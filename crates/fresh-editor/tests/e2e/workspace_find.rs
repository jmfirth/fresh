use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use fresh::config::{Config, ExplorerWidth, FileExplorerSide};
use fresh::services::authority::Authority;
use fresh::services::env_provider::EnvProvider;
use fresh::services::remote::{ProcessSpawner, SpawnError, SpawnResult};
use fresh::services::workspace_trust::WorkspaceTrust;
use fresh::test_api::Action;
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

fn git(project: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(project)
        .output()
        .expect("git must be available for Find E2E");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn find_harness(width: u16, side: FileExplorerSide) -> EditorTestHarness {
    let mut config = Config::default();
    config.editor.animations = false;
    config.editor.double_click_time_ms = 1000;
    config.file_explorer.side = side;
    let project = tempfile::tempdir().unwrap().keep();
    git(&project, &["init", "-q"]);
    git(&project, &["config", "user.email", "find@example.test"]);
    git(&project, &["config", "user.name", "Find Test"]);
    fs::write(
        project.join("needle.txt"),
        "ordinary line\npersistent-sidebar-needle\nlast line\n",
    )
    .unwrap();
    fs::write(project.join("other.txt"), "nothing here\n").unwrap();
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "base"]);
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(width, 35, config, project.clone()).unwrap();
    harness.open_file(&project.join("other.txt")).unwrap();
    harness
}

#[test]
fn find_query_results_survive_mode_switch_and_enter_opens_exact_match() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.assert_screen_contains("Type to search");
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    harness
        .wait_for_screen_contains("2:1  persistent-sidebar-needle")
        .unwrap();

    let geometry = harness.workspace_sidebar_geometry().unwrap();
    harness
        .mouse_click(geometry[3].x + 1, geometry[3].y)
        .unwrap();
    harness.wait_for_screen_contains("other.txt").unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    harness
        .mouse_click(geometry[5].x + 1, geometry[5].y)
        .unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    harness.assert_screen_contains("persistent-sidebar-needle");

    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.wait_for_screen_contains("ordinary line").unwrap();
    harness.assert_screen_contains("Ln 2, Col 1");

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.type_text("definitely-not-present").unwrap();
    harness.wait_for_screen_contains("No results").unwrap();

    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.type_text("ordinary line").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    harness
        .wait_for_screen_contains("1:1  ordinary line")
        .unwrap();
}

#[test]
fn find_mouse_activation_and_right_header_use_cached_geometry() {
    let mut config = Config::default();
    config.editor.animations = false;
    config.file_explorer.side = FileExplorerSide::Right;
    config.file_explorer.width = ExplorerWidth::Columns(24);
    let mut harness = EditorTestHarness::with_temp_project_and_config(80, 35, config).unwrap();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_eq!(geometry[5].x, geometry[3].right());
    let find = geometry[5];
    harness.mouse_move(find.x, find.y).unwrap();
    assert!(
        harness
            .get_cell_style(find.x, find.y)
            .expect("hovered Find selector style")
            .add_modifier
            .contains(ratatui::style::Modifier::UNDERLINED),
        "hover treatment must remain quiet and legible without a tab frame"
    );
    harness.mouse_click(find.x, find.y).unwrap();
    harness.wait_for_screen_contains("Type to search").unwrap();
    let active = harness.workspace_sidebar_geometry().unwrap();
    assert_eq!(active[5], find, "selection must not move the Find target");
    harness.assert_screen_contains("Find");
    harness.assert_screen_contains("Type to search");
}

#[test]
fn find_result_double_click_activates_the_match_in_editor() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    let content = harness.workspace_sidebar_geometry().unwrap()[2];
    let row = content.y + 2;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        harness
            .send_mouse(MouseEvent {
                kind,
                column: content.x + 2,
                row,
                modifiers: KeyModifiers::NONE,
            })
            .unwrap();
    }
    harness.render().unwrap();
    harness.wait_for_screen_contains("ordinary line").unwrap();
    harness.assert_screen_contains("Ln 2, Col 1");
}

#[test]
fn find_heading_double_click_does_not_open_the_stale_selected_match() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    let content = harness.workspace_sidebar_geometry().unwrap()[2];
    // Query occupies the first content row; the grouped file heading is next.
    let row = content.y + 1;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        harness
            .send_mouse(MouseEvent {
                kind,
                column: content.x + 2,
                row,
                modifiers: KeyModifiers::NONE,
            })
            .unwrap();
    }
    harness.render().unwrap();
    harness.assert_screen_contains("nothing here");
    harness.assert_screen_not_contains("ordinary line");
}

#[test]
fn live_grep_overlay_does_not_replace_persistent_sidebar_state() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();

    harness.api_mut().dispatch(Action::OpenLiveGrep);
    harness.render().unwrap();
    harness.wait_for_screen_contains("Live grep:").unwrap();
    harness.type_text("overlay-only-query").unwrap();
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.render().unwrap();

    harness.assert_screen_contains("persistent-sidebar-needle");
    harness.assert_screen_contains("needle.txt  1");
    harness.assert_screen_not_contains("overlay-only-query");
}

#[test]
fn find_prefers_eligible_unsaved_file_buffer_content_over_disk() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    let root = harness.editor_mut().active_window().root.clone();
    harness.open_file(&root.join("needle.txt")).unwrap();
    harness.api_mut().dispatch(Action::MoveDocumentEnd);
    harness.type_text("unsaved-only-needle\n").unwrap();

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("unsaved-only-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    harness
        .wait_for_screen_contains("● 4:1  unsaved-only-needle")
        .unwrap();
}

#[test]
fn origin_window_unsaved_text_survives_switch_during_async_search() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    let root_a = harness.editor_mut().active_window().root.clone();
    harness.open_file(&root_a.join("needle.txt")).unwrap();
    harness.api_mut().dispatch(Action::MoveDocumentEnd);
    harness.type_text("origin-window-unsaved-needle\n").unwrap();
    let window_a = harness.editor_mut().active_window_id();

    let root_b = tempfile::tempdir().unwrap().keep();
    git(&root_b, &["init", "-q"]);
    git(&root_b, &["config", "user.email", "find@example.test"]);
    git(&root_b, &["config", "user.name", "Find Test"]);
    fs::write(root_b.join("from-b.txt"), "window-b-synchronizer\n").unwrap();
    git(&root_b, &["add", "."]);
    git(&root_b, &["commit", "-qm", "base"]);
    let window_b = harness
        .editor_mut()
        .create_window_at(root_b, "B".to_string());

    harness.editor_mut().set_active_window(window_a);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("origin-window-unsaved-needle").unwrap();

    harness.editor_mut().set_active_window(window_b);
    harness.render().unwrap();
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("window-b-synchronizer").unwrap();
    harness.wait_for_screen_contains("from-b.txt  1").unwrap();

    harness.editor_mut().set_active_window(window_a);
    harness.render().unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    harness
        .wait_for_screen_contains("● 4:1  origin-window-unsaved-nee")
        .unwrap();
}

#[test]
fn modified_file_replaces_all_disk_hits_when_lines_shift_or_match_disappears() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    let root = harness.editor_mut().active_window().root.clone();
    let needle = root.join("needle.txt");
    harness.open_file(&needle).unwrap();
    harness.api_mut().dispatch(Action::MoveDocumentStart);
    harness.type_text("inserted line\n").unwrap();

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt  1").unwrap();
    harness
        .wait_for_screen_contains("● 3:1  persistent-sidebar-needle")
        .unwrap();
    harness.assert_screen_not_contains("  2:1  persistent-sidebar-needle");

    harness.open_file(&needle).unwrap();
    harness.api_mut().dispatch(Action::FocusEditor);
    harness.api_mut().dispatch(Action::SelectAll);
    harness
        .type_text("replacement without the search term\n")
        .unwrap();
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("No results").unwrap();
    harness.assert_screen_not_contains("needle.txt  1");
}

#[test]
fn find_preserves_structured_unicode_paths_and_utf8_byte_columns() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    let root = harness.editor_mut().active_window().root.clone();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a file:α.txt"), "αé needle\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "unicode fixture"]);

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("needle").unwrap();
    harness
        .wait_for_screen_contains("docs/a file:α.txt  1")
        .unwrap();
    harness.wait_for_screen_contains("1:6  αé needle").unwrap();
}

#[test]
fn find_falls_back_outside_a_git_repository() {
    let mut config = Config::default();
    config.editor.animations = false;
    let mut harness = EditorTestHarness::with_temp_project_and_config(100, 30, config).unwrap();
    let root = harness.editor_mut().active_window().root.clone();
    fs::write(root.join("fallback.txt"), "fallback-provider-needle\n").unwrap();

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("fallback-provider-needle").unwrap();
    harness.wait_for_screen_contains("fallback.txt  1").unwrap();
    harness
        .wait_for_screen_contains("1:1  fallback-provider-nee")
        .unwrap();
}

struct ColonPathProviderSpawner {
    provider: &'static str,
}

#[async_trait::async_trait]
impl ProcessSpawner for ColonPathProviderSpawner {
    async fn spawn(
        &self,
        command: String,
        args: Vec<String>,
        _cwd: Option<String>,
    ) -> Result<SpawnResult, SpawnError> {
        let version_probe = args.first().map(String::as_str) == Some("--version");
        let (exit_code, stdout) = if version_probe {
            if command == self.provider {
                (0, format!("{} test\n", self.provider))
            } else {
                (127, String::new())
            }
        } else if command == "ag" && self.provider == "ag" {
            assert!(args.iter().any(|arg| arg == "--ackmate"));
            (0, ":dir/a:file.txt\n1;0 6:needle content\n".into())
        } else if command == "ack" && self.provider == "ack" {
            assert!(args.iter().any(|arg| arg == "--group"));
            assert!(args.iter().any(|arg| arg == "--column"));
            (0, "dir/a:file.txt\n1:1:needle content\n".into())
        } else {
            (127, String::new())
        };
        Ok(SpawnResult {
            stdout,
            stderr: String::new(),
            exit_code,
        })
    }
}

#[test]
fn ag_and_ack_fallbacks_preserve_colons_in_paths() {
    for provider in ["ag", "ack"] {
        let root = tempfile::tempdir().unwrap().keep();
        fs::create_dir_all(root.join("dir")).unwrap();
        fs::write(root.join("dir/a:file.txt"), "needle content\n").unwrap();
        let mut harness =
            EditorTestHarness::with_config_and_working_dir(110, 32, Config::default(), root)
                .unwrap();
        let window = harness.editor_mut().active_window_id();
        let trust = Arc::new(WorkspaceTrust::permissive());
        let env = Arc::new(EnvProvider::inactive());
        let mut authority = Authority::local(trust, env);
        authority.process_spawner = Arc::new(ColonPathProviderSpawner { provider });
        authority.display_label = format!("Fake:{provider}");
        harness
            .editor_mut()
            .set_session_authority(window, authority);

        harness.api_mut().dispatch(Action::ShowWorkspaceFind);
        harness.render().unwrap();
        harness.type_text("needle").unwrap();
        harness
            .wait_for_screen_contains("dir/a:file.txt  1")
            .unwrap();
        harness
            .wait_for_screen_contains("1:1  needle content")
            .unwrap();
    }
}

#[derive(Default)]
struct RootTaggedSpawner {
    result_file: String,
    calls: Mutex<Vec<(Vec<String>, Option<String>)>>,
}

#[async_trait::async_trait]
impl ProcessSpawner for RootTaggedSpawner {
    async fn spawn(
        &self,
        command: String,
        args: Vec<String>,
        cwd: Option<String>,
    ) -> Result<SpawnResult, SpawnError> {
        self.calls.lock().unwrap().push((args.clone(), cwd));
        let stdout = if command == "git" && args.first().map(String::as_str) == Some("--version") {
            "git version test\n".to_string()
        } else if command == "git" && args.first().map(String::as_str) == Some("rev-parse") {
            "true\n".to_string()
        } else if command == "git" && args.first().map(String::as_str) == Some("grep") {
            format!("{}\01\01\0shared-authority-needle\n", self.result_file)
        } else {
            return Err(SpawnError::Process(format!(
                "unexpected command in root-tagged spawner: {command} {args:?}"
            )));
        };
        Ok(SpawnResult {
            stdout,
            stderr: String::new(),
            exit_code: 0,
        })
    }
}

fn authority_with(spawner: Arc<RootTaggedSpawner>, label: &str) -> Authority {
    let trust = Arc::new(WorkspaceTrust::permissive());
    let env = Arc::new(EnvProvider::inactive());
    let mut authority = Authority::local(trust, env);
    authority.process_spawner = spawner;
    authority.display_label = label.to_string();
    authority
}

#[test]
fn concurrent_windows_search_through_their_originating_authorities_and_roots() {
    let root_a = tempfile::tempdir().unwrap().keep();
    let root_b = tempfile::tempdir().unwrap().keep();
    fs::write(root_a.join("from-a.txt"), "shared-authority-needle\n").unwrap();
    fs::write(root_b.join("from-b.txt"), "shared-authority-needle\n").unwrap();
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(110, 32, Config::default(), root_a.clone())
            .unwrap();
    let window_a = harness.editor_mut().active_window_id();
    let window_b = harness
        .editor_mut()
        .create_window_at(root_b.clone(), "B".into());
    let editor_root_a = harness
        .editor_mut()
        .active_window()
        .root
        .to_string_lossy()
        .into_owned();
    harness.editor_mut().set_active_window(window_b);
    let editor_root_b = harness
        .editor_mut()
        .active_window()
        .root
        .to_string_lossy()
        .into_owned();
    harness.editor_mut().set_active_window(window_a);
    let spawner_a = Arc::new(RootTaggedSpawner {
        result_file: "from-a.txt".into(),
        ..RootTaggedSpawner::default()
    });
    let spawner_b = Arc::new(RootTaggedSpawner {
        result_file: "from-b.txt".into(),
        ..RootTaggedSpawner::default()
    });
    harness
        .editor_mut()
        .set_session_authority(window_a, authority_with(spawner_a.clone(), "Fake:A"));
    harness
        .editor_mut()
        .set_session_authority(window_b, authority_with(spawner_b.clone(), "Fake:B"));

    harness.editor_mut().set_active_window(window_a);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("shared-authority-needle").unwrap();
    harness.editor_mut().set_active_window(window_b);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("shared-authority-needle").unwrap();
    harness.wait_for_screen_contains("from-b.txt  1").unwrap();

    harness.editor_mut().set_active_window(window_a);
    harness.render().unwrap();
    harness.wait_for_screen_contains("from-a.txt  1").unwrap();

    let calls_a = spawner_a.calls.lock().unwrap();
    let search_calls_a: Vec<_> = calls_a
        .iter()
        .filter(|(args, _)| args.first().map(String::as_str) == Some("grep"))
        .collect();
    assert!(
        !search_calls_a.is_empty()
            && search_calls_a
                .iter()
                .all(|(_, cwd)| cwd.as_deref() == Some(editor_root_a.as_str())),
        "A root={editor_root_a:?}, calls={calls_a:?}"
    );
    let calls_b = spawner_b.calls.lock().unwrap();
    let search_calls_b: Vec<_> = calls_b
        .iter()
        .filter(|(args, _)| args.first().map(String::as_str) == Some("grep"))
        .collect();
    assert!(
        !search_calls_b.is_empty()
            && search_calls_b
                .iter()
                .all(|(_, cwd)| cwd.as_deref() == Some(editor_root_b.as_str())),
        "B root={editor_root_b:?}, calls={calls_b:?}"
    );
}

#[derive(Default)]
struct BlockingSearchSpawner {
    started: AtomicBool,
    cancelled: AtomicUsize,
    searches: AtomicUsize,
}

#[async_trait::async_trait]
impl ProcessSpawner for BlockingSearchSpawner {
    async fn spawn(
        &self,
        _command: String,
        _args: Vec<String>,
        _cwd: Option<String>,
    ) -> Result<SpawnResult, SpawnError> {
        unreachable!("workspace search uses the cancellable process path")
    }

    async fn spawn_cancellable(
        &self,
        command: String,
        args: Vec<String>,
        _cwd: Option<String>,
        _stdout_to: Option<std::path::PathBuf>,
        kill_rx: tokio::sync::oneshot::Receiver<()>,
    ) -> Result<SpawnResult, SpawnError> {
        if command == "git" && args.first().map(String::as_str) == Some("grep") {
            self.searches.fetch_add(1, Ordering::SeqCst);
            self.started.store(true, Ordering::SeqCst);
            let _ = kill_rx.await;
            self.cancelled.fetch_add(1, Ordering::SeqCst);
            return Err(SpawnError::Process("cancelled by test".into()));
        }
        Ok(SpawnResult {
            stdout: if args.first().map(String::as_str) == Some("rev-parse") {
                "true\n".into()
            } else {
                "git version test\n".into()
            },
            stderr: String::new(),
            exit_code: 0,
        })
    }
}

#[test]
fn rapid_query_edits_debounce_once_and_mode_change_kills_owned_process() {
    let root = tempfile::tempdir().unwrap().keep();
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(100, 30, Config::default(), root).unwrap();
    let spawner = Arc::new(BlockingSearchSpawner::default());
    let window = harness.editor_mut().active_window_id();
    let trust = Arc::new(WorkspaceTrust::permissive());
    let env = Arc::new(EnvProvider::inactive());
    let mut authority = Authority::local(trust, env);
    authority.process_spawner = spawner.clone();
    harness
        .editor_mut()
        .set_session_authority(window, authority);

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("debounced-query").unwrap();
    harness
        .wait_until(|_| spawner.started.load(Ordering::SeqCst))
        .unwrap();
    assert_eq!(spawner.searches.load(Ordering::SeqCst), 1);

    harness
        .send_key(KeyCode::Char('x'), KeyModifiers::NONE)
        .unwrap();
    harness
        .wait_until(|_| spawner.cancelled.load(Ordering::SeqCst) >= 1)
        .unwrap();
    harness
        .wait_until(|_| spawner.searches.load(Ordering::SeqCst) >= 2)
        .unwrap();

    let geometry = harness.workspace_sidebar_geometry().unwrap();
    harness
        .mouse_click(geometry[3].x + 1, geometry[3].y)
        .unwrap();
    harness
        .wait_until(|_| spawner.cancelled.load(Ordering::SeqCst) >= 2)
        .unwrap();
}

struct UnavailableSpawner;

#[async_trait::async_trait]
impl ProcessSpawner for UnavailableSpawner {
    async fn spawn(
        &self,
        _command: String,
        _args: Vec<String>,
        _cwd: Option<String>,
    ) -> Result<SpawnResult, SpawnError> {
        Ok(SpawnResult {
            stdout: String::new(),
            stderr: "not installed".into(),
            exit_code: 127,
        })
    }
}

#[test]
fn find_surfaces_no_backend_as_an_error_instead_of_no_results() {
    let root = tempfile::tempdir().unwrap().keep();
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 30, Config::default(), root).unwrap();
    let window = harness.editor_mut().active_window_id();
    let trust = Arc::new(WorkspaceTrust::permissive());
    let env = Arc::new(EnvProvider::inactive());
    let mut authority = Authority::local(trust, env);
    authority.process_spawner = Arc::new(UnavailableSpawner);
    harness
        .editor_mut()
        .set_session_authority(window, authority);

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("needle").unwrap();
    harness
        .wait_for_screen_contains("Search unavailable")
        .unwrap();
    harness.assert_screen_contains("no workspace search backend");
    harness.assert_screen_not_contains("No results");
}

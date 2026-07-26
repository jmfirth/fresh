use crate::common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::{Config, FileExplorerSide};
use fresh::test_api::Action;
use std::fs;
use std::process::Command;

fn git(project: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(project)
        .output()
        .expect("git must be available for Changes E2E");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn repository_harness() -> (EditorTestHarness, std::path::PathBuf) {
    let mut config = Config::default();
    config.editor.animations = false;
    let project = tempfile::tempdir().unwrap().keep();
    let plugins = project.join("plugins");
    fs::create_dir_all(&plugins).unwrap();
    copy_plugin(&plugins, "audit_mode");
    copy_plugin_lib(&plugins);
    git(&project, &["init", "-q"]);
    git(&project, &["config", "user.email", "fresh@example.test"]);
    git(&project, &["config", "user.name", "Fresh Test"]);
    fs::write(project.join("staged.txt"), "staged base\n").unwrap();
    fs::write(project.join("unstaged.txt"), "unstaged base\n").unwrap();
    fs::write(project.join("deleted.txt"), "deleted truth\n").unwrap();
    git(&project, &["add", "--", "."]);
    git(&project, &["commit", "-qm", "base"]);
    fs::write(project.join("staged.txt"), "staged current\n").unwrap();
    git(&project, &["add", "--", "staged.txt"]);
    fs::write(project.join("unstaged.txt"), "unstaged current\n").unwrap();
    fs::write(project.join("新規.rs"), "unicode untracked\n").unwrap();
    fs::remove_file(project.join("deleted.txt")).unwrap();
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 35, config, project.clone()).unwrap();
    harness.open_file(&project.join("staged.txt")).unwrap();
    (harness, project)
}

fn assert_active_mode_frame(
    harness: &EditorTestHarness,
    header: ratatui::layout::Rect,
    tab: ratatui::layout::Rect,
    leading: bool,
) {
    let cell = |row: u16, col: u16| {
        harness
            .get_screen_row(row as usize)
            .chars()
            .nth(col as usize)
            .unwrap_or_else(|| panic!("missing rendered cell ({col}, {row})"))
    };
    assert_eq!(cell(header.y, tab.x), '┌');
    assert_eq!(cell(header.y, tab.right() - 1), '┐');
    assert_eq!(cell(tab.y, tab.x), '│');
    assert_eq!(cell(tab.y, tab.right() - 1), '│');
    assert_eq!(
        cell(header.bottom() - 1, tab.x),
        if leading { '│' } else { '┘' }
    );
    assert_eq!(cell(header.bottom() - 1, tab.right() - 1), '└');
}

fn assert_borrowed_perimeter_mode_frame(
    harness: &EditorTestHarness,
    outer: ratatui::layout::Rect,
    header: ratatui::layout::Rect,
    tab: ratatui::layout::Rect,
) {
    let cell = |row: u16, col: u16| {
        harness
            .get_screen_row(row as usize)
            .chars()
            .nth(col as usize)
            .unwrap_or_else(|| panic!("missing rendered cell ({col}, {row})"))
    };
    assert_eq!(tab.x, outer.x + 1);
    assert_eq!(cell(header.y, outer.x), '┬');
    assert_eq!(cell(header.y, tab.x), '─');
    assert_eq!(cell(header.y, tab.right() - 1), '┐');
    assert_eq!(cell(tab.y, outer.x), '│');
    assert_ne!(cell(tab.y, tab.x), '│');
    assert_eq!(cell(tab.y, tab.right() - 1), '│');
    assert_eq!(cell(header.bottom() - 1, outer.x), '┼');
    assert_eq!(cell(header.bottom() - 1, tab.x), ' ');
    assert_eq!(cell(header.bottom() - 1, tab.right() - 1), '└');
}

#[test]
fn changes_mode_keyboard_open_refresh_and_safe_stage_unstage_are_rendered() {
    let (mut harness, _project) = repository_harness();
    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Staged (1)")
                && screen.contains("Changes (2)")
                && screen.contains("Untracked (1)")
        })
        .unwrap();

    // Arrow selection remains in the repository list. It must not replace
    // the MRU ordinary editor leaf with a raw file preview.
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness.assert_screen_contains("staged current");
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness.assert_screen_contains("staged current");
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness.assert_screen_contains("staged current");

    // Ctrl+Space is the only index mutation: untracked → staged, then staged
    // → untracked. Both transitions are asserted through the rendered groups.
    harness
        .send_key(KeyCode::Char(' '), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Staged (2)")
                && screen.contains("Changes (2)")
                && !screen.contains("Untracked (1)")
        })
        .unwrap();
    harness
        .send_key(KeyCode::Char(' '), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Staged (1)")
                && screen.contains("Changes (2)")
                && screen.contains("Untracked (1)")
        })
        .unwrap();

    // Enter promotes the selected identity through the existing Review Diff
    // composite. Closing the review returns to the MRU ordinary editor leaf.
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.wait_for_screen_contains("Review Diff").unwrap();
    harness.wait_for_screen_contains("UNTRACKED ·").unwrap();
    harness
        .send_key(KeyCode::Char('q'), KeyModifiers::NONE)
        .unwrap();
    harness.wait_for_screen_contains("staged current").unwrap();
}

#[test]
fn changes_header_and_file_rows_use_real_mouse_geometry() {
    let (mut harness, _project) = repository_harness();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    harness.wait_for_screen_contains("Changes").unwrap();

    let geometry = harness
        .workspace_sidebar_geometry()
        .expect("rendered workspace sidebar geometry");
    assert_active_mode_frame(&harness, geometry[1], geometry[3], true);
    let changes_tab = geometry[4];
    harness
        .mouse_click(changes_tab.x + 1, changes_tab.y)
        .unwrap();
    harness.wait_for_screen_contains("Staged (1)").unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_active_mode_frame(&harness, geometry[1], geometry[4], false);

    let content = harness.workspace_sidebar_geometry().unwrap()[2];
    let (file_col, file_row) = harness
        .find_text_in_area("unstaged.txt", content)
        .expect("rendered unstaged file row");
    harness.mouse_click(file_col, file_row).unwrap();
    harness.mouse_click(file_col, file_row).unwrap();
    harness.wait_for_screen_contains("Review Diff").unwrap();
    harness.wait_for_screen_contains("unstaged.txt").unwrap();
}

#[test]
fn constrained_sidebar_keeps_balanced_mode_tab_joints() {
    let mut config = Config::default();
    config.editor.animations = false;
    config.file_explorer.width = fresh::config::ExplorerWidth::Columns(14);
    let mut harness = EditorTestHarness::with_temp_project_and_config(80, 35, config).unwrap();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert!(geometry[3].width < 10 && geometry[4].width < 10);
    assert_active_mode_frame(&harness, geometry[1], geometry[3], true);

    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness.render().unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_active_mode_frame(&harness, geometry[1], geometry[4], false);
}

#[test]
fn right_sidebar_mode_tabs_join_cached_perimeter_at_normal_width() {
    let (mut harness, _project) = repository_harness();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
    harness.render().unwrap();

    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_borrowed_perimeter_mode_frame(&harness, geometry[0], geometry[1], geometry[3]);

    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness.wait_for_screen_contains("Staged (1)").unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_active_mode_frame(&harness, geometry[1], geometry[4], false);
}

#[test]
fn right_sidebar_mode_tabs_join_cached_perimeter_when_constrained() {
    let mut config = Config::default();
    config.editor.animations = false;
    config.file_explorer.side = FileExplorerSide::Right;
    config.file_explorer.width = fresh::config::ExplorerWidth::Columns(14);
    let mut harness = EditorTestHarness::with_temp_project_and_config(80, 35, config).unwrap();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();

    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert!(geometry[3].width < 10 && geometry[4].width < 10);
    assert_borrowed_perimeter_mode_frame(&harness, geometry[0], geometry[1], geometry[3]);

    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness.render().unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_active_mode_frame(&harness, geometry[1], geometry[4], false);
}

#[test]
fn deleted_change_activation_renders_old_side_truth() {
    let (mut harness, _project) = repository_harness();
    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness.wait_for_screen_contains("deleted.txt").unwrap();
    let content = harness.workspace_sidebar_geometry().unwrap()[2];
    let (col, row) = harness
        .find_text_in_area("deleted.txt", content)
        .expect("deleted row inside cached sidebar content rect");
    harness.mouse_click(col, row).unwrap();
    harness.mouse_click(col, row).unwrap();
    harness.wait_for_screen_contains("Review Diff").unwrap();
    harness.wait_for_screen_contains("deleted.txt").unwrap();
    harness.wait_for_screen_contains("deleted truth").unwrap();
}

#[test]
fn changes_wheel_scroll_uses_sidebar_geometry_and_survives_mode_restore() {
    let (mut harness, project) = repository_harness();
    for index in 0..40 {
        fs::write(project.join(format!("wheel-{index:02}.txt")), "wheel\n").unwrap();
    }
    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness.wait_for_screen_contains("Untracked (41)").unwrap();
    let content = harness.workspace_sidebar_geometry().unwrap()[2];
    for _ in 0..6 {
        harness
            .mouse_scroll_down(content.x + 1, content.y + 2)
            .unwrap();
    }
    harness.assert_screen_contains("wheel-39.txt");
    harness.assert_screen_contains("staged current");

    let tabs = harness.workspace_sidebar_geometry().unwrap();
    harness.mouse_click(tabs[3].x + 1, tabs[3].y).unwrap();
    harness.wait_for_screen_contains("staged.txt").unwrap();
    let tabs = harness.workspace_sidebar_geometry().unwrap();
    harness.mouse_click(tabs[4].x + 1, tabs[4].y).unwrap();
    harness.wait_for_screen_contains("wheel-39.txt").unwrap();
    harness.assert_screen_not_contains("File Explorer");
}

#[test]
fn changes_mode_explains_non_repository_state() {
    let mut harness = EditorTestHarness::with_temp_project(80, 24).unwrap();
    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness
        .wait_for_screen_contains("Not a Git repository")
        .unwrap();
    harness.assert_screen_not_contains("Commit");
    harness.assert_screen_not_contains("Discard");
}

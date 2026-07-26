//! Regression for issue #2027: quitting with only a virtual buffer
//! visible (Dashboard, plugin scratch buffers) used to clobber the
//! on-disk workspace to empty — silently wiping the user's saved
//! open-file list. The fix lives in
//! `Editor::save_workspace`: refuse to overwrite a workspace that
//! has real content with an all-virtual snapshot.
//!
//! These tests drive the Editor directly rather than through the
//! TUI: we open a real file, save the workspace, then mutate the
//! buffer set and call save_workspace a second time. The on-disk
//! file is what we assert against.

mod common;

use fresh::config::Config;
use fresh::services::plugins::api::PluginCommand;
use fresh::test_api::Action;
use fresh::view::split::SplitRole;
use fresh::view::ui::tabs::TabBarPresentation;
use fresh::workspace::{find_workspace_file_by_root, Workspace};
use std::path::Path;
use tempfile::TempDir;

use common::harness::EditorTestHarness;

fn read_workspace(working_dir: &Path) -> Option<Workspace> {
    let path = find_workspace_file_by_root(working_dir).ok()??;
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Close the harness's initial seed buffer (the unnamed scratch
/// the editor opens with) so the visible buffer set matches the
/// production scenarios we're emulating: the Dashboard's
/// openDashboard() closes leftover untitled scratch buffers
/// before showing itself, and the "truly empty" scenario by
/// definition has no buffers at all.
fn close_unnamed_buffers(harness: &mut EditorTestHarness) {
    let ids: Vec<_> = harness
        .editor()
        .active_window()
        .buffer_metadata
        .iter()
        .filter_map(|(id, m)| {
            let path_empty = m
                .file_path()
                .map(|p| p.as_os_str().is_empty())
                .unwrap_or(true);
            let is_file_kind = m.file_path().is_some();
            if is_file_kind && path_empty {
                Some(*id)
            } else {
                None
            }
        })
        .collect();
    for id in ids {
        let _ = harness.editor_mut().force_close_buffer(id);
    }
}

#[test]
fn save_with_only_virtual_buffer_does_not_clobber_real_workspace() {
    let temp = TempDir::new().unwrap();
    let project_dir = temp.path().join("project");
    std::fs::create_dir(&project_dir).unwrap();
    let project_dir = project_dir.canonicalize().unwrap();

    let real_file = project_dir.join("kept.txt");
    std::fs::write(&real_file, "important user content").unwrap();

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        80,
        24,
        Config::default(),
        project_dir.clone(),
    )
    .unwrap();

    // First save: a real file is open. Should land on disk with content.
    harness.open_file(&real_file).unwrap();
    harness.editor_mut().save_workspace().unwrap();

    let initial = read_workspace(&project_dir).expect("first save should write the workspace");
    assert!(
        !initial.has_no_real_content(),
        "sanity: first save must record the open file"
    );

    // Now simulate the bug's trigger: open a virtual buffer
    // (Dashboard), close any leftover unnamed scratch buffers (the
    // dashboard's openDashboard() does this in production), and
    // close the real file. The remaining live state is just the
    // virtual Dashboard buffer — which the serializer strips.
    let _virtual_id = harness
        .editor_mut()
        .active_window_mut()
        .create_virtual_buffer("Dashboard".to_string(), "dashboard".to_string(), true);
    close_unnamed_buffers(&mut harness);
    let real_id = harness
        .editor()
        .active_window()
        .buffer_metadata
        .iter()
        .find(|(_, m)| {
            m.file_path()
                .map(|p| p.ends_with("kept.txt"))
                .unwrap_or(false)
        })
        .map(|(id, _)| *id)
        .expect("real file buffer must exist after open_file");
    harness.editor_mut().force_close_buffer(real_id).unwrap();

    // Now only the virtual Dashboard buffer is in the active
    // window. Without the guard, save_workspace would write an
    // empty workspace and lose `kept.txt`.
    harness.editor_mut().save_workspace().unwrap();

    let after = read_workspace(&project_dir)
        .expect("workspace file must still exist; the guard skips the write, not delete it");
    assert!(
        !after.has_no_real_content(),
        "all-virtual save must NOT clobber the real workspace (issue #2027); got empty workspace"
    );
    let after_files: Vec<_> = after
        .split_states
        .values()
        .flat_map(|s| s.open_tabs.iter().cloned())
        .collect();
    assert!(
        !after_files.is_empty(),
        "previous open_tabs must be preserved after the no-op save"
    );
}

/// Terminals need a real PTY. On sandboxed CI without `/dev/ptmx` we skip
/// rather than fail.
fn pty_available() -> bool {
    use portable_pty::{native_pty_system, PtySize};
    native_pty_system()
        .openpty(PtySize {
            rows: 1,
            cols: 1,
            pixel_width: 0,
            pixel_height: 0,
        })
        .is_ok()
}

/// The terminal counterpart to the two tests above, covering the
/// terminal-vs-file distinction the issue #2027 guard must make.
///
/// A terminal is live runtime state, not a saved file reference. Once the
/// user closes a restored terminal — leaving only the virtual Dashboard, the
/// exact all-virtual condition the #2027 guard protects — the now-empty
/// snapshot MUST overwrite the on-disk workspace. Otherwise the closed
/// terminal is resurrected on the next restart (the terminal-reappears bug).
///
/// Without the fix the guard treats the on-disk terminal as "real content"
/// worth preserving and skips the save, so the terminal survives and this
/// test fails. With the fix (`has_no_preservable_content`, which ignores
/// terminals) the save proceeds and the terminal is dropped.
#[test]
fn closing_restored_terminal_with_only_dashboard_drops_it_from_workspace() {
    if !pty_available() {
        eprintln!("Skipping terminal workspace test: PTY not available");
        return;
    }

    let temp = TempDir::new().unwrap();
    let project_dir = temp.path().join("project");
    std::fs::create_dir(&project_dir).unwrap();
    let project_dir = project_dir.canonicalize().unwrap();

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        80,
        24,
        Config::default(),
        project_dir.clone(),
    )
    .unwrap();

    // Open a terminal and drop the startup `[No Name]` scratch buffer, so the
    // saved workspace mirrors the manual repro: a terminal and nothing else.
    harness.editor_mut().open_terminal();
    let terminal_id = harness.editor().active_buffer();
    close_unnamed_buffers(&mut harness);

    // First save: a terminal is open. It lands on disk, and it is the only
    // thing there — no file/unnamed content to preserve.
    harness.editor_mut().save_workspace().unwrap();
    let initial = read_workspace(&project_dir).expect("first save should write the workspace");
    assert_eq!(
        initial.terminals.len(),
        1,
        "sanity: first save must record the open terminal"
    );
    assert!(
        initial.has_no_preservable_content(),
        "sanity: the only on-disk content is the terminal (nothing to preserve)"
    );

    // Mirror the production close path: the Dashboard virtual buffer is
    // shown, leftover scratch buffers are closed, and the user closes the
    // terminal. The only live buffer left is the virtual Dashboard.
    harness
        .editor_mut()
        .active_window_mut()
        .create_virtual_buffer("Dashboard".to_string(), "dashboard".to_string(), true);
    close_unnamed_buffers(&mut harness);
    harness
        .editor_mut()
        .force_close_buffer(terminal_id)
        .unwrap();

    // The save must drop the now-closed terminal rather than preserve it.
    harness.editor_mut().save_workspace().unwrap();

    let after = read_workspace(&project_dir).expect("workspace file must still exist");
    assert!(
        after.terminals.is_empty(),
        "a closed terminal must not survive in the saved workspace (it would be \
         resurrected on the next restart); got {} terminal(s)",
        after.terminals.len()
    );
}

/// A selected plugin utility is runtime-only, but it must not cause the
/// UtilityDock's durable terminal to vanish from a real save/restore cycle.
/// The restore deliberately runs in a new editor instance: inspecting just
/// `capture_workspace` would miss the deserialization fallback that chooses a
/// surviving dock target.
#[test]
fn selected_runtime_utility_restores_its_durable_dock_terminal() {
    if !pty_available() {
        eprintln!("Skipping utility-dock workspace restore test: PTY not available");
        return;
    }

    let temp = TempDir::new().unwrap();
    let project_dir = temp.path().join("project");
    std::fs::create_dir(&project_dir).unwrap();
    let project_dir = project_dir.canonicalize().unwrap();

    {
        let mut harness = EditorTestHarness::with_config_and_working_dir(
            100,
            30,
            Config::default(),
            project_dir.clone(),
        )
        .unwrap();

        harness.api_mut().dispatch(Action::OpenTerminalInDock);
        let dock = harness
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock)
            .expect("opening a dock terminal creates the singleton UtilityDock");
        let terminal = harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock)
            .expect("dock starts with a terminal tab");
        if harness
            .editor()
            .active_window()
            .get_terminal_id(terminal)
            .is_none()
        {
            eprintln!("Skipping utility-dock workspace restore test: terminal unavailable");
            return;
        }

        harness
            .editor_mut()
            .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
                name: "*Runtime Results*".into(),
                mode: "runtime-results".into(),
                read_only: true,
                entries: Vec::new(),
                ratio: 0.3,
                direction: Some("horizontal".into()),
                panel_id: Some("runtime-results".into()),
                show_line_numbers: false,
                show_cursors: false,
                editing_disabled: true,
                line_wrap: Some(false),
                before: false,
                role: Some("utility_dock".into()),
                scrollable: Some(true),
                request_id: None,
            })
            .unwrap();
        let runtime_utility = *harness
            .editor()
            .panel_ids_for_test()
            .get("runtime-results")
            .expect("runtime utility is selected before save");
        assert_eq!(harness.editor().active_buffer_id(), runtime_utility);

        harness.editor_mut().save_workspace().unwrap();
        let persisted = read_workspace(&project_dir).expect("workspace was saved");
        assert_eq!(
            persisted.terminals.len(),
            1,
            "the selected virtual utility must not hide the durable terminal from serialization"
        );
    }

    let mut restored =
        EditorTestHarness::with_config_and_working_dir(100, 30, Config::default(), project_dir)
            .unwrap();
    assert!(
        restored.editor_mut().try_restore_workspace().unwrap(),
        "the saved workspace must restore into a fresh editor instance"
    );
    let dock = restored
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("restored durable terminal recreates its UtilityDock host");
    let restored_terminal = restored
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock)
        .expect("restored dock has a selected durable target");
    assert!(
        restored
            .editor()
            .active_window()
            .get_terminal_id(restored_terminal)
            .is_some(),
        "the dock's surviving selected target must be the restored terminal, not virtual content"
    );
    assert!(
        !restored
            .editor()
            .panel_ids_for_test()
            .contains_key("runtime-results"),
        "runtime-only plugin utilities must not be reconstructed during restore"
    );
}

#[test]
fn plural_dock_terminals_restore_order_active_identity_geometry_and_close_mru() {
    if !pty_available() {
        eprintln!("Skipping plural dock-terminal restore test: PTY not available");
        return;
    }

    let temp = TempDir::new().unwrap();
    let project_dir = temp.path().join("plural-terminal-project");
    std::fs::create_dir(&project_dir).unwrap();
    let project_dir = project_dir.canonicalize().unwrap();
    let mut original_backing_order = Vec::new();

    {
        let mut harness = EditorTestHarness::with_config_and_working_dir(
            120,
            35,
            Config::default(),
            project_dir.clone(),
        )
        .unwrap();
        for ordinal in 1..=3 {
            harness.api_mut().dispatch(Action::OpenTerminalInDock);
            let buffer_id = harness.editor().active_buffer_id();
            let terminal_id = harness
                .editor()
                .active_window()
                .get_terminal_id(buffer_id)
                .expect("dock terminal spawned");
            assert!(
                harness
                    .editor()
                    .terminal_manager()
                    .get(terminal_id)
                    .is_some_and(|handle| handle.is_alive()),
                "terminal {ordinal} has a live process identity before save"
            );
            original_backing_order.push(
                harness
                    .editor()
                    .terminal_backing_files()
                    .get(&terminal_id)
                    .cloned()
                    .expect("terminal backing identity"),
            );
        }
        harness.render().unwrap();
        let rail = harness
            .editor()
            .split_tab_geometry_for_tests()
            .into_iter()
            .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
            .and_then(|geometry| geometry.terminal_session_rail)
            .expect("three live terminals publish a rail before save");
        assert_eq!(rail.items.len(), 3);
        assert!(rail.items[2].active);

        harness.editor_mut().save_workspace().unwrap();
        let persisted = read_workspace(&project_dir).expect("workspace persisted");
        assert_eq!(persisted.terminals.len(), 3);
        assert_eq!(
            persisted
                .terminals
                .iter()
                .map(|terminal| terminal.backing_path.clone())
                .collect::<Vec<_>>(),
            original_backing_order,
            "serialized terminal indices follow dock creation/tab order"
        );
    }

    let mut restored =
        EditorTestHarness::with_config_and_working_dir(120, 35, Config::default(), project_dir)
            .unwrap();
    assert!(restored.editor_mut().try_restore_workspace().unwrap());
    restored.render().unwrap();
    restored
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("restored UtilityDock");
    let rail = restored
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("plural restored PTYs publish their rail");
    assert_eq!(rail.items.len(), 3);
    assert!(
        rail.items[2].active,
        "saved active third session is restored"
    );
    assert_eq!(
        restored.editor().active_buffer_id(),
        rail.items[2].buffer_id
    );

    let restored_backing_order = rail
        .items
        .iter()
        .map(|item| {
            let terminal_id = restored
                .editor()
                .active_window()
                .get_terminal_id(item.buffer_id)
                .expect("restored rail item has a terminal identity");
            let handle = restored
                .editor()
                .terminal_manager()
                .get(terminal_id)
                .expect("restored rail item has a process handle");
            assert!(handle.is_alive());
            restored
                .editor()
                .terminal_backing_files()
                .get(&terminal_id)
                .cloned()
                .expect("restored backing identity")
        })
        .collect::<Vec<_>>();
    assert_eq!(restored_backing_order, original_backing_order);

    let active = restored.editor().active_buffer_id();
    let (_, _, content, _, _, _) = restored
        .editor()
        .get_split_areas()
        .iter()
        .find(|(_, buffer_id, _, _, _, _)| *buffer_id == active)
        .copied()
        .expect("restored active terminal content geometry");
    let terminal_id = restored
        .editor()
        .active_window()
        .get_terminal_id(active)
        .unwrap();
    assert_eq!(
        restored
            .editor()
            .terminal_manager()
            .get(terminal_id)
            .unwrap()
            .size(),
        (content.width, content.height),
        "restored active PTY is resized to the rail-inset content rect"
    );

    let expected_mru = rail.items[1].buffer_id;
    restored.api_mut().dispatch(Action::CloseTab);
    restored.render().unwrap();
    assert_eq!(restored.editor().active_buffer_id(), expected_mru);
    let after_close = restored
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("two restored survivors retain the rail");
    assert_eq!(after_close.items.len(), 2);
    assert!(after_close.items[1].active);
}

#[test]
fn closing_real_files_without_virtual_buffer_overwrites_workspace() {
    // Complement of the test above: closing every real file when
    // NO virtual buffer is present must NOT be blocked by the
    // guard — otherwise the user can never legitimately drop a
    // file from their saved workspace. Fresh's invariant forces
    // at least one buffer to exist at all times (the editor
    // synthesises an unnamed placeholder when the last one
    // closes), so the post-close snapshot is "unnamed-only", not
    // literally empty. The contract we check here is just:
    // `once.txt` must NOT be in the post-save workspace.
    let temp = TempDir::new().unwrap();
    let project_dir = temp.path().join("project");
    std::fs::create_dir(&project_dir).unwrap();
    let project_dir = project_dir.canonicalize().unwrap();

    let real_file = project_dir.join("once.txt");
    std::fs::write(&real_file, "first session").unwrap();

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        80,
        24,
        Config::default(),
        project_dir.clone(),
    )
    .unwrap();

    harness.open_file(&real_file).unwrap();
    harness.editor_mut().save_workspace().unwrap();
    let before = read_workspace(&project_dir).unwrap();
    let before_has_once = before.split_states.values().any(|s| {
        s.open_tabs.iter().any(|t| {
            use fresh::workspace::SerializedTabRef;
            matches!(t, SerializedTabRef::File(p) if p.ends_with("once.txt"))
        })
    });
    assert!(before_has_once, "sanity: first save must include once.txt");

    let real_id = harness
        .editor()
        .active_window()
        .buffer_metadata
        .iter()
        .find(|(_, m)| {
            m.file_path()
                .map(|p| p.ends_with("once.txt"))
                .unwrap_or(false)
        })
        .map(|(id, _)| *id)
        .expect("real file buffer must exist after open_file");
    harness.editor_mut().force_close_buffer(real_id).unwrap();
    harness.editor_mut().save_workspace().unwrap();

    let after = read_workspace(&project_dir).expect("workspace file must still exist");
    let after_has_once = after.split_states.values().any(|s| {
        s.open_tabs.iter().any(|t| {
            use fresh::workspace::SerializedTabRef;
            matches!(t, SerializedTabRef::File(p) if p.ends_with("once.txt"))
        })
    });
    assert!(
        !after_has_once,
        "closing the real file (no virtual buffers present) must remove it from \
         the saved workspace, but once.txt is still listed: {:#?}",
        after.split_states
    );
}

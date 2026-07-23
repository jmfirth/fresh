//! Focused integration proofs for the relayout/renderer/PTY geometry seam.
//!
//! These assertions intentionally inspect PTY and rendered split rectangles,
//! so they live outside `tests/e2e/`: E2E tests remain user-flow/rendered-output
//! checks, while this target verifies the internal contract directly.

mod common;

use common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::model::event::SplitDirection;
use fresh::test_api::Action;
use fresh::view::prompt::PromptType;
use std::fs;
use std::path::PathBuf;

fn assert_visible_terminal_ptys_match_rendered_content(harness: &EditorTestHarness) {
    for (_, buffer_id, content_rect, _, _, _) in harness.editor().get_split_areas() {
        let Some(terminal_id) = harness.editor().active_window().get_terminal_id(*buffer_id) else {
            continue;
        };
        let actual = harness
            .editor()
            .terminal_manager()
            .get(terminal_id)
            .expect("visible terminal should have a PTY handle")
            .size();
        assert_eq!(
            actual,
            (content_rect.width, content_rect.height),
            "PTY for {buffer_id:?} must match painted content {content_rect:?}"
        );
    }
}

fn open_terminal_or_skip(harness: &mut EditorTestHarness) -> bool {
    harness.editor_mut().open_terminal();
    let buffer = harness.editor().active_buffer_id();
    if harness
        .editor()
        .active_window()
        .get_terminal_id(buffer)
        .is_none()
    {
        eprintln!("Skipping PTY geometry test: terminal unavailable");
        return false;
    }
    true
}

#[test]
fn relayout_ptys_match_renderer_across_shell_and_topology_transitions() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness
        .editor_mut()
        .open_terminal_split(SplitDirection::Vertical);
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness.editor_mut().toggle_file_explorer();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness.editor_mut().toggle_file_explorer_side();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness.api_mut().dispatch(Action::ToggleMenuBar);
    harness.api_mut().dispatch(Action::ToggleStatusBar);
    harness.api_mut().dispatch(Action::ToggleTabBar);
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness
        .editor_mut()
        .start_prompt("Find: ".to_string(), PromptType::Search);
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness.editor_mut().cancel_prompt();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    // A real user input transition from non-empty Quick Open results to an
    // empty list restores the status row while the prompt stays open.
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);
    harness.type_text("zzzz-no-command-can-match-zzzz").unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();

    // File-open state is materialized after the prompt itself; the second
    // transition suppresses the status row and must resize immediately.
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness
        .send_key(KeyCode::Char('f'), KeyModifiers::ALT)
        .unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);
}

#[test]
fn collapsed_utility_dock_is_absent_from_geometry_without_destroying_its_pty() {
    use fresh::view::split::SplitRole;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping dock PTY preservation test: terminal unavailable");
        return;
    };
    let dock_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("dock leaf has a buffer");
    let Some(terminal_id) = harness
        .editor()
        .active_window()
        .get_terminal_id(dock_buffer)
    else {
        eprintln!("Skipping dock PTY preservation test: terminal unavailable");
        return;
    };

    harness.render().unwrap();
    let pty_size_before_collapse = harness
        .editor()
        .terminal_manager()
        .get(terminal_id)
        .expect("dock terminal has a PTY handle")
        .size();
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .any(|(_, buffer, _, _, _, _)| *buffer == dock_buffer));

    // The dock is focused after OpenTerminalInDock, so Toggle is a user
    // collapse. It returns focus to the MRU editor leaf but must retain the
    // dock's leaf, tab, buffer, and PTY while removing every visible rect.
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    harness.render().unwrap();

    assert_ne!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf,
        "focused collapse must return to an editor leaf"
    );
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .all(|(_, buffer, _, _, _, _)| *buffer != dock_buffer));
    assert_eq!(
        harness
            .editor()
            .terminal_manager()
            .get(terminal_id)
            .expect("hidden dock terminal remains alive")
            .size(),
        pty_size_before_collapse,
        "hidden dock must be omitted from resize rather than receiving a zero grid"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock_leaf),
        Some(dock_buffer),
        "collapse is presentation only"
    );
    assert!(harness
        .editor()
        .split_view_state_for_tests(dock_leaf)
        .expect("hidden dock keeps its view state")
        .has_buffer(dock_buffer));

    // Repeated reveal reuses the same singleton leaf and terminal tab.
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    harness.render().unwrap();
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .any(|(_, buffer, _, _, _, _)| *buffer == dock_buffer));
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock),
        Some(dock_leaf)
    );
}

#[test]
fn utility_dock_threshold_uses_shell_geometry_and_resize_never_reclaims_focus() {
    use fresh::view::split::SplitRole;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping dock threshold test: terminal unavailable");
        return;
    };
    let dock_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("dock leaf has a buffer");
    if harness
        .editor()
        .active_window()
        .get_terminal_id(dock_buffer)
        .is_none()
    {
        eprintln!("Skipping dock threshold test: terminal unavailable");
        return;
    }

    harness.render().unwrap();
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .any(|(_, buffer, _, _, _, _)| *buffer == dock_buffer));

    // At 80×24 the shell still leaves enough actual editor-content rows for
    // the minimum visible dock. At 60×16 it does not, so only the geometry
    // collapses; desired-open stays intact and the dock leaf remains alive.
    harness.resize(80, 24).unwrap();
    harness.render().unwrap();
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .any(|(_, buffer, _, _, _, _)| *buffer == dock_buffer));

    harness.resize(60, 16).unwrap();
    harness.render().unwrap();
    let areas_at_60x16 = harness.editor().get_split_areas();
    assert!(
        areas_at_60x16
            .iter()
            .all(|(_, buffer, _, _, _, _)| *buffer != dock_buffer),
        "60×16 must survival-collapse the dock; rendered areas: {areas_at_60x16:?}"
    );
    let editor_after_survival_collapse = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(editor_after_survival_collapse, dock_leaf);

    harness.resize(120, 35).unwrap();
    harness.render().unwrap();
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .any(|(_, buffer, _, _, _, _)| *buffer == dock_buffer));
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_after_survival_collapse,
        "automatic reappearance must not steal focus back from the editor"
    );
}

#[test]
fn resize_auto_collapse_does_not_take_focus_from_a_prompt() {
    use fresh::view::split::SplitRole;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping prompt focus test: terminal unavailable");
        return;
    };
    let dock_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("dock leaf has a buffer");
    if harness
        .editor()
        .active_window()
        .get_terminal_id(dock_buffer)
        .is_none()
    {
        eprintln!("Skipping prompt focus test: terminal unavailable");
        return;
    }

    harness
        .editor_mut()
        .start_prompt("Find: ".to_string(), PromptType::Search);
    harness.resize(60, 16).unwrap();
    harness.render().unwrap();

    assert!(harness.editor().active_window().prompt.is_some());
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf,
        "a resize must not mutate split focus behind a prompt"
    );
}

#[test]
fn open_terminal_in_dock_reuses_the_existing_singleton_leaf() {
    use fresh::view::split::SplitRole;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(first_dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping dock singleton command test: terminal unavailable");
        return;
    };
    let leaf_count_after_first_open = harness
        .editor()
        .split_manager_for_tests()
        .root()
        .count_leaves();

    harness.api_mut().dispatch(Action::OpenTerminalInDock);

    let manager = harness.editor().split_manager_for_tests();
    assert_eq!(
        manager.find_leaf_by_role(SplitRole::UtilityDock),
        Some(first_dock_leaf)
    );
    assert_eq!(manager.root().count_leaves(), leaf_count_after_first_open);
}

#[test]
fn plugin_topology_commands_relayout_existing_and_new_terminal_splits() {
    use fresh_core::api::PluginCommand;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    harness.render().unwrap();

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
            name: "*geometry-panel*".into(),
            mode: "geometry-test".into(),
            read_only: true,
            entries: Vec::new(),
            ratio: 0.5,
            direction: Some("vertical".into()),
            panel_id: None,
            show_line_numbers: false,
            show_cursors: false,
            editing_disabled: true,
            line_wrap: Some(false),
            before: false,
            role: None,
            scrollable: Some(false),
            request_id: None,
        })
        .unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateTerminal {
            cwd: None,
            direction: Some("horizontal".into()),
            ratio: Some(0.5),
            focus: Some(true),
            persistent: false,
            window_id: None,
            command: None,
            title: None,
            env: None,
            command_allowlist: None,
            request_id: 7001,
        })
        .unwrap();
    harness.render().unwrap();
    assert_visible_terminal_ptys_match_rendered_content(&harness);
}

#[test]
fn plugin_prompt_suggestion_edges_relayout_and_render_status_rows() {
    use fresh_core::api::PluginCommand;
    use fresh_core::command::Suggestion;

    let mut harness = EditorTestHarness::new(100, 30).unwrap();
    harness.api_mut().dispatch(Action::TogglePromptLine);
    let bottom = harness.buffer().area.height - 1;

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::StartPrompt {
            label: "Plugin find: ".into(),
            prompt_type: "geometry-prompt".into(),
            floating_overlay: false,
        })
        .unwrap();
    harness.render().unwrap();
    assert!(harness.get_row_text(bottom).contains("Plugin find:"));
    assert!(harness.get_row_text(bottom - 1).contains("Ln"));

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::SetPromptSuggestions {
            suggestions: vec![Suggestion {
                text: "one result".into(),
                description: None,
                value: None,
                disabled: None,
                description_spans: None,
                keybinding: None,
                source: None,
            }],
            selected_index: None,
        })
        .unwrap();
    harness.render().unwrap();
    harness.assert_screen_contains("one result");
    assert!(!harness.get_row_text(bottom - 1).contains("Ln"));

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::SetPromptSuggestions {
            suggestions: Vec::new(),
            selected_index: None,
        })
        .unwrap();
    harness.render().unwrap();
    assert!(harness.get_row_text(bottom - 1).contains("Ln"));

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CancelPrompt)
        .unwrap();
    harness.render().unwrap();
    assert!(harness.get_row_text(bottom).contains("Ln"));
}

#[test]
fn disabled_plugin_suggestion_keeps_prompt_and_terminal_geometry_coherent() {
    use fresh_core::api::PluginCommand;
    use fresh_core::command::Suggestion;

    let mut harness = EditorTestHarness::new(100, 30).unwrap();
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    harness.api_mut().dispatch(Action::TogglePromptLine);
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::StartPrompt {
            label: "Choose action: ".into(),
            prompt_type: "disabled-geometry".into(),
            floating_overlay: false,
        })
        .unwrap();
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::SetPromptSuggestions {
            suggestions: vec![Suggestion {
                text: "Unavailable action".into(),
                description: None,
                value: None,
                disabled: Some(true),
                description_spans: None,
                keybinding: None,
                source: None,
            }],
            selected_index: Some(0),
        })
        .unwrap();
    harness.render().unwrap();
    let before = harness
        .editor()
        .shell_layout_for_tests()
        .expect("prompt frame publishes shell geometry");
    assert!(before.prompt_line.is_some());
    harness.assert_screen_contains("Choose action:");
    harness.assert_screen_contains("Unavailable action");
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    // Enter is the ordinary user confirmation path. A disabled selection is
    // rejected without dismissing the prompt or returning its row to the PTY.
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();
    let after = harness
        .editor()
        .shell_layout_for_tests()
        .expect("rejected confirmation republishes shell geometry");
    assert_eq!(after.prompt_line, before.prompt_line);
    assert_eq!(after.workbench, before.workbench);
    harness.assert_screen_contains("Choose action:");
    harness.assert_screen_contains("Unavailable action");
    assert_visible_terminal_ptys_match_rendered_content(&harness);
}

#[test]
fn tab_drag_topology_relayouts_the_moved_terminal() {
    let mut harness = EditorTestHarness::new(100, 30).unwrap();
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    let terminal_buffer = harness.editor().active_buffer_id();
    harness.editor_mut().new_buffer();
    harness.render().unwrap();

    let (source_split, tab_row, tab_col) = harness
        .editor()
        .get_tab_layouts()
        .iter()
        .find_map(|(split_id, layout)| {
            layout.tabs.iter().find_map(|tab| {
                (tab.buffer_id() == Some(terminal_buffer)).then_some((
                    *split_id,
                    tab.tab_area.y,
                    tab.tab_area.x + tab.tab_area.width / 2,
                ))
            })
        })
        .expect("terminal tab should be rendered");
    let content = harness
        .editor()
        .get_split_areas()
        .iter()
        .find_map(|(split_id, _, rect, _, _, _)| (*split_id == source_split).then_some(*rect))
        .expect("source split should publish content geometry");

    harness
        .mouse_drag(
            tab_col,
            tab_row,
            content.right().saturating_sub(2),
            content.y + content.height / 2,
        )
        .unwrap();
    harness.render().unwrap();
    assert_eq!(harness.editor().get_split_count(), 2);
    assert_visible_terminal_ptys_match_rendered_content(&harness);
}

fn setup_project(name: &str) -> (tempfile::TempDir, PathBuf) {
    let temp_dir = tempfile::TempDir::new().unwrap();
    let root = temp_dir.path().join(name);
    fs::create_dir(&root).unwrap();
    let plugins_dir = root.join("plugins");
    fs::create_dir(&plugins_dir).unwrap();
    copy_plugin_lib(&plugins_dir);
    copy_plugin(&plugins_dir, "orchestrator");
    fs::write(root.join("readme.txt"), "hello\n").unwrap();
    assert!(std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .status()
        .unwrap()
        .success());
    (temp_dir, root)
}

#[test]
fn mounted_left_dock_constrains_terminal_pty_to_painted_content() {
    let (_tmp, root) = setup_project("terminalproj");
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 35, Default::default(), root).unwrap();
    harness.render().unwrap();

    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("Orchestrator: Toggle Dock").unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Toggle Dock"))
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Orchestrator"))
        .unwrap();

    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    harness.render().unwrap();
    assert!(harness
        .editor()
        .shell_layout_for_tests()
        .unwrap()
        .dock
        .is_some());
    assert_visible_terminal_ptys_match_rendered_content(&harness);
}

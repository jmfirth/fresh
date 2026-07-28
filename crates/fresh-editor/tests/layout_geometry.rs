//! Focused integration proofs for the relayout/renderer/PTY geometry seam.
//!
//! These assertions intentionally inspect PTY and rendered split rectangles,
//! so they live outside `tests/e2e/`: E2E tests remain user-flow/rendered-output
//! checks, while this target verifies the internal contract directly.

mod common;

use common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};
use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use fresh::config::{Config, TerminalShellConfig};
use fresh::input::keybindings::KeyContext;
use fresh::model::event::SplitDirection;
use fresh::test_api::Action;
use fresh::view::prompt::PromptType;
use fresh::view::split::SplitRole;
use fresh::view::ui::tabs::TabBarPresentation;
use ratatui::layout::Rect;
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

fn rects_intersect(left: Rect, right: Rect) -> bool {
    left.width > 0
        && left.height > 0
        && right.width > 0
        && right.height > 0
        && left.x < right.right()
        && left.right() > right.x
        && left.y < right.bottom()
        && left.bottom() > right.y
}

#[test]
fn bottom_panel_header_actions_share_cached_geometry_and_collapse_is_nondestructive() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping bottom-panel header test: terminal unavailable");
        return;
    };
    let first_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("utility leaf has its initial terminal");
    if harness
        .editor()
        .active_window()
        .get_terminal_id(first_buffer)
        .is_none()
    {
        eprintln!("Skipping bottom-panel header test: terminal unavailable");
        return;
    }
    harness.render().unwrap();

    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("the utility leaf must publish bottom-panel tab geometry");
    let new_terminal = panel.new_terminal.expect("fixed panel + action");
    let close_utility = panel.close_utility.expect("fixed panel × action");
    let collapse = panel.collapse_panel.expect("fixed panel collapse action");
    let label_y = if panel.bar.height >= 3 {
        panel.bar.bottom() - 2
    } else {
        panel.bar.bottom() - 1
    };
    assert_eq!(
        new_terminal,
        Rect::new(panel.bar.right() - 4, label_y, 1, 1)
    );
    assert_eq!(
        close_utility,
        Rect::new(panel.bar.right() - 6, label_y, 1, 1)
    );
    assert_eq!(collapse, Rect::new(panel.bar.right() - 2, label_y, 1, 1));
    assert_eq!(
        panel.new_tab, None,
        "panel + is not the document new-tab menu"
    );
    assert_eq!(
        panel.maximize_split, None,
        "panel suppresses generic maximize"
    );
    assert_eq!(
        panel.close_split, None,
        "panel suppresses generic split close"
    );
    for (tab, close) in &panel.tabs {
        assert!(!rects_intersect(*tab, new_terminal));
        assert!(!rects_intersect(*close, new_terminal));
        assert!(!rects_intersect(*tab, collapse));
        assert!(!rects_intersect(*close, collapse));
    }
    assert!(!rects_intersect(new_terminal, collapse));

    // The cached `+` rect must route to ordinary OpenTerminalInDock semantics:
    // one existing singleton leaf gains a terminal tab rather than a new pane.
    let next_terminal = harness.editor().terminal_manager().next_terminal_id().0;
    harness.mouse_click(new_terminal.x, new_terminal.y).unwrap();
    assert!(
        harness.editor().terminal_manager().next_terminal_id().0 > next_terminal,
        "panel + must create a real terminal through the existing command"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock),
        Some(dock_leaf),
        "panel + must retain the singleton utility leaf"
    );

    // The mode header's × is destructive for the selected nested target,
    // while collapse remains nondestructive. Close the newly selected PTY,
    // then prove the original session survives collapse.
    let panel_after_new_terminal = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("bottom panel remains rendered after adding a terminal");
    let close_selected = panel_after_new_terminal
        .close_utility
        .expect("mode header exposes its destructive close cell");
    harness
        .mouse_click(close_selected.x, close_selected.y)
        .unwrap();
    assert!(
        harness
            .editor()
            .split_view_state_for_tests(dock_leaf)
            .expect("utility leaf survives a tab close")
            .has_buffer(first_buffer),
        "mode-header × must close only the selected terminal and retain the prior session"
    );

    let collapse = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.collapse_panel)
        .expect("remaining panel header retains its collapse action");
    let retained_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("closing one tab leaves the newer terminal selected");
    harness.mouse_click(collapse.x, collapse.y).unwrap();
    assert!(
        harness
            .editor()
            .get_split_areas()
            .iter()
            .all(|(leaf, _, _, _, _, _)| *leaf != dock_leaf),
        "collapse must remove only presented geometry"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock_leaf),
        Some(retained_buffer),
        "collapse must retain the selected terminal leaf/tab"
    );
}

#[test]
fn panel_header_collapse_keeps_an_ordinary_editor_split_focused() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    // Establish two ordinary editor leaves before the singleton utility leaf
    // is created. This makes the focus claim distinct from the panel-focused
    // collapse route covered above.
    harness.editor_mut().split_pane_vertical();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping editor-focused panel collapse test: terminal unavailable");
        return;
    };
    let dock_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("utility leaf has a terminal buffer");
    let Some(dock_terminal) = harness
        .editor()
        .active_window()
        .get_terminal_id(dock_buffer)
    else {
        eprintln!("Skipping editor-focused panel collapse test: terminal unavailable");
        return;
    };

    // `OpenTerminalInDock` focuses the panel. Move to an ordinary document
    // split while leaving the panel visible, then activate its cached header
    // control. This must be a presentation-only collapse and never steal the
    // editor's current focus.
    harness.api_mut().dispatch(Action::NextSplit);
    let editor_leaf = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(editor_leaf, dock_leaf);
    harness.render().unwrap();
    let collapse = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.collapse_panel)
        .expect("visible panel publishes its cached collapse cell");
    harness.mouse_click(collapse.x, collapse.y).unwrap();

    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf,
        "clicking the header collapse control from an ordinary editor split must not move focus"
    );
    assert!(
        harness
            .editor()
            .get_split_areas()
            .iter()
            .all(|(leaf, _, _, _, _, _)| *leaf != dock_leaf),
        "editor-focused collapse removes panel geometry only"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock_leaf),
        Some(dock_buffer),
        "editor-focused collapse retains the selected terminal buffer"
    );
    assert!(
        harness
            .editor()
            .terminal_manager()
            .get(dock_terminal)
            .is_some(),
        "editor-focused collapse keeps the live PTY alive"
    );
}

#[test]
fn terminal_panel_separator_drag_to_minimum_matches_painted_content_and_pty_grid() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping terminal panel resize test: terminal unavailable");
        return;
    };
    let dock_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("utility leaf has a terminal buffer");
    let Some(dock_terminal) = harness
        .editor()
        .active_window()
        .get_terminal_id(dock_buffer)
    else {
        eprintln!("Skipping terminal panel resize test: terminal unavailable");
        return;
    };
    let dock_container = harness
        .editor()
        .split_manager_for_tests()
        .parent_container_of(dock_leaf)
        .expect("utility leaf has a shared horizontal separator");
    harness.render().unwrap();
    let (_, _, separator_x, separator_y, _) = harness
        .editor()
        .get_separator_areas()
        .iter()
        .copied()
        .find(|(container, direction, _, _, _)| {
            *container == dock_container && *direction == SplitDirection::Horizontal
        })
        .expect("visible panel publishes its shared horizontal separator");

    harness
        .mouse_drag(
            separator_x,
            separator_y,
            separator_x,
            separator_y.saturating_add(35),
        )
        .unwrap();
    let preferred_total_rows = harness
        .editor()
        .active_window()
        .bottom_panel
        .preferred_height_rows();
    assert_eq!(
        preferred_total_rows, 5,
        "the terminal panel separator must clamp persisted intent at the five-row minimum"
    );
    let (_, painted_buffer, content_rect, _, _, _) = harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(leaf, _, _, _, _, _)| *leaf == dock_leaf)
        .copied()
        .expect("minimum-height panel still publishes its terminal content rect");
    let panel_chrome_height = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("minimum-height panel publishes its tab geometry")
        .bar
        .height;
    assert_eq!(painted_buffer, dock_buffer);
    assert_eq!(
        content_rect.height + panel_chrome_height,
        preferred_total_rows,
        "the expanded header band plus painted terminal content must equal persisted panel rows"
    );
    assert_eq!(
        harness
            .editor()
            .terminal_manager()
            .get(dock_terminal)
            .expect("terminal remains alive after separator drag")
            .size(),
        (content_rect.width, content_rect.height),
        "PTY rows/cols must follow the final painted content rect, not the separator or header"
    );
}

#[test]
#[cfg_attr(windows, ignore)] // The raw /bin/sh + cat -v witness is Unix-only.
fn terminal_panel_mouse_forwards_only_first_and_last_content_cells() {
    let mut config = Config::default();
    config.terminal.shell = Some(TerminalShellConfig {
        command: "/bin/sh".to_string(),
        args: Vec::new(),
    });
    let mut harness = EditorTestHarness::with_config(120, 35, config).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping terminal panel mouse witness: terminal unavailable");
        return;
    };
    let dock_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("utility leaf has a terminal buffer");
    if harness
        .editor()
        .active_window()
        .get_terminal_id(dock_buffer)
        .is_none()
    {
        eprintln!("Skipping terminal panel mouse witness: terminal unavailable");
        return;
    }
    harness.render().unwrap();
    assert!(harness.editor().is_terminal_mode());

    // Make the real terminal subscribe to SGR mouse reports, then run cat -v
    // on a raw TTY so the bytes forwarded by Fresh are observable as text.
    harness
        .editor_mut()
        .active_window_mut()
        .send_terminal_input(b"printf '\\033[?1049h\\033[?1006h\\033[?1000h%s%s\\n' PANEL _MOUSE_READY; stty raw -echo; cat -v\n");
    harness
        .wait_until(|h| h.screen_to_string().contains("PANEL_MOUSE_READY"))
        .unwrap();

    // Add a second real PTY so Terminal gains its nested rail, then return to
    // the mouse-reporting first session through the rail's painted hit cell.
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    harness.render().unwrap();
    let rail = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("plural PTYs publish the nested rail");
    let first_session = rail.items[0].rect;
    harness
        .mouse_click(first_session.x, first_session.y)
        .unwrap();
    harness.render().unwrap();

    let (_, painted_buffer, content_rect, _, _, _) = harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(leaf, _, _, _, _, _)| *leaf == dock_leaf)
        .copied()
        .expect("visible terminal panel publishes content geometry");
    assert_eq!(painted_buffer, dock_buffer);
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("visible panel publishes header geometry");
    let new_terminal = panel
        .new_terminal
        .expect("panel publishes its terminal action cell");
    let (_, _, separator_x, separator_y, _) = harness
        .editor()
        .get_separator_areas()
        .iter()
        .copied()
        .find(|(container, direction, _, _, _)| {
            *container
                == harness
                    .editor()
                    .split_manager_for_tests()
                    .parent_container_of(dock_leaf)
                    .expect("utility leaf has a separator parent")
                && *direction == SplitDirection::Horizontal
        })
        .expect("visible panel publishes its separator");

    let send_down = |harness: &mut EditorTestHarness, button, column, row| {
        harness
            .send_mouse(MouseEvent {
                kind: MouseEventKind::Down(button),
                column,
                row,
                modifiers: KeyModifiers::NONE,
            })
            .unwrap();
    };

    // These are the two content endpoints in screen coordinates. A real SGR
    // report uses 1-based coordinates, so the witness below proves Fresh
    // translated them to terminal-relative (0,0) and (w-1,h-1) first.
    send_down(
        &mut harness,
        MouseButton::Left,
        content_rect.x,
        content_rect.y,
    );
    send_down(
        &mut harness,
        MouseButton::Left,
        content_rect.right() - 1,
        content_rect.bottom() - 1,
    );

    // A middle-button press is harmless to Fresh's tab/divider commands yet
    // is a valid terminal mouse report. If any chrome cell accidentally uses
    // a broad leaf rect instead of `content_rect`, cat would echo one of the
    // three distinctive SGR code-1 reports below.
    let chrome_cells = [
        ("header", panel.bar.x, panel.bar.y),
        ("action", new_terminal.x, new_terminal.y),
        ("session rail", rail.area.x, rail.area.y),
        ("separator", separator_x, separator_y),
    ];
    for (_, column, row) in chrome_cells {
        send_down(&mut harness, MouseButton::Middle, column, row);
    }
    harness
        .editor_mut()
        .active_window_mut()
        .send_terminal_input(b"PANEL_MOUSE_END");
    harness
        .wait_until(|h| h.screen_to_string().contains("PANEL_MOUSE_END"))
        .unwrap();

    let screen = harness.screen_to_string();
    assert!(
        screen.contains("[<0;1;1M"),
        "the first painted content cell must forward as terminal-relative (0,0)\n{screen}"
    );
    assert!(
        screen.contains(&format!(
            "[<0;{};{}M",
            content_rect.width, content_rect.height
        )),
        "the last painted content cell must forward as terminal-relative (w-1,h-1)\n{screen}"
    );
    for (name, column, row) in chrome_cells {
        let incorrectly_forwarded = format!(
            "[<1;{};{}M",
            column.saturating_sub(content_rect.x) + 1,
            row.saturating_sub(content_rect.y) + 1,
        );
        assert!(
            !screen.contains(&incorrectly_forwarded),
            "{name} must not forward a terminal mouse report; found {incorrectly_forwarded:?}\n{screen}"
        );
    }
}

#[test]
fn opening_terminal_in_a_user_or_survival_collapsed_dock_settles_visibility_and_focus() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping collapsed dock open test: terminal unavailable");
        return;
    };
    harness.render().unwrap();
    let first_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("initial utility leaf has a terminal buffer");
    let first_terminal = harness
        .editor()
        .active_window()
        .get_terminal_id(first_buffer)
        .expect("initial utility leaf has a live terminal");

    // User collapse from panel focus returns to an editor. Opening another
    // terminal must reveal the existing leaf and settle terminal focus only
    // after visibility is known.
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    let editor_leaf = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(editor_leaf, dock_leaf);
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    harness.render().unwrap();
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf
    );
    assert_eq!(
        harness.editor().key_context_for_tests(),
        KeyContext::Terminal
    );
    let user_reopened_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("roomy reopen selects the newly attached terminal");
    let user_reopened_terminal = harness
        .editor()
        .active_window()
        .get_terminal_id(user_reopened_buffer)
        .expect("roomy reopen keeps a live terminal");
    assert_ne!(
        user_reopened_buffer, first_buffer,
        "OpenTerminalInDock after user collapse must attach a new terminal, not merely reveal the old tab"
    );
    assert_ne!(
        user_reopened_terminal, first_terminal,
        "the reopened tab must have its own terminal identity"
    );

    // At 60x16 the desired-open dock has no effective geometry. A command
    // may attach a terminal to its retained leaf, but it must return to the
    // editor and stay there when the frame grows back.
    harness.resize(60, 16).unwrap();
    harness.render().unwrap();
    let narrow_editor_leaf = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(narrow_editor_leaf, dock_leaf);
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    harness.render().unwrap();
    let survival_buffer = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock_leaf)
        .expect("survival-collapsed dock retains and selects the new terminal tab");
    let survival_terminal = harness
        .editor()
        .active_window()
        .get_terminal_id(survival_buffer)
        .expect("survival-collapsed dock retains a live terminal handle");
    assert_ne!(
        survival_buffer, user_reopened_buffer,
        "OpenTerminalInDock at 60x16 must attach a new buffer to the hidden leaf"
    );
    assert_ne!(
        survival_terminal, user_reopened_terminal,
        "the hidden newly attached terminal must have a distinct terminal identity"
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        narrow_editor_leaf
    );
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);
    assert!(
        harness
            .editor()
            .get_split_areas()
            .iter()
            .all(|(leaf, _, _, _, _, _)| *leaf != dock_leaf),
        "survival collapse must keep the new terminal out of painted geometry"
    );

    harness.resize(120, 35).unwrap();
    harness.render().unwrap();
    let (_, restored_buffer, restored_content, _, _, _) = harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(leaf, _, _, _, _, _)| *leaf == dock_leaf)
        .copied()
        .expect("space recovery must restore the same dock leaf");
    assert_eq!(
        restored_buffer, survival_buffer,
        "growth must restore the exact terminal buffer attached while survival-collapsed"
    );
    assert_eq!(
        harness
            .editor()
            .active_window()
            .get_terminal_id(restored_buffer),
        Some(survival_terminal),
        "growth must restore the exact live terminal identity"
    );
    assert_eq!(
        harness
            .editor()
            .terminal_manager()
            .get(survival_terminal)
            .expect("restored terminal handle remains alive")
            .size(),
        (restored_content.width, restored_content.height),
        "the restored terminal's PTY grid must match painted content"
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        narrow_editor_leaf,
        "automatic restoration must not steal editor focus"
    );
}

#[test]
fn bottom_panel_overflow_and_modal_precedence_leave_action_rail_unambiguous() {
    let mut harness = EditorTestHarness::new(80, 24).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping bottom-panel overflow test: terminal unavailable");
        return;
    };
    for _ in 0..5 {
        harness.api_mut().dispatch(Action::OpenTerminalInDock);
    }
    harness.render().unwrap();
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("panel remains visible at 80x24");
    let new_terminal = panel.new_terminal.expect("fixed new-terminal rail cell");
    let collapse = panel.collapse_panel.expect("fixed collapse rail cell");
    assert_eq!(panel.left_scroll, None);
    assert_eq!(panel.right_scroll, None);
    assert_eq!(panel.utility_modes.len(), 3);
    assert_eq!(
        harness
            .editor()
            .split_view_state_for_tests(dock_leaf)
            .expect("dock target state")
            .buffer_tab_count(),
        6,
        "plural PTYs remain live beneath the stable Terminal mode"
    );
    for rect in panel.utility_modes.iter().map(|(_, rect)| *rect) {
        assert!(!rects_intersect(rect, new_terminal));
        assert!(!rects_intersect(rect, collapse));
    }

    // Quick Open is mouse-modal. A click at the cached panel-collapse cell
    // must be swallowed by the overlay, leaving the panel's rendered geometry
    // and utility leaf intact.
    harness.api_mut().dispatch(Action::QuickOpen);
    harness.render().unwrap();
    harness.mouse_click(collapse.x, collapse.y).unwrap();
    assert!(harness.editor().palette_view().is_some());
    assert!(
        harness
            .editor()
            .split_tab_geometry_for_tests()
            .iter()
            .any(|geometry| geometry.presentation == TabBarPresentation::BottomPanel),
        "modal precedence must keep panel actions from receiving outside clicks"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock),
        Some(dock_leaf)
    );
}

#[test]
fn noop_focus_completes_an_already_active_restored_terminal_transition() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    harness.render().unwrap();
    let buffer = harness.editor().active_buffer_id();
    let split = harness.editor().split_manager_for_tests().active_split();

    harness
        .editor_mut()
        .prepare_active_terminal_restore_for_tests();
    let stale_tail_len = harness
        .editor()
        .get_buffer_content(buffer)
        .unwrap_or_default()
        .len();
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);
    assert!(harness.editor().active_window().is_editing_disabled());
    assert!(!harness
        .editor()
        .active_window()
        .split_terminal_scrollback(split, buffer));

    harness.editor_mut().focus_active_buffer_for_tests();
    harness.render().unwrap();

    assert_eq!(
        harness.editor().key_context_for_tests(),
        KeyContext::Terminal
    );
    assert!(!harness.editor().active_window().is_editing_disabled());
    assert!(!harness
        .editor()
        .active_window()
        .split_terminal_scrollback(split, buffer));
    assert!(
        harness
            .editor()
            .get_buffer_content(buffer)
            .unwrap_or_default()
            .len()
            <= stale_tail_len,
        "live-mode completion must truncate, never extend, the synchronized screen tail"
    );
    assert_visible_terminal_ptys_match_rendered_content(&harness);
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
fn dock_collapse_returns_to_mru_after_split_creation_and_navigation_actions() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.editor_mut().split_pane_vertical();
    let split_b = harness.editor().split_manager_for_tests().active_split();

    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    if harness.editor().split_manager_for_tests().active_split() == split_b {
        eprintln!("Skipping dock MRU test: terminal unavailable");
        return;
    }
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        split_b,
        "a newly created split must participate in the shared focus history"
    );

    harness.api_mut().dispatch(Action::PrevSplit);
    let split_a = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(split_a, split_b);
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        split_a,
        "PrevSplit must update the same MRU used by focused dock collapse"
    );

    harness.api_mut().dispatch(Action::NextSplit);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        split_b
    );
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        split_b,
        "NextSplit must update the same MRU used by focused dock collapse"
    );
}

fn create_plugin_utility(harness: &mut EditorTestHarness, name: &str, panel_id: &str) {
    create_plugin_utility_with_scrollability(harness, name, panel_id, true);
}

fn create_plugin_utility_with_scrollability(
    harness: &mut EditorTestHarness,
    name: &str,
    panel_id: &str,
    scrollable: bool,
) {
    use fresh_core::api::PluginCommand;

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
            name: name.into(),
            mode: "utility-test".into(),
            read_only: true,
            entries: Vec::new(),
            ratio: 0.7,
            direction: Some("horizontal".into()),
            panel_id: Some(panel_id.into()),
            show_line_numbers: false,
            show_cursors: false,
            editing_disabled: true,
            line_wrap: Some(false),
            before: false,
            role: Some("utility_dock".into()),
            scrollable: Some(scrollable),
            request_id: None,
        })
        .unwrap();
}

fn create_plugin_utility_mode(
    harness: &mut EditorTestHarness,
    name: &str,
    mode: &str,
    panel_id: &str,
) {
    use fresh_core::api::PluginCommand;

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
            name: name.into(),
            mode: mode.into(),
            read_only: true,
            entries: Vec::new(),
            ratio: 0.7,
            direction: Some("horizontal".into()),
            panel_id: Some(panel_id.into()),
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
}

#[test]
fn utility_modes_select_real_targets_and_publish_one_cached_header() {
    use fresh::view::ui::tabs::UtilityMode;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::ShowUtilityOutput);
    let output = harness.editor().active_buffer_id();
    assert_eq!(
        harness.editor().active_window().buffer_metadata[&output].virtual_mode(),
        Some("output-channel")
    );

    create_plugin_utility_mode(&mut harness, "*Issues*", "diagnostics-list", "vyaf-issues");
    let issues = harness.editor().active_buffer_id();
    harness.render().unwrap();
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("utility panel geometry");
    assert_eq!(
        panel
            .utility_modes
            .iter()
            .map(|(mode, _)| *mode)
            .collect::<Vec<_>>(),
        UtilityMode::ALL
    );
    assert!(
        panel.tabs.is_empty(),
        "nested targets must not masquerade as peer modes"
    );
    let screen = harness.screen_to_string();
    assert!(screen.contains("Output"));
    assert!(screen.contains("Issues"));
    assert!(screen.contains("Terminal"));

    harness.api_mut().dispatch(Action::ShowUtilityOutput);
    assert_eq!(harness.editor().active_buffer_id(), output);
    harness.api_mut().dispatch(Action::ShowUtilityIssues);
    assert_eq!(harness.editor().active_buffer_id(), issues);

    harness.api_mut().dispatch(Action::ShowUtilityOutput);
    harness.render().unwrap();
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .unwrap();
    let issues_rect = panel
        .utility_modes
        .iter()
        .find(|(mode, _)| *mode == UtilityMode::Issues)
        .unwrap()
        .1;
    harness
        .mouse_click(issues_rect.x + 1, issues_rect.y)
        .unwrap();
    assert_eq!(harness.editor().active_buffer_id(), issues);
}

#[test]
fn output_channels_append_in_background_and_reuse_identity_on_explicit_show() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    let editor_leaf = harness.editor().split_manager_for_tests().active_split();
    harness
        .editor_mut()
        .append_output_channel_for_tests("Build", "first\n", false);
    let output = *harness
        .editor()
        .panel_ids_for_test()
        .get("fresh.output.Build")
        .expect("background append creates a named channel identity");
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock),
        None,
        "background append must not reveal or select a dock"
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );

    harness
        .editor_mut()
        .append_output_channel_for_tests("Build", "second\n", true);
    assert_eq!(
        harness
            .editor()
            .panel_ids_for_test()
            .get("fresh.output.Build"),
        Some(&output),
        "named channel update reuses stable identity"
    );
    assert_eq!(
        harness.get_buffer_content().as_deref(),
        Some("Channel: Build\n\nfirst\nsecond\n")
    );
}

#[test]
fn utility_mode_selection_uses_current_then_truthful_nested_mru() {
    let mut terminals = EditorTestHarness::new(120, 35).unwrap();
    terminals.api_mut().dispatch(Action::OpenTerminalInDock);
    let first_terminal = terminals.editor().active_buffer_id();
    if terminals
        .editor()
        .active_window()
        .get_terminal_id(first_terminal)
        .is_none()
    {
        eprintln!("Skipping utility Terminal MRU test: terminal unavailable");
    } else {
        terminals.api_mut().dispatch(Action::OpenTerminalInDock);
        let second_terminal = terminals.editor().active_buffer_id();
        assert_ne!(first_terminal, second_terminal);
        terminals.api_mut().dispatch(Action::ShowUtilityTerminal);
        assert_eq!(
            terminals.editor().active_buffer_id(),
            second_terminal,
            "selecting the already-active Terminal mode is idempotent"
        );
        terminals
            .editor_mut()
            .append_output_channel_for_tests("Build", "build\n", true);
        terminals.api_mut().dispatch(Action::ShowUtilityTerminal);
        assert_eq!(
            terminals.editor().active_buffer_id(),
            second_terminal,
            "leaving and returning selects the newest live Terminal"
        );
        terminals.api_mut().dispatch(Action::CloseTab);
        terminals.api_mut().dispatch(Action::ShowUtilityTerminal);
        assert_eq!(
            terminals.editor().active_buffer_id(),
            first_terminal,
            "closing the newest Terminal falls back to the newest remaining live Terminal"
        );
    }

    let mut outputs = EditorTestHarness::new(120, 35).unwrap();
    outputs
        .editor_mut()
        .append_output_channel_for_tests("Build", "build\n", true);
    let first_output = outputs.editor().active_buffer_id();
    outputs
        .editor_mut()
        .append_output_channel_for_tests("Tests", "tests\n", true);
    let second_output = outputs.editor().active_buffer_id();
    assert_ne!(first_output, second_output);
    outputs.api_mut().dispatch(Action::ShowUtilityOutput);
    assert_eq!(
        outputs.editor().active_buffer_id(),
        second_output,
        "selecting the already-active Output mode is idempotent"
    );
    create_plugin_utility_mode(
        &mut outputs,
        "*Issues*",
        "diagnostics-list",
        "vyaf-mru-issues",
    );
    outputs.api_mut().dispatch(Action::ShowUtilityOutput);
    assert_eq!(outputs.editor().active_buffer_id(), second_output);
    outputs.api_mut().dispatch(Action::CloseTab);
    outputs.api_mut().dispatch(Action::ShowUtilityOutput);
    assert_eq!(
        outputs.editor().active_buffer_id(),
        first_output,
        "closing the newest Output falls back to the newest remaining live channel"
    );
}

#[test]
fn plural_terminal_sessions_use_one_cached_inset_rail_for_paint_pointer_and_pty() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let first = harness.editor().active_buffer_id();
    if harness
        .editor()
        .active_window()
        .get_terminal_id(first)
        .is_none()
    {
        eprintln!("Skipping terminal-session rail test: terminal unavailable");
        return;
    }
    harness.render().unwrap();
    assert!(
        harness
            .editor()
            .split_tab_geometry_for_tests()
            .into_iter()
            .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
            .and_then(|geometry| geometry.terminal_session_rail)
            .is_none(),
        "one terminal keeps every PTY cell instead of painting a redundant rail"
    );
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let second = harness.editor().active_buffer_id();
    harness.render().unwrap();

    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("utility panel geometry");
    let rail = panel
        .terminal_session_rail
        .expect("plural Terminal mode publishes a nested rail");
    assert_eq!(rail.items.len(), 2);
    assert_eq!(rail.items[0].buffer_id, first);
    assert_eq!(rail.items[1].buffer_id, second);
    assert!(!rail.items[0].active);
    assert!(rail.items[1].active);

    let (_, painted, content, _, _, _) = harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(_, buffer_id, _, _, _, _)| *buffer_id == second)
        .copied()
        .expect("active PTY content geometry");
    assert_eq!(painted, second);
    assert_eq!(content.x, rail.area.right());
    assert_eq!(content.y, rail.area.y);
    assert_eq!(content.height, rail.area.height);
    assert_visible_terminal_ptys_match_rendered_content(&harness);

    for (width, height) in [(92, 40), (80, 24)] {
        harness.resize(width, height).unwrap();
        harness.render().unwrap();
        let constrained = harness
            .editor()
            .split_tab_geometry_for_tests()
            .into_iter()
            .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
            .and_then(|geometry| geometry.terminal_session_rail)
            .unwrap_or_else(|| panic!("plural rail survives meaningful {width}x{height} panel"));
        let (_, _, constrained_content, _, _, _) = harness
            .editor()
            .get_split_areas()
            .iter()
            .find(|(_, buffer_id, _, _, _, _)| *buffer_id == second)
            .copied()
            .unwrap();
        assert_eq!(constrained_content.x, constrained.area.right());
        assert_visible_terminal_ptys_match_rendered_content(&harness);
    }
    harness.resize(60, 16).unwrap();
    harness.render().unwrap();
    assert!(
        harness
            .editor()
            .split_tab_geometry_for_tests()
            .iter()
            .all(|geometry| geometry.presentation != TabBarPresentation::BottomPanel),
        "60x16 survival hides the complete panel rather than exposing stale sessions"
    );
    harness.resize(120, 35).unwrap();
    harness.render().unwrap();
    let rail = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("growth restores the same plural presentation");

    let first_hit = rail.items[0].rect;
    harness.mouse_click(first_hit.x, first_hit.y).unwrap();
    assert_eq!(harness.editor().active_buffer_id(), first);
    harness.api_mut().dispatch(Action::NextBuffer);
    assert_eq!(
        harness.editor().active_buffer_id(),
        second,
        "existing keyboard/palette Next Buffer stays inside Terminal sessions"
    );

    harness
        .editor_mut()
        .append_output_channel_for_tests("Build", "ok\n", true);
    harness.api_mut().dispatch(Action::ShowUtilityTerminal);
    assert_eq!(harness.editor().active_buffer_id(), second);
    harness.api_mut().dispatch(Action::CloseTab);
    assert_eq!(
        harness.editor().active_buffer_id(),
        first,
        "closing an active PTY stays in Terminal and uses live-session MRU fallback"
    );
    harness.api_mut().dispatch(Action::ShowUtilityOutput);
    harness.render().unwrap();
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .unwrap();
    assert!(
        panel.terminal_session_rail.is_none(),
        "Output must never inherit Terminal's nested presentation"
    );
}

#[test]
fn output_channels_append_replace_and_scale_without_focus_theft() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    let editor_leaf = harness.editor().split_manager_for_tests().active_split();
    harness.editor_mut().show_output_channel_for_tests("Build");
    let output = harness.editor().active_buffer_id();
    assert_eq!(
        harness.get_buffer_content().as_deref(),
        Some("Channel: Build\n\nNo output yet.\n")
    );

    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );
    harness
        .editor_mut()
        .append_output_channel_for_tests("Build", "compile\n", false);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );
    harness
        .editor_mut()
        .append_output_channel_for_tests("Build", "link\n", false);
    harness
        .editor_mut()
        .replace_output_channel_for_tests("Build", "finished\n", false);
    assert_eq!(
        harness
            .editor()
            .panel_ids_for_test()
            .get("fresh.output.Build"),
        Some(&output)
    );
    harness.editor_mut().show_output_channel_for_tests("Build");
    assert_eq!(
        harness.get_buffer_content().as_deref(),
        Some("Channel: Build\n\nfinished\n")
    );

    let chunk = "x".repeat(4096);
    for _ in 0..256 {
        harness
            .editor_mut()
            .append_output_channel_for_tests("Load", &chunk, false);
    }
    let load = *harness
        .editor()
        .panel_ids_for_test()
        .get("fresh.output.Load")
        .expect("large background channel identity");
    assert_eq!(
        harness
            .editor()
            .active_window()
            .buffers
            .get(&load)
            .unwrap()
            .buffer
            .total_bytes(),
        "Channel: Load\n\n".len() + 256 * chunk.len(),
        "repeated chunks append in order without rebuilding accumulated content"
    );
    assert_eq!(harness.editor().active_buffer_id(), output);
}

#[test]
fn utility_mode_cached_hit_geometry_drives_hover_paint_and_stays_clear_of_actions() {
    use fresh::app::types::HoverTarget;
    use fresh::view::ui::tabs::UtilityMode;

    let mut harness = EditorTestHarness::new(80, 24).unwrap();
    harness.api_mut().dispatch(Action::ShowUtilityOutput);
    harness.render().unwrap();
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("utility dock leaf");
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("utility panel geometry");
    let issues = panel
        .utility_modes
        .iter()
        .find(|(mode, _)| *mode == UtilityMode::Issues)
        .unwrap()
        .1;
    let output = panel
        .utility_modes
        .iter()
        .find(|(mode, _)| *mode == UtilityMode::Output)
        .unwrap()
        .1;
    let action_left = panel
        .close_utility
        .into_iter()
        .chain(panel.new_terminal)
        .chain(panel.collapse_panel)
        .map(|rect| rect.x)
        .min()
        .expect("action rail");
    assert!(panel
        .utility_modes
        .iter()
        .all(|(_, rect)| rect.right() <= action_left));

    let hit = (issues.x + 1, issues.y);
    assert!(issues.contains(ratatui::layout::Position::new(hit.0, hit.1)));
    assert!(panel
        .utility_modes
        .iter()
        .filter(|(mode, _)| *mode != UtilityMode::Issues)
        .all(|(_, rect)| !rect.contains(ratatui::layout::Position::new(hit.0, hit.1))));

    let before = harness.get_cell_style(hit.0, hit.1).unwrap();
    let active_before = harness.get_cell_style(output.x + 1, output.y).unwrap();
    assert_eq!(before.bg, active_before.bg);
    assert!(!before
        .add_modifier
        .contains(ratatui::style::Modifier::UNDERLINED));
    assert!(active_before
        .add_modifier
        .contains(ratatui::style::Modifier::BOLD));
    assert!(!active_before
        .add_modifier
        .contains(ratatui::style::Modifier::UNDERLINED));
    harness.mouse_move(hit.0, hit.1).unwrap();
    assert_eq!(
        harness.editor().hover_target_for_tests(),
        Some(HoverTarget::UtilityMode(UtilityMode::Issues, dock))
    );
    let after = harness.get_cell_style(hit.0, hit.1).unwrap();
    let active_after = harness.get_cell_style(output.x + 1, output.y).unwrap();
    assert_eq!(
        before.bg, after.bg,
        "hover must not paint a background slab"
    );
    assert_ne!(
        before.fg, after.fg,
        "inactive hover uses restrained foreground emphasis"
    );
    assert!(after
        .add_modifier
        .contains(ratatui::style::Modifier::UNDERLINED));
    assert!(!after.add_modifier.contains(ratatui::style::Modifier::BOLD));
    assert_eq!(
        active_before, active_after,
        "hovering an inactive peer must not restyle the active selector"
    );
}

fn create_writable_plugin_utility(harness: &mut EditorTestHarness, name: &str, panel_id: &str) {
    use fresh_core::api::PluginCommand;

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
            name: name.into(),
            mode: "utility-writable-test".into(),
            read_only: false,
            entries: Vec::new(),
            ratio: 0.7,
            direction: Some("horizontal".into()),
            panel_id: Some(panel_id.into()),
            show_line_numbers: false,
            show_cursors: true,
            editing_disabled: false,
            line_wrap: Some(false),
            before: false,
            role: Some("utility_dock".into()),
            scrollable: Some(true),
            request_id: None,
        })
        .unwrap();
}

#[test]
fn utility_dock_group_buffer_group_selection_clears_stale_target_and_terminal_context() {
    use fresh::view::split::TabTarget;
    use fresh_core::api::PluginCommand;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping utility group focus witness: terminal unavailable");
        return;
    };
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
        eprintln!("Skipping utility group focus witness: terminal unavailable");
        return;
    }
    assert_eq!(
        harness.editor().key_context_for_tests(),
        KeyContext::Terminal
    );

    // Exercise the production group command while the UtilityDock's terminal
    // owns focus. The new group is an atomic dock target, not a nested dock.
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateBufferGroup {
            name: "*QPSD group*".into(),
            mode: "qpsd-group".into(),
            layout_json: r#"{"type":"scrollable","id":"results"}"#.into(),
            request_id: None,
        })
        .unwrap();
    let (group_leaf, group_buffer) = harness
        .editor()
        .active_window()
        .buffer_groups
        .iter()
        .next()
        .map(|(_, group)| {
            (
                group.representative_split.expect("group has a tab leaf"),
                *group
                    .panel_buffers
                    .get("results")
                    .expect("group exposes its results panel"),
            )
        })
        .expect("production group command creates a group");
    assert_eq!(
        harness
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock state")
            .active_target(),
        TabTarget::Group(group_leaf)
    );
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);

    // A regular target selected from the active group must clear both group
    // markers. This is the group → buffer edge that used to leave the group
    // visible while a terminal/utility buffer owned keyboard context.
    create_plugin_utility(&mut harness, "*QPSD Problems*", "qpsd-group-problems");
    let problems = *harness
        .editor()
        .panel_ids_for_test()
        .get("qpsd-group-problems")
        .expect("stable utility is registered");
    assert_eq!(
        harness
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock state")
            .active_target(),
        TabTarget::Buffer(problems)
    );
    assert_eq!(harness.editor().active_buffer_id(), problems);
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);

    // ShowBuffer for a grouped panel follows the same public route as a
    // plugin and reactivates the atomic group rather than copying its child
    // buffer into the dock as a regular tab.
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::ShowBuffer {
            buffer_id: group_buffer,
        })
        .unwrap();
    harness.render().unwrap();
    assert_eq!(
        harness
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock state")
            .active_target(),
        TabTarget::Group(group_leaf)
    );
    assert_eq!(harness.editor().active_buffer_id(), group_buffer);
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);
}

#[test]
fn utility_dock_group_close_uses_target_arbitration_for_command_and_header() {
    use fresh::view::split::TabTarget;
    use fresh_core::api::PluginCommand;

    // CloseTab on the active group must choose the dock MRU, not expose the
    // group's removed inner buffer as a no-op target.
    let mut command = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility(&mut command, "*Problems*", "qpsd-group-command-problems");
    let dock = command
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("utility creates dock");
    let problems = *command
        .editor()
        .panel_ids_for_test()
        .get("qpsd-group-command-problems")
        .expect("stable Problems target");
    command
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateBufferGroup {
            name: "*Command group*".into(),
            mode: "qpsd-command-group".into(),
            layout_json: r#"{"type":"scrollable","id":"results"}"#.into(),
            request_id: None,
        })
        .unwrap();
    let command_group = command
        .editor()
        .active_window()
        .buffer_groups
        .values()
        .next()
        .and_then(|group| group.representative_split)
        .expect("group has an atomic dock target");
    command.api_mut().dispatch(Action::CloseTab);
    assert_eq!(
        command
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock remains after group close")
            .active_target(),
        TabTarget::Buffer(problems),
        "active group close returns to the newest live dock target"
    );
    assert!(
        !command
            .editor()
            .active_window()
            .grouped_subtrees
            .contains_key(&command_group),
        "the closed group is removed only after its replacement is selected"
    );

    // Header close removes the selected nested group and restores the MRU
    // Output target; inactive nested targets are no longer peer tab actions.
    let mut header = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility(&mut header, "*References*", "qpsd-group-header-references");
    let header_dock = header
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("utility creates dock");
    let references = *header
        .editor()
        .panel_ids_for_test()
        .get("qpsd-group-header-references")
        .expect("stable References target");
    header
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateBufferGroup {
            name: "*Header group*".into(),
            mode: "qpsd-header-group".into(),
            layout_json: r#"{"type":"scrollable","id":"results"}"#.into(),
            request_id: None,
        })
        .unwrap();
    let header_group = header
        .editor()
        .active_window()
        .buffer_groups
        .values()
        .next()
        .and_then(|group| group.representative_split)
        .expect("group has an atomic dock target");
    header.render().unwrap();
    let group_close = header
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("dock header geometry")
        .close_utility
        .expect("selected group exposes the mode-header close cell");
    header.mouse_click(group_close.x, group_close.y).unwrap();
    assert_eq!(
        header
            .editor()
            .split_view_state_for_tests(header_dock)
            .expect("dock remains after inactive group close")
            .active_target(),
        TabTarget::Buffer(references),
        "selected group close returns to the newest live dock target"
    );
    assert!(
        !header
            .editor()
            .active_window()
            .grouped_subtrees
            .contains_key(&header_group),
        "header close removes the intended group target"
    );
}

#[test]
fn anonymous_utility_dock_producers_create_distinct_ephemeral_targets() {
    use fresh_core::api::PluginCommand;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    for name in ["*Anonymous one*", "*Anonymous two*"] {
        harness
            .editor_mut()
            .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
                name: name.into(),
                mode: "qpsd-anonymous-utility".into(),
                read_only: true,
                entries: Vec::new(),
                ratio: 0.3,
                direction: Some("horizontal".into()),
                panel_id: None,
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
    }
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("anonymous role producer creates the dock");
    let tabs = harness
        .editor()
        .split_view_state_for_tests(dock)
        .expect("dock tab state")
        .buffer_tab_ids_vec();
    assert_eq!(
        tabs.len(),
        2,
        "anonymous utilities must not be deduplicated"
    );
    assert_ne!(
        tabs[0], tabs[1],
        "each anonymous request owns a fresh buffer"
    );
    assert_eq!(
        harness.editor().active_buffer_id(),
        tabs[1],
        "the explicit second producer selects its own ephemeral target"
    );
}

#[test]
fn modified_utility_target_close_guards_precede_header_or_command_mutation() {
    // Header close on a non-final target: selected sibling, dock membership,
    // and the modified target must all survive the confirmation prompt.
    let mut nonfinal = EditorTestHarness::new(120, 35).unwrap();
    create_writable_plugin_utility(&mut nonfinal, "*Writable A*", "qpsd-writable-a");
    let dock = nonfinal
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("first utility creates dock");
    let first = *nonfinal
        .editor()
        .panel_ids_for_test()
        .get("qpsd-writable-a")
        .expect("first panel id");
    nonfinal.type_text("modified A").unwrap();
    create_writable_plugin_utility(&mut nonfinal, "*Writable B*", "qpsd-writable-b");
    let _second = *nonfinal
        .editor()
        .panel_ids_for_test()
        .get("qpsd-writable-b")
        .expect("second panel id");
    nonfinal.render().unwrap();
    nonfinal
        .editor_mut()
        .handle_plugin_command(fresh_core::api::PluginCommand::ShowBuffer { buffer_id: first })
        .unwrap();
    nonfinal.render().unwrap();
    let first_close = nonfinal
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("dock header geometry")
        .close_utility
        .expect("selected writable target exposes header close cell");
    nonfinal.mouse_click(first_close.x, first_close.y).unwrap();
    nonfinal.wait_for_prompt().unwrap();
    assert!(
        nonfinal
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock survives rejected header close")
            .has_buffer(first),
        "header close must not remove a modified non-final target before confirmation"
    );
    assert_eq!(
        nonfinal
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(first),
        "rejected header close must not select an MRU replacement"
    );
    nonfinal.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    nonfinal.wait_for_prompt_closed().unwrap();

    // Command close on the final target must leave its leaf and selected
    // buffer intact until the user resolves the same modified-buffer prompt.
    let mut final_target = EditorTestHarness::new(120, 35).unwrap();
    create_writable_plugin_utility(&mut final_target, "*Final Writable*", "qpsd-final-writable");
    let final_dock = final_target
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("final utility creates dock");
    let final_buffer = *final_target
        .editor()
        .panel_ids_for_test()
        .get("qpsd-final-writable")
        .expect("final panel id");
    final_target.type_text("modified final target").unwrap();
    final_target.api_mut().dispatch(Action::CloseTab);
    final_target.wait_for_prompt().unwrap();
    assert_eq!(
        final_target
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock),
        Some(final_dock),
        "command close must not remove the final modified target's dock leaf"
    );
    assert_eq!(
        final_target
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(final_dock),
        Some(final_buffer),
        "command close must retain the final modified target as the active tab"
    );
}

#[test]
fn explicit_fixed_utility_reshow_selects_and_focuses_the_dock() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility_with_scrollability(&mut harness, "*Problems*", "fixed-problems", false);
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("fixed utility creates the singleton dock");
    let problems = *harness
        .editor()
        .panel_ids_for_test()
        .get("fixed-problems")
        .expect("stable id is registered");

    harness.api_mut().dispatch(Action::NextSplit);
    assert_ne!(
        harness.editor().split_manager_for_tests().active_split(),
        dock
    );

    create_plugin_utility_with_scrollability(
        &mut harness,
        "*Problems updated*",
        "fixed-problems",
        false,
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock,
        "explicit re-show must settle a fixed utility as the active dock target"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(problems),
        "fixed utility re-show reuses the exact buffer"
    );
}

#[test]
fn utility_panel_ids_reuse_targets_without_reordering_or_focus_theft() {
    use fresh_core::api::PluginCommand;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility(&mut harness, "*Problems*", "problems");
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("Problems creates the singleton utility dock");
    let problems = *harness
        .editor()
        .panel_ids_for_test()
        .get("problems")
        .expect("stable Problems id is registered");

    create_plugin_utility(&mut harness, "*References*", "references");
    let references = *harness
        .editor()
        .panel_ids_for_test()
        .get("references")
        .expect("stable References id is registered");
    assert_eq!(
        harness
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock has tab state")
            .buffer_tab_ids_vec(),
        vec![problems, references],
        "distinct stable utilities retain their first-open order"
    );

    // Re-show Problems from an editor-owned focus target. It must reuse the
    // exact buffer and focus the dock, with neither a duplicate nor a reorder.
    harness.api_mut().dispatch(Action::NextSplit);
    let editor_leaf = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(editor_leaf, dock);
    create_plugin_utility(&mut harness, "*Problems renamed*", "problems");
    assert_eq!(
        harness.editor().panel_ids_for_test().get("problems"),
        Some(&problems),
        "stable panelId, not label, owns reuse"
    );
    assert_eq!(
        harness
            .editor()
            .split_view_state_for_tests(dock)
            .expect("dock survives repeat show")
            .buffer_tab_ids_vec(),
        vec![problems, references],
        "repeat show must not duplicate or reorder a stable tab"
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock
    );
    assert_eq!(harness.editor().active_buffer_id(), problems);

    // A passive content refresh is UpdateOnly: keep the editor target and the
    // user's currently selected utility tab intact.
    harness.api_mut().dispatch(Action::NextSplit);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::SetVirtualBufferContent {
            buffer_id: problems,
            entries: Vec::new(),
        })
        .unwrap();
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(problems),
        "background content refresh must not select another target or steal focus"
    );

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::ShowBuffer {
            buffer_id: references,
        })
        .unwrap();
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock,
        "ShowBuffer routes an owned target to its UtilityDock leaf"
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(references),
        "ShowBuffer selects the existing utility tab instead of copying it into the editor"
    );
}

#[test]
fn utility_target_close_uses_dock_mru_and_removes_only_the_final_leaf() {
    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility(&mut harness, "*Problems*", "problems-close");
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .unwrap();
    let problems = *harness
        .editor()
        .panel_ids_for_test()
        .get("problems-close")
        .unwrap();
    create_plugin_utility(&mut harness, "*References*", "references-close");
    let references = *harness
        .editor()
        .panel_ids_for_test()
        .get("references-close")
        .unwrap();

    assert!(harness.editor_mut().close_tab_in_split(references, dock));
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(problems),
        "closing the focused target returns to the newest live dock target"
    );
    assert!(harness
        .editor()
        .split_view_state_for_tests(dock)
        .expect("first target keeps the dock alive")
        .has_buffer(problems));

    // Closing the final target removes the dock leaf and returns to the
    // remaining editor leaf; it never creates an empty bottom panel.
    assert!(harness.editor_mut().close_tab_in_split(problems, dock));
    assert!(
        harness
            .editor()
            .split_manager_for_tests()
            .find_leaf_by_role(SplitRole::UtilityDock)
            .is_none(),
        "the final target removes the UtilityDock leaf"
    );
}

#[test]
fn survival_collapsed_utility_activation_selects_without_stealing_editor_focus() {
    let mut harness = EditorTestHarness::new(60, 16).unwrap();
    let editor_leaf = harness.editor().split_manager_for_tests().active_split();
    create_plugin_utility(&mut harness, "*Problems*", "survival-problems");
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("utility target still creates its backing leaf at 60x16");
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf,
        "an effectively hidden dock must preserve editor input focus"
    );
    harness.render().unwrap();
    assert!(
        harness
            .editor()
            .get_split_areas()
            .iter()
            .all(|(leaf, _, _, _, _, _)| *leaf != dock),
        "the ratified 60x16 survival policy hides the panel projection"
    );
    assert!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock)
            .is_some(),
        "survival collapse is nondestructive"
    );
}

#[test]
fn workspace_keeps_durable_dock_terminal_when_virtual_utility_is_selected() {
    use fresh::workspace::SerializedTabRef;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping workspace terminal witness: PTY unavailable");
        return;
    };
    let terminal = harness
        .editor()
        .split_manager_for_tests()
        .buffer_for_split(dock)
        .expect("dock starts with a terminal target");
    if harness
        .editor()
        .active_window()
        .get_terminal_id(terminal)
        .is_none()
    {
        eprintln!("Skipping workspace terminal witness: PTY unavailable");
        return;
    }

    create_plugin_utility(&mut harness, "*Problems*", "workspace-problems");
    let virtual_target = *harness
        .editor()
        .panel_ids_for_test()
        .get("workspace-problems")
        .unwrap();
    assert_eq!(harness.editor().active_buffer_id(), virtual_target);

    let workspace = harness.editor().capture_workspace();
    assert!(
        matches!(
            workspace
                .bottom_panel
                .as_ref()
                .and_then(|state| state.selected_utility.as_ref()),
            Some(SerializedTabRef::Terminal(_))
        ),
        "a selected runtime-only utility must serialize a durable terminal fallback"
    );
    let serialized = serde_json::to_string(&workspace).unwrap();
    assert!(
        serialized.contains("\"terminal_index\"") && serialized.contains("UtilityDock"),
        "the UtilityDock terminal survives pruning behind a virtual selected target: {serialized}"
    );
    assert!(
        !serialized.contains("workspace-problems"),
        "plugin virtual content and panel identity must not be persisted"
    );
}

#[test]
fn explicit_plugin_utility_role_reveals_existing_collapsed_dock() {
    use fresh::view::split::SplitRole;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let Some(dock_leaf) = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
    else {
        eprintln!("Skipping plugin dock reveal test: terminal unavailable");
        return;
    };
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert!(!harness.editor().active_window().bottom_panel.desired_open());
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    assert_eq!(
        harness.editor().key_context_for_tests(),
        KeyContext::Terminal
    );

    create_plugin_utility(&mut harness, "*existing-utility*", "existing-utility");
    harness.render().unwrap();

    assert!(harness.editor().active_window().bottom_panel.desired_open());
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf
    );
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock_leaf),
        Some(harness.editor().active_buffer_id()),
        "the explicit utility buffer is the selected dock tab"
    );
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);
    assert!(harness
        .editor()
        .get_split_areas()
        .iter()
        .any(|(leaf, _, _, _, _, _)| *leaf == dock_leaf));
}

#[test]
fn explicit_plugin_utility_role_reveals_when_creating_the_first_dock_leaf() {
    use fresh::view::split::{SplitRole, UtilityDockSide};

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    if !open_terminal_or_skip(&mut harness) {
        return;
    }
    assert_eq!(
        harness.editor().key_context_for_tests(),
        KeyContext::Terminal
    );
    harness
        .editor_mut()
        .set_bottom_panel_desired_open_for_tests(false);
    assert!(harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .is_none());

    create_plugin_utility(&mut harness, "*first-utility*", "first-utility");
    harness.render().unwrap();

    let manager = harness.editor().split_manager_for_tests();
    let dock_leaf = manager
        .find_leaf_by_role(SplitRole::UtilityDock)
        .expect("explicit utility role creates the singleton dock leaf");
    let parent = manager.parent_container_of(dock_leaf).unwrap();
    assert_eq!(
        manager.utility_dock_side(parent),
        Some(UtilityDockSide::Second)
    );
    assert!(harness.editor().active_window().bottom_panel.desired_open());
    assert_eq!(manager.active_split(), dock_leaf);
    assert_eq!(
        manager.buffer_for_split(dock_leaf),
        Some(harness.editor().active_buffer_id())
    );
    assert_eq!(harness.editor().key_context_for_tests(), KeyContext::Normal);
}

#[test]
fn utility_dock_suppresses_generic_split_controls_and_remains_coherent_across_collapse_reveal() {
    use fresh::view::split::SplitRole;

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility(&mut harness, "*maximize-utility*", "maximize-utility");
    let dock_leaf = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .unwrap();

    harness.render().unwrap();
    assert!(
        harness
            .editor()
            .get_maximize_split_areas()
            .iter()
            .all(|(leaf, _, _, _)| *leaf != dock_leaf),
        "bottom-panel presentation must not publish generic maximize"
    );
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("rendered dock chrome publishes bottom-panel geometry");
    assert!(panel.new_terminal.is_some());
    assert!(panel.collapse_panel.is_some());
    assert_eq!(panel.close_split, None);
    assert!(!harness.editor().split_manager_for_tests().is_maximized());
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf
    );

    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert_ne!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf
    );
    harness.api_mut().dispatch(Action::ToggleUtilityDock);
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock_leaf
    );
    assert!(!harness.editor().split_manager_for_tests().is_maximized());
}

#[test]
fn dock_mouse_and_keyboard_resize_update_persisted_row_preference() {
    use fresh::view::split::{SplitRole, UtilityDockSide};

    let mut harness = EditorTestHarness::new(120, 35).unwrap();
    create_plugin_utility(&mut harness, "*resize-utility*", "resize-utility");
    harness.render().unwrap();
    let dock_leaf = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(SplitRole::UtilityDock)
        .unwrap();
    let dock_container = harness
        .editor()
        .split_manager_for_tests()
        .parent_container_of(dock_leaf)
        .unwrap();
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .utility_dock_side(dock_container),
        Some(UtilityDockSide::Second)
    );
    let (_, _, sep_x, sep_y, _) = harness
        .editor()
        .get_separator_areas()
        .iter()
        .copied()
        .find(|(container, direction, _, _, _)| {
            *container == dock_container && *direction == SplitDirection::Horizontal
        })
        .expect("visible dock publishes its separator");
    let before_mouse = harness
        .editor()
        .active_window()
        .bottom_panel
        .preferred_height_rows();
    harness
        .mouse_drag(sep_x, sep_y, sep_x, sep_y.saturating_sub(2))
        .unwrap();
    harness.render().unwrap();
    let after_mouse = harness
        .editor()
        .active_window()
        .bottom_panel
        .preferred_height_rows();
    assert_eq!(after_mouse, before_mouse + 2);

    harness.api_mut().dispatch(Action::IncreaseSplitSize);
    let after_keyboard = harness
        .editor()
        .active_window()
        .bottom_panel
        .preferred_height_rows();
    assert!(after_keyboard > after_mouse);

    let workspace = harness.editor().capture_workspace();
    let json = serde_json::to_string(&workspace).unwrap();
    let restored: fresh::workspace::Workspace = serde_json::from_str(&json).unwrap();
    assert_eq!(
        restored
            .bottom_panel
            .expect("workspace persists bottom-panel presentation")
            .preferred_height_rows,
        after_keyboard
    );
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
    assert!(harness.get_row_text(bottom - 1).contains("Plugin find:"));
    assert!(harness.get_row_text(bottom).contains("Ln"));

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
    assert!(harness.get_row_text(bottom).contains("Ln"));

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::SetPromptSuggestions {
            suggestions: Vec::new(),
            selected_index: None,
        })
        .unwrap();
    harness.render().unwrap();
    assert!(harness.get_row_text(bottom - 1).contains("Plugin find:"));
    assert!(harness.get_row_text(bottom).contains("Ln"));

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

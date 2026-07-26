//! User-visible witnesses for plural PTYs nested behind Terminal mode.

use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::test_api::Action;
use fresh::view::ui::tabs::TabBarPresentation;
use portable_pty::{native_pty_system, PtySize};

fn harness_or_skip(width: u16, height: u16) -> Option<EditorTestHarness> {
    if native_pty_system()
        .openpty(PtySize {
            rows: 1,
            cols: 1,
            pixel_width: 0,
            pixel_height: 0,
        })
        .is_err()
    {
        eprintln!("Skipping terminal-panel test: PTY unavailable");
        return None;
    }
    EditorTestHarness::new(width, height).ok()
}

fn run_palette_command(harness: &mut EditorTestHarness, name: &str) {
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text(name).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains(name))
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
}

#[test]
fn plural_terminal_rail_is_mouseable_and_palette_navigation_stays_nested() {
    let Some(mut harness) = harness_or_skip(120, 35) else {
        return;
    };
    run_palette_command(&mut harness, "Open Terminal in Dock");
    let first = harness.editor().active_buffer_id();
    harness
        .wait_until(|h| h.screen_to_string().contains("Terminal"))
        .unwrap();
    run_palette_command(&mut harness, "Open Terminal in Dock");
    let second = harness.editor().active_buffer_id();
    harness
        .wait_until(|h| {
            h.editor()
                .split_tab_geometry_for_tests()
                .into_iter()
                .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
                .and_then(|geometry| geometry.terminal_session_rail)
                .is_some_and(|rail| rail.items.len() == 2)
        })
        .unwrap();

    let rail = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("plural PTYs publish cached rail geometry");
    let first_rect = rail
        .items
        .iter()
        .find(|item| item.buffer_id == first)
        .expect("first PTY is a painted rail item")
        .rect;
    harness.mouse_click(first_rect.x, first_rect.y).unwrap();
    assert_eq!(harness.editor().active_buffer_id(), first);

    run_palette_command(&mut harness, "Next Buffer");
    assert_eq!(harness.editor().active_buffer_id(), second);
    let final_screen = harness.screen_to_string();
    assert!(final_screen.contains("Output"));
    assert!(final_screen.contains("Issues"));
    assert!(final_screen.contains("Terminal"));
    assert!(final_screen.contains("▸2"));
}

#[test]
#[cfg(not(windows))]
fn terminal_exit_rederives_live_rail_and_preserves_dead_scrollback_truthfully() {
    let Some(mut harness) = harness_or_skip(120, 35) else {
        return;
    };
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let first = harness.editor().active_buffer_id();
    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let second = harness.editor().active_buffer_id();
    harness.render().unwrap();
    let second_terminal = harness
        .editor()
        .active_window()
        .get_terminal_id(second)
        .expect("second PTY is live");
    let rail_before = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("two live PTYs publish the rail");
    let hovered = rail_before.items[1].rect;
    harness.mouse_move(hovered.x, hovered.y).unwrap();
    let content_x_with_rail = harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(_, buffer_id, _, _, _, _)| *buffer_id == second)
        .map(|(_, _, rect, _, _, _)| rect.x)
        .expect("second PTY content rect");

    harness
        .editor_mut()
        .active_window_mut()
        .send_terminal_input(b"exit\n");
    harness
        .wait_until(|h| h.editor().active_window().get_terminal_id(second).is_none())
        .unwrap();
    harness.render().unwrap();

    assert_eq!(
        harness.editor().active_buffer_id(),
        first,
        "active exit selects the surviving live Terminal session"
    );
    assert!(
        harness
            .editor()
            .terminal_manager()
            .get(second_terminal)
            .is_none(),
        "the exited process handle is cleaned up"
    );
    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .expect("dock remains visible on the survivor");
    assert!(
        panel.terminal_session_rail.is_none(),
        "two-live to one-live removes the rail and stale hover geometry"
    );
    let content_x_without_rail = harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(_, buffer_id, _, _, _, _)| *buffer_id == first)
        .map(|(_, _, rect, _, _, _)| rect.x)
        .expect("survivor PTY content rect");
    assert!(content_x_without_rail < content_x_with_rail);

    harness.api_mut().dispatch(Action::NextBuffer);
    assert_eq!(
        harness.editor().active_buffer_id(),
        first,
        "dead scrollback is not a keyboard session target"
    );
    harness.api_mut().dispatch(Action::ShowUtilityOutput);
    harness.api_mut().dispatch(Action::ShowUtilityTerminal);
    assert_eq!(harness.editor().active_buffer_id(), first);

    harness
        .editor_mut()
        .active_window_mut()
        .send_terminal_input(b"exit\n");
    harness
        .wait_until(|h| h.editor().active_window().get_terminal_id(first).is_none())
        .unwrap();
    harness.render().unwrap();
    assert_eq!(
        harness.editor().active_buffer_id(),
        first,
        "one-live to zero-live retains the exited session as read-only scrollback"
    );
    assert!(harness
        .editor()
        .get_buffer_content(first)
        .is_some_and(|content| content.contains("[Terminal process exited]")));
    assert!(harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .is_some_and(|geometry| geometry.terminal_session_rail.is_none()));

    harness.api_mut().dispatch(Action::ShowUtilityTerminal);
    let replacement = harness.editor().active_buffer_id();
    assert_ne!(replacement, first);
    assert!(
        harness
            .editor()
            .active_window()
            .get_terminal_id(replacement)
            .is_some(),
        "explicit Show Terminal creates a process when only dead metadata remains"
    );

    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let newest = harness.editor().active_buffer_id();
    let inactive_terminal = harness
        .editor()
        .active_window()
        .get_terminal_id(replacement)
        .expect("replacement becomes the inactive first live PTY");
    harness
        .editor()
        .terminal_manager()
        .get(inactive_terminal)
        .expect("inactive process handle")
        .shutdown();
    harness
        .wait_until(|h| {
            h.editor()
                .active_window()
                .get_terminal_id(replacement)
                .is_none()
        })
        .unwrap();
    harness.render().unwrap();
    assert_eq!(
        harness.editor().active_buffer_id(),
        newest,
        "an inactive exit does not disturb the selected surviving PTY"
    );
    assert!(harness
        .editor()
        .terminal_manager()
        .get(inactive_terminal)
        .is_none());
    assert!(
        harness
            .editor()
            .split_tab_geometry_for_tests()
            .into_iter()
            .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
            .is_some_and(|geometry| geometry.terminal_session_rail.is_none()),
        "inactive two-live to one-live exit also removes the rail"
    );
}

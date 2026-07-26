//! User-visible witnesses for plural PTYs nested behind Terminal mode.

use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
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
    harness
        .wait_until(|h| h.screen_to_string().contains("Terminal"))
        .unwrap();
    run_palette_command(&mut harness, "Open Terminal in Dock");
    harness
        .wait_until(|h| h.screen_to_string().contains("▸2"))
        .unwrap();

    let screen = harness.screen_to_string();
    let (active_row, active_col) = screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| line.find("▸2").map(|col| (row as u16, col as u16)))
        .unwrap_or_else(|| panic!("second PTY identity was not rendered:\n{screen}"));
    harness.mouse_click(active_col, active_row - 1).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("▸1"))
        .unwrap();

    run_palette_command(&mut harness, "Next Buffer");
    harness
        .wait_until(|h| h.screen_to_string().contains("▸2"))
        .unwrap();
    let final_screen = harness.screen_to_string();
    assert!(final_screen.contains("Output"));
    assert!(final_screen.contains("Issues"));
    assert!(final_screen.contains("Terminal"));
    assert!(final_screen.contains("▸2"));
}

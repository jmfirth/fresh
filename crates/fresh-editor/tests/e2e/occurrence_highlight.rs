use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::Config;

#[test]
fn test_occurrence_highlight_toggle() {
    let mut config = Config::default();
    config.theme = "dark".into();
    let mut harness = EditorTestHarness::with_config(80, 24, config).unwrap();
    harness
        .type_text("apple banana apple cherry apple")
        .unwrap();
    harness.render().unwrap();

    let content = harness
        .active_content_area()
        .expect("active split should publish its content rectangle");

    for _ in 0..14 {
        harness.send_key(KeyCode::Left, KeyModifiers::NONE).unwrap();
    }
    harness.render().unwrap();

    let row = harness.get_row_text(content.y);
    let apple_cols: Vec<u16> = row
        .match_indices("apple")
        .map(|(byte, _)| row[..byte].chars().count() as u16)
        .collect();
    let first_apple_col = apple_cols[0];
    let third_apple_col = apple_cols[2];
    let default_bg = harness.get_cell_style(content.x, content.y).unwrap().bg;

    // Use wait_until for initial highlight
    harness
        .wait_until(|h| {
            h.get_cell_style(first_apple_col, content.y).unwrap().bg != default_bg
                && h.get_cell_style(third_apple_col, content.y).unwrap().bg != default_bg
        })
        .expect("Background should become highlighted initially");

    let initial_bg_first = harness
        .get_cell_style(first_apple_col, content.y)
        .unwrap()
        .bg;
    let initial_bg_third = harness
        .get_cell_style(third_apple_col, content.y)
        .unwrap()
        .bg;

    // Toggle off
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.type_text("Toggle Occurrence Highlight").unwrap();
    harness.render().unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait until it returns to default
    harness
        .wait_until(|h| {
            h.get_cell_style(first_apple_col, content.y).unwrap().bg == default_bg
                && h.get_cell_style(third_apple_col, content.y).unwrap().bg == default_bg
        })
        .expect("Background should be restored to default when toggled off");

    // Toggle back on
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.type_text("Toggle Occurrence Highlight").unwrap();
    harness.render().unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait until it returns to highlighted
    harness
        .wait_until(|h| {
            h.get_cell_style(first_apple_col, content.y).unwrap().bg == initial_bg_first
                && h.get_cell_style(third_apple_col, content.y).unwrap().bg == initial_bg_third
        })
        .expect("Background should be highlighted again");
}

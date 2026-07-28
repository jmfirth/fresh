//! End-to-end coverage for Command-key shortcuts delivered by enhanced
//! keyboard protocols as crossterm `SUPER` events.

use crate::common::harness::{EditorTestHarness, HarnessOptions};
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::{Config, KeybindingMapName};

#[test]
fn macos_gui_command_copy_and_paste_reach_editor_actions() {
    let mut config = Config::default();
    config.active_keybinding_map = KeybindingMapName("macos-gui".to_string());
    let options = HarnessOptions::new()
        .with_config(config)
        .with_preserved_keybinding_map();
    let mut harness = EditorTestHarness::create(80, 24, options).unwrap();

    // Keep the test host-independent while exercising the real editor Copy
    // and Paste actions selected by the macos-gui keymap.
    harness.editor_mut().set_clipboard_for_test(String::new());
    harness.type_text("command keys").unwrap();
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::SUPER)
        .unwrap();
    harness
        .send_key(KeyCode::Char('c'), KeyModifiers::SUPER)
        .unwrap();
    harness.send_key(KeyCode::End, KeyModifiers::NONE).unwrap();
    harness
        .send_key(KeyCode::Char('v'), KeyModifiers::SUPER)
        .unwrap();

    harness.assert_buffer_content("command keyscommand keys");
}

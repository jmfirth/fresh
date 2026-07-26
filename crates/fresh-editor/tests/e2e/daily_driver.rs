//! Source-neutral daily-driver qualification journeys for the desktop shell.
//!
//! These are deliberately short composition witnesses. Focused E2E modules
//! remain the owners of exhaustive Explorer, tabs, LSP, terminal, utility,
//! pointer, and restoration behavior. The journeys here drive real input and
//! assert rendered output so a required surface cannot silently disappear.

use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::{Config, TerminalShellConfig};
use fresh::test_api::Action;
use fresh::view::ui::tabs::TabBarPresentation;
use fresh::view::ui::FileExplorerLayout;
use portable_pty::{native_pty_system, PtySize};
use std::fs;

const EDIT_MARKER: &str = "daily-driver edit";
const FIRST_TERMINAL_MARKER: &str = "HSF1_TERMINAL_ONE";
const SECOND_TERMINAL_MARKER: &str = "HSF1_TERMINAL_TWO";

fn desktop_config() -> Config {
    let mut config = Config::default();
    config.editor.animations = false;
    config
}

fn terminal_config() -> Config {
    let mut config = desktop_config();
    config.terminal.shell = Some(TerminalShellConfig {
        command: "/bin/cat".into(),
        args: Vec::new(),
    });
    config
}

fn require_pty() {
    native_pty_system()
        .openpty(PtySize {
            rows: 1,
            cols: 1,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("daily-driver terminal journey requires a usable PTY");
    assert!(
        std::path::Path::new("/bin/cat").exists(),
        "daily-driver terminal journey requires /bin/cat"
    );
}

fn explorer_row(harness: &EditorTestHarness, filename: &str) -> u16 {
    harness
        .screen_to_string()
        .lines()
        .enumerate()
        .skip(2)
        .find_map(|(row, line)| {
            line.chars()
                .take(40)
                .collect::<String>()
                .contains(filename)
                .then_some(row as u16)
        })
        .unwrap_or_else(|| panic!("{filename} is not rendered in Explorer"))
}

fn assert_desktop_explore_mode(harness: &EditorTestHarness) {
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("rendered desktop shell");
    let layout = FileExplorerLayout::desktop(
        shell.file_explorer.expect("rendered desktop sidebar"),
        harness.editor().active_window().file_explorer_side,
        shell.desktop_chrome_height,
    );
    let screen = harness.screen_to_string();
    let row = screen
        .lines()
        .nth(layout.mode_tab.y as usize)
        .expect("Explore mode row");
    let cells = row.chars().collect::<Vec<_>>();
    let start = layout.mode_tab.x as usize;
    let end = layout.mode_tab.right() as usize;
    assert!(
        cells[start..end]
            .iter()
            .collect::<String>()
            .trim()
            .starts_with("Explore"),
        "authoritative sidebar mode rect must contain the Explore identity"
    );
}

fn open_fixture(config: Config) -> EditorTestHarness {
    let mut harness = EditorTestHarness::with_temp_project_and_config(120, 35, config).unwrap();
    let project = harness.project_dir().unwrap();
    fs::write(project.join("alpha.txt"), "alpha original\n").unwrap();
    fs::write(project.join("beta.txt"), "beta destination\n").unwrap();
    fs::write(project.join("gamma.txt"), "gamma split\n").unwrap();
    harness.open_file(&project.join("alpha.txt")).unwrap();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    for name in ["alpha.txt", "beta.txt", "gamma.txt"] {
        harness.wait_for_file_explorer_item(name).unwrap();
    }
    harness
}

/// A cold local project crosses Explorer pointer preview, edit/save promotion,
/// Quick Open, and both split directions. The legacy control uses the same
/// fixture, so changing the product default to the rollback shell makes the
/// rendered discrimination fail even if every generic editor action survives.
#[test]
fn desktop_default_composes_local_editing_navigation_and_splits() {
    let mut desktop = open_fixture(desktop_config());
    let mut legacy_config = desktop_config();
    legacy_config.editor.legacy_shell = true;
    let legacy = open_fixture(legacy_config);

    let desktop_initial = desktop.screen_to_string();
    let legacy_initial = legacy.screen_to_string();
    assert_ne!(
        desktop_initial, legacy_initial,
        "the default must render the desktop shell, not editor.legacy_shell"
    );
    assert_desktop_explore_mode(&desktop);
    assert!(
        !desktop_initial.contains("File Explorer") && legacy_initial.contains("File Explorer"),
        "desktop default must render the selected Explore local mode while the legacy control retains its boxed title\ndesktop:\n{desktop_initial}\nlegacy:\n{legacy_initial}"
    );

    // Single-click through the real Explorer mouse route: beta becomes preview.
    let beta_row = explorer_row(&desktop, "beta.txt");
    desktop.mouse_click(10, beta_row).unwrap();
    desktop.assert_screen_contains("beta.txt");
    desktop.assert_screen_contains("(preview)");

    // Editing promotes the preview, then Save clears the visible dirty marker.
    desktop.mouse_click(60, 12).unwrap();
    desktop.type_text(EDIT_MARKER).unwrap();
    desktop.assert_screen_contains(EDIT_MARKER);
    desktop.assert_screen_not_contains("(preview)");
    desktop.api_mut().dispatch(Action::Save);
    desktop.render().unwrap();
    desktop.assert_screen_contains("Saved");

    // Quick Open uses the centered modal and lands in ordinary editor chrome.
    desktop
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    desktop.wait_for_prompt().unwrap();
    desktop
        .send_key(KeyCode::Backspace, KeyModifiers::NONE)
        .unwrap();
    desktop.type_text("gamma.txt").unwrap();
    desktop
        .wait_until(|h| h.screen_to_string().matches("gamma.txt").count() >= 3)
        .unwrap();
    desktop
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    desktop.wait_for_prompt_closed().unwrap();
    desktop.assert_screen_contains("gamma split");

    desktop.api_mut().dispatch(Action::SplitVertical);
    desktop.render().unwrap();
    desktop.api_mut().dispatch(Action::SplitHorizontal);
    desktop.render().unwrap();
    let screen = desktop.screen_to_string();
    assert!(
        screen.matches("gamma.txt").count() >= 3,
        "both split actions must leave three rendered peer document surfaces\n{screen}"
    );
}

/// Two real PTYs share the accepted UtilityDock. Resizing to survival geometry
/// hides presentation without destroying either terminal, and roomy restore
/// returns the selected process output without opening a replacement.
#[test]
#[cfg_attr(windows, ignore)]
fn desktop_default_composes_two_terminals_and_survival_restoration() {
    require_pty();
    let mut harness = open_fixture(terminal_config());

    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let first = harness.editor().active_buffer_id();
    harness
        .editor_mut()
        .active_window_mut()
        .send_terminal_input(format!("{FIRST_TERMINAL_MARKER}\n").as_bytes());
    harness
        .wait_until(|h| h.screen_to_string().contains(FIRST_TERMINAL_MARKER))
        .unwrap();

    harness.api_mut().dispatch(Action::OpenTerminalInDock);
    let second = harness.editor().active_buffer_id();
    harness
        .editor_mut()
        .active_window_mut()
        .send_terminal_input(format!("{SECOND_TERMINAL_MARKER}\n").as_bytes());
    harness
        .wait_until(|h| h.screen_to_string().contains(SECOND_TERMINAL_MARKER))
        .unwrap();
    let roomy = harness.screen_to_string();
    let rail = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("both terminals render behind Terminal mode");
    assert_eq!(
        rail.items
            .iter()
            .map(|item| item.buffer_id)
            .collect::<Vec<_>>(),
        vec![first, second]
    );
    assert!(rail.items[1].active);
    assert!(roomy.contains("+ ▾"));

    harness.resize(60, 16).unwrap();
    let survival = harness.screen_to_string();
    assert!(
        survival.contains("alpha original"),
        "editor must survive at 60x16\n{survival}"
    );
    assert_desktop_explore_mode(&harness);
    assert!(
        !survival.contains(SECOND_TERMINAL_MARKER),
        "60x16 editor-first survival removes the whole utility panel\n{survival}"
    );

    harness.resize(120, 35).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains(SECOND_TERMINAL_MARKER))
        .unwrap();
    let restored_rail = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| geometry.presentation == TabBarPresentation::BottomPanel)
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("roomy geometry restores the live session rail");
    let first_rect = restored_rail
        .items
        .iter()
        .find(|item| item.buffer_id == first)
        .expect("first live session restored")
        .rect;
    harness.mouse_click(first_rect.x, first_rect.y).unwrap();
    assert_eq!(harness.editor().active_buffer_id(), first);
    harness
        .wait_until(|h| h.screen_to_string().contains(FIRST_TERMINAL_MARKER))
        .unwrap();
    harness.assert_screen_contains("▸1");
}

/// A modal remains above a populated desktop frame at normal and constrained
/// sizes; clicking its border cannot fall through, and Escape restores the
/// editor scene without stealing Explorer or panel focus.
#[test]
fn desktop_default_composes_modal_pointer_and_constrained_frames() {
    let mut harness = open_fixture(desktop_config());
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("split vertical").unwrap();
    harness.assert_screen_contains("Command Palette");
    harness.assert_screen_contains("Split Vertical");

    let (palette_x, palette_y) = harness
        .find_text_on_screen("Command Palette")
        .expect("palette title must render");
    harness.mouse_click(palette_x, palette_y).unwrap();
    harness.assert_screen_contains("Command Palette");
    harness.assert_screen_contains("alpha.txt");

    harness.resize(80, 24).unwrap();
    harness.assert_screen_contains("Command Palette");
    harness.resize(60, 16).unwrap();
    harness.assert_screen_contains("Command Palette");
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.assert_screen_not_contains("Command Palette");
    harness.assert_screen_contains("alpha original");
    harness.resize(120, 35).unwrap();
    assert_desktop_explore_mode(&harness);
    harness.assert_screen_contains("alpha.txt");
}

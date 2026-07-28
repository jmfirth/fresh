//! E2E witnesses for the Utility Dock interaction model.
//!
//! 1. **Quick Open routes new files to the editor.** With Search/Replace
//!    hosted in the bottom dock (which takes focus), pressing Ctrl+P and
//!    selecting a file opens that file in the main editor split above. The
//!    dock is intended for panel-style content (search results, diagnostics,
//!    terminals, quickfix); ordinary file buffers should never land there.
//!
//! 2. **Maximize button targets the active split, not the clicked one.**
//!    Each split's tab bar has a `□` maximize button. Clicking the top
//!    split's button while the dock is focused maximizes the dock
//!    instead of the top split — the click handler ignores which
//!    button was clicked and toggles the *active* split.
//!
//! The tests assert only on rendered output, per CONTRIBUTING.md §2.
//!
//! See repro session in tmux for the manual steps these tests automate.

use crate::common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};
use crossterm::event::{KeyCode, KeyModifiers};
use std::fs;

/// Set up a project directory with the search_replace plugin and a few text files.
fn setup_dock_project() -> (tempfile::TempDir, std::path::PathBuf) {
    let temp_dir = tempfile::TempDir::new().unwrap();
    let project_root = temp_dir.path().join("project_root");
    fs::create_dir(&project_root).unwrap();

    let plugins_dir = project_root.join("plugins");
    fs::create_dir(&plugins_dir).unwrap();
    copy_plugin_lib(&plugins_dir);
    copy_plugin(&plugins_dir, "search_replace");

    fs::write(project_root.join("main.txt"), "main file content\n").unwrap();
    fs::write(project_root.join("other.txt"), "other file content\n").unwrap();

    // The Quick Open file finder uses `git ls-files`, so the project must
    // be a git repo with the test files tracked for them to appear in the
    // picker.
    let status = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&project_root)
        .status()
        .unwrap();
    assert!(status.success());
    let status = std::process::Command::new("git")
        .args(["add", "main.txt", "other.txt"])
        .current_dir(&project_root)
        .status()
        .unwrap();
    assert!(status.success());

    (temp_dir, project_root)
}

/// Open the Search/Replace panel via the command palette and wait for it
/// to render in the bottom dock with focus.
fn open_search_replace_panel(harness: &mut EditorTestHarness) {
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("Search and Replace").unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Search and Replace"))
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    // Panel renders with the Search field — this is the dock taking focus.
    harness
        .wait_until(|h| h.screen_to_string().contains("Search:"))
        .unwrap();
}

/// Return the screen row index (0-based) of the line containing the given text,
/// or panic with the screen for debugging.
fn row_of(harness: &EditorTestHarness, needle: &str) -> usize {
    let screen = harness.screen_to_string();
    screen
        .lines()
        .position(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("expected screen to contain '{needle}'\nScreen:\n{screen}"))
}

/// Identify the UtilityDock mode selector by its ordered semantic labels,
/// without coupling routing witnesses to the selector's presentation spacing.
fn is_utility_mode_header(line: &str) -> bool {
    let mut remainder = line;
    for label in ["Output", "Issues", "Terminal"] {
        let Some(offset) = remainder.find(label) else {
            return false;
        };
        remainder = &remainder[offset + label.len()..];
    }
    true
}

/// Return the screen row containing the stable UtilityDock mode selector.
fn utility_mode_header_row(harness: &EditorTestHarness) -> usize {
    let screen = harness.screen_to_string();
    screen
        .lines()
        .position(is_utility_mode_header)
        .unwrap_or_else(|| panic!("expected UtilityDock mode header\nScreen:\n{screen}"))
}

// ---------------------------------------------------------------------------
// Bug 1
// ---------------------------------------------------------------------------

/// With the Search/Replace dock open and focused, pressing Ctrl+P and
/// selecting a file should open the file in the **main** split — not as a
/// new tab in the dock.
#[test]
fn test_quick_open_after_search_replace_opens_in_main_split() {
    let (_temp_dir, project_root) = setup_dock_project();

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        120,
        30,
        Default::default(),
        project_root.clone(),
    )
    .unwrap();
    harness.open_file(&project_root.join("main.txt")).unwrap();
    harness.render().unwrap();

    // Open Search/Replace — splits the bottom dock and gives it focus.
    open_search_replace_panel(&mut harness);

    // Sanity: the stable UtilityDock mode header and main split are distinct
    // rows. Search/Replace is hosted beneath these modes; it no longer owns a
    // flat utility-buffer tab.
    let dock_row = utility_mode_header_row(&harness);
    let main_tab_row = row_of(&harness, "main.txt");
    assert!(
        main_tab_row < dock_row,
        "expected main split's tab bar above the dock's tab bar (main_tab_row={main_tab_row}, \
         dock_row={dock_row})"
    );

    // Now: Ctrl+P → Backspace (drop the ">command" prefix that Quick Open
    // remembers from the last invocation) → type filename → Enter.
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness
        .send_key(KeyCode::Backspace, KeyModifiers::NONE)
        .unwrap();
    harness.type_text("other").unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("other.txt"))
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();

    // Wait for the file to actually finish opening (status message confirms).
    harness
        .wait_until(|h| h.screen_to_string().contains("other.txt"))
        .unwrap();
    harness.wait_for_prompt_closed().unwrap();
    // Let any post-open re-renders settle.
    harness
        .wait_until_stable(|h| h.screen_to_string().contains("other.txt"))
        .unwrap();

    let screen = harness.screen_to_string();

    // The stable utility-mode header must not host the newly opened ordinary
    // file. The dock is for utility panels, not file buffers.
    let dock_mode_line = screen
        .lines()
        .find(|line| is_utility_mode_header(line))
        .unwrap_or_else(|| panic!("utility-mode header gone after open\nScreen:\n{screen}"));
    assert!(
        !dock_mode_line.contains("other.txt"),
        "Bug: ordinary file opened in the bottom dock instead of the main split.\n\
         Dock mode line: '{dock_mode_line}'\nFull screen:\n{screen}"
    );
}

// ---------------------------------------------------------------------------
// Bug 2
// ---------------------------------------------------------------------------

/// Clicking the **top** split's maximize button while the dock is focused
/// must maximize the top split, not the dock. The click handler should
/// honor the split that owns the clicked button rather than blindly
/// toggling the currently-active split.
#[test]
fn test_maximize_button_click_targets_clicked_split_not_active() {
    let (_temp_dir, project_root) = setup_dock_project();

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        120,
        30,
        Default::default(),
        project_root.clone(),
    )
    .unwrap();
    harness.open_file(&project_root.join("main.txt")).unwrap();
    harness.render().unwrap();

    // Open Search/Replace — bottom dock takes focus.
    open_search_replace_panel(&mut harness);

    // Locate the maximize button on the *top* split's tab bar. The icon
    // is "□" when not maximized; the first occurrence on screen belongs
    // to the topmost split (the main editor pane).
    let (max_col, max_row) = harness
        .find_text_on_screen("□")
        .expect("expected a '□' maximize button on the top split's tab bar");
    // Sanity: the button is on the main split's tab bar (above the dock).
    let dock_row = utility_mode_header_row(&harness);
    assert!(
        (max_row as usize) < dock_row,
        "expected the first '□' button to belong to the top split (max_row={max_row}, \
         dock_row={dock_row})"
    );

    harness.mouse_click(max_col, max_row).unwrap();

    // Wait for the maximize transition to complete (status message confirms).
    harness
        .wait_until(|h| h.screen_to_string().contains("Maximized split"))
        .unwrap();
    harness
        .wait_until_stable(|h| h.screen_to_string().contains("Maximized split"))
        .unwrap();

    let screen = harness.screen_to_string();

    // After maximizing the top split, the dock's Search/Replace content must
    // no longer be visible — only one split is shown. Under the bug the dock
    // gets maximized instead, so the Search field stays on screen and the main
    // split's "main.txt" tab disappears.
    assert!(
        !screen.contains("Search:"),
        "Bug: clicking the top split's maximize button maximized the dock instead. \
         The Search/Replace panel is still visible.\nScreen:\n{screen}"
    );
    assert!(
        screen.contains("main.txt"),
        "After maximizing the top split, main.txt should still be on screen.\nScreen:\n{screen}"
    );
}

// ---------------------------------------------------------------------------
// Utility-dock maximize policy
// ---------------------------------------------------------------------------

/// UtilityDock is a persistent shell region, not an ordinary maximizable
/// editor split. Invoking Toggle Maximize Split while it owns focus must show
/// the rejection without changing editor/panel geometry or keyboard focus.
#[test]
fn test_utility_dock_maximize_is_rejected_without_layout_or_focus_change() {
    let (_temp_dir, project_root) = setup_dock_project();

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        120,
        30,
        Default::default(),
        project_root.clone(),
    )
    .unwrap();
    harness.open_file(&project_root.join("main.txt")).unwrap();
    harness.render().unwrap();

    // Open Search/Replace in the bottom dock; its Search field owns input.
    open_search_replace_panel(&mut harness);
    let main_tab_row_before = row_of(&harness, "main.txt");
    let main_content_row_before = row_of(&harness, "main file content");
    let dock_header_row_before = utility_mode_header_row(&harness);
    let search_row_before = row_of(&harness, "Search:");

    // Invoke the public action through the real command palette while the
    // dock is focused.
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("Toggle Maximize Split").unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Toggle Maximize Split"))
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.wait_for_prompt_closed().unwrap();

    // The visible status is the accepted rejection contract. Both shell
    // regions and their painted row coordinates must remain unchanged, and a
    // restore glyph must never replace the maximize glyph.
    harness
        .wait_until_stable(|h| {
            h.screen_to_string()
                .contains("Cannot maximize the utility dock")
        })
        .unwrap();
    let screen = harness.screen_to_string();
    assert!(
        screen.contains("main file content")
            && screen.lines().any(is_utility_mode_header)
            && screen.contains("Search:")
            && screen.contains("□")
            && !screen.contains("⧉"),
        "Rejected dock maximize must leave both regions visible and unmaximized.\nScreen:\n{screen}"
    );
    assert_eq!(row_of(&harness, "main.txt"), main_tab_row_before);
    assert_eq!(
        row_of(&harness, "main file content"),
        main_content_row_before
    );
    assert_eq!(utility_mode_header_row(&harness), dock_header_row_before);
    assert_eq!(row_of(&harness, "Search:"), search_row_before);

    // Keyboard focus also returns to the dock field. If rejection moved focus
    // to the editor, this marker would alter main.txt instead of appearing in
    // the rendered Search input.
    harness.type_text("dock-focus-proof").unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("dock-focus-proof"))
        .expect("Rejected maximize should preserve Search field focus");
    let focused_screen = harness.screen_to_string();
    assert!(
        focused_screen.contains("main file content"),
        "Focus proof must not edit the editor buffer.\nScreen:\n{focused_screen}"
    );
}

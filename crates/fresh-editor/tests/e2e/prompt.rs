use crate::common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};

/// User-visible row transitions must settle immediately as prompt state moves
/// through non-empty suggestions, empty suggestions, close, and native file
/// browser materialization. Assertions use only keyboard input and rendered
/// rows; PTY/cache equality belongs to `tests/layout_geometry.rs`.
#[test]
fn prompt_row_transitions_render_without_waiting_for_resize() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use fresh::test_api::Action;

    let mut harness = EditorTestHarness::new(100, 30).unwrap();
    // Exercise the user's auto-hide configuration: no prompt row until a
    // prompt exists.
    harness.api_mut().dispatch(Action::TogglePromptLine);
    harness.render().unwrap();
    let bottom = harness.buffer().area.height - 1;
    assert!(harness.get_row_text(bottom).contains("Ln"));

    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.render().unwrap();
    harness.assert_screen_contains("Add Cursor Above");
    assert!(
        harness.get_row_text(bottom).contains("Ln"),
        "desktop Quick Open should preserve the persistent status row"
    );

    harness.type_text("zzzz-no-command-can-match-zzzz").unwrap();
    harness.render().unwrap();
    assert!(
        harness.get_row_text(bottom).contains("Ln"),
        "empty centered suggestions should leave status at the bottom"
    );

    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.render().unwrap();
    assert!(
        harness.get_row_text(bottom).contains("Ln"),
        "closing an auto-hide prompt should return status to the bottom row"
    );

    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Open file:"))
        .unwrap();
    harness.render().unwrap();
    assert!(harness.screen_to_string().contains("Open file:"));
    assert!(
        harness.get_row_text(bottom).contains("Ln"),
        "desktop file discovery must preserve the persistent status row"
    );
    assert!(
        !harness.get_row_text(bottom).contains("Open file:"),
        "desktop file discovery belongs in the centered picker, not the legacy bottom row"
    );
}

/// Open-file discovery is the same bounded modal family as Quick Open: it
/// never reallocates the workbench, remains reachable at the canonical grids,
/// and owns outside pointer input until Escape dismisses it.
#[test]
fn desktop_file_picker_is_centered_modal_at_canonical_sizes() {
    use crossterm::event::{KeyCode, KeyModifiers};

    for (width, height) in [(120, 35), (80, 24), (60, 16)] {
        let mut harness = EditorTestHarness::with_temp_project(width, height).unwrap();
        let marker = harness.project_dir().unwrap().join("picker-marker.rs");
        std::fs::write(&marker, "fn picker_marker() {}\n").unwrap();
        harness.render().unwrap();
        let before = harness.screen_to_string();

        harness
            .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
            .unwrap();
        harness
            .wait_until(|h| h.screen_to_string().contains("Open file:"))
            .unwrap();
        harness
            .wait_until(|h| h.screen_to_string().contains("picker-marker.rs"))
            .unwrap();
        harness.render().unwrap();

        let bottom = height - 1;
        assert!(harness.get_row_text(bottom).contains("Ln"));
        assert!(!harness.get_row_text(bottom).contains("Open file:"));
        assert!(harness.screen_to_string().contains("picker-marker.rs"));

        // The upper-left workbench cell is outside every centered card at the
        // canonical grids. A click there must not dismiss or reach the buffer.
        harness.mouse_click(0, 1).unwrap();
        assert!(harness.screen_to_string().contains("Open file:"));

        harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
        assert!(!harness.screen_to_string().contains("Open file:"));
        assert_eq!(
            harness.screen_to_string().lines().count(),
            before.lines().count(),
            "picker dismissal must restore the same physical grid at {width}x{height}"
        );
    }
}

/// A plugin command arriving after frame start waits for the next frame rather
/// than producing a hybrid of old workbench cells and new chrome rows. Prove
/// both structural directions: StartPrompt and CancelPrompt.
#[test]
fn test_mid_render_shell_commands_settle_at_frame_boundaries() {
    use fresh_core::api::{JsCallbackId, PluginCommand};
    use ratatui::layout::Rect;

    // Match the user-reported environment (200x50 tmux pane, default
    // auto-hide prompt line).
    let mut harness = EditorTestHarness::new(200, 50).unwrap();
    {
        let window = harness.editor_mut().active_window_mut();
        window.menu_bar_visible = false;
        window.prompt_line_visible = false;
    }

    // Set a status message so the bottom row's status-bar content is
    // distinguishable from the editor body. The marker word lets the
    // assertion below detect any leak unambiguously.
    harness
        .editor_mut()
        .set_status_message("Test status XYZZY-bleed-marker".to_string());
    harness.render().unwrap();

    // Sanity: with no prompt active and the prompt line auto-hidden,
    // the status bar lands on the bottom row.
    let height = harness.buffer().area.height;
    let bottom_baseline = harness.get_row_text(height - 1);
    assert!(
        bottom_baseline.contains("XYZZY-bleed-marker"),
        "Setup expected status bar on bottom row, got: {:?}",
        bottom_baseline,
    );

    // Release both commands only after the renderer's next (pre-layout)
    // command drain. SetSetting makes the menu visible and also synchronizes
    // bar visibility from config; StartPromptAsync supplies prompt content.
    {
        let mut plugin_manager = harness.editor_mut().plugin_manager_mut();
        plugin_manager.test_inject_command_after_next_drain(PluginCommand::SetSetting {
            plugin_name: "shell-layout-regression".to_string(),
            path: "editor.show_menu_bar".to_string(),
            value: serde_json::Value::Bool(true),
        });
        plugin_manager.test_inject_command_after_next_drain(PluginCommand::StartPromptAsync {
            label: "Base ref to compare against (default: master): ".to_string(),
            initial_value: "master".to_string(),
            callback_id: JsCallbackId(1),
        });
    }

    // This render exposes the deferred commands only after its frame-start
    // drain. It must remain entirely in the original shell state.
    harness.render().unwrap();
    let first = harness
        .editor()
        .shell_layout_for_tests()
        .expect("render publishes shell geometry");
    assert_eq!(first.frame, Rect::new(0, 0, 200, 50));
    assert_eq!(first.main, Rect::new(0, 0, 200, 49));
    assert_eq!(first.workbench, Rect::new(1, 0, 198, 48));
    assert_eq!(first.menu_bar, None);
    assert_eq!(first.prompt_line, None);
    assert_eq!(first.status_bar, Some(Rect::new(1, 49, 198, 1)));
    assert!(!harness
        .screen_to_string()
        .contains("Base ref to compare against"));
    assert!(harness
        .get_row_text(height - 1)
        .contains("XYZZY-bleed-marker"));

    // Next frame drains both commands before layout. Painted cells and cached
    // geometry must now agree on menu → workbench → command → status.
    harness.render().unwrap();
    let screen = harness.screen_to_string();
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("render publishes settled shell geometry");
    assert_eq!(shell.frame, Rect::new(0, 0, 200, 50));
    assert_eq!(shell.shell, shell.frame);
    assert_eq!(shell.main, Rect::new(0, 1, 200, 47));
    assert_eq!(shell.workbench, Rect::new(1, 1, 198, 46));

    let menu_area = shell.menu_bar.expect("menu row cached");
    let status_area = shell.status_bar.expect("status row cached");
    let prompt_area = shell.prompt_line.expect("prompt row cached");
    assert_eq!(menu_area, Rect::new(1, 0, 198, 1));
    assert_eq!(prompt_area, Rect::new(1, 48, 198, 1));
    assert_eq!(status_area, Rect::new(1, 49, 198, 1));
    assert_eq!(shell.search_options, None);

    assert!(
        harness.get_row_text(menu_area.y).contains("File"),
        "cached menu row must be the row actually painted\nFull screen:\n{screen}",
    );
    assert!(
        harness
            .get_row_text(status_area.y)
            .contains("XYZZY-bleed-marker"),
        "cached status row must be the row actually painted\nFull screen:\n{screen}",
    );

    assert!(
        harness
            .get_row_text(prompt_area.y)
            .contains("Base ref to compare against"),
        "Expected AsyncPrompt label after StartPromptAsync settled at frame start.\n\
         Command row: {:?}\nFull screen:\n{}",
        harness.get_row_text(prompt_area.y),
        screen,
    );
    assert_eq!(prompt_area.y, height - 2);
    assert_eq!(status_area.y, height - 1);
    assert!(
        harness
            .get_row_text(height - 1)
            .contains("XYZZY-bleed-marker"),
        "Persistent desktop status must remain on the bottom row.\nFull screen:\n{}",
        screen,
    );

    // Inverse transition: a late CancelPrompt also waits one complete frame.
    harness
        .editor_mut()
        .plugin_manager_mut()
        .test_inject_command_after_next_drain(PluginCommand::CancelPrompt);
    harness.render().unwrap();
    let waiting = harness
        .editor()
        .shell_layout_for_tests()
        .expect("waiting frame publishes geometry");
    assert_eq!(waiting, shell, "late cancel cannot alter the current frame");
    assert!(harness
        .screen_to_string()
        .contains("Base ref to compare against"));

    harness.render().unwrap();
    let closed = harness
        .editor()
        .shell_layout_for_tests()
        .expect("cancelled frame publishes geometry");
    assert_eq!(closed.menu_bar, Some(Rect::new(1, 0, 198, 1)));
    assert_eq!(closed.main, Rect::new(0, 1, 200, 48));
    assert_eq!(closed.workbench, Rect::new(1, 1, 198, 47));
    assert_eq!(closed.prompt_line, None);
    assert_eq!(closed.status_bar, Some(Rect::new(1, 49, 198, 1)));
    assert!(!harness
        .screen_to_string()
        .contains("Base ref to compare against"));
}

fn rendered_tab_position(
    harness: &EditorTestHarness,
    label: &str,
    peer_label: &str,
) -> Option<(u16, u16)> {
    harness
        .screen_to_string()
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            (line.contains(label) && line.contains(peer_label)).then(|| {
                let byte = line.find(label).unwrap();
                (line[..byte].chars().count() as u16, row as u16)
            })
        })
}

/// Quick Open owns the entire pointer channel, not merely the cells painted by
/// its card. Probe each major underlying chrome route outside the card.
#[test]
fn quick_open_swallows_outside_clicks_before_all_underlying_surfaces() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use fresh::config::Config;

    let mut config = Config::default();
    config.editor.animations = false;
    let temp_dir = tempfile::TempDir::new().unwrap();
    let project = temp_dir.path().join("project_root");
    std::fs::create_dir(&project).unwrap();
    let plugins = project.join("plugins");
    std::fs::create_dir(&plugins).unwrap();
    copy_plugin_lib(&plugins);
    copy_plugin(&plugins, "search_replace");
    let file = project.join("modal-proof.rs");
    let alternate = project.join("modal-alternate.rs");
    let sidebar_target = project.join("sidebar-target.rs");
    std::fs::write(
        &file,
        "EDITOR_HOME\nline two\nline three\nline four\nEDITOR_CLICK_TARGET\n",
    )
    .unwrap();
    std::fs::write(&alternate, "ALTERNATE_TAB_CONTENT\n").unwrap();
    std::fs::write(&sidebar_target, "SIDEBAR_TARGET_CONTENT\n").unwrap();
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 35, config, project).unwrap();
    harness.open_file(&file).unwrap();

    // Open the second document through Quick Open so both tab targets are
    // established through the same public route a user takes.
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness
        .send_key(KeyCode::Backspace, KeyModifiers::NONE)
        .unwrap();
    harness.type_text("modal-alternate.rs").unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("modal-alternate.rs"))
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("ALTERNATE_TAB_CONTENT"))
        .unwrap();

    // Return to the proof document by clicking its painted tab. The alternate
    // tab is now a visible target whose leaked click would swap the document.
    let proof_tab = rendered_tab_position(&harness, "modal-proof.rs", "modal-alternate.rs")
        .expect("both document tabs must be painted on one chrome row");
    harness.mouse_click(proof_tab.0, proof_tab.1).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("EDITOR_HOME"))
        .unwrap();

    // Build the remaining desktop regions through their public shortcuts.
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    harness
        .wait_for_file_explorer_item("sidebar-target.rs")
        .unwrap();
    let editor_home = harness
        .find_text_on_screen("EDITOR_HOME")
        .expect("proof document must be visible beside the Explorer");
    harness.mouse_click(editor_home.0, editor_home.1).unwrap();
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::ALT)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Search:"))
        .unwrap();

    // Give the editor focus and a visible line-1 cursor before recording the
    // scene. A leaked editor click below would instead move it to line 5.
    let editor_home = harness
        .find_text_on_screen("EDITOR_HOME")
        .expect("proof document must be visible above the panel");
    harness.mouse_click(editor_home.0, editor_home.1).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Ln 1,"))
        .unwrap();
    // Normalize the transient status through the same public cancel route the
    // final Escape will take, so the before/after frame comparison includes
    // the persistent status surface as well as the workbench.
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Search cancelled."))
        .unwrap();
    let before = harness.screen_to_string();

    // Every probe is derived from painted text. Each underlying route has a
    // visible consequence if modality breaks: moving the editor cursor,
    // opening the sidebar file, focusing the panel field, opening Workspace
    // Trust, or activating the inactive tab.
    let editor = harness
        .find_text_on_screen("EDITOR_CLICK_TARGET")
        .expect("editor click target must be painted");
    let sidebar = harness
        .find_text_on_screen("sidebar-target.rs")
        .expect("sidebar click target must be painted");
    let search = harness
        .find_text_on_screen("Search:")
        .expect("bottom-panel search field must be painted");
    let status = harness
        .find_text_on_screen("Trusted")
        .expect("workspace-trust status target must be painted");
    let inactive_tab = rendered_tab_position(&harness, "modal-alternate.rs", "modal-proof.rs")
        .expect("inactive alternate tab must remain painted");

    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("zzzz-modal-owner").unwrap();

    let probes = [
        ("editor", editor),
        ("sidebar", sidebar),
        ("panel", (search.0 + 8, search.1)),
        ("status", status),
        ("tab", inactive_tab),
    ];
    let mut query = String::from("zzzz-modal-owner");
    for (index, (surface, (col, row))) in probes.into_iter().enumerate() {
        harness.mouse_click(col, row).unwrap();
        let suffix = char::from(b'a' + index as u8);
        harness.type_text(&suffix.to_string()).unwrap();
        query.push(suffix);
        harness
            .wait_until(|h| h.screen_to_string().contains(&query))
            .unwrap_or_else(|_| panic!("{surface} click stole Quick Open keyboard ownership"));
    }

    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness
        .wait_until(|h| !h.screen_to_string().contains(&query))
        .unwrap();
    assert_eq!(
        harness.screen_to_string(),
        before,
        "Esc must restore the exact editor/sidebar/panel/status/tab scene after consumed clicks"
    );
}

/// Test that the prompt is rendered correctly
#[test]
fn test_prompt_rendering() {
    use crossterm::event::{KeyCode, KeyModifiers};
    let mut harness = EditorTestHarness::new(100, 24).unwrap();

    // Trigger the open file prompt with Ctrl+O
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Check that the prompt is visible in the status bar area (bottom line)
    let _screen = harness.screen_to_string();
    harness.assert_screen_contains("Open file:");

    let screen = harness.screen_to_string();
    let (title_y, title_x) = screen
        .lines()
        .enumerate()
        .find_map(|(y, line)| line.find("Open file:").map(|x| (y as u16, x as u16)))
        .expect("rendered Open file title");
    let title_cell = harness
        .get_cell_style(title_x, title_y)
        .expect("title cell style");
    assert_eq!(
        title_cell.bg,
        Some(harness.editor().theme().prompt_bg),
        "desktop picker title should use the active prompt background"
    );
}

/// Test prompt input handling (typing, backspace, cursor movement)
#[test]
fn test_prompt_input_handling() {
    use crossterm::event::{KeyCode, KeyModifiers};
    // Use harness with temp project so file paths are relative
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();

    // Trigger the open file prompt with Ctrl+O
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.assert_screen_contains("Open file:");

    // Type some text
    harness.type_text("test.txt").unwrap();
    harness.assert_screen_contains("test.txt");

    // Test backspace
    harness
        .send_key(KeyCode::Backspace, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();
    harness.assert_screen_contains("test.tx");
    harness.assert_screen_not_contains("test.txt");

    // Type more
    harness.type_text("t2").unwrap();
    harness.assert_screen_contains("test.txt2");

    // Test Home (move cursor to start)
    harness.send_key(KeyCode::Home, KeyModifiers::NONE).unwrap();

    // Type at the beginning
    harness.type_text("my_").unwrap();
    harness.assert_screen_contains("my_test.txt2");

    // Test End (move cursor to end)
    harness.send_key(KeyCode::End, KeyModifiers::NONE).unwrap();
    harness.type_text("!").unwrap();
    harness.assert_screen_contains("my_test.txt2!");
}

/// Test canceling the prompt with Escape
#[test]
fn test_prompt_cancel() {
    use crossterm::event::{KeyCode, KeyModifiers};
    // Use harness with temp project so file paths are relative
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();

    // Trigger the open file prompt
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.assert_screen_contains("Open file:");

    // Type some text (relative path)
    harness.type_text("test.txt").unwrap();
    harness.assert_screen_contains("test.txt");

    // Cancel with Escape
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.render().unwrap();

    // Prompt should be gone, and "cancelled" message should appear
    harness.assert_screen_not_contains("Open file:");
    harness.assert_screen_contains("cancelled");
}

/// Test the complete open file workflow
#[test]
fn test_open_file_workflow() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    use tempfile::TempDir;

    // Create a temporary directory and file
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test_prompt.txt");
    fs::write(&file_path, "Hello from prompt test!").unwrap();

    let mut harness = EditorTestHarness::new(100, 24).unwrap();

    // Trigger the open file prompt
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.assert_screen_contains("Open file:");

    // Type the file path
    let path_str = file_path.to_str().unwrap();
    harness.type_text(path_str).unwrap();

    // Confirm with Enter
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Check that the file was opened
    harness.assert_screen_not_contains("Open file:");

    // Check that the file content is displayed
    // Note: File content display may require additional renders after async file load
    harness.assert_screen_contains("Hello from prompt test!");

    // Check that the filename appears in the status bar
    harness.assert_screen_contains("test_prompt.txt");
}

/// Test opening a non-existent file creates an unsaved buffer
#[test]
fn test_open_nonexistent_file() {
    // Use harness with temp project so file paths are relative
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();
    let new_file_path = project_dir.join("new_file.txt");

    // Open non-existent file directly (via open_file, not file picker)
    harness.open_file(&new_file_path).unwrap();

    // Should NOT show an error - should open as unsaved buffer
    harness.assert_screen_not_contains("Error opening file");

    // Should show the filename in the tab/status bar
    harness.assert_screen_contains("new_file.txt");

    // Buffer should be empty
    assert_eq!(harness.get_buffer_content().unwrap(), "");

    // Should show "Opened" message
    harness.assert_screen_contains("Opened");
}

/// Test that opening a non-existent file allows editing and saving
#[test]
fn test_open_nonexistent_file_edit_and_save() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    // Use harness with temp project so file paths are relative
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();
    let new_file_path = project_dir.join("created_file.txt");

    // Verify file doesn't exist yet
    assert!(!new_file_path.exists());

    // Open non-existent file directly (via open_file, not file picker)
    harness.open_file(&new_file_path).unwrap();

    // Should open successfully
    harness.assert_screen_not_contains("Error");

    // Type some content
    harness.type_text("Hello, World!").unwrap();
    assert_eq!(harness.get_buffer_content().unwrap(), "Hello, World!");

    // Save the file with Ctrl+S
    harness
        .send_key(KeyCode::Char('s'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Should show "Saved" message
    harness.assert_screen_contains("Saved");

    // Verify file was created on disk with correct content
    assert!(new_file_path.exists());
    let saved_content = fs::read_to_string(&new_file_path).unwrap();
    assert_eq!(saved_content, "Hello, World!");
}

/// Test spawning CLI with non-existent file directly (via open_file)
#[test]
#[cfg_attr(windows, ignore)] // File content is corrupted with terminal output on Windows
fn test_spawn_with_nonexistent_file() {
    use std::fs;
    use tempfile::TempDir;

    // Create a temporary directory
    let temp_dir = TempDir::new().unwrap();
    let new_file_path = temp_dir.path().join("spawn_test.rs");

    // Verify file doesn't exist
    assert!(!new_file_path.exists());

    let mut harness = EditorTestHarness::new(100, 24).unwrap();

    // Open non-existent file directly (simulating CLI spawn)
    harness.open_file(&new_file_path).unwrap();

    // Should show the filename
    harness.assert_screen_contains("spawn_test.rs");

    // Buffer should be empty
    assert_eq!(harness.get_buffer_content().unwrap(), "");

    // Type content with trailing newline and save
    use crossterm::event::{KeyCode, KeyModifiers};
    harness.type_text("fn main() {}").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness
        .send_key(KeyCode::Char('s'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Verify file was created
    assert!(new_file_path.exists());
    let content = fs::read_to_string(&new_file_path).unwrap();
    assert_eq!(content, "fn main() {}\n");
}

/// Test creating a new file via the Open File dialog by typing a non-existent filename
#[test]
fn test_open_file_dialog_create_new_file() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    // Use harness with temp project
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Create an existing file for initial context
    let existing_file = project_dir.join("existing.txt");
    fs::write(&existing_file, "Existing content").unwrap();

    // Open the existing file first
    harness.open_file(&existing_file).unwrap();
    harness.assert_screen_contains("existing.txt");

    // Now use command palette to open a NEW file
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains(">command"))
        .unwrap();

    // Type to search for Open File command
    harness.type_text("Open File").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();

    // Wait for the Open File prompt
    harness.wait_for_screen_contains("Open file:").unwrap();

    // Type a filename that doesn't exist (has extension so it's treated as a filename)
    harness.type_text("brandnew.txt").unwrap();

    // Confirm with Enter
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Should show "New file" message
    harness.assert_screen_contains("New file");

    // Should show the new filename in the tab
    harness.assert_screen_contains("brandnew.txt");

    // Buffer should be empty (new unsaved buffer)
    assert_eq!(harness.get_buffer_content().unwrap(), "");
}

/// Test Save As functionality
#[test]
fn test_save_as_functionality() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;
    use tempfile::TempDir;

    // Create a temporary directory and original file
    let temp_dir = TempDir::new().unwrap();
    let original_path = temp_dir.path().join("original.txt");
    fs::write(&original_path, "Original content").unwrap();

    let mut harness = EditorTestHarness::new(100, 24).unwrap();

    // Open the original file
    harness.open_file(&original_path).unwrap();
    harness.assert_screen_contains("original.txt");
    assert_eq!(harness.get_buffer_content().unwrap(), "Original content");

    // Trigger command palette with Ctrl+P
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Type to search for Save As command
    harness.type_text("Save File As").unwrap();

    // Confirm with Enter
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait for the Save As prompt to appear
    harness.wait_for_screen_contains("Save as:").unwrap();

    // Clear the current filename and type new name
    // First select all with Ctrl+A
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::CONTROL)
        .unwrap();

    // Type new filename (relative path)
    let new_file_path = temp_dir.path().join("saved_as.txt");
    let new_path_str = new_file_path.to_str().unwrap();
    harness.type_text(new_path_str).unwrap();

    // Confirm with Enter
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Note: "Saved as:" status message may be overwritten by auto-revert status
    // We verify the save succeeded by checking the file exists and has correct content below

    // Verify new file was created with correct content
    assert!(new_file_path.exists());
    let new_content = fs::read_to_string(&new_file_path).unwrap();
    assert_eq!(new_content, "Original content");

    // Original file should still exist
    assert!(original_path.exists());

    // Buffer should now show the new filename
    harness.assert_screen_contains("saved_as.txt");
}

/// Test Save As with tilde path expansion (~/path expands to home directory)
#[test]
fn test_save_as_tilde_expansion() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;
    use tempfile::TempDir;

    // Create a temp dir to use as a fake "home/subdir"
    let temp_dir = TempDir::new().unwrap();
    let target_dir = temp_dir.path().join("subdir");
    fs::create_dir_all(&target_dir).unwrap();

    // Create a test file
    let original_path = temp_dir.path().join("original.txt");
    fs::write(&original_path, "Test content").unwrap();

    let mut harness = EditorTestHarness::new(100, 24).unwrap();

    // Open the original file
    harness.open_file(&original_path).unwrap();
    harness.assert_buffer_content("Test content");

    // Trigger command palette with Ctrl+P
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains(">command"))
        .unwrap();

    // Type to search for Save As command
    harness.type_text("Save File As").unwrap();

    // Confirm with Enter
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();

    // Wait for the Save As prompt to appear
    harness.wait_for_screen_contains("Save as:").unwrap();

    // Clear the current filename
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::CONTROL)
        .unwrap();

    // Type a tilde path - save to home directory
    // We use ~/fresh_test_tilde_<random>.txt to test tilde expansion
    let random_suffix: u32 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    let tilde_filename = format!("~/fresh_test_tilde_{}.txt", random_suffix);
    harness.type_text(&tilde_filename).unwrap();

    // Confirm with Enter
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // The file should be saved to the home directory, not as a literal "~"
    if let Some(home) = dirs::home_dir() {
        let expected_path = home.join(format!("fresh_test_tilde_{}.txt", random_suffix));

        // Give it a moment to save
        std::thread::sleep(std::time::Duration::from_millis(100));

        // The file should exist in home directory
        assert!(
            expected_path.exists(),
            "File should be saved to home directory at {:?}, not as literal ~/...",
            expected_path
        );

        // Clean up
        let _ = fs::remove_file(&expected_path);
    }
}

/// Test Save As with relative path
#[test]
#[ignore] // Flaky test - ignore for now
fn test_save_as_relative_path() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    let _ = tracing_subscriber::fmt()
        .with_env_filter("fresh=debug")
        .try_init();

    eprintln!("[TEST] Starting test_save_as_relative_path");

    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();
    eprintln!("[TEST] Project dir: {:?}", project_dir);

    // Create and open original file
    let original_path = project_dir.join("original.txt");
    fs::write(&original_path, "Test content").unwrap();
    eprintln!("[TEST] Opening file: {:?}", original_path);
    harness.open_file(&original_path).unwrap();

    eprintln!("[TEST] Opening command palette");
    // Trigger command palette
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    eprintln!("[TEST] Typing 'Save File As'");
    harness.type_text("Save File As").unwrap();

    eprintln!("[TEST] Waiting for 'Save File As' to appear in palette");
    // Wait for command to appear in palette before executing
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            let found = screen.contains("Save File As");
            if !found {
                eprintln!(
                    "[TEST] Still waiting for 'Save File As' in palette. Screen:\n{}",
                    screen
                );
            }
            found
        })
        .unwrap();

    eprintln!("[TEST] Pressing Enter to execute command");
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    eprintln!("[TEST] Waiting for 'Save as:' prompt");
    // Wait for the Save As prompt to appear
    harness.wait_for_screen_contains("Save as:").unwrap();

    eprintln!("[TEST] Clearing and typing relative path");
    // Clear the prompt field by selecting all and typing new text
    // Send Ctrl+A to select all
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::CONTROL)
        .unwrap();

    // Wait for Ctrl+A to take effect (semantic waiting)
    // The prompt should process the selection before we type
    harness.process_async_and_render().unwrap();

    harness.type_text("relative_save.txt").unwrap();

    eprintln!("[TEST] Pressing Enter to confirm save");
    // Confirm
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();

    // Should save to working directory
    let expected_path = project_dir.join("relative_save.txt");
    eprintln!(
        "[TEST] Waiting for file to be created at: {:?}",
        expected_path
    );

    // Wait for file to be created AND readable
    // Check both existence and readability to handle filesystem caching issues
    harness
        .wait_until(|_| {
            let exists = expected_path.exists();
            let readable = exists && fs::read_to_string(&expected_path).is_ok();
            if !readable {
                eprintln!("[TEST] File not yet created/readable. Exists: {}", exists);
            }
            readable
        })
        .unwrap_or_else(|_| panic!("File should be created at {:?}", expected_path));

    eprintln!("[TEST] File created successfully, verifying content");
    let content = fs::read_to_string(&expected_path).unwrap();
    assert_eq!(content, "Test content");
    eprintln!("[TEST] Test completed successfully");
}

/// Test Save As prompts to create parent directories if needed
#[test]
fn test_save_as_nested_path() {
    use crossterm::event::{KeyCode, KeyModifiers};

    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Start with new buffer
    harness.new_buffer().unwrap();

    // Type some content
    harness.type_text("Nested file content").unwrap();

    // Trigger Save As via command palette
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.type_text("Save File As").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait for the Save As prompt to appear
    harness.wait_for_screen_contains("Save as:").unwrap();

    // Type nested relative path (parent dir doesn't exist yet)
    let nested_path = project_dir.join("subdir").join("nested.txt");
    harness.type_text("subdir/nested.txt").unwrap();

    // Confirm
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Should prompt to create the missing directory
    // (check for "does not exist" which appears in the prompt text;
    // use a wide terminal to avoid truncation of long macOS temp paths)
    harness.assert_screen_contains("does not exist");

    // Confirm directory creation
    harness.type_text("c").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // File should be saved successfully
    harness.wait_for_screen_contains("Saved").unwrap();
    assert!(nested_path.exists(), "Nested file should be created");
    assert_eq!(
        std::fs::read_to_string(&nested_path).unwrap(),
        "Nested file content"
    );
}

/// Test Save As prompts for confirmation when overwriting an existing file
#[test]
fn test_save_as_overwrite_confirmation() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    // Use with_temp_project to get a working directory with short relative paths
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Create two files in the project directory
    let original_path = project_dir.join("original.txt");
    let existing_path = project_dir.join("existing.txt");
    fs::write(&original_path, "Original content").unwrap();
    fs::write(&existing_path, "Existing content").unwrap();

    // Open the original file
    harness.open_file(&original_path).unwrap();
    harness.assert_screen_contains("original.txt");

    // Trigger Save As via command palette
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.type_text("Save File As").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait for the Save As prompt to appear
    harness.wait_for_screen_contains("Save as:").unwrap();

    // Clear and type just the relative filename (existing.txt)
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::CONTROL)
        .unwrap();
    harness.type_text("existing.txt").unwrap();

    // Confirm with Enter - should show overwrite confirmation
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Should show the overwrite confirmation prompt
    harness
        .wait_for_screen_contains("exists. (o)verwrite, (C)ancel?")
        .unwrap();

    // Cancel the operation
    harness.type_text("c").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Verify cancellation message
    harness.wait_for_screen_contains("Save cancelled").unwrap();

    // Verify the existing file was NOT overwritten
    let existing_content = fs::read_to_string(&existing_path).unwrap();
    assert_eq!(existing_content, "Existing content");

    // Buffer should still show original filename
    harness.assert_screen_contains("original.txt");
}

/// Test Save As overwrites file when user confirms
#[test]
fn test_save_as_overwrite_confirmed() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    // Use with_temp_project to get a working directory with short relative paths
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Create two files in the project directory
    let original_path = project_dir.join("original.txt");
    let existing_path = project_dir.join("existing.txt");
    fs::write(&original_path, "Original content").unwrap();
    fs::write(&existing_path, "Existing content").unwrap();

    // Open the original file
    harness.open_file(&original_path).unwrap();
    harness.assert_screen_contains("original.txt");

    // Trigger Save As via command palette
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.type_text("Save File As").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait for the Save As prompt to appear
    harness.wait_for_screen_contains("Save as:").unwrap();

    // Clear and type just the relative filename (existing.txt)
    harness
        .send_key(KeyCode::Char('a'), KeyModifiers::CONTROL)
        .unwrap();
    harness.type_text("existing.txt").unwrap();

    // Confirm with Enter - should show overwrite confirmation
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Should show the overwrite confirmation prompt
    harness
        .wait_for_screen_contains("exists. (o)verwrite, (C)ancel?")
        .unwrap();

    // Confirm overwrite with 'o'
    harness.type_text("o").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Verify file was saved
    harness.wait_for_screen_contains("Saved as:").unwrap();

    // Verify the existing file WAS overwritten with original content
    let existing_content = fs::read_to_string(&existing_path).unwrap();
    assert_eq!(existing_content, "Original content");

    // Buffer should now show the new filename
    harness.assert_screen_contains("existing.txt");
}

/// Test Save As to same file does NOT prompt for confirmation
#[test]
fn test_save_as_same_file_no_confirmation() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    // Use with_temp_project to get a working directory with short relative paths
    let mut harness = EditorTestHarness::with_temp_project(100, 24).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Create a file in the project directory
    let file_path = project_dir.join("test.txt");
    fs::write(&file_path, "Test content").unwrap();

    // Open the file
    harness.open_file(&file_path).unwrap();
    harness.assert_screen_contains("test.txt");

    // Trigger Save As via command palette
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.type_text("Save File As").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Wait for the Save As prompt to appear with current filename
    harness.wait_for_screen_contains("Save as:").unwrap();
    harness.assert_screen_contains("test.txt");

    // Just press Enter to save to the same file
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Should save directly without confirmation (same file)
    harness.wait_for_screen_contains("Saved as:").unwrap();

    // Should NOT have shown confirmation prompt
    let screen = harness.screen_to_string();
    assert!(
        !screen.contains("overwrite"),
        "Should not prompt for confirmation when saving to the same file"
    );
}

/// Test that long paths are truncated in the Open File prompt
///
/// When the path + input would exceed 90% of the prompt width, the path should be
/// truncated to show: /first/[...]/last/components/
#[test]
#[cfg_attr(windows, ignore)] // Path truncation format differs on Windows
fn test_open_file_prompt_truncates_long_paths() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;

    // Create a deeply nested directory structure to get a long path
    let temp_dir = tempfile::TempDir::new().unwrap();
    let mut nested_path = temp_dir.path().to_path_buf();

    // Create a path that's definitely longer than 80 chars
    // e.g., /tmp/.../very/deeply/nested/directory/structure/here
    for name in &[
        "very_long_directory_name",
        "another_long_name",
        "deeply",
        "nested",
        "path",
        "structure",
    ] {
        nested_path = nested_path.join(name);
    }
    fs::create_dir_all(&nested_path).unwrap();

    // Create a test file in the nested directory
    fs::write(nested_path.join("test.txt"), "test content").unwrap();

    // Create harness with the deeply nested working directory
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(80, 24, Default::default(), nested_path)
            .unwrap();

    // Trigger Open File with Ctrl+O
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // The prompt should show "Open:" and the truncated path
    harness.assert_screen_contains("Open file:");

    // The path should be truncated with "[...]" indicator
    // Since the path is very long, it should show something like:
    // Open: /tmp/[...]/path/structure/
    let screen = harness.screen_to_string();

    // Verify the path is truncated (contains [...])
    assert!(
        screen.contains("[...]"),
        "Long path should be truncated with [...]. Screen:\n{}",
        screen
    );

    // The test.txt file should still be visible in the file browser.
    // The directory listing is populated asynchronously (see
    // "Loading..." placeholder) so wait for it indefinitely rather
    // than relying on a fixed sleep — per CONTRIBUTING.md
    // "No timeouts or time-sensitive tests".
    harness.wait_for_screen_contains("test.txt").unwrap();
}

/// Test that Open File prompt shows completions popup immediately when opened (issue #193)
///
/// BUG: The suggestions dropdown/popup doesn't appear until the user types a few characters.
/// Users expect to see file completions immediately when the Open File prompt appears.
#[test]
fn test_open_file_prompt_shows_completions_immediately() {
    use crossterm::event::{KeyCode, KeyModifiers};
    use std::fs;
    use std::time::Duration;

    // Create a temp directory with test files directly in root
    let temp_dir = tempfile::TempDir::new().unwrap();
    let project_root = temp_dir.path().to_path_buf();

    // Create test files in root (these names won't appear elsewhere on screen)
    fs::write(project_root.join("alpha.txt"), "alpha content").unwrap();
    fs::write(project_root.join("beta.txt"), "beta content").unwrap();
    fs::write(project_root.join("gamma.txt"), "gamma content").unwrap();

    // Copy the real path_complete.ts plugin to the temp directory
    let real_plugins_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("plugins");
    let temp_plugins_dir = project_root.join("plugins");
    fs::create_dir(&temp_plugins_dir).unwrap();

    // Copy path_complete.ts
    fs::copy(
        real_plugins_dir.join("path_complete.ts"),
        temp_plugins_dir.join("path_complete.ts"),
    )
    .unwrap();

    // Copy the lib/ directory that path_complete.ts might depend on
    let real_lib_dir = real_plugins_dir.join("lib");
    if real_lib_dir.exists() {
        let temp_lib_dir = temp_plugins_dir.join("lib");
        fs::create_dir(&temp_lib_dir).unwrap();
        for entry in fs::read_dir(&real_lib_dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_file() {
                fs::copy(&path, temp_lib_dir.join(path.file_name().unwrap())).unwrap();
            }
        }
    }

    // Create harness with temp directory
    let mut harness = EditorTestHarness::with_config_and_working_dir(
        80,
        24,
        Default::default(),
        project_root.clone(),
    )
    .unwrap();

    // Let plugins load
    harness.render().unwrap();
    for _ in 0..10 {
        let _ = harness.editor_mut().process_async_messages();
        harness.sleep(Duration::from_millis(20));
    }
    harness.render().unwrap();

    // Trigger Open File with Ctrl+O (no file opened first, so prompt starts empty)
    harness
        .send_key(KeyCode::Char('o'), KeyModifiers::CONTROL)
        .unwrap();

    harness.assert_screen_contains("Open file:");

    // ISSUE #193: File completions should appear IMMEDIATELY when the prompt opens
    // The prompt starts empty, so we should see files from cwd right away.
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            // Should see test files in completions (these only appear in suggestions)
            screen.contains("alpha.txt")
                || screen.contains("beta.txt")
                || screen.contains("gamma.txt")
        })
        .expect("Completions should appear immediately when Open File prompt opens");

    let screen = harness.screen_to_string();
    println!("Screen after opening prompt:\n{}", screen);
}

use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::Config;
use fresh::test_api::Action;
use std::fs;
use std::process::Command;

fn git(project: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(project)
        .output()
        .expect("git must be available for Changes E2E");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn repository_harness() -> EditorTestHarness {
    let mut config = Config::default();
    config.editor.animations = false;
    let mut harness = EditorTestHarness::with_temp_project_and_config(120, 35, config).unwrap();
    let project = harness.project_dir().unwrap().to_path_buf();
    git(&project, &["init", "-q"]);
    git(&project, &["config", "user.email", "fresh@example.test"]);
    git(&project, &["config", "user.name", "Fresh Test"]);
    fs::write(project.join("staged.txt"), "staged base\n").unwrap();
    fs::write(project.join("unstaged.txt"), "unstaged base\n").unwrap();
    git(&project, &["add", "--", "staged.txt", "unstaged.txt"]);
    git(&project, &["commit", "-qm", "base"]);
    fs::write(project.join("staged.txt"), "staged current\n").unwrap();
    git(&project, &["add", "--", "staged.txt"]);
    fs::write(project.join("unstaged.txt"), "unstaged current\n").unwrap();
    fs::write(project.join("新規.rs"), "unicode untracked\n").unwrap();
    harness.open_file(&project.join("staged.txt")).unwrap();
    harness
}

#[test]
fn changes_mode_keyboard_open_refresh_and_safe_stage_unstage_are_rendered() {
    let mut harness = repository_harness();
    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Staged (1)")
                && screen.contains("Changes (1)")
                && screen.contains("Untracked (1)")
        })
        .unwrap();

    // Arrow selection previews into the existing editor target while the
    // sidebar remains focused.
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness
        .wait_for_screen_contains("unstaged current")
        .unwrap();
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness
        .wait_for_screen_contains("unicode untracked")
        .unwrap();

    // Ctrl+Space is the only index mutation: untracked → staged, then staged
    // → untracked. Both transitions are asserted through the rendered groups.
    harness
        .send_key(KeyCode::Char(' '), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Staged (2)") && !screen.contains("Untracked (1)")
        })
        .unwrap();
    harness
        .send_key(KeyCode::Char(' '), KeyModifiers::CONTROL)
        .unwrap();
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Staged (1)") && screen.contains("Untracked (1)")
        })
        .unwrap();

    // Enter promotes the preview and returns focus to the ordinary editor.
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.type_text("// promoted\n").unwrap();
    harness.assert_screen_contains("promoted");
}

#[test]
fn changes_header_and_file_rows_use_real_mouse_geometry() {
    let mut harness = repository_harness();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    harness.wait_for_screen_contains("Changes").unwrap();

    let screen = harness.screen_to_string();
    let (header_row, header_col) = screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| line.find("Changes").map(|col| (row as u16, col as u16 + 2)))
        .expect("real Changes mode header");
    harness.mouse_click(header_col, header_row).unwrap();
    harness.wait_for_screen_contains("Staged (1)").unwrap();

    let screen = harness.screen_to_string();
    let (file_row, file_col) = screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            line.find("unstaged.txt")
                .map(|col| (row as u16, col as u16 + 3))
        })
        .expect("rendered unstaged file row");
    harness.mouse_click(file_col, file_row).unwrap();
    harness
        .wait_for_screen_contains("unstaged current")
        .unwrap();
}

#[test]
fn changes_mode_explains_non_repository_state() {
    let mut harness = EditorTestHarness::with_temp_project(80, 24).unwrap();
    harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
    harness
        .wait_for_screen_contains("Not a Git repository")
        .unwrap();
    harness.assert_screen_not_contains("Commit");
    harness.assert_screen_not_contains("Discard");
}

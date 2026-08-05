//! E2E tests for the first-class "File History" command.
//!
//! The command scopes the magit-style log to the focused buffer's file
//! (`git log -- <file>`), as opposed to the full-repository "Git Log"
//! command. The test asserts on rendered output only: the focused file's
//! commits appear, and a commit that touches a *different* file does not.

use crate::common::git_test_helper::{DirGuard, GitTestRepo};
use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::Config;

/// Opening the command on a focused file shows only that file's history.
// TODO: git command output differs on Windows; the other git_log tests skip it too.
#[test]
#[cfg_attr(target_os = "windows", ignore)]
fn git_log_current_file_filters_to_focused_file() {
    let repo = GitTestRepo::new();

    // Two files, each with its own commit, so a file-scoped log can be told
    // apart from the full-repo log: alpha's history must not contain beta's
    // commit. A second alpha commit gives the scoped log two entries.
    repo.create_file("alpha.txt", "alpha one\n");
    repo.git_add(&["alpha.txt"]);
    repo.git_commit("Add alpha file");

    repo.create_file("beta.txt", "beta one\n");
    repo.git_add(&["beta.txt"]);
    repo.git_commit("Add beta file");

    repo.create_file("alpha.txt", "alpha one\nalpha two\n");
    repo.git_add(&["alpha.txt"]);
    repo.git_commit("Update alpha file");

    repo.setup_git_log_plugin();

    let original_dir = repo.change_to_repo_dir();
    let _guard = DirGuard::new(original_dir);

    let mut harness = EditorTestHarness::with_config_and_working_dir(
        120,
        40,
        Config::default(),
        repo.path.clone(),
    )
    .unwrap();

    harness.open_file(&repo.path.join("alpha.txt")).unwrap();
    harness
        .wait_until(|h| h.get_buffer_content().unwrap().contains("alpha"))
        .unwrap();

    // Invoke the new command from the command palette. The command is gated
    // on a buffer being focused, which it is (alpha.txt is open).
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("File History").unwrap();
    harness.wait_for_screen_contains("File History").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();

    // The scoped log lists alpha's two commits.
    harness
        .wait_until(|h| {
            let s = h.screen_to_string();
            s.contains("Update alpha file") && s.contains("Add alpha file")
        })
        .unwrap();

    let screen = harness.screen_to_string();
    println!("Git log (current file) screen:\n{screen}");

    // The defining property of a file-scoped log: a commit that does not
    // touch alpha.txt must be excluded.
    assert!(
        !screen.contains("Add beta file"),
        "File-scoped log must exclude commits that don't touch alpha.txt.\nScreen:\n{screen}"
    );
    // The tab title carries the file's basename.
    assert!(
        screen.contains("alpha.txt"),
        "The log tab should reference the scoped file name.\nScreen:\n{screen}"
    );
}

/// File History follows a path backward through a rename instead of silently
/// presenting only the commits made under its newest name.
#[test]
#[cfg_attr(target_os = "windows", ignore)]
fn file_history_follows_renames() {
    let repo = GitTestRepo::new();
    repo.create_file("old-name.txt", "first name\n");
    repo.git_add(&["old-name.txt"]);
    repo.git_commit("Create original name");

    std::fs::rename(
        repo.path.join("old-name.txt"),
        repo.path.join("new-name.txt"),
    )
    .unwrap();
    repo.git_add_all();
    repo.git_commit("Rename the file");
    repo.create_file("new-name.txt", "first name\nafter rename\n");
    repo.git_add(&["new-name.txt"]);
    repo.git_commit("Edit after rename");
    repo.setup_git_log_plugin();

    let original_dir = repo.change_to_repo_dir();
    let _guard = DirGuard::new(original_dir);
    let mut harness = EditorTestHarness::with_config_and_working_dir(
        88,
        24,
        Config::default(),
        repo.path.clone(),
    )
    .unwrap();

    harness.open_file(&repo.path.join("new-name.txt")).unwrap();
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("File History").unwrap();
    harness.wait_for_screen_contains("File History").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("Create original name"))
        .unwrap();

    let screen = harness.screen_to_string();
    assert!(
        screen.contains("File History: new-name.txt"),
        "file scope should be explicit in the tab title:\n{screen}"
    );
    assert!(screen.contains("Edit after rename"));
    assert!(screen.contains("Rename the file"));
}

#[test]
#[cfg_attr(target_os = "windows", ignore)]
fn file_history_keeps_an_empty_inspection_view_for_untracked_files() {
    let repo = GitTestRepo::new();
    repo.create_file("tracked.txt", "tracked\n");
    repo.git_add(&["tracked.txt"]);
    repo.git_commit("Seed repository");
    repo.create_file("untracked.txt", "not committed\n");
    repo.setup_git_log_plugin();

    let original_dir = repo.change_to_repo_dir();
    let _guard = DirGuard::new(original_dir);
    let mut harness = EditorTestHarness::with_config_and_working_dir(
        80,
        22,
        Config::default(),
        repo.path.clone(),
    )
    .unwrap();
    harness.open_file(&repo.path.join("untracked.txt")).unwrap();
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("File History").unwrap();
    harness.wait_for_screen_contains("File History").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.wait_for_screen_contains("(no commits)").unwrap();

    let screen = harness.screen_to_string();
    assert!(screen.contains("File History: untracked.txt"));
    assert!(
        screen.contains("(no commits)"),
        "empty history should remain an inspectable view:\n{screen}"
    );
}

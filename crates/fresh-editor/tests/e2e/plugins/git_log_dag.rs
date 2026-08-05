//! Visual behavior for the repository-history topology view.

use crate::common::git_test_helper::{git_command, DirGuard, GitTestRepo};
use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::Config;

fn run_git(repo: &GitTestRepo, args: &[&str]) {
    let output = git_command(&repo.path)
        .args(args)
        .output()
        .expect("run git fixture command");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn open_git_log(harness: &mut EditorTestHarness) {
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("Git Log").unwrap();
    harness.wait_for_screen_contains("Git Log").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
}

/// Git itself owns lane placement; Fresh turns that topology into a restrained
/// Unicode graph and keeps decorations adjacent to their commit.
#[test]
#[cfg_attr(target_os = "windows", ignore)]
fn git_log_renders_merge_topology_and_refs_at_constrained_width() {
    let repo = GitTestRepo::new();
    repo.create_file("base.txt", "base\n");
    repo.git_add(&["base.txt"]);
    repo.git_commit("Base commit");

    run_git(&repo, &["checkout", "-b", "feature"]);
    repo.create_file("feature.txt", "feature\n");
    repo.git_add(&["feature.txt"]);
    repo.git_commit("Feature commit");
    run_git(
        &repo,
        &["update-ref", "refs/remotes/origin/feature", "feature"],
    );

    run_git(&repo, &["checkout", "master"]);
    repo.create_file("main.txt", "main\n");
    repo.git_add(&["main.txt"]);
    repo.git_commit("Main commit");
    run_git(
        &repo,
        &["merge", "--no-ff", "feature", "-m", "Merge feature"],
    );
    run_git(&repo, &["tag", "v1.0"]);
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

    open_git_log(&mut harness);
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Merge feature") && screen.contains("Feature commit")
        })
        .unwrap();

    let screen = harness.screen_to_string();
    assert!(
        screen.contains('●'),
        "commit nodes should be visible:\n{screen}"
    );
    assert!(
        screen.contains('╲') || screen.contains('╱'),
        "merge lanes should be visible:\n{screen}"
    );
    assert!(
        screen.contains('│'),
        "continuing lanes should be visible:\n{screen}"
    );
    assert!(
        screen.contains("v1.0"),
        "tag decoration should be visible:\n{screen}"
    );
    assert!(
        screen.contains("origin/feature"),
        "remote ref decoration should be visible:\n{screen}"
    );

    // A connector-only row must not trap keyboard navigation: one Down moves
    // from the merge commit to the next logical commit.
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("feature.txt"))
        .unwrap();
}

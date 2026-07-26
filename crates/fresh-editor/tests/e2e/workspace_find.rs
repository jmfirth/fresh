use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use fresh::config::{Config, ExplorerWidth, FileExplorerSide};
use fresh::test_api::Action;
use std::fs;
use std::process::Command;

fn git(project: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(project)
        .output()
        .expect("git must be available for Find E2E");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn find_harness(width: u16, side: FileExplorerSide) -> EditorTestHarness {
    let mut config = Config::default();
    config.editor.animations = false;
    config.editor.double_click_time_ms = 1000;
    config.file_explorer.side = side;
    let project = tempfile::tempdir().unwrap().keep();
    git(&project, &["init", "-q"]);
    git(&project, &["config", "user.email", "find@example.test"]);
    git(&project, &["config", "user.name", "Find Test"]);
    fs::write(
        project.join("needle.txt"),
        "ordinary line\npersistent-sidebar-needle\nlast line\n",
    )
    .unwrap();
    fs::write(project.join("other.txt"), "nothing here\n").unwrap();
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "base"]);
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(width, 35, config, project.clone()).unwrap();
    harness.open_file(&project.join("other.txt")).unwrap();
    harness
}

#[test]
fn find_query_results_survive_mode_switch_and_enter_opens_exact_match() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.assert_screen_contains("Type to search");
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt:2:1").unwrap();

    let geometry = harness.workspace_sidebar_geometry().unwrap();
    harness
        .mouse_click(geometry[3].x + 1, geometry[3].y)
        .unwrap();
    harness.wait_for_screen_contains("other.txt").unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    harness
        .mouse_click(geometry[5].x + 1, geometry[5].y)
        .unwrap();
    harness.wait_for_screen_contains("needle.txt:2:1").unwrap();
    harness.assert_screen_contains("persistent-sidebar-needle");

    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.wait_for_screen_contains("ordinary line").unwrap();
    harness.assert_screen_contains("Ln 2, Col 1");

    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.type_text("definitely-not-present").unwrap();
    harness.wait_for_screen_contains("No results").unwrap();

    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
    harness.type_text("ordinary line").unwrap();
    harness.wait_for_screen_contains("needle.txt:1:1").unwrap();
}

#[test]
fn find_mouse_activation_and_right_constrained_header_use_cached_geometry() {
    let mut config = Config::default();
    config.editor.animations = false;
    config.file_explorer.side = FileExplorerSide::Right;
    config.file_explorer.width = ExplorerWidth::Columns(14);
    let mut harness = EditorTestHarness::with_temp_project_and_config(80, 35, config).unwrap();
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_file_explorer().unwrap();
    let geometry = harness.workspace_sidebar_geometry().unwrap();
    assert_eq!(geometry[5].x, geometry[3].right());
    assert!(geometry[5].width >= geometry[3].width);
    harness.mouse_click(geometry[5].x, geometry[5].y).unwrap();
    harness.wait_for_screen_contains("Type to sea").unwrap();
    harness.assert_screen_contains("Find");
}

#[test]
fn find_result_double_click_activates_the_match_in_editor() {
    let mut harness = find_harness(120, FileExplorerSide::Left);
    harness.api_mut().dispatch(Action::ShowWorkspaceFind);
    harness.render().unwrap();
    harness.type_text("persistent-sidebar-needle").unwrap();
    harness.wait_for_screen_contains("needle.txt:2:1").unwrap();
    let content = harness.workspace_sidebar_geometry().unwrap()[2];
    let row = content.y + 1;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        harness
            .send_mouse(MouseEvent {
                kind,
                column: content.x + 2,
                row,
                modifiers: KeyModifiers::NONE,
            })
            .unwrap();
    }
    harness.render().unwrap();
    harness.wait_for_screen_contains("ordinary line").unwrap();
    harness.assert_screen_contains("Ln 2, Col 1");
}

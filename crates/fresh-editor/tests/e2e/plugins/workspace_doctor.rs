//! Rendered-output coverage for the authority-aware Workspace Doctor.

use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::Config;
use fresh::services::authority::{
    Authority, AuthorityPayload, FilesystemSpec, SpawnerSpec, TerminalWrapperSpec,
};
use fresh::services::env_provider::EnvProvider;
use fresh::services::workspace_trust::WorkspaceTrust;
use fresh::types::{LspLanguageConfig, LspServerConfig};
use std::sync::Arc;

fn open_doctor(harness: &mut EditorTestHarness) {
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.wait_for_prompt().unwrap();
    harness.type_text("Workspace Doctor").unwrap();
    harness
        .wait_for_screen_contains("Workspace Doctor")
        .unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
}

#[test]
fn workspace_doctor_renders_available_and_missing_active_language_tools() {
    let mut config = Config::default();
    config.lsp.clear();
    config.universal_lsp.clear();
    config.languages.get_mut("rust").unwrap().formatter = None;
    config.lsp.insert(
        "rust".to_string(),
        LspLanguageConfig::Multi(vec![
            LspServerConfig {
                command: "sh".to_string(),
                name: Some("Known shell".to_string()),
                enabled: true,
                auto_start: false,
                ..LspServerConfig::default()
            },
            LspServerConfig {
                command: "fresh-doctor-definitely-missing".to_string(),
                name: Some("Missing test server".to_string()),
                enabled: true,
                auto_start: false,
                ..LspServerConfig::default()
            },
        ]),
    );

    let mut harness = EditorTestHarness::with_temp_project_and_config(100, 32, config).unwrap();
    let file = harness.project_dir().unwrap().join("doctor.rs");
    std::fs::write(&file, "fn main() {}\n").unwrap();
    harness.open_file(&file).unwrap();
    harness.wait_for_screen_contains("fn main").unwrap();

    open_doctor(&mut harness);
    harness
        .wait_for_screen_contains("Missing test server")
        .unwrap();

    let screen = harness.screen_to_string();
    assert!(screen.contains("Authority  Local"), "{screen}");
    assert!(screen.contains("Active language  rust"), "{screen}");
    assert!(
        screen.contains("Known shell  available in Local"),
        "{screen}"
    );
    assert!(
        screen.contains("Missing test server  not found in Local"),
        "{screen}"
    );
    assert!(
        screen.contains("Action needed  1 configured tool missing"),
        "{screen}"
    );
}

#[test]
fn workspace_doctor_remains_legible_at_constrained_width() {
    let mut config = Config::default();
    config.lsp.clear();
    config.universal_lsp.clear();
    config.languages.get_mut("rust").unwrap().formatter = None;
    config.lsp.insert(
        "rust".to_string(),
        LspLanguageConfig::Multi(vec![LspServerConfig {
            command: "fresh-doctor-missing-constrained".to_string(),
            enabled: true,
            auto_start: false,
            ..LspServerConfig::default()
        }]),
    );

    let mut harness = EditorTestHarness::with_temp_project_and_config(60, 18, config).unwrap();
    let file = harness.project_dir().unwrap().join("narrow.rs");
    std::fs::write(&file, "fn narrow() {}\n").unwrap();
    harness.open_file(&file).unwrap();
    harness.wait_for_screen_contains("fn narrow").unwrap();

    open_doctor(&mut harness);
    harness
        .wait_for_screen_contains("Language servers")
        .unwrap();

    let screen = harness.screen_to_string();
    assert!(screen.contains("Workspace Doctor"), "{screen}");
    assert!(screen.contains("Language servers"), "{screen}");
    assert!(
        screen.contains("fresh-doctor-missing-constrained"),
        "{screen}"
    );
}

#[test]
fn workspace_doctor_identifies_the_active_non_local_authority() {
    let mut config = Config::default();
    config.lsp.clear();
    config.universal_lsp.clear();
    config.languages.get_mut("rust").unwrap().formatter = None;
    config.lsp.insert(
        "rust".to_string(),
        LspLanguageConfig::Multi(vec![LspServerConfig {
            command: "fresh-doctor-missing-remote".to_string(),
            enabled: true,
            auto_start: false,
            ..LspServerConfig::default()
        }]),
    );

    let mut harness = EditorTestHarness::with_temp_project_and_config(100, 30, config).unwrap();
    let file = harness.project_dir().unwrap().join("remote.rs");
    std::fs::write(&file, "fn remote() {}\n").unwrap();
    harness.open_file(&file).unwrap();
    harness.wait_for_screen_contains("fn remote").unwrap();

    // Local filesystem/spawner keeps this rendered test hermetic; the
    // non-empty label exercises the same installed-authority snapshot Doctor
    // reads for SSH and containers. Backend command routing is covered by the
    // authority spawner contract tests.
    let authority = Authority::from_plugin_payload(
        AuthorityPayload {
            filesystem: FilesystemSpec::Local,
            spawner: SpawnerSpec::Local,
            terminal_wrapper: TerminalWrapperSpec::HostShell,
            display_label: "Container:doctor-test".to_string(),
            path_translation: None,
        },
        Arc::new(WorkspaceTrust::permissive()),
        Arc::new(EnvProvider::inactive()),
    )
    .unwrap();
    harness.editor_mut().set_boot_authority(authority);

    open_doctor(&mut harness);
    harness
        .wait_for_screen_contains("fresh-doctor-missing-remote")
        .unwrap();

    let screen = harness.screen_to_string();
    assert!(
        screen.contains("Authority  Container:doctor-test"),
        "{screen}"
    );
    assert!(
        screen.contains("not found in Container:doctor-test"),
        "{screen}"
    );
}

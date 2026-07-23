//! LSP find references tests that depend on the find_references plugin

use crate::common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::test_api::Action;

/// Exercise the production async-dispatch → core LSP response → plugin-hook
/// route without depending on a shell-script LSP transport. The test sends the
/// same [`AsyncMessage`] that `LspAsyncHandler` publishes after a real response,
/// then waits for the find-references plugin to create or refresh its dock tab.
///
/// This is deliberately not a direct Finder call: it covers the pending request
/// gate, the hook payload (including zero/error outcomes), and the plugin's
/// utility-dock policy in one deterministic E2E witness.
#[test]
fn lsp_results_route_to_the_references_utility_without_zero_or_error_reveal() {
    use fresh::services::async_bridge::AsyncMessage;

    let temp_dir = tempfile::TempDir::new().unwrap();
    let project_root = temp_dir.path();
    let plugins_dir = project_root.join("plugins");
    std::fs::create_dir(&plugins_dir).unwrap();
    copy_plugin(&plugins_dir, "find_references");
    copy_plugin_lib(&plugins_dir);

    let source = project_root.join("source.rs");
    std::fs::write(&source, "fn target() {}\n").unwrap();
    let mut harness = EditorTestHarness::with_config_and_working_dir(
        120,
        35,
        Default::default(),
        project_root.to_path_buf(),
    )
    .unwrap();
    harness.open_file(&source).unwrap();
    harness.process_async_and_render().unwrap();

    let location_uri = format!("file://{}", source.to_string_lossy())
        .parse::<lsp_types::Uri>()
        .unwrap();
    let location = lsp_types::Location {
        uri: location_uri,
        range: lsp_types::Range::default(),
    };

    let first_request = 41;
    harness
        .editor_mut()
        .active_window_mut()
        .pending_references_request = Some(first_request);
    harness
        .editor_mut()
        .active_window_mut()
        .pending_references_symbol = "target".into();
    harness
        .editor()
        .async_bridge()
        .expect("test editor has an async bridge")
        .sender()
        .send(AsyncMessage::LspReferences {
            request_id: first_request,
            locations: vec![location.clone()],
            error: None,
        })
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("References to 'target' (1)"))
        .unwrap();

    assert!(
        harness.screen_to_string().contains("*References*"),
        "a nonempty response must create the stable References utility"
    );
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(fresh::view::split::SplitRole::UtilityDock)
        .expect("References owns the singleton UtilityDock");

    // A zero result reaches the plugin but must only refresh the existing
    // result; it neither creates a second target nor steals editor focus.
    harness.api_mut().dispatch(Action::NextSplit);
    let editor_before_zero = harness.editor().split_manager_for_tests().active_split();
    assert_ne!(
        editor_before_zero, dock,
        "NextSplit leaves the dock for the editor"
    );
    let editor_buffer_before_zero = harness.editor().active_buffer_id();
    let zero_request = 42;
    harness
        .editor_mut()
        .active_window_mut()
        .pending_references_request = Some(zero_request);
    harness
        .editor_mut()
        .active_window_mut()
        .pending_references_symbol = "target".into();
    harness
        .editor()
        .async_bridge()
        .expect("test editor has an async bridge")
        .sender()
        .send(AsyncMessage::LspReferences {
            request_id: zero_request,
            locations: Vec::new(),
            error: None,
        })
        .unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("References to 'target' (0)"))
        .unwrap();
    assert_eq!(
        harness.editor().active_buffer_id(),
        editor_buffer_before_zero
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_before_zero,
        "zero results update the existing utility without revealing or focusing it"
    );

    let error_request = 43;
    harness
        .editor_mut()
        .active_window_mut()
        .pending_references_request = Some(error_request);
    harness
        .editor_mut()
        .active_window_mut()
        .pending_references_symbol = "target".into();
    harness
        .editor()
        .async_bridge()
        .expect("test editor has an async bridge")
        .sender()
        .send(AsyncMessage::LspReferences {
            request_id: error_request,
            locations: Vec::new(),
            error: Some("test LSP failed".into()),
        })
        .unwrap();
    harness
        .wait_until(|h| {
            h.screen_to_string()
                .contains("References unavailable for 'target'")
        })
        .unwrap();
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_before_zero,
        "error results must also update in place without stealing focus"
    );

    // Implementations share the same Finder singleton but arrive through a
    // separate core response and hook. Exercise both its explicit reveal and
    // its failure-in-place policy.
    let implementation_request = 44;
    harness
        .editor_mut()
        .active_window_mut()
        .pending_implementation_request = Some(implementation_request);
    harness
        .editor_mut()
        .active_window_mut()
        .pending_implementation_symbol = "target".into();
    harness
        .editor()
        .async_bridge()
        .expect("test editor has an async bridge")
        .sender()
        .send(AsyncMessage::LspImplementation {
            request_id: implementation_request,
            locations: vec![location.clone()],
            error: None,
        })
        .unwrap();
    harness
        .wait_until(|h| {
            h.screen_to_string()
                .contains("Implementations of 'target' (1)")
        })
        .unwrap();
    assert_ne!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_before_zero,
        "nonempty implementation results explicitly reveal and focus their utility"
    );
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        dock,
        "nonempty implementation results reactivate their stable dock target"
    );

    harness.api_mut().dispatch(Action::NextSplit);
    let editor_before_implementation_error =
        harness.editor().split_manager_for_tests().active_split();
    let implementation_error_request = 45;
    harness
        .editor_mut()
        .active_window_mut()
        .pending_implementation_request = Some(implementation_error_request);
    harness
        .editor_mut()
        .active_window_mut()
        .pending_implementation_symbol = "target".into();
    harness
        .editor()
        .async_bridge()
        .expect("test editor has an async bridge")
        .sender()
        .send(AsyncMessage::LspImplementation {
            request_id: implementation_error_request,
            locations: Vec::new(),
            error: Some("test implementation LSP failed".into()),
        })
        .unwrap();
    harness
        .wait_until(|h| {
            h.screen_to_string()
                .contains("Implementations unavailable for 'target'")
        })
        .unwrap();
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_before_implementation_error,
        "implementation errors update an existing utility without revealing it"
    );
}

/// Drive the actual References and Implementation keybindings through a fake
/// LSP transport. Each request kind returns nonempty, zero, and JSON-RPC
/// error outcomes in sequence, proving that the command → async handler →
/// core hook → Finder path has the same no-reveal policy as the deterministic
/// async-dispatch witness above.
#[test]
#[cfg_attr(windows, ignore)] // Uses a Unix shell script as the fake LSP.
fn lsp_actions_deliver_references_and_implementations_to_the_utility_dock() -> anyhow::Result<()> {
    let temp_dir = tempfile::TempDir::new()?;
    let project_root = temp_dir.path().canonicalize()?;
    let plugins_dir = project_root.join("plugins");
    std::fs::create_dir(&plugins_dir)?;
    copy_plugin(&plugins_dir, "find_references");
    copy_plugin_lib(&plugins_dir);

    let source = project_root.join("target.rs");
    std::fs::write(&source, "fn target() {}\n")?;
    let source_uri = format!("file://{}", source.to_string_lossy());
    let log_file = project_root.join("lsp.log");
    let log_path = log_file.to_string_lossy();
    let script = format!(
        r##"#!/bin/bash
LOG_FILE="{log_path}"
SOURCE_URI="{source_uri}"
> "$LOG_FILE"

read_message() {{
    local content_length=0
    while IFS=: read -r key value; do
        key=$(echo "$key" | tr -d '\r\n')
        value=$(echo "$value" | tr -d '\r\n ')
        if [ "$key" = "Content-Length" ]; then content_length=$value; fi
        if [ -z "$key" ]; then break; fi
    done
    if [ $content_length -gt 0 ]; then dd bs=1 count=$content_length 2>/dev/null; fi
}}

send_message() {{
    local message="$1"
    local length=${{#message}}
    printf "Content-Length: $length\r\n\r\n%s" "$message"
}}

references=0
implementations=0
while true; do
    msg=$(read_message)
    if [ -z "$msg" ]; then break; fi
    method=$(echo "$msg" | grep -o '"method":"[^"]*"' | cut -d'"' -f4)
    msg_id=$(echo "$msg" | grep -o '"id":[0-9]*' | cut -d':' -f2)
    case "$method" in
        "initialize")
            send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":{{"capabilities":{{"textDocumentSync":1,"referencesProvider":true,"implementationProvider":true}}}}}}'
            ;;
        "initialized") echo "INITIALIZED" >> "$LOG_FILE" ;;
        "textDocument/didOpen"|"textDocument/didChange"|"textDocument/didClose") ;;
        "textDocument/diagnostic")
            send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":{{"kind":"full","items":[]}}}}'
            ;;
        "textDocument/inlayHint") send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":[]}}' ;;
        "textDocument/semanticTokens/full"|"textDocument/semanticTokens/full/delta"|"textDocument/semanticTokens/range")
            send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":{{"data":[]}}}}'
            ;;
        "textDocument/references")
            references=$((references + 1))
            case "$references" in
                1)
                    send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":[{{"uri":"'$SOURCE_URI'","range":{{"start":{{"line":0,"character":3}},"end":{{"line":0,"character":9}}}}}},{{"uri":"'$SOURCE_URI'","range":{{"start":{{"line":0,"character":3}},"end":{{"line":0,"character":9}}}}}}]}}'
                    echo "REFERENCES nonempty" >> "$LOG_FILE" ;;
                2)
                    send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":[]}}'
                    echo "REFERENCES zero" >> "$LOG_FILE" ;;
                *)
                    send_message '{{"jsonrpc":"2.0","id":'$msg_id',"error":{{"code":-32001,"message":"fake references failure"}}}}'
                    echo "REFERENCES error" >> "$LOG_FILE" ;;
            esac
            ;;
        "textDocument/implementation")
            implementations=$((implementations + 1))
            case "$implementations" in
                1)
                    send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":[{{"uri":"'$SOURCE_URI'","range":{{"start":{{"line":0,"character":3}},"end":{{"line":0,"character":9}}}}}}]}}'
                    echo "IMPLEMENTATIONS nonempty" >> "$LOG_FILE" ;;
                2)
                    send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":[]}}'
                    echo "IMPLEMENTATIONS zero" >> "$LOG_FILE" ;;
                *)
                    send_message '{{"jsonrpc":"2.0","id":'$msg_id',"error":{{"code":-32002,"message":"fake implementation failure"}}}}'
                    echo "IMPLEMENTATIONS error" >> "$LOG_FILE" ;;
            esac
            ;;
        "shutdown") send_message '{{"jsonrpc":"2.0","id":'$msg_id',"result":null}}'; break ;;
    esac
done
"##
    );
    let script_path = project_root.join("fake_references_lsp.sh");
    std::fs::write(&script_path, script)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&script_path)?.permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script_path, permissions)?;
    }

    let mut config = fresh::config::Config::default();
    config.lsp.insert(
        "rust".into(),
        fresh::types::LspLanguageConfig::Multi(vec![fresh::services::lsp::LspServerConfig {
            command: script_path.to_string_lossy().into_owned(),
            args: Some(Vec::new()),
            enabled: true,
            auto_start: true,
            process_limits: fresh::services::process_limits::ProcessLimits::default(),
            initialization_options: None,
            env: Default::default(),
            language_id_overrides: Default::default(),
            root_markers: Default::default(),
            name: None,
            only_features: None,
            except_features: None,
        }]),
    );
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 35, config, project_root)?;
    harness.open_file(&source)?;
    harness.wait_until(|_| {
        std::fs::read_to_string(&log_file)
            .unwrap_or_default()
            .contains("INITIALIZED")
    })?;
    harness.wait_until(|h| h.editor().active_window().is_lsp_server_ready("rust"))?;
    for _ in 0..3 {
        harness.send_key(KeyCode::Right, KeyModifiers::NONE)?;
    }

    let request = |h: &mut EditorTestHarness, modifiers: KeyModifiers, log_marker: &str| {
        h.send_key(KeyCode::F(12), modifiers).unwrap();
        h.wait_until(|_| {
            std::fs::read_to_string(&log_file)
                .unwrap_or_default()
                .contains(log_marker)
        })
        .unwrap();
    };
    let return_to_editor = |h: &mut EditorTestHarness| {
        h.api_mut().dispatch(Action::NextSplit);
        h.editor().split_manager_for_tests().active_split()
    };

    request(&mut harness, KeyModifiers::SHIFT, "REFERENCES nonempty");
    harness.wait_until(|h| h.screen_to_string().contains("References to 'target' (2)"))?;
    let references_dock = harness.editor().split_manager_for_tests().active_split();
    let editor_leaf = return_to_editor(&mut harness);
    assert_ne!(editor_leaf, references_dock);

    request(&mut harness, KeyModifiers::SHIFT, "REFERENCES zero");
    harness.wait_until(|h| h.screen_to_string().contains("References to 'target' (0)"))?;
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );
    request(&mut harness, KeyModifiers::SHIFT, "REFERENCES error");
    harness.wait_until(|h| {
        h.screen_to_string()
            .contains("References unavailable for 'target'")
    })?;
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );

    request(
        &mut harness,
        KeyModifiers::CONTROL,
        "IMPLEMENTATIONS nonempty",
    );
    harness.wait_until(|h| {
        h.screen_to_string()
            .contains("Implementations of 'target' (1)")
    })?;
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        references_dock
    );
    let editor_leaf = return_to_editor(&mut harness);
    request(&mut harness, KeyModifiers::CONTROL, "IMPLEMENTATIONS zero");
    harness.wait_until(|h| {
        h.screen_to_string()
            .contains("Implementations of 'target' (0)")
    })?;
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );
    request(&mut harness, KeyModifiers::CONTROL, "IMPLEMENTATIONS error");
    harness.wait_until(|h| {
        h.screen_to_string()
            .contains("Implementations unavailable for 'target'")
    })?;
    assert_eq!(
        harness.editor().split_manager_for_tests().active_split(),
        editor_leaf
    );

    Ok(())
}

/// Test find references functionality with a fake LSP server
///
/// This test verifies that the find references feature works correctly:
/// 1. LSP server responds to textDocument/references
/// 2. The find_references plugin receives the results
/// 3. The references panel opens without hanging
///
/// TODO: This test needs investigation - the fake LSP server and plugin loading
/// may not be working correctly in the test environment.
#[test]
#[ignore = "The legacy shell-script fake LSP transport is not deterministic"]
#[cfg_attr(windows, ignore)] // Uses bash script for fake LSP server
fn test_lsp_find_references() -> anyhow::Result<()> {
    // Create a temporary project directory
    let temp_dir = tempfile::TempDir::new()?;
    let project_root = temp_dir.path().to_path_buf();

    // Create plugins directory and copy find_references plugin
    let plugins_dir = project_root.join("plugins");
    std::fs::create_dir(&plugins_dir)?;

    copy_plugin(&plugins_dir, "find_references");
    copy_plugin_lib(&plugins_dir);

    // Create a fake LSP server script that responds to references requests
    let fake_lsp_script = r#"#!/bin/bash

# Function to read a message
read_message() {
    local content_length=0
    while IFS=: read -r key value; do
        key=$(echo "$key" | tr -d '\r\n')
        value=$(echo "$value" | tr -d '\r\n ')
        if [ "$key" = "Content-Length" ]; then
            content_length=$value
        fi
        if [ -z "$key" ]; then
            break
        fi
    done

    if [ $content_length -gt 0 ]; then
        dd bs=1 count=$content_length 2>/dev/null
    fi
}

# Function to send a message
send_message() {
    local message="$1"
    local length=${#message}
    echo -en "Content-Length: $length\r\n\r\n$message"
}

# Main loop
while true; do
    msg=$(read_message)

    if [ -z "$msg" ]; then
        break
    fi

    method=$(echo "$msg" | grep -o '"method":"[^"]*"' | cut -d'"' -f4)
    msg_id=$(echo "$msg" | grep -o '"id":[0-9]*' | cut -d':' -f2)

    case "$method" in
        "initialize")
            send_message '{"jsonrpc":"2.0","id":'$msg_id',"result":{"capabilities":{"referencesProvider":true,"textDocumentSync":1}}}'
            ;;
        "initialized")
            # No response needed
            ;;
        "textDocument/didOpen"|"textDocument/didChange"|"textDocument/didSave")
            # No response needed for notifications
            ;;
        "textDocument/diagnostic")
            # Handle pull diagnostics - return empty diagnostics
            send_message '{"jsonrpc":"2.0","id":'$msg_id',"result":{"kind":"full","items":[]}}'
            ;;
        "textDocument/references")
            uri=$(echo "$msg" | grep -o '"uri":"[^"]*"' | head -1 | cut -d'"' -f4)
            # Return some fake references
            send_message '{"jsonrpc":"2.0","id":'$msg_id',"result":[{"uri":"'$uri'","range":{"start":{"line":0,"character":4},"end":{"line":0,"character":14}}},{"uri":"'$uri'","range":{"start":{"line":2,"character":8},"end":{"line":2,"character":18}}},{"uri":"'$uri'","range":{"start":{"line":4,"character":12},"end":{"line":4,"character":22}}}]}'
            ;;
        "shutdown")
            send_message '{"jsonrpc":"2.0","id":'$msg_id',"result":null}'
            break
            ;;
    esac
done
"#;

    let script_path = project_root.join("fake_lsp.sh");
    std::fs::write(&script_path, fake_lsp_script)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&script_path)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&script_path, perms)?;
    }

    // Create test rust file
    let test_file = project_root.join("test.rs");
    std::fs::write(
        &test_file,
        r#"fn test_func() {
    println!("hello");
    test_func();
    let x = 1;
    test_func();
}
"#,
    )?;

    // Create config with the fake LSP
    let mut config = fresh::config::Config::default();
    config.lsp.insert(
        "rust".to_string(),
        fresh::types::LspLanguageConfig::Multi(vec![fresh::services::lsp::LspServerConfig {
            command: script_path.to_string_lossy().to_string(),
            args: Some(vec![]),
            enabled: true,
            auto_start: true, // Auto-start so LSP starts when file is opened
            process_limits: fresh::services::process_limits::ProcessLimits::default(),
            initialization_options: None,
            env: Default::default(),
            language_id_overrides: Default::default(),
            root_markers: Default::default(),
            name: None,
            only_features: None,
            except_features: None,
        }]),
    );

    // Create harness with config and working directory
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(100, 30, config, project_root.clone())?;

    // Open the test file
    harness.open_file(&test_file)?;
    harness.process_async_and_render()?;

    // Give LSP time to start - the fake LSP doesn't show "ready" in status bar
    // We don't need to wait for LSP ready; we wait for the references panel to appear
    for _ in 0..5 {
        harness.process_async_and_render()?;
    }

    // Move cursor to the function name (line 1, after "fn ")
    harness.send_key(KeyCode::Right, KeyModifiers::NONE)?;
    harness.send_key(KeyCode::Right, KeyModifiers::NONE)?;
    harness.send_key(KeyCode::Right, KeyModifiers::NONE)?;
    harness.process_async_and_render()?;

    // Trigger the same registered action that the command palette invokes.
    // Dispatching it directly keeps this test focused on the LSP → hook →
    // Finder route rather than command-palette filtering.
    harness.api_mut().dispatch(Action::LspReferences);
    harness.process_async_and_render()?;

    // Wait for the references panel to appear with actual results using semantic waiting
    // The panel should show references content (═══ References header or test.rs: file references)
    harness.wait_until(|h| {
        let screen = h.screen_to_string();
        screen.contains("═══ References") || screen.contains("test.rs:")
    })?;

    Ok(())
}

/// Test find references with real rust-analyzer on a cargo project
///
/// This test creates a temporary cargo project, starts rust-analyzer,
/// and tests the find references functionality end-to-end.
///
/// Requires rust-analyzer to be installed on the system.
#[test]
#[ignore] // Run with: cargo test test_find_references_with_rust_analyzer -- --ignored --nocapture
fn test_find_references_with_rust_analyzer() -> anyhow::Result<()> {
    use std::process::Command;

    // Check if rust-analyzer is available
    let ra_check = Command::new("rust-analyzer").arg("--version").output();
    if ra_check.is_err() || !ra_check.unwrap().status.success() {
        eprintln!("rust-analyzer not found, skipping test");
        return Ok(());
    }

    // Create a temporary cargo project
    let temp_dir = tempfile::TempDir::new()?;
    let project_root = temp_dir.path().to_path_buf();

    // Create Cargo.toml
    let cargo_toml = r#"[package]
name = "test_project"
version = "0.1.0"
edition = "2021"

[dependencies]
"#;
    std::fs::write(project_root.join("Cargo.toml"), cargo_toml)?;

    // Create src directory
    let src_dir = project_root.join("src");
    std::fs::create_dir(&src_dir)?;

    // Create main.rs with a function that has multiple references
    let main_rs = r#"fn helper_function(value: i32) -> i32 {
    value * 2
}

fn main() {
    let x = helper_function(5);
    let y = helper_function(10);
    let z = helper_function(x + y);
    println!("Result: {}", z);
}
"#;
    let main_rs_path = src_dir.join("main.rs");
    std::fs::write(&main_rs_path, main_rs)?;

    // Create plugins directory and copy find_references plugin
    let plugins_dir = project_root.join("plugins");
    std::fs::create_dir(&plugins_dir)?;

    copy_plugin(&plugins_dir, "find_references");

    // Use default config (which includes rust-analyzer)
    let config = fresh::config::Config::default();

    // Create harness with config and working directory
    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 40, config, project_root.clone())?;

    // Open the test file
    harness.open_file(&main_rs_path)?;
    harness.process_async_and_render()?;

    // Wait for LSP to initialize using semantic waiting
    harness.wait_until(|h| {
        let screen = h.screen_to_string();
        screen.contains(" LSP ") || screen.contains("rust: ready")
    })?;

    // Move cursor to the function name "helper_function" on line 1
    // The function starts at column 3 (after "fn "), move to column 7 to be clearly inside
    for _ in 0..7 {
        harness.send_key(KeyCode::Right, KeyModifiers::NONE)?;
    }
    harness.render()?;

    // Trigger find references via command palette
    harness.send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)?;
    harness.process_async_and_render()?;
    harness.type_text("Find References")?;
    harness.send_key(KeyCode::Enter, KeyModifiers::NONE)?;

    // Wait for the references panel to appear with actual results using semantic waiting
    // The panel should show references to helper_function
    harness.wait_until(|h| {
        let screen = h.screen_to_string();
        screen.contains("═══ References")
            || (screen.contains("helper_function") && screen.contains("main.rs:"))
    })?;

    // Verify the panel shows helper_function in results
    let final_screen = harness.screen_to_string();
    assert!(
        final_screen.contains("helper_function"),
        "Panel should show 'helper_function' in results. Screen:\n{}",
        final_screen
    );

    Ok(())
}

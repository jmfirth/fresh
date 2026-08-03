//! Migration of `tests/e2e/animation.rs` — Editor-level animation policy
//! and cursor-jump trails that run independent of the plugin system.
//!
//! ## DECLARATIVE-REWRITE DEFERRAL
//!
//! A purely declarative rewrite as a `TemporalScenario` (with
//! `InputEvent::AdvanceClock(Duration)` and `expected_frames`) was
//! attempted and DEFERRED. The animation machinery is the
//! load-bearing observable for every test in this file and has no
//! `EditorTestApi` projection. Extensions needed:
//!
//!   * `EditorTestApi::animations_total_started() -> u64` projecting
//!     `active_window().animations.total_started()`.
//!   * `EditorTestApi::animations_is_active() -> bool` projecting
//!     `active_window().animations.is_active()`.
//!   * `RenderSnapshot` field carrying both observables, plus a
//!     `RenderSnapshotExpect.animations_started_gt: Option<u64>` /
//!     `animations_is_active: Option<bool>` so a scenario can assert
//!     them.
//!   * `TemporalScenario` runner extension: a `WaitCondition`
//!     variant `AnimationsIdle` mapped to the new
//!     `animations_is_active()` accessor so a scenario can
//!     `AdvanceClock` until idle without polling from Rust code.
//!   * Multi-file workspace (matches the deferral in
//!     `migrated_tab_scrolling.rs`) — the slide-animation tests need
//!     two or three real files on disk so `prev_buffer()` / `next_buffer()`
//!     actually cycles between distinguishable buffers.
//!   * `cursor_jump_animation` config — `Config::default()` enables
//!     `animations` and `cursor_jump_animation`, but flipping the
//!     toggle off in scenarios requires `BufferContext.config` to
//!     carry a `cursor_jump_animation: Option<bool>` field (or just
//!     to pass through the full `editor` config block).
//!
//! Until those land, the harness-direct implementation below
//! preserves the e2e claims verbatim. See
//! `docs/internal/scenario-migration-status.md`.
//!
//! Load-bearing claims preserved here:
//!
//!   1. **Tab switching is deliberately animation-free.** `prev_buffer()`
//!      (or `next_buffer()`) must leave the per-window animation counter
//!      unchanged, and one render must show the target buffer.
//!
//!   2. **Buffer-group to file switching also settles immediately.**
//!      Group geometry must not reintroduce a transition or delay.
//!
//!   3. **Rapid switches settle on the target content in one render.**
//!
//!   4. **`cursor_jump_animation = true` fires for long Ctrl+End
//!      jumps.** The dedicated toggle gates the cursor-jump trail
//!      effect for long vertical moves (dy > 2).
//!
//!   5. **`cursor_jump_animation = false` suppresses the trail.**
//!      Even with master `editor.animations = true`, the dedicated
//!      toggle being off must prevent any cursor-jump effect from
//!      starting.
//!
//! ## Harness-direct pattern
//!
//! The animation machinery (`active_window().animations.total_started()`,
//! `is_active()`) and `prev_buffer()`/`next_buffer()` live on
//! `Editor` directly with no `EditorTestApi` projection — they're
//! per-window runner state, not abstract editor observables. These
//! tests therefore use the harness-direct pattern (same pattern
//! `migrated_redraw_screen.rs` uses for the full-redraw flag).
//!
//! Animations are off by default in the test harness (see the comment
//! in `common/harness.rs`); these tests opt them back on via an
//! explicit `Config::default()` (which enables `editor.animations`)
//! or an explicit `editor.animations = true`.
//!
//! Source: `tests/e2e/animation.rs` (5 tests migrated; no tests
//! deferred). The `tab_switch_from_group_to_file_animates` test
//! depends on the `test_buffer_groups.ts` plugin and runs only when
//! the `plugins` feature is enabled, matching the e2e routing.

use crate::common::harness::EditorTestHarness;
use crate::common::tracing::init_tracing_from_env;
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::Config;

/// Cycling to the next/prev tab is a one-frame identity change even when the
/// global animation setting is enabled. This specifically guards slow/remote
/// terminals from transport-amplified full-pane motion.
#[test]
fn migrated_next_buffer_settles_without_slide_animation() {
    let mut harness =
        EditorTestHarness::with_temp_project_and_config(100, 24, Config::default()).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Two files with distinctive content so the post-settle frame
    // assertion can target one or the other.
    let file_a = project_dir.join("alpha.txt");
    let file_b = project_dir.join("bravo.txt");
    std::fs::write(&file_a, "ALPHA_BUFFER_CONTENT").unwrap();
    std::fs::write(&file_b, "BRAVO_BUFFER_CONTENT").unwrap();

    harness.open_file(&file_a).unwrap();
    harness.render().unwrap();
    harness.open_file(&file_b).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("BRAVO_BUFFER_CONTENT"))
        .unwrap();
    // Baseline: any open-time animation has settled.
    harness
        .wait_until(|h| !h.editor().active_window().animations.is_active())
        .unwrap();
    let baseline = harness.editor().active_window().animations.total_started();

    // One action followed by one render must expose the target content.
    harness.editor_mut().prev_buffer();
    harness.render().unwrap();
    assert_eq!(
        harness.editor().active_window().animations.total_started(),
        baseline,
        "tab activation must not stream a full-pane animation"
    );
    assert!(
        harness.screen_to_string().contains("ALPHA_BUFFER_CONTENT"),
        "one render after the tab action must show alpha — screen:\n{}",
        harness.screen_to_string()
    );
}

/// Rapid cycling remains deterministic without queuing decorative work.
#[test]
fn migrated_rapid_tab_switches_settle_on_target_content() {
    // Original: `rapid_tab_switches_settle_on_target_content`.
    let mut harness =
        EditorTestHarness::with_temp_project_and_config(100, 24, Config::default()).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Three files so we can bounce between them multiple times and
    // reliably land back on a predictable one at the end.
    let file_a = project_dir.join("alpha.txt");
    let file_b = project_dir.join("bravo.txt");
    let file_c = project_dir.join("charlie.txt");
    std::fs::write(&file_a, "ALPHA_BUFFER_CONTENT").unwrap();
    std::fs::write(&file_b, "BRAVO_BUFFER_CONTENT").unwrap();
    std::fs::write(&file_c, "CHARLIE_BUFFER_CONTENT").unwrap();

    harness.open_file(&file_a).unwrap();
    harness.open_file(&file_b).unwrap();
    harness.open_file(&file_c).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("CHARLIE_BUFFER_CONTENT"))
        .unwrap();
    // Let unrelated open-time effects settle and take a clean baseline.
    harness
        .wait_until(|h| !h.editor().active_window().animations.is_active())
        .unwrap();

    let baseline = harness.editor().active_window().animations.total_started();
    // Fire four switches back-to-back. Net motion lands on charlie:
    // prev/prev/next/next from charlie → bravo → alpha → bravo → charlie.
    harness.editor_mut().prev_buffer();
    harness.editor_mut().prev_buffer();
    harness.editor_mut().next_buffer();
    harness.editor_mut().next_buffer();

    harness.render().unwrap();
    assert_eq!(
        harness.editor().active_window().animations.total_started(),
        baseline,
        "rapid tab activation must not enqueue pane animations"
    );
    let screen = harness.screen_to_string();
    assert!(
        screen.contains("CHARLIE_BUFFER_CONTENT"),
        "after rapid switches settle, charlie should be visible — \
         screen:\n{}",
        screen
    );
    // No residue from the bouncing switches should remain.
    assert!(
        !screen.contains("ALPHA_BUFFER_CONTENT"),
        "alpha must not linger after the animations finish — \
         screen:\n{}",
        screen
    );
    assert!(
        !screen.contains("BRAVO_BUFFER_CONTENT"),
        "bravo must not linger after the animations finish — \
         screen:\n{}",
        screen
    );
}

/// Buffer-group → file activation follows the same one-frame policy.
#[cfg(feature = "plugins")]
#[test]
fn migrated_tab_switch_from_group_to_file_settles_without_animation() {
    use crate::common::harness::copy_plugin_lib;
    use std::fs;

    init_tracing_from_env();

    let temp_dir = tempfile::TempDir::new().unwrap();
    let project_root = temp_dir.path().join("project_root");
    fs::create_dir(&project_root).unwrap();

    // Drop the tiny test_buffer_groups plugin next to the test so we
    // can create a group with deterministic panels without pulling
    // in git_log (which needs a real repo).
    let plugins_dir = project_root.join("plugins");
    fs::create_dir_all(&plugins_dir).unwrap();
    copy_plugin_lib(&plugins_dir);
    const PLUGIN_SRC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/plugins/test_buffer_groups.ts"
    ));
    fs::write(plugins_dir.join("test_buffer_groups.ts"), PLUGIN_SRC).unwrap();

    // Write a file so we have a real file buffer to cycle to.
    let file_path = project_root.join("somefile.txt");
    fs::write(&file_path, "FILE_BUFFER_CONTENT").unwrap();

    let mut harness =
        EditorTestHarness::with_config_and_working_dir(120, 40, Config::default(), project_root)
            .unwrap();
    harness.render().unwrap();

    // Open the file first, then the buffer-group, so `open_buffers`
    // has both targets and we can cycle between them.
    harness.open_file(&file_path).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("FILE_BUFFER_CONTENT"))
        .unwrap();

    // Trigger the group via the palette, then wait for its markers.
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.type_text("TestBG: Create").unwrap();
    harness.render().unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness
        .wait_until(|h| {
            let s = h.screen_to_string();
            s.contains("LEFT") && s.contains("RIGHT")
        })
        .unwrap();

    // Wait for unrelated open-time effects to settle.
    harness
        .wait_until(|h| !h.editor().active_window().animations.is_active())
        .unwrap();
    let baseline = harness.editor().active_window().animations.total_started();

    // Cycle to the previous tab: group → file.
    harness.editor_mut().prev_buffer();
    harness.render().unwrap();
    assert_eq!(
        harness.editor().active_window().animations.total_started(),
        baseline,
        "group-to-file tab activation must not start an animation"
    );
    assert!(
        harness.screen_to_string().contains("FILE_BUFFER_CONTENT"),
        "one render after group-to-file activation must show the file — screen:\n{}",
        harness.screen_to_string()
    );
}

/// Drive a long vertical cursor move (`Ctrl+End`, dy ≫ 2 — well past
/// the cursor-jump threshold) and return how many animations started.
/// Used by the two toggle-gated tests below.
fn cursor_jump_long_move_test(cursor_jump_enabled: bool) -> u64 {
    let mut config = Config::default();
    config.editor.animations = true;
    config.editor.cursor_jump_animation = cursor_jump_enabled;

    let mut harness = EditorTestHarness::with_config(80, 30, config).unwrap();
    harness.new_buffer().unwrap();

    // Twenty short lines: enough that Ctrl+End jumps the cursor far
    // past the dy > 2 threshold for the cursor-jump animation.
    for i in 1..=20 {
        harness.type_text(&format!("line {}", i)).unwrap();
        if i < 20 {
            harness
                .send_key(KeyCode::Enter, KeyModifiers::empty())
                .unwrap();
        }
    }
    // Park the cursor at the top so the next jump is unambiguous.
    harness
        .send_key(KeyCode::Home, KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness
        .wait_until(|h| !h.editor().active_window().animations.is_active())
        .unwrap();

    let baseline = harness.editor().active_window().animations.total_started();

    // Long jump: top → end of buffer.
    harness
        .send_key(KeyCode::End, KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Give the runner one extra render tick so the jump observed
    // in this frame can call `start()` if it's going to.
    harness.render().unwrap();

    harness.editor().active_window().animations.total_started() - baseline
}

#[test]
fn migrated_cursor_jump_animation_runs_when_toggle_enabled() {
    // Original: `cursor_jump_animation_runs_when_toggle_enabled`.
    let started = cursor_jump_long_move_test(true);
    assert!(
        started >= 1,
        "long Ctrl+End jump should kick off a cursor-jump effect \
         when editor.cursor_jump_animation = true (started: {})",
        started,
    );
}

#[test]
fn migrated_cursor_jump_animation_suppressed_when_toggle_disabled() {
    // Original: `cursor_jump_animation_suppressed_when_toggle_disabled`.
    let started = cursor_jump_long_move_test(false);
    assert_eq!(
        started, 0,
        "long Ctrl+End jump must not start any animation when \
         editor.cursor_jump_animation = false even though \
         editor.animations = true",
    );
}

/// Anti-test: without a tab-switch input, neither the active buffer nor the
/// animation counter changes. This complements the one-render switch tests by
/// proving their observed activation comes from the switch itself rather than
/// incidental harness or open-time activity.
#[test]
fn anti_no_tab_switch_means_total_started_stays_at_baseline() {
    let mut harness =
        EditorTestHarness::with_temp_project_and_config(100, 24, Config::default()).unwrap();
    let project_dir = harness.project_dir().unwrap();
    let file_a = project_dir.join("alpha.txt");
    let file_b = project_dir.join("bravo.txt");
    std::fs::write(&file_a, "ALPHA_BUFFER_CONTENT").unwrap();
    std::fs::write(&file_b, "BRAVO_BUFFER_CONTENT").unwrap();

    harness.open_file(&file_a).unwrap();
    harness.render().unwrap();
    harness.open_file(&file_b).unwrap();
    harness
        .wait_until(|h| h.screen_to_string().contains("BRAVO_BUFFER_CONTENT"))
        .unwrap();
    harness
        .wait_until(|h| !h.editor().active_window().animations.is_active())
        .unwrap();
    let baseline = harness.editor().active_window().animations.total_started();

    // No prev_buffer() / next_buffer() here — that's the
    // load-bearing step we drop.
    harness.render().unwrap();
    harness.render().unwrap();

    let after = harness.editor().active_window().animations.total_started();
    assert_eq!(
        after, baseline,
        "anti: without a prev_buffer()/next_buffer() call, \
         animations.total_started must not advance \
         (baseline={baseline}, after={after})."
    );
}

/// Anti-test: drop the long `Ctrl+End` jump from the cursor-jump
/// path. With the cursor still parked at the top and only a
/// settle-wait afterward, `total_started()` must not advance — proves
/// the positive `migrated_cursor_jump_animation_runs_when_toggle_enabled`
/// claim is gated on the actual long jump, not on harness init or
/// `Ctrl+Home` parking incidentally bumping the counter.
#[test]
fn anti_cursor_jump_without_long_move_does_not_advance_counter() {
    let mut config = Config::default();
    config.editor.animations = true;
    config.editor.cursor_jump_animation = true;

    let mut harness = EditorTestHarness::with_config(80, 30, config).unwrap();
    harness.new_buffer().unwrap();

    for i in 1..=20 {
        harness.type_text(&format!("line {}", i)).unwrap();
        if i < 20 {
            harness
                .send_key(KeyCode::Enter, KeyModifiers::empty())
                .unwrap();
        }
    }
    harness
        .send_key(KeyCode::Home, KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness
        .wait_until(|h| !h.editor().active_window().animations.is_active())
        .unwrap();

    let baseline = harness.editor().active_window().animations.total_started();

    // No Ctrl+End jump here — only two render ticks.
    harness.render().unwrap();
    harness.render().unwrap();

    let after = harness.editor().active_window().animations.total_started();
    assert_eq!(
        after, baseline,
        "anti: without the long Ctrl+End jump, the cursor-jump \
         animation must not start (baseline={baseline}, \
         after={after}). The positive cursor-jump test depends on \
         that long move actually happening."
    );
}

---
id: 4E8X
title: Unify relayout and terminal geometry with ShellLayout
status: complete
priority: P0
complexity: hard
tracks:
- shell-foundation
blocked_by:
- 45J3
touches:
- crates/fresh-editor/src/app/active_focus.rs
- crates/fresh-editor/src/app/buffer_close.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/mod.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/split_actions.rs
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/toggle_actions.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/app/window_actions.rs
- crates/fresh-editor/src/view/ui/split_rendering/layout.rs
- crates/fresh-editor/src/view/ui/split_rendering/mod.rs
- crates/fresh-editor/src/view/ui/split_rendering/orchestration/mod.rs
- crates/fresh-editor/tests/e2e/orchestrator_dock.rs
- crates/fresh-editor/tests/e2e/terminal.rs
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/async_messages.rs
- crates/fresh-editor/src/app/clipboard.rs
- crates/fresh-editor/src/app/editor_init.rs
- crates/fresh-editor/src/app/file_explorer.rs
- crates/fresh-editor/src/app/file_open_input.rs
- crates/fresh-editor/src/app/input_helpers.rs
- crates/fresh-editor/src/app/lsp_actions.rs
- crates/fresh-editor/src/app/lsp_requests.rs
- crates/fresh-editor/src/app/menu_actions.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/plugin_commands.rs
- crates/fresh-editor/src/app/search_ops.rs
- crates/fresh-editor/src/app/settings_actions.rs
- crates/fresh-editor/src/app/settings_prompts.rs
- crates/fresh-editor/src/app/tab_drag.rs
- crates/fresh-editor/src/app/terminal_mouse.rs
- crates/fresh-editor/src/app/widget_runtime.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/e2e/prompt.rs
- crates/fresh-editor/tests/e2e/toggle_bars.rs
opened: 2026-07-23
started: 2026-07-23T02:23:29.881363-04:00
closed: 2026-07-23
active_form: Unifying relayout and terminal geometry
---
Finish native geometry unification after #45J3. Make Editor::relayout derive the same effective ShellLayout inputs for each window and pass the resulting workbench geometry down without overwriting the last-rendered cache used by mouse input. Remove Window::editor_content_area and effective-tabs-width arithmetic that reconstructs dock, menu/status rows, and explorer placement. Resize visible PTYs from the same split/content geometry the renderer uses, including live-grid scrollbar and tab/chrome rules, rather than fixed menu/status deductions. Preserve current visible behavior and the arbitrary-Rect SplitRenderer boundary.

Acceptance: terminal PTY rows/columns agree with rendered terminal content for normal 120x35, hidden menu/status, active prompt/search rows, left and right explorer, dock-constrained width, side-by-side splits, and a UtilityDock terminal. Relayout remains the one-way funnel, all windows are updated, plugin resize dedupe remains stable, and last-rendered hit geometry is not replaced during input. Add focused unit/integration coverage; run fmt, focused tests, fresh-editor check/clippy, and Planner check. Bail if correctness requires bottom-panel presentation policy or changing terminal runtime semantics.

## Outcome

- `Editor::relayout` now computes one effective `ShellLayout` per window and pushes that layout into regular split viewports and visible PTYs without touching the last-painted mouse geometry cache.
- Render and relayout share the same window-state adapter for menu, status, prompt/search, explorer, and global left-dock geometry. The old `dock_cols`, `editor_content_area`, and whole-window tab-width reconstructions are gone.
- Regular split painting and PTY sizing share `split_content_layout`, including tab suppression, live-terminal vertical-scrollbar reclamation, horizontal scrollbars, and non-scrollable buffers.
- Plugin resize dedupe keys on the OS frame dimensions plus the focused split's actual content rectangle, so a host resize still notifies plugins when a fully saturated side surface leaves focused content unchanged.
- Runtime shell inputs now settle through the relayout funnel across prompt consume/cancel and suggestion edges, file-browser materialization, menu auto-show/hide, settings/reload, explorer initialization, tab drag, split ratio/maximize/close/focus paths, and plugin virtual-buffer/terminal topology changes.
- Confirming a disabled selected suggestion is explicitly non-consuming: the prompt is restored through the same funnel before return, and validation runs before Live Grep caching or overlay cleanup. This matches disabled Tab completion and the existing invalid-confirmation paths.
- Direct PTY/cache equality assertions live in the focused `layout_geometry` integration target rather than broad E2E modules. Rendered user-flow tests separately cover prompt rows, settings/reload, menu behavior, tab drag, and terminal scrollbar transitions.
- Fixed-size coverage proves PTY equality with painted content at 120x35 across peer splits, UtilityDock, both explorer sides, hidden chrome, search/prompt rows, a mounted plugin left dock, and plugin-created splits. The existing visual-regression baselines remained unchanged.

## Validation

- `cargo fmt --all`
- `cargo test -p fresh-editor --lib view::ui::split_rendering::layout::tests`
- `cargo test -p fresh-editor --lib layout_notification_signature_preserves_os_frame_dimensions -- --nocapture`
- `cargo test -p fresh-editor --test layout_geometry -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests prompt -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_terminal_mode_hides_scrollbar_and_reclaims_width -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests prompt_row_transitions_render_without_waiting_for_resize -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_toggle_menu_bar_visibility_and_auto_show -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_settings_show_prompt_line_applies_immediately -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_reload_config_reflows_rendered_shell_rows -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_drag_tab_to_right_creates_vertical_split -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_hidden_terminal_resyncs_pty_size_when_revealed -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_mid_render_shell_rows_match_published_geometry -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests visual_regression`
- `cargo check -p fresh-editor --all-targets`
- `cargo clippy -p fresh-editor --all-features --all-targets --no-deps`
- `planner check`

## Residual boundary

Buffer-group inner leaves remain a deliberate paint-time special case: their outer leaf is expanded into nested content rectangles by `SplitRenderer`, so pre-paint relayout projects regular leaves only. Normal editor terminals, side-by-side terminals, plugin-dock-constrained terminals, and UtilityDock terminals are covered by the unified path. If terminal buffers become supported inside grouped inner leaves, that presentation layer must publish its nested rectangles before PTY sizing rather than reintroducing arithmetic here.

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
- Plugin resize dedupe now keys on the focused split's actual content rectangle. User-facing chrome, explorer, prompt, and terminal-split mutations route through the relayout funnel.
- Fixed-size integration coverage proves PTY equality with painted content at 120x35 across peer splits, UtilityDock, both explorer sides, hidden chrome, search/prompt rows, and a mounted plugin left dock. The existing visual-regression suite remained unchanged.

## Validation

- `cargo fmt --all`
- `cargo test -p fresh-editor --lib view::ui::split_rendering::layout::tests`
- `cargo test -p fresh-editor --test e2e_tests test_terminal_mode_hides_scrollbar_and_reclaims_width -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_terminal_ptys_follow_rendered_shell_and_split_geometry -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests dock_constrained_terminal_pty_matches_painted_content -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_hidden_terminal_resyncs_pty_size_when_revealed -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests test_mid_render_shell_rows_match_published_geometry -- --nocapture`
- `cargo test -p fresh-editor --test e2e_tests visual_regression`
- `cargo check -p fresh-editor --all-targets`
- `cargo clippy -p fresh-editor --all-features --all-targets --no-deps`
- `planner check`

## Residual boundary

Buffer-group inner leaves remain a deliberate paint-time special case: their outer leaf is expanded into nested content rectangles by `SplitRenderer`, so pre-paint relayout projects regular leaves only. Normal editor terminals, side-by-side terminals, plugin-dock-constrained terminals, and UtilityDock terminals are covered by the unified path. If terminal buffers become supported inside grouped inner leaves, that presentation layer must publish its nested rectangles before PTY sizing rather than reintroducing arithmetic here.

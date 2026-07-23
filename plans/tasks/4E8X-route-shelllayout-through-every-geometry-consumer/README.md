---
id: 4E8X
title: Unify relayout and terminal geometry with ShellLayout
status: active
priority: P0
complexity: hard
tracks:
- shell-foundation
blocked_by:
- 45J3
touches:
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/view/ui/split_rendering/layout.rs
opened: 2026-07-23
started: 2026-07-23T02:23:29.881363-04:00
active_form: Unifying relayout and terminal geometry
---
Finish native geometry unification after #45J3. Make Editor::relayout derive the same effective ShellLayout inputs for each window and pass the resulting workbench geometry down without overwriting the last-rendered cache used by mouse input. Remove Window::editor_content_area and effective-tabs-width arithmetic that reconstructs dock, menu/status rows, and explorer placement. Resize visible PTYs from the same split/content geometry the renderer uses, including live-grid scrollbar and tab/chrome rules, rather than fixed menu/status deductions. Preserve current visible behavior and the arbitrary-Rect SplitRenderer boundary.

Acceptance: terminal PTY rows/columns agree with rendered terminal content for normal 120x35, hidden menu/status, active prompt/search rows, left and right explorer, dock-constrained width, side-by-side splits, and a UtilityDock terminal. Relayout remains the one-way funnel, all windows are updated, plugin resize dedupe remains stable, and last-rendered hit geometry is not replaced during input. Add focused unit/integration coverage; run fmt, focused tests, fresh-editor check/clippy, and Planner check. Bail if correctness requires bottom-panel presentation policy or changing terminal runtime semantics.
---
id: S1QJ
title: Make workspace sidebar reveal window-scoped and immediate
status: complete
priority: P0
complexity: easy
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/file_explorer.rs
- crates/fresh-editor/src/app/workspace_changes.rs
- crates/fresh-editor/src/app/async_messages.rs
- crates/fresh-editor/src/app/async_dispatch.rs
- plans/STATUS.md
opened: 2026-08-02
started: 2026-08-02T22:46:46.735216-04:00
closed: 2026-08-02
closed_reason: Real Mosh dogfood confirmed sidebar opening is dramatically faster after window-scoped relayout.
commits:
- 6fb0429e7
---
Real Mosh dogfood confirms tab activation is immediate but sidebar opening remains noticeably slow with many restored workspaces. Showing one workspace sidebar currently invokes Editor::relayout, resizing every restored window; first initialization can do so twice and async completion repeats it. Add a window-scoped relayout path for local sidebar reveal/focus/mode/init completion while preserving global relayout for terminal resize, global dock changes, and other truly global geometry. Validate Explorer focus, geometry, async initialization/failure, workspace modes, and a daily-driver binary.

## Progress

Added `Editor::relayout_window` and routed sidebar reveal, focus, mode changes,
initial reservation, and async initialization/expansion/failure completion
through the owning window. Global terminal resize and dock geometry retain
`Editor::relayout`. Validation: formatting; all-target check; Explorer-filtered
E2E slice (101 passed, five ignored); daily-driver binary rebuilt. Real Mosh
dogfood then confirmed sidebar opening is “really so much faster now.”

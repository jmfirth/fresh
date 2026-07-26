---
id: K16H
title: Make Changes a repository-aware workspace-sidebar mode
status: active
priority: P0
complexity: epic
tracks:
- interaction-polish
- daily-driver-cutover
blocked_by:
- S01H
touches:
- crates/fresh-core/src/api.rs
- crates/fresh-core/src/hooks.rs
- crates/fresh-editor/plugins/git_gutter.ts
- crates/fresh-editor/plugins/live_diff.ts
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/services/async_bridge.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/workspace_sidebar.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-26T09:08:27.460417-04:00
---
Add a real Changes mode to the workspace sidebar. Present staged, unstaged, and untracked repository files with status and refresh behavior; open the existing diff/editor journey from selection; support safe file-level stage and unstage; and reuse ProcessSpawner, filesystem, diff, and plugin seams. Defer commit UI and destructive discard/revert actions. Preserve remote-aware authority and never shell out through std::process.
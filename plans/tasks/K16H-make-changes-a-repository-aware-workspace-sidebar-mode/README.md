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
- crates/fresh-editor/keymaps
- crates/fresh-editor/locales
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/app/file_explorer.rs
- crates/fresh-editor/src/app/file_operations.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/mod.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/prompt_actions.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/app/window_actions.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/app/workspace_changes.rs
- crates/fresh-editor/src/input/actions.rs
- crates/fresh-editor/src/input/commands.rs
- crates/fresh-editor/src/input/keybindings.rs
- crates/fresh-editor/src/services/async_bridge.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/fixtures/large.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-26T09:08:27.460417-04:00
---
Add a real Changes mode to the workspace sidebar. Present staged, unstaged, and untracked repository files with status and refresh behavior; open the existing diff/editor journey from selection; support safe file-level stage and unstage; and reuse ProcessSpawner, filesystem, diff, and plugin seams. Defer commit UI and destructive discard/revert actions. Preserve remote-aware authority and never shell out through std::process.
---
id: CFCX
title: Nest terminal sessions behind a vertical session rail
status: active
priority: P0
complexity: hard
tracks:
- bottom-panel
- daily-driver-cutover
blocked_by:
- VYAF
touches:
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/utility_dock.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/terminal_session_rail.rs
- crates/fresh-editor/tests/e2e/terminal.rs
- crates/fresh-editor/tests/e2e/terminal_panel.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
- crates/fresh-editor/src/app/buffer_close.rs,crates/fresh-editor/src/app/editor_accessors.rs,crates/fresh-editor/src/app/render.rs,crates/fresh-editor/src/app/types/hover.rs,crates/fresh-editor/src/app/types/layout.rs,crates/fresh-editor/src/input/command_registry.rs,crates/fresh-editor/src/input/commands.rs,crates/fresh-editor/src/view/scene.rs,crates/fresh-editor/src/view/ui/mod.rs,crates/fresh-editor/src/view/ui/split_rendering/layout.rs,crates/fresh-editor/src/view/ui/split_rendering/mod.rs,crates/fresh-editor/src/view/ui/split_rendering/orchestration/mod.rs,crates/fresh-editor/src/webui/mod.rs,crates/fresh-editor/tests/e2e/mod.rs,crates/fresh-editor/tests/e2e/terminal_panel.rs
opened: 2026-07-25
started: 2026-07-26T00:33:24.452929-04:00
---
Within the Terminal utility mode, move plural live PTYs from the top-level horizontal utility strip into a narrow vertical session-tab rail. Reuse existing PTY buffers and lifecycle state; support create, select, close, dirty/live survival, restore, mouse and keyboard access, narrow layouts, and exact shared painting/hit-test/PTY geometry.
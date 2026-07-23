---
id: 70YY
title: Export authoritative ShellLayout geometry to the web scene
status: active
priority: P0
complexity: hard
tracks:
- shell-foundation
blocked_by:
- 45J3
touches:
- crates/fresh-editor/src/webui/mod.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/tests/scene_parity.rs
opened: 2026-07-23
started: 2026-07-23T02:23:29.892656-04:00
active_form: Exporting shell geometry to the web scene
---
Make the semantic web scene consume the last-rendered ShellLayout instead of reconstructing menu/workbench/explorer rectangles heuristically from editor_content_area. Preserve web-native chrome suppression and the existing semantic renderer contract. Export only geometry that was actually painted; handle hidden menu/status, left dock, left/right explorer, constrained and zero-sized frames without a second layout computation. Remove obsolete aliases only if no native consumer remains after #4E8X; otherwise leave an explicit follow-up. Add fixed-rectangle scene-parity assertions at 120x35, 80x24, and constrained/hidden-chrome states. Run focused scene/web tests, fmt, fresh-editor check/clippy as applicable, and Planner check. Bail on any product styling or browser-JS redesign; this task is geometry parity only.
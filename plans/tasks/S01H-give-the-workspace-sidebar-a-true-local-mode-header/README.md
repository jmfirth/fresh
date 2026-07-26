---
id: S01H
title: Give the workspace sidebar a true local-mode header
status: active
priority: P0
complexity: hard
tracks:
- interaction-polish
- daily-driver-cutover
blocked_by:
- 7KVH
touches:
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/app/click_geometry.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-25T21:10:30.677077-04:00
---
Replace the floating File Explorer title treatment with a genuine TTT-inspired local mode header. Deliver a visible Explore mode, stable trailing actions, correct padding, focus, adaptive density, continuous baseline joints, and shared render/hit-test geometry. Preserve Fresh's superior tree behavior and do not add inert Find or Changes placeholders.
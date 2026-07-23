---
id: 45J3
title: Make outer shell geometry one source of truth
status: pending
priority: P0
complexity: hard
tracks:
- shell-foundation
touches:
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/mod.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/types/layout.rs
opened: 2026-07-23
active_form: Unifying outer shell geometry
---
P0 keystone from #NKV6. Introduce a pure, saturating ShellLayout computation that names the current outer-frame rectangles without visible product change. Route live Editor::render, its mid-frame recomputation, and Editor::recompute_layout through the same computation; publish the rendered geometry coherently for downstream consumers. Preserve SplitRenderer as the unchanged arbitrary-Rect workbench. Add focused geometry tests at normal and constrained sizes, including hidden chrome and left/right explorer. Do not create a renderer trait, permanent layout preset, bottom-panel policy, or visual redesign. Validate targeted tests plus fmt/check/clippy. Bail and report if maintaining current behavior requires redesigning SplitRenderer or making a product decision.
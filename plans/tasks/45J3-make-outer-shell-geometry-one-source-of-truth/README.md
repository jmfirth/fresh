---
id: 45J3
title: Make outer shell geometry one source of truth
status: complete
priority: P0
complexity: hard
tracks:
- shell-foundation
touches:
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/mod.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/src/app/mod.rs
- crates/fresh-editor/src/app/editor_accessors.rs
- crates/fresh-editor/src/app/window/mod.rs
opened: 2026-07-23
started: 2026-07-23T01:38:47.464913-04:00
closed: 2026-07-23
active_form: Unifying outer shell geometry
---
P0 keystone from #NKV6. Introduce a pure, saturating ShellLayout computation that names the current outer-frame rectangles without visible product change. Route live Editor::render, its mid-frame recomputation, and Editor::recompute_layout through the same computation; publish the rendered geometry coherently for downstream consumers. Preserve SplitRenderer as the unchanged arbitrary-Rect workbench. Add focused geometry tests at normal and constrained sizes, including hidden chrome and left/right explorer. Do not create a renderer trait, permanent layout preset, bottom-panel policy, or visual redesign. Validate targeted tests plus fmt/check/clippy. Bail and report if maintaining current behavior requires redesigning SplitRenderer or making a product decision.

## Outcome

Implemented `view::ui::shell_layout`, a pure geometry authority which names the frame, optional plugin dock, remaining shell, menu/main/bottom rows, file explorer, and workbench. `Editor::render` now computes that value once, publishes it atomically on `WindowLayoutCache`, and hands `workbench` unchanged to `SplitRenderer`. Existing `file_explorer_area` and `editor_content_area` fields remain as transitional aliases for consumers owned by #4E8X.

The bounded mid-render plugin-command path recomputes its bottom chrome through the same function while deliberately retaining the workbench selected at frame start, preserving the existing one-frame settling behavior. `Editor::recompute_layout` now uses the same effective state as live rendering, including dock geometry, right-side explorers, active search rows, popup-suppressed status, and overlay-prompt behavior. It does not overwrite the last-rendered shell cache, so mouse input continues to target painted geometry.

`compute_dock_split` is now a compatibility wrapper over the shell module's constrained dock primitive. No `SplitRenderer`, terminal sizing, relayout, web scene, layout preset, bottom-panel policy, or visual styling behavior was added; those broader consumers remain #4E8X.

## Validation

- `cargo test -p fresh-editor shell_layout --lib` — 4 passed (normal dock + left explorer; hidden chrome + right explorer; 3×2 constrained frame; zero-sized frame).
- `cargo test -p fresh-editor --test e2e_tests visual_regression` — 4 passed; authoritative `insta` text snapshots unchanged. The harness-overwritten SVG review artifacts were restored rather than accepted as baselines.
- `cargo check -p fresh-editor --all-targets` — passed; only pre-existing warnings outside the changed surface.
- `cargo clippy -p fresh-editor --all-features --all-targets --no-deps` — passed; only pre-existing warnings outside the changed surface.
- `cargo fmt --all -- --check` and `git diff --check` — passed.

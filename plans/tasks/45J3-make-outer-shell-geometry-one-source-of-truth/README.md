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
- crates/fresh-editor/src/app/types/mod.rs
- crates/fresh-editor/src/services/plugins/manager.rs
- crates/fresh-editor/tests/e2e/prompt.rs
opened: 2026-07-23
started: 2026-07-23T01:38:47.464913-04:00
closed: 2026-07-23
active_form: Unifying outer shell geometry
---
P0 keystone from #NKV6. Introduce a pure, saturating ShellLayout computation that names the current outer-frame rectangles without visible product change. Route live Editor::render, its mid-frame recomputation, and Editor::recompute_layout through the same computation; publish the rendered geometry coherently for downstream consumers. Preserve SplitRenderer as the unchanged arbitrary-Rect workbench. Add focused geometry tests at normal and constrained sizes, including hidden chrome and left/right explorer. Do not create a renderer trait, permanent layout preset, bottom-panel policy, or visual redesign. Validate targeted tests plus fmt/check/clippy. Bail and report if maintaining current behavior requires redesigning SplitRenderer or making a product decision.

## Outcome

Implemented `view::ui::shell_layout`, a pure geometry authority which names the frame, optional plugin dock, remaining shell, menu/main/bottom rows, file explorer, and workbench. `Editor::render` computes frame-start structural geometry and hands `workbench` unchanged to `SplitRenderer`. Existing `file_explorer_area` and `editor_content_area` fields remain as transitional aliases for consumers owned by #4E8X.

The bounded mid-render plugin-command path recomputes every shell row painted after the drain—including the menu—and merges those rows with the frame-start dock/explorer/workbench. That final hybrid is published atomically and all late row painters consume it, so cached geometry describes the frame users can click while preserving the existing one-frame structural settling behavior. `Editor::recompute_layout` uses the same effective state as live rendering, including dock geometry, right-side explorers, active search rows, popup-suppressed status, and overlay-prompt behavior; it does not overwrite the last-rendered cache.

The plugin test harness can now defer injected commands until after one command drain, deterministically reproducing a response arriving between render's pre-layout and post-hook drains. The regression changes hidden→visible menu state and opens an async prompt in that window, then proves both the rendered cells and cached row rectangles agree while the cached workbench remains the frame-start rectangle.

`compute_dock_split` is now a compatibility wrapper over the shell module's constrained dock primitive. No `SplitRenderer`, terminal sizing, relayout, web scene, layout preset, bottom-panel policy, or visual styling behavior was added; those broader consumers remain #4E8X.

## Validation

- `cargo test -p fresh-editor shell_layout --lib` — 4 passed (normal dock + left explorer; hidden chrome + right explorer; 3×2 constrained frame; zero-sized frame).
- `cargo test -p fresh-editor --test e2e_tests test_mid_render_shell_rows_match_published_geometry -- --nocapture` — passed; deferred menu/status/prompt rows matched the published hybrid geometry.
- `cargo test -p fresh-editor --test e2e_tests visual_regression` — 4 passed; authoritative `insta` text snapshots unchanged. The harness-overwritten SVG review artifacts were restored rather than accepted as baselines.
- `cargo check -p fresh-editor --all-targets` — passed; only pre-existing warnings outside the changed surface.
- `cargo clippy -p fresh-editor --all-features --all-targets --no-deps` — passed; only pre-existing warnings outside the changed surface.
- `cargo fmt --all -- --check` and `git diff --check` — passed.

---
id: ETV8
title: Compose the first coherent desktop workbench frame
status: active
priority: P0
complexity: epic
tracks:
- desktop-frame
- visual-language
blocked_by:
- 3G5N
- R3YQ
touches:
- crates/fresh-editor/plugins/config-schema.json
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/editor_accessors.rs
- crates/fresh-editor/src/app/editor_init.rs
- crates/fresh-editor/src/app/file_explorer.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/scroll_sync.rs
- crates/fresh-editor/src/app/settings_actions.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/src/app/types/mod.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/src/partial_config.rs
- crates/fresh-editor/src/services/async_bridge.rs
- crates/fresh-editor/src/services/plugins/manager.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/view/ui/mod.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/split_rendering/mod.rs
- crates/fresh-editor/src/view/ui/split_rendering/orchestration/mod.rs
- crates/fresh-editor/src/view/ui/status_bar.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/tests/e2e/file_explorer.rs
- crates/fresh-editor/tests/e2e/prompt.rs
- crates/fresh-editor/tests/e2e/sessions.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- web-ui/css/30-palette.css
- web-ui/js/10-core.js
- web-ui/js/15-theme.js
- web-ui/js/50-palette.js
- web-ui/js/75-app.js
- web-ui/js/80-input.js
- web-ui/test/drive.mjs
- plans/tasks/3BDF-delete-the-legacy-shell-migration-gate-at-daily-driver
opened: 2026-07-23
started: 2026-07-23T10:12:37.622336-04:00
active_form: Composing the first desktop workbench frame
---
Deliver the first complete visible desktop-shell frame as one vertical slice, governed by docs/desktop-shell/visual-language.md. Compose a continuous left workspace sidebar, compact one-row document tabs with stable actions/overflow, restrained split/focus hierarchy, quiet persistent status with priority/collision behavior, shared axes and border budget around the unchanged SplitRenderer workbench, and centered bounded palette composition. Implement editor-first desired/effective collapse behavior at canonical sizes, but do not implement bottom-panel presentation beyond the existing UtilityDock geometry needed by the fixture. The old shell may remain only behind an explicit temporary migration gate whose deletion is P4; do not create permanent layout polymorphism. Capture and inspect the canonical dark review matrix plus representative light assertions; require an independent visual critic verdict. Bail for root/Justin on any proposed change to the ratified silhouette, row budgets, focus grammar, or collapse order.
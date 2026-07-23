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
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/status_bar.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
opened: 2026-07-23
started: 2026-07-23T10:12:37.622336-04:00
active_form: Composing the first desktop workbench frame
---
Deliver the first complete visible desktop-shell frame as one vertical slice, governed by docs/desktop-shell/visual-language.md. Compose a continuous left workspace sidebar, compact one-row document tabs with stable actions/overflow, restrained split/focus hierarchy, quiet persistent status with priority/collision behavior, shared axes and border budget around the unchanged SplitRenderer workbench, and centered bounded palette composition. Implement editor-first desired/effective collapse behavior at canonical sizes, but do not implement bottom-panel presentation beyond the existing UtilityDock geometry needed by the fixture. The old shell may remain only behind an explicit temporary migration gate whose deletion is P4; do not create permanent layout polymorphism. Capture and inspect the canonical dark review matrix plus representative light assertions; require an independent visual critic verdict. Bail for root/Justin on any proposed change to the ratified silhouette, row budgets, focus grammar, or collapse order.
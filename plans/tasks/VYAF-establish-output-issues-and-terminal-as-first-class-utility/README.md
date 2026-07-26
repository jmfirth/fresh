---
id: VYAF
title: Establish Output, Issues, and Terminal as first-class utility modes
status: active
priority: P0
complexity: epic
tracks:
- bottom-panel
- daily-driver-cutover
blocked_by:
- S01H
touches:
- crates/fresh-core/src/hooks.rs
- crates/fresh-editor/src/app/utility_dock.rs
- crates/fresh-editor/src/app/types/bottom_panel.rs
- crates/fresh-editor/src/app/lsp_requests.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/plugins/diagnostics_panel.ts
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-25T22:19:14.540914-04:00
---
Replace the flat UtilityDock buffer strip with stable top-level Output, Issues, and Terminal modes. Issues must present linter and LSP diagnostics coherently; Output must be a real host-owned surface with honest channel/update semantics; Terminal selects the existing live PTY collection. Preserve QPSD identity, reveal, focus, close, MRU, and persistence behavior without duplicating editor or terminal runtimes.
---
id: QYFD
title: Make Find a persistent workspace-sidebar mode
status: active
priority: P0
complexity: hard
tracks:
- interaction-polish
- daily-driver-cutover
blocked_by:
- S01H
touches:
- crates/fresh-core/src/api.rs
- crates/fresh-core/src/hooks.rs
- crates/fresh-editor/plugins/live_grep.ts
- crates/fresh-editor/plugins/lib/finder.ts
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/workspace_sidebar.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-26T14:34:05.257976-04:00
---
Add a real Find mode to the workspace sidebar. Reuse Live Grep provider, cancellation, filtering, ignore, and result-navigation behavior rather than creating a second search engine. Keep query and results available while editing, route activation into the MRU editor, preserve keyboard/mouse access and constrained layouts, and make mode state honest across project/workspace changes. Do not ship an inert header label.
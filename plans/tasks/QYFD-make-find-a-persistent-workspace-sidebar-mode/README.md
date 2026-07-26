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
- crates/fresh-plugin-runtime/src/backend/quickjs_backend.rs
- crates/fresh-plugin-runtime/src/ts_export.rs
- crates/fresh-editor/plugins/live_grep.ts
- crates/fresh-editor/plugins/lib/fresh.d.ts
- crates/fresh-editor/locales
- crates/fresh-editor/src/app/workspace_find.rs
- crates/fresh-editor/src/app/workspace_changes.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/editor_accessors.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/input
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/test_api.rs
- crates/fresh-editor/tests/common/harness.rs
- crates/fresh-editor/tests/e2e/workspace_find.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-26T14:34:05.257976-04:00
---
Add a real Find mode to the workspace sidebar. Reuse Live Grep provider, cancellation, filtering, ignore, and result-navigation behavior rather than creating a second search engine. Keep query and results available while editing, route activation into the MRU editor, preserve keyboard/mouse access and constrained layouts, and make mode state honest across project/workspace changes. Do not ship an inert header label.
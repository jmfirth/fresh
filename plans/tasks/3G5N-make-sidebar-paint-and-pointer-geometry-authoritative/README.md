---
id: 3G5N
title: Make sidebar paint and pointer geometry authoritative
status: active
priority: P0
complexity: hard
tracks:
- desktop-frame
touches:
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/tests/e2e/file_explorer.rs
opened: 2026-07-23
started: 2026-07-23T03:28:27.698820-04:00
active_form: Unifying sidebar paint and pointer geometry
---
Create one semantic FileExplorerLayout for the sidebar outer rect, local header/actions, content origin, scrollbar, close control, and resize boundary, and make both renderer and mouse/hover routing consume the rendered value. Preserve current visuals and explorer behavior in this keystone; do not perform the desktop restyle yet. Prove left/right placement, constrained width, empty/loading/populated states, close/action clicks, resize, scrolling, and rendered-coordinate agreement. This removes the last known component-local geometry duplication before the sidebar becomes a desktop workspace.
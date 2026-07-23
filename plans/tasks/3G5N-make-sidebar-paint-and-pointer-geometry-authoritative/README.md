---
id: 3G5N
title: Make sidebar paint and pointer geometry authoritative
status: complete
priority: P0
complexity: hard
tracks:
- desktop-frame
touches:
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/tests/e2e/file_explorer.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/app/scrollbar_input.rs
- crates/fresh-editor/src/view/ui/mod.rs
- crates/fresh-editor/src/view/ui/layout.rs
opened: 2026-07-23
started: 2026-07-23T03:28:27.698820-04:00
closed: 2026-07-23
active_form: Unifying sidebar paint and pointer geometry
---
Create one semantic FileExplorerLayout for the sidebar outer rect, local header/actions, content origin, scrollbar, close control, and resize boundary, and make both renderer and mouse/hover routing consume the rendered value. Preserve current visuals and explorer behavior in this keystone; do not perform the desktop restyle yet. Prove left/right placement, constrained width, empty/loading/populated states, close/action clicks, resize, scrolling, and rendered-coordinate agreement. This removes the last known component-local geometry duplication before the sidebar becomes a desktop workspace.


## Outcome

- Added one cached `FileExplorerLayout` shared by sidebar paint, hover, clicks, resize, wheel routing, and trailing-slot hit testing. The right-side divider is now the workbench-adjacent left border and uses inverse drag direction.
- Selected-row theme recording and cursor placement now consume named `content_row`/`cursor_at` geometry. Header actions exclusively own the top row, while resize begins below it, so even a three-column right sidebar has disjoint close and resize targets.
- Expanded the footprint to the render/cache, click-handler, scrollbar-input, and UI re-export seams. After #70YY moved the web scene to `ShellLayout::file_explorer`, integration removed the obsolete `file_explorer_area` outer-rect projection; TUI input has no legacy path.
- Proof: pure left/right/constrained geometry tests, including the exact three-column right-sidebar precedence case; rendered-coordinate E2Es for close, both divider directions, and wheel scrolling; placement, loading, empty/body, populated, and constrained-width witnesses; the complete file-explorer E2E selection (98 passed, 5 ignored); `cargo check --all-targets`; `cargo clippy --all-features --all-targets`; formatting and Planner checks.

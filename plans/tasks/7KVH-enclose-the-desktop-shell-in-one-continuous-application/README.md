---
id: 7KVH
title: Enclose the desktop shell in one continuous application frame
status: active
priority: P0
complexity: epic
tracks:
- interaction-polish
- daily-driver-cutover
touches:
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/click_geometry.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/view/prompt.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/status_bar.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-25T19:08:44.417417-04:00
---
Make the terminal viewport read as one framed desktop application. Add one
quiet square perimeter around the workspace body; join sidebar, editor,
utility-panel, and split separators into it; align the menu above and the status
footer below to its interior axes; and make ShellLayout authoritative for every
inset, junction, hit target, editor viewport, scrollbar, overlay clamp, and PTY
size. This is one structural boundary, not a return to independently boxed
widgets or the rejected rounded border assembly.

The normal-height result must visibly preserve the TTT relationship: quiet
global menu, framed body, and low-noise status footer. The footer uses open
spacing and left/right collision priority rather than a filled band or its own
box. Transient command input may replace or sit immediately above that footer
without breaking the frame silhouette. Compact and 60x16 survival retain safe
geometry and never expose stale mouse or PTY rectangles.

Publish fixed 120x35, 92x40 Mosh-like, 80x24, and 60x16 evidence with sidebar
left/right, utility open/closed, editor/sidebar/panel focus, terminal-native and
explicit opaque themes, status pressure, prompt open, and modal overlay. Direct
visual review must compare against `/Users/jfirth/Desktop/ttt.png` and reject a
result whose only visible change is more border glyphs.

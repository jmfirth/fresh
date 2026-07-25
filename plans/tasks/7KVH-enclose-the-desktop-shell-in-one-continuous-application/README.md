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

## Fixed-cell target checkpoint (2026-07-25)

Pinned against `ttt.png`, the 0–24s TTT video contact sheet, and Fresh's
accepted terminal-host-blue 120x35/92x40 captures before production edits:

- At 120x35 with menu and status visible and no prompt, row 0 is the global
  menu, rows 1–33 are the square body perimeter, and row 34 is the open status
  footer. The perimeter content plane is `Rect(1, 1, 118, 32)`: its top row is
  intentionally shared with the existing selected-tab top-edge/air row, so
  the frame does not add a fourth stacked chrome row. With a one-row
  prompt, the perimeter becomes rows 1–32, prompt row 33, and status row 34;
  its content plane is `Rect(1, 1, 118, 31)`.
- At 92x40 the same relationship is menu row 0, perimeter rows 1–38, status
  row 39, with content `Rect(1, 1, 90, 37)`. At 80x24 it is menu row 0,
  perimeter rows 1–22, status row 23, with content `Rect(1, 1, 78, 21)`.
  At 60x16 it is menu row 0, perimeter rows 1–14, status row 15, with interior
  `Rect(1, 1, 58, 13)`; editor-first collapse still decides which optional
  regions inhabit that interior.
- `ShellLayout.main` is the body perimeter and `body_content` reserves its
  left/right/bottom cells while sharing the top adaptive-chrome axis.
  Explorer/workbench splitting happens only inside that plane. Status, prompt,
  and menu align to its left/right axes rather
  than spanning the terminal canvas. Zero/narrow geometry saturates safely.
- Painting uses exactly one `┌─┐ / │ │ / └─┘` boundary. The Explorer divider,
  editor split separators, and UtilityDock boundary terminate into it with
  square tees/corners where their axes meet. Existing tab baselines may replace
  perimeter cells only at deliberate joins; no nested region receives another
  full box.
- The body border consumes cells rather than overlaying content. Therefore
  split content, scrollbars, Explorer rows/actions/resize, overlay clamps,
  terminal mouse projection, and PTY rows/columns all derive from the inset
  workbench/explorer rectangles. The status remains unboxed and keeps its
  current left/right collision priority.

Reference observations: the TTT still places its menu wholly above the frame,
keeps the status wholly below it, and joins the sidebar/editor divider into the
frame at square top/bottom tees. Video samples at 2s (editing), 6s
(multicursor), 10s (Changes/diff), 14s (panel), 18s (terminal), and 22s
(modal/theme) retain that outer relationship while internal surfaces change.

---
id: S01H
title: Give the workspace sidebar a true local-mode header
status: active
priority: P0
complexity: hard
tracks:
- interaction-polish
- daily-driver-cutover
blocked_by:
- 7KVH
touches:
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/app/click_geometry.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-25T21:10:30.677077-04:00
---
Replace the floating File Explorer title treatment with a genuine TTT-inspired local mode header. Deliver a visible Explore mode, stable trailing actions, correct padding, focus, adaptive density, continuous baseline joints, and shared render/hit-test geometry. Preserve Fresh's superior tree behavior and do not add inert Find or Changes placeholders.

## Source candidate

- The accepted live geometry did not require another shell primitive:
  `ShellLayout` still resolves the shared one-/three-row chrome height and
  `FileExplorerLayout` remains the cached paint/input authority.
- `FileExplorerLayout` now names the selected mode, optional remote/filter
  context, stable trailing action rail, content, scrollbar, and resize edge.
  This is the peer-mode seam for #QYFD/#K16H; it does not duplicate or branch
  the explorer tree engine.
- Desktop paint always presents the real `Explore` mode. Normal density shares
  the document-tab top/side/open-baseline grammar; compact density is a flat,
  padded selected mode. The real close action stays pinned and mouseable.
- No Find/Changes placeholders, new configuration/preset, editor/LSP/terminal
  changes, second layout authority, or extra vertical row were introduced.

## Evidence and validation

Pending final source/proof commit identifiers. The permanent review publisher
records the `ttt.png` SHA-256, accepted #7KVH frame dependency, exact grid,
theme, focus, and before/after provenance for 120x35, 92x40, 80x24, and 60x16
scenes, including utility open/closed, left/right, focused/blurred, Auto and
forced Compact states. Exact cell geometry and a rendered mouse flow cover the
selected-mode contour and trailing close action together.

Keep this task active for independent/root review and Justin's live acceptance.

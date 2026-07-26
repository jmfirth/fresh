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
active_form: Reviewing the Explore local-mode header candidate
commits:
- 528530572
- 1632a95f7
tests:
- view::ui::layout::tests (9 passed)
- layout_geometry (63 passed)
- focused Explore render/focus/compact/right/action E2E (4 passed)
- slow-build placeholder chrome E2E (1 passed)
- canonical palette-independent focus/boundary E2E (1 passed)
- visual_regression (20 passed, 10 ignored)
- sidebar_header_publish_review_pack (1 passed; ignored publisher run explicitly)
- cargo fmt --all -- --check
- cargo check -p fresh-editor --all-targets
- planner check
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

Source `528530572` and proof `1632a95f7` publish 13 deterministic text/SVG
steps with manifests. They record `ttt.png` SHA-256
`16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e`,
the accepted #7KVH dependency, exact grid/theme/focus, and before/after
provenance for 120x35, 92x40, 80x24, and 60x16 scenes. The matrix includes
utility open/closed, left/right, focused/blurred, Auto and forced Compact,
terminal-native, dark, light, and high-contrast states. Exact cell assertions
and a rendered mouse flow cover the selected-mode contour and trailing close
action together.

Direct inspection compared the normal, focused, compact, Mosh/right, light,
utility-panel, and survival SVGs with `/Users/jfirth/Desktop/ttt.png` and the
accepted #7KVH frame. The candidate reads as one shared local-mode/document-tab
band: Explore owns a deliberate selected opening, the close action remains
quiet and pinned, left/right junctions remain continuous, compact does not fake
side walls, the sidebar stays subordinate to editor content, and 60x16 removes
the whole sidebar under the existing survival policy rather than clipping a
partial header. No independent sidebar box or perimeter-heavy #56C4 grammar
reappears.

Keep this task active for independent/root review and Justin's live acceptance.

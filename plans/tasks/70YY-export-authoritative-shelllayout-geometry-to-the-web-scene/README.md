---
id: 70YY
title: Export authoritative ShellLayout geometry to the web scene
status: complete
priority: P0
complexity: hard
tracks:
- shell-foundation
blocked_by:
- 45J3
touches:
- crates/fresh-editor/src/webui/mod.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/src/app/render.rs
- web-ui/js/10-core.js
- web-ui/css/90-cosmos.css
- web-ui/css/92-theme-macos.css
- web-ui/css/94-theme-compact.css
- web-ui/css/95-theme-winamp.css
- web-ui/test/drive.mjs
opened: 2026-07-23
started: 2026-07-23T02:23:29.892656-04:00
closed: 2026-07-23
active_form: Exporting shell geometry to the web scene
---
Make the semantic web scene consume the last-rendered ShellLayout instead of reconstructing menu/workbench/explorer rectangles heuristically from editor_content_area. Preserve web-native chrome suppression and the existing semantic renderer contract. Export only geometry that was actually painted; handle hidden menu/status, left dock, left/right explorer, constrained and zero-sized frames without a second layout computation. Remove obsolete aliases only if no native consumer remains after #4E8X; otherwise leave an explicit follow-up. Add fixed-rectangle scene-parity assertions at 120x35, 80x24, and constrained/hidden-chrome states. Run focused scene/web tests, fmt, fresh-editor check/clippy as applicable, and Planner check. Bail on any product styling or browser-JS redesign; this task is geometry parity only.

## Outcome

`scene_json` now reads `WindowLayoutCache::shell_layout` after the real
Ratatui frame renders and exports the menu rectangle from that exact value. It
no longer derives menu geometry from `editor_content_area`. `file_explorer_view`
and `status_view` likewise consume the cached shell rectangles, while retaining
their existing semantic models for tree rows and status segments. Zero-area
rectangles are omitted from the scene so the browser never receives a phantom
chrome hit target.

The only `render.rs` change clears the status semantic/hit-test cache at the
start of every frame. A subsequently hidden or popup-suppressed status row can
therefore not leak the preceding frame's rectangle to the scene or mouse
input. It does not alter shell composition. `file_explorer_area` and
`editor_content_area` remain native transitional aliases because #4E8X still
owns their other consumers.

The scene witness serializes and asserts exact geometry for a materialized
left explorer at 120x35, a right explorer at 80x24, hidden menu/status after a
visible frame, a constrained 3x2 frame, and a zero-sized frame. It also proves
the first pane tab bar starts at the cached workbench rectangle in each
paintable scenario.

## Validation

- `cargo test -p fresh-editor --features web --test scene_parity --no-fail-fast` — 2 passed.
- `cargo check -p fresh-editor --features web --all-targets` — passed (pre-existing warnings only).
- `cargo clippy -p fresh-editor --features web --all-targets --no-deps` — passed (pre-existing warnings only).
- `cargo fmt --all -- --check`, `git diff --check`, and `planner check` — passed.

## Rework outcome

The browser shell had retained an obsolete compensating assumption: Cosmos and
Winamp clipped the menu bar by the dock's width even though the server now
emits the menu's `ShellLayout` rectangle already offset past that dock. The
second offset visibly removed the first dock-width portion of the menu. The
`--clip-left` bridge variable and its theme rules are removed; the existing
native placement from `regions.menubar` is now the only offset.

The scene parity witness now mounts a real left dock alongside the explorer at
120×35 and asserts the dock, menu, explorer, workbench/tab bar, and status
rectangles exactly. It distinguishes the dock's 31-cell native content rect
from its one-cell divider and therefore proves the 32-cell shell boundary. A
return to the old `editor_content_area` menu heuristic would fail this test.
The browser test checks both default Cosmos and Winamp: each semantic region
starts at the expected dock/workbench boundary, the menubar DOM box matches
the server rect, and its computed `clip-path` is `none` after entrance motion
settles.

### Rework validation

- `cargo test -p fresh-editor --features web --test scene_parity --no-fail-fast` — 3 passed.
- Focused real-browser WebUI bridge check at 1280×960 — Cosmos and Winamp geometry assertions both passed.
- `cargo check -p fresh-editor --features web --all-targets` and `cargo clippy -p fresh-editor --features web --all-targets --no-deps` — passed with pre-existing warnings only.
- `cargo fmt --all -- --check`, `git diff --check`, and `planner check` — passed.

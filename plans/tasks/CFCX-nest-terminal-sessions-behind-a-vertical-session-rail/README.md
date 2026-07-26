---
id: CFCX
title: Nest terminal sessions behind a vertical session rail
status: active
priority: P0
complexity: hard
tracks:
- bottom-panel
- daily-driver-cutover
blocked_by:
- VYAF
touches:
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/utility_dock.rs
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/terminal_session_rail.rs
- crates/fresh-editor/tests/e2e/terminal.rs
- crates/fresh-editor/tests/e2e/terminal_panel.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/e2e/daily_driver.rs
- crates/fresh-editor/tests/workspace_virtual_buffer_clobber.rs
- crates/fresh-editor/src/server/tests.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
- crates/fresh-editor/src/app/buffer_close.rs,crates/fresh-editor/src/app/editor_accessors.rs,crates/fresh-editor/src/app/render.rs,crates/fresh-editor/src/app/types/hover.rs,crates/fresh-editor/src/app/types/layout.rs,crates/fresh-editor/src/input/command_registry.rs,crates/fresh-editor/src/input/commands.rs,crates/fresh-editor/src/view/scene.rs,crates/fresh-editor/src/view/ui/mod.rs,crates/fresh-editor/src/view/ui/split_rendering/layout.rs,crates/fresh-editor/src/view/ui/split_rendering/mod.rs,crates/fresh-editor/src/view/ui/split_rendering/orchestration/mod.rs,crates/fresh-editor/src/webui/mod.rs,crates/fresh-editor/tests/e2e/mod.rs,crates/fresh-editor/tests/e2e/terminal_panel.rs
opened: 2026-07-25
started: 2026-07-26T00:33:24.452929-04:00
active_form: Reviewing the vertical Terminal session-rail candidate
commits:
- d0fcf659c
- 4e22a687b
- 011d14ac9
tests:
- terminal_session_rail unit tests (2 passed)
- layout_geometry (69 passed)
- scene_parity --features web (8 passed)
- terminal_panel lifecycle/pointer/palette E2E (2 passed)
- terminal active-buffer restore E2E (1 passed)
- terminal exit retains scrollback E2E (1 passed)
- workspace_virtual_buffer_clobber (37 passed)
- named daemon plural-terminal detach/reattach (1 passed)
- daily_driver (3 passed)
- visual_regression (20 passed, 12 ignored)
- terminal_session_rail_publish_review_pack (1 passed; ignored publisher run explicitly)
- cargo fmt -- --check
- cargo check -p fresh-editor --all-targets
- cargo build -p fresh-editor --bin fresh
- planner check
---
Within the Terminal utility mode, move plural live PTYs from the top-level horizontal utility strip into a narrow vertical session-tab rail. Reuse existing PTY buffers and lifecycle state; support create, select, close, dirty/live survival, restore, mouse and keyboard access, narrow layouts, and exact shared painting/hit-test/PTY geometry.

## Source candidate

Source `d0fcf659c` nests plural live PTYs behind the accepted `Terminal`
utility mode without introducing another terminal runtime, dock leaf, or
persisted layout authority.

- Zero or one terminal spends no cells. With two or more live PTYs, a quiet
  six-cell rail presents stable creation-order ordinals, a non-color active
  marker, and one structural separator. Ten-session proof shows active-centered
  overflow with truthful arrows.
- `SplitContentLayoutInputs.leading_content_inset` is the common authority for
  paint, PTY grid sizing, cursor/mouse translation, selection, and horizontal
  scrollbar geometry. The rail's cached item rectangles drive click, hover,
  wheel, native paint, and scene export.
- The panel's `+` still creates a real dock PTY. Mouse selection and the
  existing Next/Previous Buffer palette actions switch only between terminal
  sessions while Terminal owns the dock, leaving Output and Issues fixed peers.
- Closing a terminal prefers the MRU surviving terminal before heterogeneous
  utility targets. Collapse, constrained survival, growth restoration, and
  workspace restore continue to derive from Fresh's existing buffer, terminal,
  split, and dock state; no duplicate lifecycle or session state was added.
- Rail allocation requires enough height for useful identities and enough
  width to retain at least twenty PTY columns. At 60x16 the existing
  editor-first survival policy removes the panel and rail entirely rather than
  leaving stale cells.

The eight-scenario review pack covers terminal-host 120x35, Mosh-like 92x40,
80x24, 60x16 survival, opaque dark/light, high contrast, and ten-session
overflow. The generated snapshots, SVGs, and provenance manifests are under
`crates/fresh-editor/tests/common/snapshots/` and
`crates/fresh-editor/docs/visual-regression/`. Direct SVG inspection confirmed
that the rail remains visually subordinate to Terminal, preserves a large PTY
plane, disappears cleanly in survival, and remains legible across the palette
matrix.

The all-features clippy invocation reaches two pre-existing denied
`let_underscore_must_use` findings in `app/utility_dock.rs` from parent commit
`1bf2c53e49`; this task does not alter those expressions. The task remains
active for independent source/visual review, integration, and live terminal
acceptance.

## Independent review correction

Independent review scored the published visual evidence 19/20 but held the
candidate for lifecycle correctness: the rail and selection paths were still
able to infer sessions from terminal presentation metadata after a PTY had
exited. Correction `011d14ac9` makes the process-backed terminal binding and
live manager handle the single authority consumed by rail paint/input/scene,
Terminal selection and cycling, close MRU, and non-paint PTY relayout.

Semantic exit coverage now proves active 2→1, last-live 1→0, inactive exit,
Output/Issues coexistence, stale-hit removal, and retained read-only dead
scrollback. Explicit Show Terminal with only dead scrollback creates a fresh
PTY. Persistence coverage restores three dock terminals in exact tab order
with active identity, backing identities, geometry, and close MRU intact. A
real named `EditorServer` witness opens plural terminals through the control
channel, detaches, reconnects to the same daemon, and verifies both identities
and navigation survived. Pointer proof now clicks cached rail geometry and
asserts buffer identity rather than finding a UTF-8 glyph byte offset.

The correction changes no intended pixels: the complete visual suite and the
ignored #CFCX publisher pass against the existing eight-scene evidence pack.
The previously stale daily-driver assertions were also repaired and now pass
3/3. #CFCX remains active for re-review, integration, and Justin's live
acceptance.

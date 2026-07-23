---
id: '4659'
title: Make transient desktop surfaces feel like one shell
status: complete
priority: P0
complexity: epic
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/view/prompt.rs
- crates/fresh-editor/src/view/popup.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/tests/e2e/prompt.rs
- crates/fresh-editor/tests/e2e/search.rs
- crates/fresh-editor/tests/e2e/live_grep.rs
- crates/fresh-editor/tests/e2e/explorer_context_menu.rs
- crates/fresh-editor/tests/e2e/lsp_completion_popup_behavior.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/visual_testing.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- web-ui/js/60-popups.js
- web-ui/js/70-panels.js
- web-ui/css/50-popups.css
- web-ui/css/60-polish.css
- web-ui/test/drive.mjs
- crates/fresh-editor/src/view/ui/file_browser.rs
- crates/fresh-editor/tests/e2e/file_explorer.rs
- web-ui/css/35-editor.css
- web-ui/js/50-palette.js
- web-ui/js/65-widgets.js
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/e2e/terminal.rs
opened: 2026-07-23
started: 2026-07-23T15:29:05.056358-04:00
closed: 2026-07-23
active_form: Unifying transient desktop surfaces
---
Bring the existing prompt, picker, popup, context-menu, and core
empty/loading/error states into the ratified desktop-shell grammar without
changing their content models. The accepted desktop frame proves Quick Open,
but the live tree still has several older prompt and popup presentations and no
permanent desktop review evidence for the common transitional states. A daily
driver must not visibly fall back into another shell when a command asks a
question or an async surface has no rows yet.

## Product outcome

- Single-line input, search/replace options, and confirmations use the existing
  one-row transient command surface above the persistent status row and reserve
  no cells while closed.
- Selection-heavy discovery surfaces use the existing centered, bounded overlay
  grammar established by Quick Open. Live Grep, file/project selection, and the
  representative prompt families clamp and degrade coherently at 120x35,
  80x24, and 60x16 without reflowing the workbench beneath them.
- Cursor popups, code-action/completion lists, status/action popups, tab and
  explorer context menus, and their hover/selected/disabled states use one
  restrained spacing, boundary, and focus vocabulary. Anchored surfaces remain
  anchored; this is not a command-palette-shaped hammer for every popup.
- The file-explorer empty, loading, and error states and representative empty
  overlay/result states retain their populated content origin, remain readable
  in dark and light themes, and expose the same semantic state to the browser.
- Keyboard and mouse interaction, dismissal, modality, selection, scrolling,
  and z-order continue to use the existing prompt/popup/content machinery.

Treat the accepted #ETV8 Quick Open and #8YZW frame/panel packs as the before
baseline. Reuse cached painted rectangles for input and web semantic actions;
do not introduce a parallel overlay layout authority or shell-specific copies
of feature content.

## Empirical acceptance

1. Add public-flow E2E journeys for a single-line search/replace command row, a
   selection overlay, Live Grep with preview, completion or code action, an
   explorer or tab context menu, and explorer empty/loading/error. Exercise
   keyboard and pointer entry, hover/selection, outside dismissal, modal
   precedence, and first/last visible rows without reading editor internals.
2. At 120x35 and 80x24, prove shared axes, stable content origin, no clipped
   actionable cells, and exact rendered/hit rectangles. At 60x16, prove safe
   clamping, editor-first survival, and no off-screen or click-through target.
3. Prove TUI/web scene and action parity for every changed native surface. Web
   may render native HTML/CSS, but it may not infer different rectangles,
   visibility, focus, or action policy.
4. Publish a compact review pack: the unchanged canonical matrix plus only the
   new representative dark states and light focus/boundary witnesses. Inspect
   the SVGs directly; require the visual-constitution rubric (>=17/20, no zero
   in silhouette/sidebar/axes/focus/modality) and no regression in the accepted
   Quick Open composition.
5. Run focused prompt/popup/context-menu/explorer suites, `layout_geometry`,
   `scene_parity --features web`, the canonical desktop suite, and the relevant
   browser actions. Production behavior that already has stronger coverage
   must remain byte/behavior compatible unless this brief explicitly changes
   its presentation.

## Review shape and boundaries

Use one independent Terra `xhigh` reviewer for the combined cross-layer source,
interaction evidence, and visual-rubric verdict. Escalate only a marginal
visual verdict or a genuine Tier-C boundary to root/Justin. This task is Tier B
while it stays inside the ratified command row, overlay, anchor, focus, and
survival contracts.

Defer plugin-specific content redesign, Settings/Keybinding Editor redesign,
new sidebar modes, core Output semantics, `panelId` namespacing, plugin virtual
content persistence, the Orchestrator widget-dock composition decision, GUI
backend styling, and browser pixel matching. Bail if the work needs a new
persistent row, changes the shell axes/canonical grids/focus grammar/collapse
order, replaces the prompt or popup model, or changes feature semantics merely
to make a screenshot convenient.

## Author handoff (2026-07-23)

Source candidate: `9768d1d736a3dbfd915311e74423bde5f1f38e6c`

- Desktop Open File, Switch Project, and Save As now mount the existing
  `FileOpenState`/`FileBrowserLayout` in the accepted centered picker. The
  cached outer, command-input, result-list, and scrollbar rectangles are shared
  by paint, mouse routing, scene projection, and native web presentation.
- Anchored popups and explorer/tab context menus project their painted boundary,
  focus/transient/bordered state, close action, and action-row rectangles. TUI
  focus/selection gains a bold non-color cue; web consumes those rectangles
  directly. Explorer loading/error placeholders retain the populated tree's
  content origin.
- Updated the duplicate browser assertion that explicitly required Open File to
  have no `outerRect`/`listRect`, render `.palette.input-only`, and hug the grid
  bottom. It now requires one centered `browserRect == outerRect`, contained
  input/list rectangles, no duplicate native palette, and exact cell-to-pixel
  browser geometry.

Validation:

- `cargo fmt -- --check`
- `cargo check --all-targets`
- `cargo clippy --all-features --all-targets` (passes with existing warnings)
- focused Open File canonical-size, prompt-transition, context-menu, completion,
  Live Grep, explorer loading/error, and canonical desktop E2E tests
- `cargo test -p fresh-editor --test scene_parity --features web` (8 passed)
- `cargo test -p fresh-editor --test layout_geometry` (63 passed)
- `cargo check -p fresh-editor --features web`
- changed JavaScript and browser-driver syntax checks
- `web-ui/test/run.sh`: all picker/popup/context-menu/explorer assertions pass;
  broad run remains non-green only in unrelated #E070 terminal interactions
  (two Ctrl+Space assertions and Alt-drag selection). One of two runs also had
  the existing terminal path-link probe time out; it passed the preceding run.
- `planner check`

The task remains active for independent source review and the requested visual
rubric/review pack. No final SVG artifact pack was generated or published in
this wave. No Tier-C boundary was crossed.

## Source rework after review (2026-07-23)

Correction candidate: `0f539345c3fbf5300a91d17192ca6678cfebd357`

The first review correctly found that an overlay-marked structured file picker
was reaching generic overlay suggestion scrolling before `FileOpenState`, and
that early terminal mouse forwarding recognized only Quick Open. The correction
keeps the shared overlay geometry while fixing the owning input boundary:

- FileOpenState receives wheel events over its cached browser rectangle before
  generic prompt suggestion scrolling. The public wheel test now proves the
  visible file window advances and returns to its first row.
- The existing `overlay_prompt_active` predicate now gates outside-card routing
  and alternate-screen terminal mouse forwarding for all overlay prompts.
  A public terminal E2E places a mouse-reporting alternate-screen terminal
  under Open File, proves outside input is swallowed, then selects and opens a
  visible picker row through the real mouse/action flow.
- The structured browser no longer registers itself as a generic suggestions
  popup, so its own file-row click handler remains reachable. Its command-band
  offset is now applied consistently to navigation, header, list, and scrollbar
  rectangles; this also restores the visible navigation rows.

Rework validation:

- `cargo fmt -- --check`
- `cargo check --all-targets`
- all 24 `e2e::file_browser` tests
- `e2e::terminal::file_picker_click_beats_mouse_capturing_terminal`
- `e2e::prompt::desktop_file_picker_is_centered_modal_at_canonical_sizes`
- `scene_parity --features web` (8 passed)
- `layout_geometry` (63 passed)
- `cargo check -p fresh-editor --features web`
- `web-ui/test/run.sh`: 171 passed; only unrelated #E070 terminal-area
  assertions remained (two Ctrl+Space, Alt-drag selection, and the known
  Ctrl-hover/path-link flake in this run). All picker/popup/menu assertions
  passed.
- `planner check`

No visual evidence was generated. The task remains active pending source
re-review before any review-pack work.

## Final visual evidence (2026-07-23)

Evidence commit: `eca0dce3a83ae54faf10429e51e2708207f68267`

The final pack is tied to corrected source
`0f539345c3fbf5300a91d17192ca6678cfebd357` and source-review handoff
`be8ccdcec8ab2c96afedebe3bdb1bc7d84d55b46`. It adds six SVGs and six
matching `insta` snapshots across dark 120x35, light 80x24, and dark 60x16,
plus three manifests, three generated flow documents, and
`TRANSIENT_SURFACES_4659_REVIEW.md`. The accepted #ETV8 canonical matrix and
#8YZW artifacts remain unchanged.

The witnesses cover the one-row Go to Line command surface, selected centered
Open File in dark and light themes, an anchored explorer context menu, the
explorer loading state at the populated tree origin, and constrained-width
picker survival. Every SVG was rasterized and inspected directly. The
transferred visual-constitution rubric scores 19/20, with the sole deduction
for low-priority navigation-label truncation at 60x16. No criterion is zero,
including silhouette, sidebar, axes, focus, and modality; there is no hard
acceptance failure or Quick Open composition regression.

Evidence validation:

- `INSTA_UPDATE=always cargo test -p fresh-editor --test e2e_tests transient_surfaces_publish_review_pack -- --ignored`
- `INSTA_UPDATE=no cargo test -p fresh-editor --test e2e_tests transient_surfaces_publish_review_pack -- --ignored`
- `cargo test -p fresh-editor --test e2e_tests visual_regression::canonical_desktop` (8 passed; publication generator ignored)
- `cargo fmt -- --check`
- manifest audit: all `after_commit` values equal the corrected source and all
  review references equal the source-review handoff
- artifact audit: exactly six SVGs and six snapshots; SHA-256 values are
  recorded in `TRANSIENT_SURFACES_4659_REVIEW.md`

The evidence commit changes tests and review artifacts only. Production source
remains frozen, task status remains active, and the final evidence runs had no
unrelated failures. The earlier broad browser run's unrelated #E070 failures
were not rerun as part of this evidence-only step.

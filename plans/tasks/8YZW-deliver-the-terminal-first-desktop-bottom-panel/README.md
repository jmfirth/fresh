---
id: 8YZW
title: Deliver the terminal-first desktop bottom panel
status: complete
priority: P0
complexity: epic
tracks:
- bottom-panel
- visual-language
blocked_by:
- 732W
- ETV8
touches:
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/src/app/types/hover.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/src/webui/mod.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/visual_testing.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- web-ui/js/30-render.js
- web-ui/js/45-tabs.js
- web-ui/css/20-chrome.css
- web-ui/css/60-polish.css
- web-ui/test/drive.mjs
- crates/fresh-editor/src/app/editor_accessors.rs
- crates/fresh-editor/tests/layout_geometry.rs
opened: 2026-07-23
started: 2026-07-23T12:32:08.355226-04:00
closed: 2026-07-23
active_form: Delivering the terminal-first bottom panel
commits:
- 0e3bf712e
- 3ff3ee2c6
- 17e774c88
tests:
- layout_geometry (54 passed)
- scene_parity --features web (6 passed)
- canonical_desktop (10 passed, publication generator ignored)
- web-ui/test/run.sh bottom-panel DOM action section (4 passed)
---
Render and interact with the first intentional desktop bottom panel using BottomPanelPresentation and the existing UtilityDock/TerminalBuffer machinery. The panel spans only the workbench, adapts the utility leaf’s one tab strip into its compact header, and shares that rendered geometry for selection, collapse, actions, focus cues, resize drag, and mouse hit testing. Opening Terminal in Dock reveals/reuses the panel; collapse retains PTY/buffer state and restores editor focus. Terminal grid and mouse reporting must match final content geometry across resize and auto-collapse. Capture paired editor-focused/panel-focused 120x35 scenes, constrained 80x24, desired-open 60x16 effective collapse, dark matrix and representative light focus/boundary assertions. Require independent visual critic PASS. Do not generalize Problems/References/Output arbitration yet or add a second terminal model.

## Ratified implementation contract

Keep the panel as the existing root-level `SplitRole::UtilityDock` leaf; do not
carve a second region from `ShellLayout`. Introduce a named tab-bar presentation
(`Document` / `BottomPanel`) and adapt the existing one-row utility tab strip.
The panel has one shared separator, one header row, then terminal content. Its
10-row default, 5-row minimum, protected 8-row editor content, workbench axis,
and 60x16 effective collapse are unchanged.

The bottom-panel header reserves a fixed five-cell trailing action rail before
tab layout. `+` invokes the existing new-terminal-in-dock semantics. `▾`
explicitly collapses presentation without destroying the leaf, tabs, buffers,
scrollback, PTYs, selection, or preferred height. Per-tab `×` remains the
destructive terminal-close action; generic maximize and close-split controls do
not appear for this role. This distinct glyph/lifecycle assignment is a Tier-B
orchestrator decision, not a new product fork.

All transitions pass through the existing presentation/relayout/focus
authorities. Opening a terminal in an existing user-collapsed dock must settle
visibility and focus coherently; automatic narrow collapse retains editor focus
and restoration never steals it. Header, separator, and action cells never
forward to the PTY. Cached painted geometry owns native mouse and web semantic
actions; web exports the presentation kind, focus/boundary state, and exact
action rectangles rather than inferring them.

Required discriminating witnesses cover existing-collapsed + open-terminal at
roomy and 60x16 sizes, growth restoration identity/no-focus-steal, collapse from
editor and panel focus, destructive tab close versus nondestructive collapse,
disjoint tab/action rails under overflow, separator resize agreement with PTY
content geometry, first/last PTY mouse coordinates, modal precedence, and web
scene/action parity. Republish the canonical 12-scene matrix from integrated
before commit `d24cbd733`, plus one dark pointer-driven flow for action hover,
new terminal, separator hover/drag to minimum, and collapse. Require independent
source review and visual PASS (>=17/20, with full axes, hierarchy, focus, and
survival scores).

Bail only if implementation requires a second shell carve, extra header row,
changed 10/5/8 sizing policy, split-ratio persistence, a second terminal model,
new utility arbitration from #QPSD, a permanent compatibility surface, or
web-only geometry policy.

## Outcome

The existing UtilityDock now presents as an intentional terminal-first desktop
bottom panel without creating a new shell carve or terminal runtime. Its compact
one-row header reserves a stable `+` / `▾` action rail, preserves semantic
terminal tabs and destructive per-tab close, suppresses generic split controls,
and routes native and web actions through the same cached geometry. Collapse is
nondestructive; narrow survival, focus restoration, resizing, PTY dimensions,
and terminal-relative mouse forwarding share the existing authorities.

Independent source review returned PASS after one proof-only correction. The
independent visual critic returned PASS at 19/20 with full scores on axes,
editor/utility hierarchy, non-color focus, and constrained survival. The new
browser DOM action path passes. The full browser suite retains two failures
identical at pre-task commit `6eaeadcdd`; follow-up #E070 owns that existing
terminal-interaction witness instability rather than hiding it in this closure.

---
id: QPSD
title: Unify utility selection and reveal policy in the bottom panel
status: complete
priority: P1
complexity: hard
tracks:
- bottom-panel
blocked_by:
- 8YZW
touches:
- crates/fresh-core/src/hooks.rs
- crates/fresh-plugin-runtime/src/ts_export.rs
- crates/fresh-editor/src/services/async_bridge.rs
- crates/fresh-editor/src/services/lsp/async_handler.rs
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/utility_dock.rs
- crates/fresh-editor/src/app/mod.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/plugin_commands.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/buffer_close.rs
- crates/fresh-editor/src/app/buffer_groups.rs
- crates/fresh-editor/src/app/active_focus.rs
- crates/fresh-editor/src/app/types/bottom_panel.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/lsp_requests.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/plugins/lib/finder.ts
- crates/fresh-editor/plugins/lib/fresh.d.ts
- crates/fresh-editor/plugins/diagnostics_panel.ts
- crates/fresh-editor/plugins/search_replace.ts
- crates/fresh-editor/plugins/live_grep.ts
- crates/fresh-editor/plugins/find_references.ts
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/workspace_virtual_buffer_clobber.rs
- crates/fresh-editor/tests/fixtures/large.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
opened: 2026-07-23
started: 2026-07-23T13:32:01.978310-04:00
closed: 2026-07-23
active_form: Unifying bottom-panel utility policy
---
Extend the proven terminal-first panel policy to diagnostics/problems, references, output, quickfix, search/replace, and plugin virtual buffers that already target SplitRole::UtilityDock. Define one arbitration rule for selecting/reusing tabs, whether each command reveals and/or focuses the panel, returning to the previous utility, close behavior, and grouped utility buffers. Preserve existing buffers, plugin modes, scroll state, and singleton role. Add command-by-command behavior tests and do not introduce shell-specific copies of utility content or widget-dock semantics.

## Ratified utility-target policy

Add one host-owned utility-target authority around existing `TabTarget::{Buffer,
Group}` and the singleton `SplitRole::UtilityDock`; do not add content-specific
selection state to `BottomPanelPresentation`. Use named activation intent such
as `UpdateOnly`, `RevealSelect`, and `RevealSelectFocus`, not boolean parameter
combinations. Existing `SplitViewState.active_target` and focus history own
selection and MRU.

| Producer/action | Identity and creation | Reveal/select/focus policy |
|---|---|---|
| Open terminal / header `+` | Always create a terminal tab in the singleton leaf | Reveal, select, focus if effectively visible |
| Problems / Diagnostics | Stable runtime singleton `panelId` | Explicit show reveals/selects/focuses; passive updates never do |
| References / Implementations | Stable singleton; replace generation for nonempty results | Nonempty explicit result reveals/selects/focuses; zero/error updates an existing result if present and reports status without creating/revealing |
| Quickfix export | Stable singleton; replace result generation | Reveal/select/focus; repeat export never duplicates |
| Search/Replace | Reuse its singleton widget/buffer identity | Explicit start reveals/selects/focuses and preserves mode/view identity |
| Named/plugin Output channel | Stable `panelId` | Explicit show reveals/selects/focuses; background append/update never does |
| Generic utility with `panelId` | Reuse exact buffer | Explicit create/show reveals/selects/focuses |
| Anonymous generic utility | Create a distinct ephemeral tab | Reveal/select/focus |
| Content/background update | Reuse existing target | Never reveal, select, or steal focus |

Resolve a live `panelId` before the existing-dock creation branch. Stable
identity is `panelId`, never label or mode. Re-show preserves buffer ID, plugin
mode/state, viewport, and scroll; a new result generation may reset its own body
selection without recreating or reordering the tab. Terminal instances remain
plural and live. Terminals stay in creation order; stable utilities stay in
first-open order. Groups remain atomic existing tabs and are not flattened into
a synthetic Results group.

Result activation opens/navigates in the MRU nonutility editor leaf, focuses
that editor, and leaves the panel visible. Diagnostics, References, and Quickfix
must not destroy the dock merely because a result was chosen. `ShowBuffer` for
a dock-owned target routes back to its owning dock rather than copying it into
the active editor.

Target close (`×`, `q`, or utility-specific close) removes only that buffer or
group and fires normal lifecycle hooks. If the dock owns focus, select the
newest live target from its own focus history, then an adjacent target. If an
editor owns focus, preserve editor focus and the dock's current selection.
Remove the UtilityDock leaf only after its final target closes, returning to the
MRU editor. Collapse remains nondestructive and distinct from close.

Workspace persistence must retain the dock and every durable terminal/file tab
behind a selected runtime-only virtual utility. Choose a durable selected/fallback
target when serializing the leaf; do not persist or reconstruct plugin virtual
content or groups.

## Scope decisions and proof

References' already-declared `useUtilityDock` path is activated for nonempty
results. Core shell-command output remains its current editable editor buffer;
this task supports only existing opt-in named/plugin output channels and must
not invent an Output product, history model, or streaming policy. Passive
diagnostics/build/output updates never auto-reveal. The final-target state is no
dock, not an empty placeholder. `panelId` remains globally scoped for compatibility;
plugin namespacing is deferred.

Discriminating tests must exercise each supported producer with no dock,
another selected utility, user collapse, survival collapse, repeated stable ID,
background refresh, active/inactive/final close, MRU return, terminal↔utility
round trips, atomic groups where supported, and save/restore with a selected
virtual utility over a durable terminal. Add command-specific Problems,
References, Quickfix, Search/Replace, and generic plugin witnesses. Prove
120x35/80x24 header selection/close and 60x16 no-focus-steal, plus native/web
scene geometry parity.

Republish the canonical matrix with heterogeneous `Terminal`, `Problems`, and
`References` labels in panel scenes while nonpanel scenes remain byte-identical.
Add a dark arbitration sequence: terminal active → Problems → References →
close References → MRU Problems → still-live terminal. Keep the accepted one
row, `+` / `▾` rail, overflow, workbench axis, 10/5/8 sizing, and focus grammar.
Require independent source review and visual PASS.

Bail for root/Justin if implementation requires inventing/migrating core Output,
persisting plugin utility contents, public role-capable group APIs, namespacing
`panelId`, a new empty-panel state, extra rows/controls, a second dock runtime,
or any change to the accepted shell geometry and survival policy.

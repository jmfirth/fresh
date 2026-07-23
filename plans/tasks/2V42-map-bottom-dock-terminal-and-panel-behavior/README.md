---
id: 2V42
title: Map bottom dock, terminal, and panel behavior
status: complete
priority: P0
complexity: hard
touches:
- plans/tasks/2V42-map-bottom-dock-terminal-and-panel-behavior/README.md
opened: 2026-07-23
started: 2026-07-23T01:11:58.634129-04:00
closed: 2026-07-23
active_form: Mapping dock and terminal behavior
---

## Finding

Fresh already has the right **content primitive** for a desktop bottom panel: a
root-level horizontal split leaf tagged `SplitRole::UtilityDock`. It can host a
real PTY-backed terminal or a virtual-buffer utility, has native tab/view/scroll
state, follows normal split sizing, and persists with workspace layout. It is
not a persistent shell-owned region yet: it is created on demand and is a normal
member of the split tree.

Conversely, the existing feature called a **dock** is not a reusable bottom
panel. It is an Orchestrator-driven, full-height *left* widget-panel column,
carved out before all editor chrome. It owns an editor-global overlay slot,
special focus/resize/mouse behavior, and plugin-specific feedback-loop guards.
Do not repurpose that mechanism for the desktop bottom panel.

The desktop shell should therefore promote the existing `UtilityDock` role into
an intentional bottom region, while continuing to render its existing terminal
and virtual-buffer contents. That reuses Fresh's one terminal model and one
split/panel model rather than inventing either a second PTY surface or a
parallel editor-pane hierarchy.

## What exists today

### 1. Split-tree utility dock: the relevant bottom-area primitive

`SplitRole::UtilityDock` is a singleton role on a normal `SplitNode::Leaf`.
The role description explicitly names diagnostics, search/replace, terminal,
quickfix, and other panel-like utilities as occupants that swap into one leaf
([`view/split.rs:65-91`](../../../crates/fresh-editor/src/view/split.rs#L65)).
`SplitManager::split_root_positioned` exists specifically to create it as the
second child of the root so it spans the full width below pre-existing vertical
editor panes ([`view/split.rs:1285-1305`](../../../crates/fresh-editor/src/view/split.rs#L1285)).
The corresponding internal architecture document confirms the binary split tree
reserves a one-cell separator and supports fixed-size children, and that the
root-split path was added for this full-width-bottom behavior
([`docs/internal/buffers-splits-undo.md:56-82`](../../../docs/internal/buffers-splits-undo.md#L56)).

Opening a terminal in this region (`OpenTerminalInDock`) first reuses the tagged
leaf if present. Otherwise it spawns a normal PTY and terminal buffer, creates a
horizontal root sibling, inserts standard `SplitViewState`, tags the leaf, and
enters ordinary terminal key context
([`app/input.rs:3132-3234`](../../../crates/fresh-editor/src/app/input.rs#L3132)).
This is exactly the desired ownership model: a terminal is a terminal buffer in
a split; the shell only chooses its region.

The same role can route plugin-created virtual buffers. The dispatcher attaches
to an existing role leaf, or root-splits, configures a normal split view, and
tags the newly-created leaf ([`app/plugin_dispatch.rs:3245-3375`](../../../crates/fresh-editor/src/app/plugin_dispatch.rs#L3245)).
The user command `ToggleUtilityDock` currently only moves focus between the
tagged leaf and another split; it does not create, collapse, or own a persistent
shell region ([`app/input.rs:1403-1433`](../../../crates/fresh-editor/src/app/input.rs#L1403)).

### 2. Terminal buffers are the one live terminal model

`Window::TerminalBuffer` maps a buffer to one `TerminalId`; the PTY belongs to
the window terminal manager. Live versus read-only scrollback is split-local,
not a competing terminal representation: the same terminal can be live in one
split and scrolled back in another ([`app/window/mod.rs:86-160`](../../../crates/fresh-editor/src/app/window/mod.rs#L86)).

Normal split content renders first. `Window::render_terminal_splits` then clears
only each live terminal's computed content rect and overlays the actual PTY grid
there; scrollback leaves retain ordinary buffer rendering
([`app/terminal.rs:1908-1976`](../../../crates/fresh-editor/src/app/terminal.rs#L1908)).
PTY resize derives from the visible split rects and subtracts the tab/chrome rows
and applicable scrollbar column ([`app/terminal.rs:1701-1729`](../../../crates/fresh-editor/src/app/terminal.rs#L1701)).

**Consequence:** a bottom-panel terminal must keep using a normal terminal
buffer/leaf and must be resized from its final panel content rect. A separate
`BottomTerminal` renderer would duplicate live-grid/scrollback/input semantics
and create divergent resize behavior.

### 3. Other panel mechanisms, and their limits

Fresh has three relevant kinds of non-file content:

1. **Virtual buffers in regular or utility splits.** They are normal editable
   model buffers with a plugin mode/display configuration. `role: utility_dock`
   is supported explicitly ([`fresh-core/api.rs:3447-3500`](../../../crates/fresh-core/src/api.rs#L3447)).
2. **Buffer groups.** A `Grouped` split subtree appears as one tab but each
   inner panel remains a real buffer with its own viewport and scrollbar
   ([`app/types/buffer_group.rs:8-63`](../../../crates/fresh-editor/src/app/types/buffer_group.rs#L8)); `ShowBuffer` correctly routes a grouped panel through the group tab
   instead of clobbering the current leaf ([`app/plugin_commands.rs:1488-1530`](../../../crates/fresh-editor/src/app/plugin_commands.rs#L1488)).
3. **Declarative plugin widgets.** `MountWidgetPanel` mounts into an existing
   virtual buffer and uses the widget registry; `MountFloatingWidget` instead
   mounts one centered modal or a left dock ([`fresh-core/api.rs:4378-4491`](../../../crates/fresh-core/src/api.rs#L4378)). This is appropriate for forms and plugin-owned custom surfaces, not for hosting the editor's terminal.

The widget `Dock` slot and the split `UtilityDock` role are unrelated despite
their names. The former uses sentinel buffer IDs and `FloatingWidgetState` in
editor-global state; it coexists with a centered modal
([`app/mod.rs:1119-1226`](../../../crates/fresh-editor/src/app/mod.rs#L1119)).

### 4. Orchestrator left dock: existing but product-specific

The render loop computes a left `dock_area` *before* all normal chrome, then
lays menu, editor splits, status, prompts, explorer, popups, and modals into the
remaining `chrome_area` ([`app/render.rs:59-191`](../../../crates/fresh-editor/src/app/render.rs#L59)).
`compute_dock_split` enforces a 24-column dock / 20-column editor minimum and
hides the dock altogether when the terminal is too narrow
([`app/render.rs:4318-4357`](../../../crates/fresh-editor/src/app/render.rs#L4318)).

This is explicitly the Orchestrator's persistent session-list column. Its
implementation was shaped around multi-window agent-session management: the
plugin owns dock UI, while Rust owns the underlying windows/persistence
([`docs/internal/orchestrator-sessions.md:1-47`](../../../docs/internal/orchestrator-sessions.md#L1)). Its known focus/input gaps are documented as Orchestrator concerns, including terminal-mode shadowing of dock keys
([`docs/internal/orchestrator-sessions.md:325-336`](../../../docs/internal/orchestrator-sessions.md#L325)).

It is therefore useful evidence for a **shell carving pattern**, but not a
candidate to become the bottom panel's content or state model.

## Focus, input, geometry, and resizing constraints

- The split manager has one active leaf plus a focus-history LRU. File opening
  deliberately redirects away from a focused utility leaf so ordinary files do
  not become utility tabs ([`app/window/mod.rs:2689-2719`](../../../crates/fresh-editor/src/app/window/mod.rs#L2689)). A desktop panel must preserve that policy (and should make the old
  "cycle next split" fallback obsolete rather than copying it).
- Terminal input is correctly gated by `focused_terminal_live()` and by the
  overlay stack. A focused modal or focused left widget dock blocks PTY input;
  a blurred dock does not ([`app/input_dispatch.rs:18-104`](../../../crates/fresh-editor/src/app/input_dispatch.rs#L18)). The bottom region should use ordinary active-split focus, not borrow the left dock's modal-ish focus state.
- The left dock proves the correct geometry discipline: `relayout` is the
  one-way funnel for OS resize, dock/explorer toggles and drags, and split
  changes. It derives geometry once, applies it to all windows/PTYs, and
  signature-dedupes plugin resize notification ([`app/lifecycle.rs:352-416`](../../../crates/fresh-editor/src/app/lifecycle.rs#L352)). Any bottom-region height/collapse/resize operation must feed that same funnel.
- Mouse routing is ordered by z and shared geometry: centered widget modal,
  then left-dock resize/click, then normal chrome/buffer routing
  ([`app/mouse_input.rs:1660-1722`](../../../crates/fresh-editor/src/app/mouse_input.rs#L1660)). A bottom utility region already benefits from split separators, leaf rectangles, tabs, scrollbars, and terminal mouse handling; desktop shell chrome must not add a second, independently calculated divider hit zone.
- The existing left dock drag clamps width then calls `relayout`; it keeps the
  drag-set value ahead of an Orchestrator resize-response loop
  ([`app/mouse_input.rs:2751-2785`](../../../crates/fresh-editor/src/app/mouse_input.rs#L2751)). That loop prevention is Orchestrator-specific. The reusable rule is only “source-of-truth change → relayout,” not the width override or plugin feedback policy.

## Session persistence

Workspace persistence already records split layout, active split, per-split
state, and terminal metadata ([`workspace.rs:40-82`](../../../crates/fresh-editor/src/workspace.rs#L40)). Serialized leaf/terminal nodes retain `SplitRole`, including
`UtilityDock` ([`workspace.rs:177-210`](../../../crates/fresh-editor/src/workspace.rs#L177)). Restore creates terminal buffers before restoring the split tree and re-selects
the saved active leaf ([`app/workspace.rs:2146-2225`](../../../crates/fresh-editor/src/app/workspace.rs#L2146)).

Terminal persistence is intentionally nuanced: commandless plugin/agent
ephemerals are dropped, while reproducible command-bearing sessions retain a
command/resume record ([`app/workspace.rs:2243-2265`](../../../crates/fresh-editor/src/app/workspace.rs#L2243)); serialized terminal metadata includes PTY dimensions and
resume information ([`workspace.rs:470-505`](../../../crates/fresh-editor/src/workspace.rs#L470)).

**Implication:** a desktop panel can persist naturally if it continues to be a
`UtilityDock` terminal/split. A new shell-level visibility/height preference
would be separate presentation state and needs an explicit workspace/config
ownership decision; it is not present in the current serialized schema.

## Recommended incremental path

1. **Make no new terminal or panel runtime.** First map and name the desktop
   shell's `BottomPanel` presentation state separately from `TerminalBuffer`.
   It should designate the existing utility-role leaf, not own buffers/PTYs.
2. **Establish one shell geometry object.** Before painting a bottom chrome
   divider/header, derive `main_editor_rect`, `bottom_panel_rect`, and divider
   rect from the existing root split/layout result (or refactor that result into
   a shared layout object). Rendering, separator drag, terminal PTY sizing, and
   mouse hit testing must consume those same rects.
3. **Land a terminal-only vertical slice.** In desktop shell mode, `Open
   Terminal in Utility Dock` should produce a visibly intentional bottom
   region—header/divider/focus treatment and a collapse/focus affordance—but
   use the existing root horizontal split, role, tab bar, terminal live-grid,
   scrollback, and persistence unchanged. Test a pre-existing side-by-side
   editor layout, narrow terminals, terminal mouse reporting, and PTY resize.
4. **Generalize content policy only after the slice works.** Let diagnostics,
   quickfix, search/replace, and plugin virtual buffers claim the same role
   according to an explicit panel-selection policy. A buffer-group can be used
   for compound tool views where its normal tab/scroll semantics are desired;
   a widget panel should remain a plugin-owned custom control surface.
5. **Then add desktop-only panel memory.** Define whether collapsed/open and
   preferred height are global UI preference, workspace state, or both. Migrate
   workspace schema deliberately and retain temporary legacy-shell behavior
   only until the desktop shell owns the region.

## Risks and explicit unknowns

- **Terminology collision:** “dock” currently means both the utility split role
  and Orchestrator left widget column. New code/specs should say **bottom panel**
  for the desktop shell and **utility leaf/role** for its backing primitive;
  reserve **left widget dock** for the Orchestrator feature.
- **Height semantics are unchosen.** The utility split currently stores ratio
  in its parent split; fixed-size child support exists in `SplitNode`, but no
  evidence found of a user-facing persisted bottom-panel height contract. Do
  not silently choose fixed rows versus ratio during chrome work.
- **Creation/collapse lifecycle is incomplete.** There is no generic panel
  manager that creates the bottom region empty, hides it without deleting its
  buffer, or restores focus deterministically after collapse. The current
  `ToggleUtilityDock` is focus-only.
- **Plugin claim arbitration is unspecified.** Existing role routing safely
  shares the one leaf, but which utility becomes active, whether it opens the
  panel, and how a user cycles tool contents need product policy.
- **Small-height behavior needs proof.** The left widget dock has explicit
  width/minimum logic; no corresponding bottom-region minimum/auto-collapse
  policy was found. Tests must define it before adopting a desktop panel header
  that steals scarce terminal rows.
- **Web/GUI parity is unknown.** This report maps the Ratatui path. `Scene`
  projections already aim to keep semantic UI frontend-neutral
  ([`docs/internal/rendering-and-layout.md:35-61`](../../../docs/internal/rendering-and-layout.md#L35)); whether a desktop bottom panel must project to `web-ui` is a
  roadmap/product decision, not established by this investigation.

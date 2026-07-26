# Desktop shell visual constitution

This document is the product contract for Fresh's desktop shell. It turns the
north star—**Fresh's power, ttt's taste**—into constraints that implementation
and visual review can enforce without asking for a fresh taste decision on
every change.

The shell is a hard product direction, not a permanent alternate skin. The old
Fresh shell is migration scaffolding and will be deleted at daily-driver
cutover. These rules describe the destination.

The evidence behind the rules, including pinned TTT sources and reproducible
captures, lives in [Planner task #24YA](../../plans/tasks/24YA-extract-ttt-visual-grammar-into-a-reference-dossier/README.md).

## The product silhouette

The application must read as one terminal-native desktop workbench:

```text
  global command/menu surface
┌ workspace sidebar ┬ document tabs / editor workbench     ┐
│                   │                                      │
│                   ├ bottom-panel header ─────────────────┤
│                   │ terminal / issues / output           │
└───────────────────┴──────────────────────────────────────┘
  status and transient notification surface
```

This is a mandate for one quiet, square perimeter around the application body.
The pinned TTT reference places the menu above that frame and the status
immediately below it as an aligned footer; Fresh should preserve that hierarchy
rather than adding a second box around its global chrome. Menu, body, and
status must still read as one terminal-native application instead of regions
ending independently against the terminal canvas. Host chrome such as tmux
remains visibly outside it.

The sidebar is a continuous workspace region. The bottom panel belongs beneath
the editor workbench, not beneath the sidebar. Splits remain inside the
workbench and use Fresh's existing split renderer. Major edges must share axes
and terminate into the perimeter with deliberate corners and tees so the whole
frame is legible after labels and color are mentally removed.

The shell owns composition and presentation policy. It must not duplicate
buffers, terminals, splits, LSP behavior, navigation, or plugin content.

## Ratified silhouette decisions

### Adaptive desktop tabs

At normal sizes, use the ratified three-row document grammar: top edge, padded
label/actions, and a true baseline interrupted by the active tab's `┘ … └`
opening. This connection and the added air make the active document legible as
part of its content instead of as text laid over a rule. Preserve stable
close/overflow/action zones and consume the same computed rectangles for input.

There are only two honest grammars. `Auto` uses the three-row form when the
usable-height survival budget permits it and otherwise selects a flat one-row
compact form. `Compact`, toggled for the current session from the command
palette, forces that one-row form at any size. It uses spaced labels, semantic
active emphasis and actions, plus a quiet shared underline; it does not fake a
framed joint with partial-height side glyphs.

### Workbench-width bottom panel

The bottom panel starts on the workbench axis and leaves the workspace sidebar
full height. It presents the existing `UtilityDock` leaf and existing terminal
or virtual-buffer contents; it is not a new terminal runtime or pane tree.

Why: the continuous sidebar is a defining part of the desktop silhouette, and
the workbench-owned panel expresses the right hierarchy without duplicating
Fresh's content machinery.

### Editor-first survival policy

At constrained sizes, preserve a useful editing surface rather than preserving
every piece of chrome. The target minimum is 40 columns by 8 editor-content
rows. `Editor-content` means a split leaf's content rectangle after its one tab
row and workbench separators.

Preserve desired visibility separately from effective visibility. Auto-collapse
never destroys panel contents, preferred panel height, sidebar width, user
visibility preference, or focus-return history. Evaluate these priorities in
order, skipping a step that cannot recover the deficient axis:

1. Elide low-priority status segments and trailing action labels.
2. Collapse the bottom panel when its presence would leave fewer than eight
   editor-content rows.
3. Collapse the sidebar when its presence would leave fewer than forty
   workbench columns.
4. Compact or hide the global menu only if the protected editor rectangle still
   cannot fit.

If the focused region auto-collapses, focus moves to the most recently focused
editor leaf. When space returns, desired regions reappear without stealing
focus. An active prompt or modal may temporarily violate the editor minimum
because it becomes the primary interaction surface; it remains reachable and
clamped to the frame. Below the minimum physically possible size, all geometry
saturates safely and the workbench receives the remaining cells. No panic,
wraparound, or off-screen mouse target is acceptable.

## Composition rules

### Hierarchy before decoration

Spatially, the editor workbench remains the dominant region. Interaction
prominence follows focus: whichever of editor, sidebar, or bottom panel owns
input receives the active-region cue and local-action cue. Inactive regions
retain orientation and selection state but render more quietly. The global
menu, inactive tabs, status details, separators, and passive actions remain
tertiary. A modal temporarily outranks all regions while leaving enough context
visible to preserve orientation.

Changing colors or glyphs without improving those relationships is not shell
progress.

### Border budget

Spend a line only when it explains ownership, nesting, resize, modality, or
selection. Share boundaries between adjacent major regions. Do not place an
independent full box around every tab strip, file list, status group, terminal,
or toolbar.

The application-body perimeter is the one intentional full boundary. It
explains that navigation, editing, and utilities belong to the same desktop
workspace. It must remain quiet and square, consume geometry from
`ShellLayout`, and include its one-cell insets in editor viewports, pointer
targets, scrollbars, overlays, and PTY sizing. Menu and status align to its
interior content axes without receiving independent boxes. This is not a
license to box the components nested inside it.

At any major boundary there should be one structural separator, not stacked
component borders. Corners and tees should join deliberate axes. Rounded,
sharp, ASCII, or Unicode glyph variants may alter mood but may not alter the
geometry contract.

### Spacing and alignment

- Reuse a small shell-owned alignment grid: sidebar content/header, workbench
  tabs/content, bottom-panel header/content, and scrollbars must not drift by a
  cell because each renderer invented local padding.
- Give labels one cell of lateral breathing room where space permits.
- Group status information with spacing and priority, not a wall of repeated
  pipe glyphs.
- Put region-local actions at the trailing edge of that region's header rather
  than creating another toolbar.
- Empty, loading, and error states retain the same content origin as the
  populated state.

### Focus grammar

Focus must be obvious at two levels: which region owns input and what the next
action affects inside that region.

Use at most two dominant shell-focus signals at once:

- an active tab/header or one boundary treatment for region focus; and
- a local cursor, selected row, active line, or terminal cursor.

This limit does not apply to syntax highlighting, selections, diagnostics, or
terminal content. Every focusable region retains one non-color-dependent region
cue even when its cursor or selected row is off-screen; its immediate local
target may supply the second cue. Do not saturate every ancestor, draw glowing
boxes around all focused regions, or rely on color alone. Keyboard and mouse
focus must produce the same visual state.

## Surface contracts

### Sidebar

The sidebar is a durable workspace with a local identity, modes, and trailing
actions—not a titled file-list popup. The file explorer is the first mode, not
the limit of the region. Selection, nesting, dirty/loading state, scrolling,
resize, and focus remain usable without adding boxes around individual rows.

The local-mode header renders **Explore**, **Find**, and **Changes** as real peers inside
the same adaptive band as document tabs. At normal density the selected mode
owns a top edge, padded identity row, and opening in the continuous baseline;
compact density keeps all identities flat and gives the selected peer a
non-color cue. The real close action remains pinned at the trailing edge, while
remote-host or active-filter context yields the middle cells before displacing
mode or action. The header layout names each mode, context, and action rectangle
separately from the content so paint and pointer routing share one authority.

Find is a persistent projection of Fresh's existing Live Grep providers, not a
second search engine or a modal finder embedded in the sidebar. Its query,
selected result, and result list survive focus changes and moves among sidebar
modes. Results retain the provider's filtering and ignore semantics; activation
opens the exact match in the MRU editor leaf. Empty, searching, no-result, and
provider-error states are explicit. Workspace-authority changes invalidate
in-flight results so a late local or remote response cannot populate the wrong
project.

Changes is a repository projection, not a second file tree. It groups staged,
unstaged, and untracked paths; preserves the selected path when an index action
moves it between groups; and reports loading, clean, non-repository, and error
states honestly. Selection previews through the existing editor target and
Enter promotes that preview into the ordinary editor/MRU journey. Refresh and
safe file-scoped stage/unstage use the active workspace authority, including
remote workspaces. Commit, discard, and revert do not belong to this first
mode: no inert or destructive control is painted for them.

Canonical desktop composition uses a left workspace sidebar. If the existing
right-side preference remains supported during migration, it mirrors the same
relationships and the bottom panel still spans only the workbench.

The existing Orchestrator left widget dock is neither the workspace sidebar nor
the bottom panel. Its coexistence with the desktop shell requires a separate
Tier-C composition decision; agents must not merge, restyle, or treat it as
canonical sidebar geometry incidentally.

### Document tabs and splits

Tabs expose stable active, dirty, close, overflow, and action geometry. A split
is a peer editor surface inside the workbench; focus is distinguishable without
giving every leaf a heavy frame. Split separators and tab/content edges align,
and all pointer targets consume the geometry that was actually rendered.

At workbench heights of 30 rows or more, the sidebar identity and every document
or utility tab strip share one three-row chrome band. Its upper row supplies
quiet breathing room and the selected tab's top edge; its middle row owns
padded labels, actions, and vertical tab sides; its lower row is a true
horizontal baseline with `┘` at the selected left edge, `└` at the selected
right edge, and spaces beneath the selected tab so it opens cleanly into
content. Below 30 usable workbench rows, `Auto` selects the one-row compact
grammar rather than stealing the editor-first survival budget. The session-only
`Toggle Compact Chrome` command switches between `Auto` and forced `Compact`;
it has no default shortcut or persisted configuration setting.

### Bottom panel

A utility leaf has exactly one local mode surface. Desktop presentation projects
the existing utility leaf into three stable peers—**Output**, **Issues**, and
**Terminal**—inside the shared adaptive chrome band. These are real selectors,
not labels or a second panel model: Terminal selects the existing live PTY
collection, Issues selects the existing diagnostics view, and Output selects
host-owned named channels plus the remaining utility producers. Their buffers,
groups, MRU, lifecycle, viewport, and persistence remain attached to the one
`UtilityDock` leaf. A later nested rail may expose plural terminal sessions
without turning those sessions back into top-level modes.

Selecting the already-active mode is idempotent; returning to a mode selects
its newest live nested target. Named Output channels expose distinct append and
replace operations. Append inserts only the incoming suffix into the existing
piece tree and never materializes accumulated output; replace atomically
rewrites the named channel while retaining its identity. Empty channels say
`No output yet.` There is deliberately no silent retention bound or truncation
policy in this slice—producers and users see every byte they append until they
explicitly replace or close the channel.

The trailing `×` closes only the selected nested target, `+` creates a live PTY,
and `▾` collapses presentation nondestructively. Collapse, resize, mode
selection, and trailing actions consume the same cached header geometry.
Reveal, focus transfer, and restoration are intentional shell policy. The
normal three-row and constrained one-row chrome grammars match document and
sidebar headers; the utility region does not add another toolbar or box. Under
horizontal pressure the active mode receives a meaningful/full label first,
then remaining peers consume space in canonical Output/Issues/Terminal order;
blank or border-only fragments never become pointer targets. Hover uses the
same restrained tab-hover surface and the same cached selector rectangles as
click and scene export.

When Terminal owns the utility content and at least two PTYs remain live, a
six-cell vertical session rail subdivides the content at its leading edge. It
is not a fourth utility mode, another toolbar, or a second terminal model. A
bold `▸` plus stable creation-order ordinal identifies the selected session;
unselected ordinals remain quiet, and overflow arrows appear only where hidden
sessions actually exist. The rail inherits the content background and spends
one restrained separator column, avoiding both a nested box and a bright slab.
One or zero sessions, content shorter than four rows, and content too narrow to
retain twenty PTY columns spend no rail cells.

The existing `Next Buffer` / `Previous Buffer` keyboard and palette commands
cycle only live sessions while a dock Terminal owns input. Pointer selection
and wheel/overflow navigation consume the last-painted rail geometry. The
existing top-level `×`, `+`, and `▾` remain the sole close, create, and collapse
controls. Rail inset, PTY rows/columns, scrollbar placement, cursor, selection,
links, mouse translation, hover, and scene export all derive from the same
split-content partition. Closing a terminal prefers the MRU surviving terminal
before falling back to another utility mode; collapse and constrained survival
remain nondestructive, and growth derives the rail again from restored targets.

### Status and command surfaces

Persistent status owns the shell's bottom row. It uses left/right priority and
an explicit collision policy; low-value segments disappear before high-value
state collides. Transient notifications may replace status content temporarily
without changing its geometry.

Inline command and search entry use one temporary one-row command surface
immediately above status, with zero rows reserved while closed. Search options
are integrated into that surface and yield space to the active input rather
than creating another persistent row. Command palettes and selection dialogs
are centered, bounded overlays—never expanded bottom lists. They preserve scene
context, have one clear input/list hierarchy, and reserve no workbench space
while closed.

### Overlays

An overlay is one bounded surface above the shell. It must clamp on every edge,
retain a clear selected row/action, and respect the same spacing and focus
grammar. Nested decorative boxes are prohibited. Modality and input ordering
must match the painted z-order.

### Background composition

Fresh's factory desktop uses the `terminal` theme: the editor, gutter,
post-EOF rows, Explorer tree and empty space, UtilityDock content, and embedded
terminal defer to the host terminal default with `Color::Reset`. This preserves
the emulator's palette and transparency as one continuous workbench content
plane instead of painting an accidental black slab.

Themes remain authoritative. Bundled `dark`, `light`, and `high-contrast`
themes, and custom themes with explicit backgrounds, remain opaque when
selected. `editor.use_terminal_bg = true` is the one explicit override: it
makes content planes inherit the host background even under an opaque theme.
It does not rewrite restrained chrome (tab/header bands and status/prompt rows),
bounded overlays, selections, current-line emphasis, diagnostics, or search
accents. Those theme-owned tints preserve hierarchy and contrast. Setting the
option to `false` honors all theme background choices.

Selection remains semantic when its background also inherits the host. The
terminal theme's `selection_modifier = reversed` is consumed by editor and
Explorer rows in both focused and blurred states, so selection never depends
on a color delta that may be zero. Themes with an empty selection modifier keep
their existing background-only treatment.

Every clear/fill path must repaint its complete authoritative rectangle with
the same resolved content background. Resize, sidebar/panel collapse, overlay
dismissal, and theme reload may not expose stale opaque cells or one-cell seams.

## Terminal-native constraints

- Correct cell geometry outranks pixel mimicry.
- No special font, ligature, icon patch, or true-color support may be required
  for structure or meaning.
- Unicode-width behavior and ASCII fallback must preserve axes and hit targets.
- Color is an enhancement. Active/inactive, selected/unselected, error, and
  focus states require a non-color cue where ambiguity would otherwise remain.
- Mouse support augments complete keyboard behavior. Visible controls should be
  mouseable where practical, and hit testing must reuse last-rendered geometry.

## Canonical proof scenes

Every visible shell milestone must render these fixed cell grids. All core
scenes start from one named deterministic project fixture, theme, document set,
sidebar width, panel height, and desired-visibility state.

| Grid | Purpose | Required state |
|---|---|---|
| 120x35 | Intended desktop composition | Left sidebar, at least three documents, one dirty tab, selected explorer row, focused editor, status |
| 120x35 | Utility hierarchy | Side-by-side editor split plus open terminal panel; paired editor-focused and panel-focused frames |
| 120x35 | Modality | Command palette over the populated workbench fixture |
| 80x24 | Constrained daily use | Deliberately forced tab overflow and status collision |
| 80x24 | Focus transfer | Paired editor, sidebar, and bottom-panel focus captures with geometry unchanged |
| 60x16 | Survival | Sidebar and panel desired open; exact effective auto-collapse result with preferences retained |

Render the complete matrix in `dark`. Assert representative focus/boundary
contracts under `light` so palette-independent hierarchy
is proved. Add empty/loading/error scenes when changing the affected component.
Add hover, drag, and click captures when changing a visible pointer target.

The authoritative geometry assertion is the deterministic Ratatui cell/text
snapshot. SVG output is a review artifact unless a later test explicitly makes
style-normalized output authoritative. Style-only changes require focused cell
style assertions or a normalized style snapshot; unchanged glyphs do not prove
unchanged visual hierarchy.

## Acceptance rubric

A shell change passes only when all applicable statements are true:

1. The review pack names the constitution clause or visible hierarchy defect
   being addressed. That relationship is demonstrably improved, or preserved
   by an approved behavior-only change, and no canonical frame regresses.
2. Major region edges share intentional axes; no new unexplained one-cell drift
   or double border appears.
3. Active region and immediate action are identifiable without reading status
   text or depending solely on hue.
4. The editor retains the protected surface whenever the frame can physically
   provide it under the survival policy.
5. Rendered controls, resize handles, and content cells agree with mouse hit
   geometry.
6. Keyboard behavior, terminal semantics, split behavior, LSP/editor behavior,
   and overlay ordering continue to use Fresh's existing machinery.
7. The change adds no permanent old-shell abstraction or classic/desktop test
   matrix.
8. Fixed-size snapshots are inspected as compositions, not accepted merely
   because a test runner can update them.

### Transferred-TTT critic score

The independent critic scores each canonical visible change from `0` (absent
or contradicted) through `2` (clear and coherent) on these transferable
qualities. This measures TTT's visual grammar, not copied colors, glyphs, or
tab contours:

1. One coherent workbench silhouette.
2. A continuous workspace sidebar.
3. Shared axes and single-cell boundaries.
4. Editor dominance with subordinate utility regions.
5. Compact, stable document tabs and actions.
6. Quiet, whitespace-grouped status information.
7. Restrained focus grammar with a non-color cue.
8. A centered, bounded command/palette surface.
9. Composition and hierarchy preserved across dark and light themes.
10. Coherent editor-first behavior under constrained geometry.

Passing requires at least `17/20`, with no zero in items 1, 2, 3, 7, or 8.
The numeric score is a repeatable critic aid, not a way to average away a hard
acceptance-rubric failure: any violated applicable statement above remains
`REWORK`. A score cannot authorize a Tier-C silhouette or product-direction
change; that remains `HUMAN-DECISION` for Justin and the root orchestrator.

## Review authority

### Tier A — contract-preserving

Spacing corrections, alignment fixes, clipped labels, deterministic hit-target
repairs, and other changes with one obvious result may land with focused tests,
canonical captures, and an independent critic pass. They must remain inside
already allocated rectangles and may not change region dimensions, visibility,
focus semantics, or collapse behavior. Justin need not review.

### Tier B — component interpretation

Tab treatment, sidebar header composition, status grouping, focus styling, and
similar changes may reinterpret a component only within its ratified rectangle
and surface contract. They require an independent visual critic before
integration. The critic returns exactly `PASS`, `REWORK`, or `HUMAN-DECISION`,
with concrete evidence against the rubric. Root resolves `REWORK`; only a
genuine product fork escalates.

### Tier C — visual-language or product direction

Changes to the shell silhouette, added or removed rows, major axes, row/column
budgets, bottom-panel ownership, visibility thresholds, restoration behavior,
responsive collapse order, focus grammar, canonical scenes, or this review
boundary belong to Justin and the root orchestrator. Record the decision here
before agents implement against it.

The author of a visible change does not serve as its only visual critic. Review
packs must name before/after commits, artifact paths, exact grid/scene/focus,
the relevant TTT reference where applicable, and the specific constitution
clauses evaluated so a critic can reproduce the judgment.

## Prohibited shortcuts

- Copying TTT's palette, glyphs, or tab contour and calling the shell complete.
- Adding local boxes while leaving the global silhouette incoherent.
- Maintaining two permanent render paths for old and desktop shells.
- Recomputing mouse geometry independently from the rendered frame.
- Introducing a second terminal, buffer, split, navigation, or plugin model.
- Freezing a narrow screenshot before its collapse policy is intentional.
- Treating generated SVGs as test assertions when only text snapshots are
  compared.

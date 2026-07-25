# #56C4 persistent workbench target — one quiet desktop editor

Status: **revised Tier-C product target, approved by Justin on 2026-07-23.**

**2026-07-25 dogfood supersession:** the accepted quiet-surface work exposed
one remaining silhouette gap. Justin now requires a single square perimeter
around the workspace body, with menu above and status below aligned as global
chrome. This does not revive the rejected rounded, junction-heavy,
independently boxed geometry. The perimeter is one sparse ownership edge;
internal regions remain continuous and share it.

The original geometry-first checkpoint is rejected. It made the shell more
explicit but did not capture why TTT looks like a real desktop editor. The
destination is not a rounded perimeter with more junctions. It is one stable,
quiet visual system in which code dominates and every surrounding surface
belongs to the same application.

## Reproducible visual evidence

Justin supplied these local references:

| Evidence | Shape / duration | SHA-256 | Use |
|---|---:|---|---|
| `/Users/jfirth/Desktop/ttt.png` | 1080x617 | `16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e` | Quiet overlay-closed target state. |
| `/Users/jfirth/Desktop/ttt.mp4` | 1400x800, 24.84s | `fe09fd0f2315bad5e16cb79034647b2e11337a984b911a9b0d8ef383f1b4ec72` | Editing, multicursor, menus, Changes/diff, theme changes, panel, terminal, and modal transitions. |
| `/Users/jfirth/Desktop/fresh-demo2.gif` | 1920x1148, 25.16s | `31ef71464e9748ce446fe8506129dde7d69c025b9a26b159e59a13721dcd402b` | Negative baseline for the persistent Fresh component grammar. |

Inspect the media itself. A useful sampling command is:

```sh
ffmpeg -i INPUT -vf 'fps=1,scale=700:-1,tile=5x5' -frames:v 1 /tmp/contact.png
```

Enlarge at least the TTT editing/multicursor, Changes/diff, theme-modal,
panel-open, terminal-focused, and menu states; enlarge the Fresh explorer,
split, selection, command/prompt, and maximized-editor states. Record exact
timestamps used in the final evidence report.

## What TTT actually demonstrates

TTT is close to a graphical editor because it uses relationships rather than
decoration:

- **Surface continuity:** sidebar, editor, and utility panel use neighboring
  dark values with no abrupt slab announcing a new widget.
- **Quiet chrome:** inactive tabs, modes, separators, gutters, scrollbars, and
  status recede. Text content is the dominant visual mass.
- **Controlled state:** the active line is a subtle full-width band; selected
  rows and active tabs become legible without becoming luminous blocks.
- **Semantic contrast:** red/green diff regions can be strong because they mean
  something. Ordinary focus is not granted the same intensity.
- **Stable composition:** Explore/Changes, one/two editors, panel closed/open,
  terminal focus, menus, modal input, and live theme switching all preserve the
  same application identity.
- **Sparse ownership edges:** square rules appear at real region boundaries.
  TTT does not need a decorative outer frame around every surface.
- **Desktop tab depth:** an active document tab is joined to its document
  surface; inactive documents sit behind it instead of appearing as unrelated
  colored labels.
- **Local controls:** sidebar and panel actions live in aligned local header
  rows. They do not require high-contrast background bands.
- **Typographic discipline:** one-cell spacing, aligned content origins, muted
  secondary labels, and uncluttered empty space create hierarchy.

Fresh need not copy TTT's Go implementation, exact colors, exact glyphs,
three-row tabs, fixed sidebar width, or sidebar products. It must reproduce
these relationships through Fresh's existing editor and Ratatui seams.

## What the Fresh comparison exposes

The supplied Fresh GIF shows a powerful editor with a fragmented presentation:

- editor, Explorer, tab bars, selected tabs, status, prompt, and popups look
  like separately themed widgets;
- the Explorer is a complete box beside comparatively unbounded editor content;
- nested splits repeat filled tab strips and hard edges, making each leaf look
  like another terminal application;
- full-row lavender status/prompt surfaces compete with code;
- bright cyan selection fill overwhelms syntax and cursor hierarchy;
- selected-tab fill is louder than the document it represents;
- the collapsed directory marker is a typographic `>` while expansion uses a
  mismatched `▼`;
- closing/maximizing regions changes which background slab dominates rather
  than preserving one application surface.

The vivid green line in the GIF is tmux, not Fresh. Fresh still must coexist
gracefully with host terminal chrome rather than adding another dominant band.

The already-landed palette and transient-surface work is valuable and should be
preserved. It demonstrates that Fresh can reach the desired visual class. It
does not by itself resolve the persistent component grammar.

## Before / destination relationship map

| Surface | Fresh baseline | Destination relationship |
|---|---|---|
| Base surfaces | Abrupt editor/sidebar/tab/status background changes | Near-continuous workbench values; small value differences and sparse edges express ownership. |
| Explorer | Independent titled box; `>`/`▼` disclosures | Superior Fresh tree retained inside a quiet sidebar; matched `▸`/`▾` defaults; selection and focus restrained. |
| Document tabs | Filled labels separated from content | Active document joined to its surface; inactive/preview/dirty/close hierarchy recedes predictably. |
| Editor | Code on stark black field; focus often delegated to tab fill | Code dominates; quiet gutter/current-line/selection layers; pane focus adds one regional cue. |
| Splits | Repeated tab bands and box-like leaves | Sibling documents sharing the same desk; one precise draggable separator and stable content axes. |
| Utility panel | Another split/tab presentation | Same application surface below the editor; local quiet header, meaningful focus, terminal body continuous with panel. |
| Status/prompt | Full-width high-contrast slabs | Low-noise status; transient command input may be clear without becoming the application's strongest permanent band. |
| Menus/modals | Component-specific fills | Same surface family with one clear selected row and preserved scene context. |

## Visual hierarchy contract

For the canonical dark theme, think in relative layers rather than fixed RGB:

1. **Application base:** terminal-safe background underlying the workbench.
2. **Document/sidebar/panel surfaces:** equal or extremely close values; no
   region should look pasted onto another.
3. **Quiet chrome:** inactive headers, gutters, separators, scrollbars, and
   status have enough contrast to read but less than document content.
4. **Local state:** active line, selected tree row, active tab, menu selection,
   and focused panel each use one restrained elevation/tint.
5. **Semantic emphasis:** selections, search matches, diagnostics, diff, dirty
   state, and trust/error conditions are ordered by meaning and may exceed
   ordinary focus contrast.
6. **Cursor/text:** the strongest routine contrast belongs to the caret and
   readable code, not chrome.

The light theme must preserve the same ordering. Terminal-adaptive and user
themes must continue loading safely; exact visual parity across every bundled
theme is not required in this slice, but presentation code must use semantic
roles rather than dark-only constants.

## Composition target

Keep the established outer behavior contracts—menu, optional Explorer,
split-tree workspace, optional workbench-width UtilityDock, persistent status,
editor-first collapse—unless evidence demands a Tier-C return. Reinterpret the
painting inside those rectangles:

- Prefer one square, sparse application perimeter and shared internal ownership
  edges over a conspicuous rounded or independently boxed assembly.
- Do not draw a rule merely because a rectangle exists.
- Align sidebar header/tree, tab/document, panel header/body, and status groups
  on stable axes.
- At normal workbench heights, use a three-row chrome band: selected-tab top
  edge and quiet air, a padded Explorer/title/action row with vertical tab
  sides, then a true baseline whose `┘ … └` opening joins the active tab to its
  content. There is no intermediate two-row grammar: `Auto` uses the flat
  one-row compact form below the normal-height budget, and the session-only
  `Compact` policy forces it at any size. Compact chrome uses spaced labels,
  semantic active emphasis/actions, and a quiet divider without pretending to
  own a framed joint. A baseline or contour is useful only when it makes the
  tab belong to the content rather than adding ornament.
- Preserve the Explorer's rich content behavior. Explorer-only is enough for
  cutover; a quiet local header may suggest extensibility without fake modes.
- Use the matched disclosure caret pair by default and account for Unicode
  display width in paint, clipping, hit testing, and snapshots.
- Preserve the panel's real utility and terminal behavior; remove the feeling
  of a second editor theme appearing when it opens.

## Required proof scenes

Publish identical-fixture before/after evidence for:

- dark 120x35 editor + Explorer, editor focus;
- dark 120x35 Explorer focus with nested caret states and selection;
- dark 120x35 two-pane focus transfer;
- dark 120x35 multicursor and multi-line selection;
- dark 120x35 panel closed/open/editor-focus/panel-focus/resized/terminal;
- dark 120x35 semantic contrast (diff or diagnostics);
- dark 120x35 menu and centered modal;
- representative light 120x35 workbench/sidebar/panel/modal states;
- 80x24 constrained workbench and panel;
- 60x16 editor-first survival.

Text snapshots protect cells and glyphs. SVGs are human-review evidence. At
least one captured flow must drive real keyboard/mouse transitions rather than
constructing internal state directly.

## Review rubric

A passing reviewer must answer all of these with concrete visual evidence:

1. Does code remain the first visual read in every ordinary scene?
2. Do sidebar, document, and panel feel like one application even when their
   borders are mentally removed?
3. Are active/inactive/focused/selected states distinguishable in grayscale
   without large accent slabs?
4. Does semantic contrast remain available for diff, diagnostics, search, and
   error states?
5. Do splits and panel transitions preserve the same visual system?
6. Are at least five relationships visible in the TTT evidence now present?
7. Are at least five anti-patterns visible in the Fresh GIF absent or materially
   reduced?
8. Is the result more than a nicer palette and more than a decorated frame?

Any “no” is REWORK. A passing autonomous review still requires Justin's final
live-build judgment.

## Preservation and non-goals

Preserve buffer identity, editing, undo, selections/cursors, huge-file render,
viewport/gutter behavior, LSP, navigation, split tree, tab identities,
terminals/PTY/scrollback, UtilityDock policy, file-tree semantics, remote
filesystem/process behavior, plugins, restore, daemon flows, and authoritative
paint/input geometry.

Do not add a second editor/tree/terminal model, activity bar, fake sidebar
modes, core Output product, new UI framework, permanent preset system, or
`web-ui` work. Do not copy TTT's palette or source. Do not merge or reproduce
the rejected geometry-first #56C4 branch merely because it has passing tests.

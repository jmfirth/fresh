# #56C4 persistent workbench target

Status: **Tier-C target checkpoint; production implementation requires root
approval.**

This document fixes the silhouette for #56C4 before production code changes.
It responds to Justin's live one-look rejection of the integrated desktop
shell: Fresh's palette and transient surfaces reached the intended quality,
but the overlay-closed frame still read as polished old Fresh.

The target is not a TTT replica. It transfers the structural qualities visible
in the pinned TTT revision
[`afe561d`](../../plans/tasks/24YA-extract-ttt-visual-grammar-into-a-reference-dossier/README.md):
shared ownership edges, connected document chrome, a durable sidebar, a
subordinate-but-intentional utility panel, restrained focus, and a quiet status
surface. Fresh keeps one-row content-bearing tabs, editor-first survival, and
its existing editor and utility machinery.

## Comparison evidence

The Fresh baseline is the integrated `desktop-shell` branch at `57c693c1c`,
using the canonical deterministic fixture, dark theme, and 120x35 grid. The
primary overlay-closed artifacts are:

- `Utility Policy #QPSD dark-intended-composition-120x35-editor`;
- `Utility Policy #QPSD dark-utility-hierarchy-120x35-editor`; and
- `Utility Policy #QPSD dark-utility-hierarchy-120x35-bottom-panel`.

The TTT comparison is the fixed-cell 120x35 capture produced from the pinned
revision with the command in #24YA. It was reproduced for this checkpoint both
with the panel closed and with `panel problems`, first against TTT's own repo
and then against an exact copy of Fresh's canonical `project_root` tree and
document contents (including `src/workbench.rs`). Both applications used their
built-in dark theme; their theme schemas are not treated as palette-equivalent.
The reference is used for relationships, not its exact 30-column sidebar,
three-row tabs, glyph set, colors, labels, or small-terminal policy.

### What the current Fresh frame says

With labels and color mentally removed, current Fresh leaves almost no shell
shape to reconstruct. The sidebar/workbench divider is the one persistent
structural edge. Everything else reads as component output laid into terminal
rows:

- the inherited `File / Edit / View` row floats as a full-width menu strip;
- `File Explorer` is a plain label over an otherwise unframed file list;
- document tabs are independent filled rectangles with no document/content
  connection;
- split focus is carried mostly by content and color;
- the utility dock has a strong horizontal rule and another row of flat tabs,
  but its rule does not join a larger frame; and
- status is a flat terminal-edge strip, not the base of the same workbench.

The pinned TTT frame remains legible as a workbench after the text and palette
are ignored: outer edges, sidebar divider, tab baseline, panel seams, tees, and
status separation preserve the hierarchy. #56C4 transfers that property.

## Required persistent-frame deltas

These deltas are all visible with overlays closed. Passing only a subset is
not the target.

| Surface | Integrated Fresh | #56C4 target |
|---|---|---|
| Global menu | A high-area filled strip whose labels float over the rest of the UI | A quiet tertiary one-row surface above a bounded workbench. The main-frame top contour below it, rather than menu fill, establishes application shape. Labels use consistent one-cell padding and open groups; only an open/hovered menu gains a block. |
| Workbench perimeter | No shared left/right/bottom ownership edge; component backgrounds reach terminal edges | One shell-owned perimeter around sidebar + workbench, with a single left edge, right edge, and joined lower edge above status. It costs one column at each outer side and one bottom row because those cells explain ownership. |
| Sidebar | A header label and close glyph above an unframed list; the divider is its only durable edge | A two-row workspace header assembly inside the shared perimeter: one content-bearing `EXPLORER`/action row and one joined separator. Tree, focus cursor, selection, and scrollbar share a stable content origin below it. |
| Document tabs | One row of unrelated colored blocks | One content-bearing tab row plus one structural baseline. The active tab opens into its editor by leaving a baseline gap; inactive tabs sit on the quiet header surface. Close, dirty, overflow, and `+` targets remain stable. |
| Editor splits | A vertical rule separates content, but its endpoints and focus do not participate in the shell | Split rules terminate in real junctions at document baselines and the panel seam/bottom edge. The focused editor pane uses a heavy non-color boundary on its owning side; inactive peers use the quiet rule. |
| Bottom panel | A heavy resize rule followed by flat utility tabs; the assembly is visually detached from the outer shell | A three-row transition: resize seam, one content-bearing utility header, one header/body baseline. Both horizontal rules join the sidebar divider and right perimeter. The panel remains workbench-width and the sidebar remains full-height. |
| Status | A flat filled terminal-edge row | A quiet grouped row below the workbench's joined bottom edge. Left identity/state and right document/tool state collide by priority and whitespace, not repeated pipes or a persistent palette advertisement. |
| Focus | Strong active colors and local cursor/selection, with weak region ownership | One composite structural region cue plus one local cue: active tab/baseline or focused boundary, then editor caret/sidebar row/terminal cursor. The same glyph distinction survives monochrome. |

This is structurally different from polished old Fresh because it reallocates
cells at the shell and split-layout boundaries. Theme changes alone cannot
produce the perimeter, baseline gaps, junctions, or panel header/body depth.

## Cell vocabulary

The wireframes use these glyphs as geometry notation, not a final mandated
border style:

| Mark | Meaning |
|---|---|
| `─ │` | quiet ownership boundary / draggable divider |
| `━ ┃` | focused ownership boundary; same hit rectangle as its quiet form |
| `┼ ├ ┬ ┴` | one cell joining two or more shell axes |
| `╭ … ╮` | active tab contour in the content-bearing row |
| an open baseline span | the active tab is connected to the content below |
| `···` | application content, not literal dots |

ASCII fallback substitutes `-`, `|`, and `+` without changing a rectangle or
hit target. The fallback may be less sculpted, but labels, gaps, and heavy
focus (bold/reverse when heavy ASCII is unavailable) must preserve meaning.

Coordinate notation is zero-based and half-open: `[x0,x1) x [y0,y1)`.

## 120x35 intended composition

The canonical fixture keeps its configured 24-column sidebar. This permits an
identical-fixture before/after comparison; #56C4 does not manufacture a visual
win by widening the explorer toward TTT's 30-column default.

```text
y=00  File   Edit   View   Selection   Go   LSP   Help                         (menu, quiet)
y=01  ╭ EXPLORER          ×┬╭ README.md × ╮ commands.rs* ×  workbench.rs ×  + ─────────────╮
y=02  ├────────────────────┼│              ╰───────────────────────────────────────────────┤
y=03  │▼ project_root      ││  1 │ pub fn workbench_axes() -> (u16, u16) {                 │
      │  > docs            ││  2 │     (40, 8)                                             │
      │  ▼ src             ││  3 │ }                                                       │
      │    commands.rs   ● ││························ editor content ···················│
      │    workbench.rs    ││                                                               │
y=22  │                    ├━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┤
y=23  │                    │ Terminal  Problems  References                            +  ▾ │
y=24  │                    ├───────────────────────────────────────────────────────────────┤
y=25  │                    │ $ cargo check                                                 │
      │                    │ ····················· panel content ······················· │
y=32  │                    │                                                               │
y=33  ╰────────────────────┴───────────────────────────────────────────────────────────────╯
y=34   Trusted  Local                                      Ln 1, Col 1  LF  UTF-8  Rust     (status)
```

The sketch shows the panel-focused state (`━` at `y=22`). In the
editor-focused state the same row is `─`; the active editor pane's owning
vertical split boundary becomes `┃` in a two-pane scene. The geometry does not
move when focus moves.

### Exact 120x35 rectangles

| Owner | Rectangle / cells | Contract |
|---|---|---|
| Menu | `[0,120) x [0,1)` | Existing one-row menu behavior; tertiary base style. |
| Main frame | `[0,120) x [1,34)` | Shared shell object. Left edge `x=0`, right edge `x=119`, lower edge `y=33`. |
| Sidebar allocation | `[0,24) x [1,34)` | Configured width still includes its workbench-facing divider. |
| Sidebar header | `[1,23) x [1,2)` | Label begins at `x=2`; trailing action rail is `[20,23)`, with close at `x=21`. |
| Sidebar header baseline | `[0,24) x [2,3)` | Left tee at `(0,2)`, sidebar/workbench junction at `(23,2)`. |
| Sidebar content | `[1,23) x [3,33)` | Cursor lane `x=1`; tree text begins `x=2`; reserved scrollbar is `x=22`. |
| Sidebar resize | `[23,24) x [3,33)` | Painted divider and pointer drag target are identical. Header and baseline do not start a resize. |
| Workbench stack | `[24,119) x [1,33)` | Exact rectangle passed to split/panel layout; right and lower perimeter cells are excluded. |
| Document header | `[24,119) x [1,2)` | Tabs, close cells, overflow, and `+`; no unrelated toolbar. |
| Document baseline | `[24,119) x [2,3)` | One structural row. Gap exactly equals active tab's visible `[tab_start,tab_end)` range excluding its side cells. |
| Editor content, panel open | `[24,119) x [3,22)` | 95x19 before per-leaf scrollbar/gutter subtraction. |
| Panel resize seam | `[24,119) x [22,23)` | Paint, hover, click, and vertical drag use this exact 95x1 rectangle. Junction `(23,22)` extends right from sidebar divider. |
| Panel header | `[24,119) x [23,24)` | Utility tabs share this row; fixed action rail `[114,119)`, `+` at `115`, collapse at `117`. |
| Panel baseline | `[24,119) x [24,25)` | Joins sidebar divider at `(23,24)` and right perimeter at `(119,24)`; active utility leaves an optional open span only when that remains unambiguous. |
| Panel body | `[24,119) x [25,33)` | 95x8 area handed to the existing ten-row utility leaf; its persisted preferred height keeps the same meaning. Terminal PTY sizing derives from the actual leaf content rectangle. |
| Main lower edge | `[0,120) x [33,34)` | One joined boundary separating workbench from status. |
| Status | `[0,120) x [34,35)` | Existing clickable segments retain exact recorded spans; collision policy removes lowest priority first. |

With the panel closed, the document header and baseline are unchanged and the
editor stack becomes `[24,119) x [3,33)` (95x30). No empty dock rows remain.

For the canonical side-by-side split, use a single vertical separator cell
column within `[24,119)`: the deterministic fixture places it at `x=72`.
Document header/baseline geometry is per leaf. The separator is
`[72,73) x [1,22)` with junctions at `(72,2)` and `(72,22)`; content rectangles
are `[24,72) x [3,22)` and `[73,119) x [3,22)`. A drag starts only on the
painted separator cells. When either editor is focused, this same column is
heavy; it does not grow to a second column.

## 80x24 constrained daily use

At 80 columns the same 24-column sidebar remains because the 55-column framed
workbench interior exceeds the protected 40 columns. With the desired panel
open, the editor receives exactly eight content rows. The panel therefore
remains visible, but it cannot grow further upward.

```text
y=00  File  Edit  View  Selection  Go  LSP  Help
y=01  ╭ EXPLORER          ×┬╭ terminal-native… × ╮ workbench.rs ×  > + ───────╮
y=02  ├────────────────────┼│                     ╰────────────────────────────┤
y=03  │▼ project_root      ││ 1 │ pub fn workbench_axes() -> (u16, u16) {     │
      │  > docs            ││ 2 │     (40, 8)                                 │
      │  ▼ src             ││············ editor (eight content rows) ······│
y=10  │    workbench.rs    ││                                                  │
y=11  │                    ├──────────────────────────────────────────────────┤
y=12  │                    │ Terminal  Problems  References               + ▾ │
y=13  │                    ├──────────────────────────────────────────────────┤
y=14  │                    │ $ cargo check                                    │
      │                    │ ··········· panel body ······················· │
y=21  │                    │                                                  │
y=22  ╰────────────────────┴──────────────────────────────────────────────────╯
y=23   Trusted  Local                         Ln 1, Col…  LF  UTF-8  Rust
```

### Exact 80x24 rectangles

| Owner | Rectangle / cells | Contract |
|---|---|---|
| Menu | `[0,80) x [0,1)` | Same surface; labels may elide by menu priority but do not wrap. |
| Main frame | `[0,80) x [1,23)` | Left `x=0`, right `x=79`, lower `y=22`. |
| Sidebar / divider | `[0,24) x [1,23)` / `[23,24) x [3,22)` | Same configured width and content origins as 120x35. |
| Sidebar header / baseline / content | `[1,23) x [1,2)`, `[0,24) x [2,3)`, `[1,23) x [3,22)` | No local reflow into another component grammar. |
| Workbench stack | `[24,79) x [1,22)` | 55 columns; right/lower perimeter excluded. |
| Document header / baseline | `[24,79) x [1,2)`, `[24,79) x [2,3)` | Overflow indicator and pinned `+` own stable trailing cells; active visible range owns the baseline gap. |
| Editor content | `[24,79) x [3,11)` | 55x8, the protected minimum height. |
| Panel resize / header / baseline | `[24,79) x [11,12)`, `[24,79) x [12,13)`, `[24,79) x [13,14)` | Height drag clamps here; action rail `[74,79)`. |
| Panel body | `[24,79) x [14,22)` | 55x8 before the utility leaf's own gutters. |
| Main lower edge / status | `[0,80) x [22,23)`, `[0,80) x [23,24)` | Status drops low-priority right items before collision. |

With the panel closed, editor content is `[24,79) x [3,22)` (55x19). Focus
transfer among editor, sidebar, and panel never changes any rectangle.

## 60x16 survival

Desired sidebar and panel visibility remain stored, but both are effectively
collapsed. A 24-column sidebar would leave only 35 framed workbench columns,
below the protected 40. An open panel would need its seam/header/baseline and a
real body after preserving eight editor rows, which cannot fit. The shell does
not render empty panel chrome merely to claim the panel is present.

```text
y=00  File  Edit  View  Selection  Go  LSP  Help
y=01  ╭ README.md × ╮ commands.rs* ×  workbench.rs ×  > + ───────╮
y=02  │              ╰────────────────────────────────────────────┤
y=03  │ 1 │ pub fn workbench_axes() -> (u16, u16) {              │
      │ 2 │     (40, 8)                                          │
      │············ editor content (58x11) ···················│
y=13  │                                                           │
y=14  ╰───────────────────────────────────────────────────────────╯
y=15   Trusted  Local                         Ln 1, Col…  Rust
```

Exact effective geometry is: menu `[0,60) x [0,1)`, main frame
`[0,60) x [1,15)`, document header `[1,59) x [1,2)`, baseline
`[1,59) x [2,3)`, editor content `[1,59) x [3,14)` (58x11), lower edge
`[0,60) x [14,15)`, and status `[0,60) x [15,16)`. Sidebar, sidebar resize,
panel seam, panel header, panel actions, and panel body have zero rectangles
and cannot receive pointer events. Restoring width/height restores desired
regions without stealing focus.

## Ownership axes and junction rules

The shell owns five reusable axes:

1. `frame_left` and `frame_right`: the persistent outside edges of main;
2. `sidebar_workbench`: the sidebar resize divider;
3. `document_content`: the baseline under each leaf's document header;
4. `editor_panel`: the workbench-width panel resize seam and its header/body
   baseline; and
5. `workbench_status`: the joined lower edge immediately above status.

Every crossing is painted once by a shell-level junction pass after component
backgrounds but before hover/focus overlays. Components may request an edge or
gap; they do not independently guess a corner glyph. In particular:

- sidebar header baseline + sidebar divider = `┼`;
- panel seam/baseline terminating at sidebar divider = `├`;
- vertical editor split terminating at document baseline = `┬` or `┼`;
- vertical editor split terminating at panel seam/lower edge = `┴`; and
- right/left frame endpoints use one corner, never a component border stacked
  against a shell border.

This can be implemented within the existing Rust/Ratatui architecture by
extending the named geometry already present, not by introducing a widget
framework or another scene tree:

- `ShellLayout` names `main_frame`, its perimeter, sidebar chrome/content, and
  the workbench stack rectangle handed to `SplitRenderer`;
- `FileExplorerLayout` names the header baseline and outer/shared edges in
  addition to its existing content/action/resize rectangles;
- split leaf layout uses a named desktop document-header presentation (header,
  baseline, content) instead of threading another boolean;
- `TabLayout` retains tab/close/overflow/action hit rectangles and adds the
  painted baseline plus active-gap range;
- utility presentation names resize seam, header, baseline, and body from the
  existing `UtilityDock` split; and
- paint, hover, drag, scene export, PTY sizing, and tests consume those exact
  rectangles. None may reconstruct them from constants.

## Semantic style roles

Geometry must pass in a monochrome rendering. Color then reinforces it through
these roles. Initial implementation should derive the roles from existing
`Theme` fields through one small `DesktopShellStyles` mapping; #56C4 does not
require expanding the serialized theme schema unless two roles prove
impossible to distinguish in both built-in dark and light themes.

| Role | Purpose | Existing source |
|---|---|---|
| `shell_surface` | sidebar/editor/panel body continuity | `editor_bg` / `editor_fg` |
| `chrome_surface` | quiet menu, inactive header remainder | `menu_bg`, `tab_separator_bg` |
| `boundary_quiet` | perimeter, baseline, inactive split | `split_separator_fg` on `editor_bg` |
| `boundary_focused` | one focused region edge | `cursor` plus heavy glyph |
| `text_primary` | active document/utility/sidebar label | `editor_fg` or `tab_active_fg` |
| `text_secondary` | inactive tabs, passive actions, unfocused header | `tab_inactive_fg`, `line_number_fg` |
| `active_document` | connected active tab surface | `tab_active_fg` / `tab_active_bg`; geometry still carries selection |
| `local_selection` | explorer row or active editor line | existing selection/current-line roles |
| `status_surface` | quiet persistent bottom information | `status_bar_fg` / `status_bar_bg` |
| `hover_action` | the one target under pointer | existing tab/menu hover roles |

The menu may keep mnemonic underlines for keyboard discovery, but underlining
must not be mistaken for global focus: menu text is secondary until menu focus
or hover is real.

## Focus and pointer contract

Focus changes style/glyphs, not layout.

- **Editor focused:** active document contour/baseline is structural cue one;
  the caret/current line is local cue two. In a split scene, the separator on
  the active pane's owning side becomes `┃` as part of cue one.
- **Sidebar focused:** `EXPLORER` gains the active header treatment and the
  selected row gains the existing leading cursor cell. The divider may become
  heavy only if no other sidebar region cue remains visible.
- **Panel focused:** the 95x1/55x1 panel resize seam becomes `━`; the active
  utility tab and terminal cursor/selected utility row are the local cue.
- **Unfocused:** selection and active-document identity remain legible but
  boundaries return to the quiet glyph/style.

Pointer geometry is last-painted geometry:

- menu item spans remain the actual label cells at `y=0`;
- sidebar close/action rail, content rows, scrollbar, and resize divider use
  the rectangles in the grid tables;
- each tab name and close cell owns only its visible clipped range; baseline
  cells are not tab click targets;
- document `+` and overflow controls have pinned visible cells at constrained
  widths;
- vertical split and panel seams use their single painted row/column for hover
  and drag; heavy focus does not enlarge the hit box;
- panel `+`/collapse actions use the trailing five header cells and win hit
  testing over tabs painted beneath them; and
- status clicks remain the recorded text spans after collision/elision.

No invisible grab strip may cross into editor text, the sidebar action row, or
the panel header. If a wider ergonomic drag target is later desired, it is a
separate, visibly justified interaction decision.

## Identity gate and proof obligation

The old 17/20 numerical gate is insufficient on its own. #56C4 adds this hard
gate to the implementation review:

> Show the overlay-closed after-frame for three seconds, then hide it. Can the
> reviewer classify it as one terminal desktop workbench and name at least
> four persistent ownership cues without referring to palette, syntax color,
> command palette, or implementation notes?

The four cues must include:

1. the shared perimeter and workbench/status separation;
2. the continuous sidebar and one joined sidebar/workbench axis;
3. the active document's connected baseline; and
4. either split junction/focus structure or the dock's joined
   seam/header/body assembly.

If the reviewer instead describes “Fresh with nicer tabs/colors/borders,” the
result is `REWORK` regardless of numeric critic score. The proof pack must put
before and after at the identical fixture, grid, theme, focus, sidebar width,
panel height, documents, and content. It must include overlay-closed dark
120x35 editor-only, sidebar-focus, two-split editor-focus, dock closed/open and
editor/panel focus, equivalent 80x24 states, 60x16 survival, and representative
light-theme ownership states. A color-normalized or monochrome rendering must
retain the four cues above.

## Preservation and non-goals

The following behavior is preserved, not reimplemented:

- buffer identity, editing, undo/redo, selections, cursors, and huge-file
  render behavior;
- LSP lifecycle, diagnostics, references, completion, hover, and navigation;
- split tree, leaf identity, tab target identity, maximize/close, grouped
  buffers, and terminal-in-split behavior;
- the existing terminal runtime, PTY, scrollback, key capture, process
  spawning, and terminal lifetime;
- `UtilityDock` content ownership, singleton routing, MRU/close policy,
  persistence, reveal/focus/restore, and plugin utility producers;
- file tree, decorations, remote/loading/error states, explorer navigation,
  configurable width, and left/right preference (right placement remains
  noncanonical but mirrors the same geometry safely);
- plugin APIs, virtual/composite buffers, status tokens, menu actions, and
  command/action dispatch;
- workspace/session restore, desired/effective region visibility, focus-return
  history, remote filesystem/process abstractions, and remote authority state;
  and
- centered/anchored transient surfaces already accepted under #4659.

Non-goals:

- no Bubble Tea, Lip Gloss, alternate UI framework, or second render tree;
- no pixel-perfect TTT copy, TTT palette, TTT three-row tabs, vertical terminal
  instance strip, exact labels, or fixed 30-column sidebar;
- no activity bar, additional sidebar modes, new core Output product, or new
  content model;
- no redesign of the Orchestrator widget dock; it remains preserved but
  excluded from the canonical shell;
- no `web-ui` implementation, parity, pixels, or browser acceptance gate;
- no deletion of the temporary legacy shell gate in this task; and
- no persistent row beyond the approved menu, document header/baseline,
  optional panel seam/header/baseline, main lower edge, and status rectangles.

If production cannot realize this silhouette without duplicating editor/core
behavior, introducing a second geometry authority, or violating the protected
40x8 editor surface, stop and return to this checkpoint. A result that keeps
the old unbounded component layout and merely changes its glyphs is not an
acceptable approximation.

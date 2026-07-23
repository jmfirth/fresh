---
id: 24YA
title: Extract TTT visual grammar into a reference dossier
status: complete
priority: P0
complexity: hard
tracks:
- shell-foundation
- visual-language
touches:
- plans/tasks/24YA-extract-ttt-visual-grammar-into-a-reference-dossier/README.md
opened: 2026-07-23
started: 2026-07-23T01:38:53.011809-04:00
closed: 2026-07-23
active_form: Extracting TTT visual grammar
---
Build the evidence layer for the desktop-shell visual constitution. Inspect the current eugenioenko/ttt repository, site, themes, screenshots, and if practical a locally run fixed-size instance. Identify the small canonical reference set and annotate WHY each composition works: hierarchy, border budget, alignment, density, focus, sidebar, tabs, split/panel relationship, bottom panel, status/command surfaces, overlays, narrow behavior, and terminal-native constraints. Separate transferable grammar from TTT-specific features and incidental colors/glyphs. Record source URLs/commit, licensing implications for any copied assets, concrete reference crops or reproducible capture instructions, anti-pattern contrasts with current Fresh, and the Tier-C questions Justin/root must decide. This is evidence, not the final visual constitution. Do not alter Fresh source or make final product decisions; write the durable dossier into this task README.

## Result

TTT's quality comes from a coherent **workbench silhouette**, not from a magic
palette or a collection of box-drawing glyphs. It presents one stable desktop:
a quiet global menu, a framed and independently useful sidebar, a dominant
editor, a subordinate but first-class bottom panel, and a low-noise status
surface. Shared edges join those regions into one object. Contrast is spent on
focus and selection; borders are spent on structure.

The most transferable lesson for Fresh is therefore:

> Make region ownership, alignment, and focus legible before decorating any
> individual widget.

TTT is not itself the specification. Its three-row sculpted editor tabs, fixed
30-column sidebar, exact border glyphs, and panel-under-editor silhouette are
design choices that need conscious adoption or rejection. Its 60x16 behavior
also shows the limit of imitation: it remains structurally coherent, but keeps
sidebar and bottom panel visible until the editor is reduced to roughly two
content rows. Fresh should take the visual grammar without inheriting that
small-terminal policy accidentally.

No TTT source or image asset was copied into Fresh. This dossier contains only
analysis, links, checksums, and reproduction commands.

## Provenance and source pin

Research was performed on 2026-07-23 against the canonical public repository:

- Repository: <https://github.com/eugenioenko/ttt>
- Website declared by the repository: <https://tttedit.dev>
- Inspected revision:
  [`afe561de0ceb6160ee49958b2b4e527155f2ca4b`](https://github.com/eugenioenko/ttt/tree/afe561de0ceb6160ee49958b2b4e527155f2ca4b)
  (`main` at clone time)
- Revision metadata: 2026-07-22 22:36:23 -0700, “Merge pull request #420
  from eugenioenko/fix/terminal-clear-scrollback”
- Local research environment: macOS/Darwin 24.6.0 arm64, Go 1.25.0, Git
  2.46.2

The website is generated from the same repository. Its Astro configuration
pins the public site URL and links back to the repository
([`astro.config.mjs`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/astro.config.mjs));
the home page embeds the checked-in hero video and describes the product as a
GUI in the terminal
([`index.mdx`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/src/content/docs/index.mdx)).
Source-pinned repository links are authoritative when the live site and the
current branch later diverge.

### Licensing implication

TTT is MIT-licensed, copyright 2026 Eugene Yakhnenko
([`LICENSE`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/LICENSE),
SHA-256 `c707616518e3fce85635504ec18ab7d12e204686a56f0b683601e300e6429aa2`).
Fresh is GPL-2.0. Reimplementing general visual ideas and independently drawing
our own shell requires no copied asset. If a future change copies a TTT image,
theme file, glyph table, or substantial source fragment, keep it separately
identified and carry TTT's copyright and MIT permission notice with the copy.
Do not import the marketing screenshots as Fresh baselines: they depict TTT,
are not deterministic Fresh output, and create provenance/review noise even
though the MIT license permits reuse with notice.

## Canonical reference set

Keep this deliberately small. The reference set exists to answer composition
questions, not to turn every TTT screenshot into an imitation target.

### R1 — complete desktop frame with a real terminal

- Source:
  [`docs-web/public/demo/screenshot.png`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/public/demo/screenshot.png)
- Raw dimensions: 1793x994 RGBA
- SHA-256: `dd83581eca18c1084513f133dc168d11e42f34d76ab2b006ef99d84ac097cf64`
- Use it to review: overall silhouette, menu/sidebar/tab alignment, active
  editor line, bottom-panel hierarchy, terminal nesting, and status density.

Why it works:

- The sidebar is visibly a sibling of the editor, not a titled popup stuck on
  top of it. Its local tabs and action affordance establish region ownership.
- The editor tab is connected to its content frame. The open baseline under
  the active tab reads like a selected desktop document rather than text on a
  row.
- The bottom panel begins at the editor column, so the explorer remains a
  continuous vertical navigation region. The terminal is subordinate by
  height but not visually provisional.
- One continuous frame and a small number of tees align every major region.
  The eye can reconstruct the whole layout from the edges alone.
- The status row is separated from the workbench and uses whitespace rather
  than repeated pipe glyphs to group information.

### R2 — hero sequence for state transitions

- Sources:
  [`demo.gif`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/public/demo/demo.gif),
  [`demo.webm`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/public/demo/demo.webm),
  and the reproducible
  [`demo.tape`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/public/demo/demo.tape)
- Dimensions: 1400x800, 24.84-second GIF
- SHA-256: GIF
  `d941b9ecf8213f3b39d0a07b0af79643d53bef2527ec05c06dec591db8b20bae`;
  WebM `84e7b59dc2266f5a41ea412ae3fc566a687eaf01e4cb7014eaa1c6ca5eacc099`;
  tape `468da977f01bb870dd604c91ec5e27af40382e40d116928700157bdd63ed98d3`
- Recreate from a pinned checkout with `make build && vhs
  docs-web/public/demo/demo.tape`. The tape creates isolated fixtures and
  config under `/tmp` and specifies font, pixel dimensions, padding, and theme.

Review the named acts in `demo.tape`, rather than relying on fragile timestamps:

1. **Act 1, editor + explorer:** selection can become visually strong without
   competing chrome becoming loud.
2. **Act 3, Changes + side-by-side diff:** a sidebar mode changes its contents
   while retaining the same regional grammar; the split is legible primarily
   through alignment and diff backgrounds.
3. **Act 4, theme picker:** a centered, bounded overlay leaves enough scene
   visible to retain context; input, divider, selection, and scrolling form a
   clear local hierarchy.
4. **Act 5, editor + terminal:** panel height and focus can change without
   changing what a terminal *is*; the outer frame stays stable while secondary
   regions reveal, resize, and disappear.

### R3 — layout invariance across palettes, not a theme target

- Gallery source:
  [`docs-web/public/themes/`](https://github.com/eugenioenko/ttt/tree/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/public/themes)
- Generation script:
  [`scripts/screenshot-themes.sh`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/scripts/screenshot-themes.sh)
- Theme schema and current default:
  [`theme.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/config/theme.go),
  [`default-dark.json`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/config/themes/default-dark.json)

Use only a contrasting pair—`01-vermeer.webp` and `29-slate.webp`—plus one
deliberately stylized border example such as `59-experiment-double-line.webp`.
The same composition remains readable across the pair; the experimental image
shows why glyph choice is incidental. The gallery is useful negative evidence:
blue fills, phosphor green, double borders, and rounded corners change mood but
do not create the hierarchy.

## Reproducible fixed-cell observations

TTT has a built-in simulation-screen harness. `--size WxH` fixes the cell grid,
`--exec` drives real commands/mouse/keys, and `screenshot` emits the rendered
grid as text
([`main.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/cmd/ttt/main.go#L66-L127),
[`exec_script.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/app/exec_script.go#L19-L74)).
The following procedure was run from the pinned TTT checkout:

```sh
go build -o /tmp/ttt-afe561d ./cmd/ttt
capture_cfg=$(mktemp -d /tmp/ttt-cfg.XXXXXX)

TTT_CONFIG_DIR="$capture_cfg" /tmp/ttt-afe561d --size 120x35 . README.md \
  --exec 'wait 400; screenshot /tmp/120x35-frame.txt; panel problems; wait 100; screenshot /tmp/120x35-panel.txt; key ctrl+p; wait 100; screenshot /tmp/120x35-palette.txt; quit'

TTT_CONFIG_DIR="$capture_cfg" /tmp/ttt-afe561d --size 80x24 . README.md \
  --exec 'wait 400; panel problems; wait 100; screenshot /tmp/80x24-panel.txt; key ctrl+p; wait 100; screenshot /tmp/80x24-palette.txt; quit'

TTT_CONFIG_DIR="$capture_cfg" /tmp/ttt-afe561d --size 60x16 . README.md \
  --exec 'wait 400; screenshot /tmp/60x16-frame.txt; panel problems; wait 100; screenshot /tmp/60x16-panel.txt; key ctrl+p; wait 100; screenshot /tmp/60x16-palette.txt; quit'
```

The text files were intentionally not committed. They are trivial to recreate,
contain project-relative content, and style is better inspected in R1/R2.
Their local-run SHA-256 values are recorded only as an audit fingerprint:

| Scene | Local-run SHA-256 |
|---|---|
| 120x35 frame | `55e305b20e595e0db9d389302f2e00eae335259d24dde37efa48ae269628fabf` |
| 120x35 panel | `4e46568c0c96f13bdf4444af707c091491b40502222ae4e80f2707a3dbb57e49` |
| 120x35 palette | `be54102d304cdaace2036b29d1ef2424ffde17572a879b663fa44457aff55a0f` |
| 80x24 panel | `64da0cf9fb37fb887acdf13f6b026e31626946d2c3c4675d666d0f08bcea18a5` |
| 80x24 palette | `49196a2ac52b53a86cefe6c9f49b73367aee32a2c8c96ce96047522786389f11` |
| 60x16 frame | `59b0717d7bf4a6e800007f258c81c435d7b732867673cb00cd19d91d1d2fed10` |
| 60x16 panel | `3e54c0f0c2c3f0d782a57944218f0ff72ca13be740eec01ce0c44c4684e88538` |
| 60x16 palette | `cbe7e2d33221a5195565000355c0efc8927501e14e1079c730c65c1f0abfa059` |

These are not portable golden hashes: the status bar includes relative Git
blame time, and environment/config can alter text. The fixed rectangles and
state sequence are the reproducible evidence.

### What the constrained captures prove

- **120x35:** the intended hierarchy is fully expressed. With the panel open,
  editor, panel tabs, panel content, explorer, and status all retain independent
  identities.
- **80x24:** the 30-column sidebar is retained; the active editor tab still
  reads clearly; the panel tab row overflows deliberately into `»`; the palette
  scales to 60% of the terminal (48 columns) and clamps within the frame.
- **60x16:** TTT preserves chrome rather than prioritizing the editor. The menu
  still fits and the centered palette clamps to 40 columns, but an open bottom
  panel leaves only about two editor-content rows. Long status segments win on
  the left and the right-side status details disappear. This is coherent
  degradation, not necessarily desirable degradation.

## Why the visual grammar works

### 1. Major regions form one comprehensible silhouette

The implementation composes `menu -> (sidebar | editor/bottom) -> status` as a
single vertical/root structure
([`widgets.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/app/widgets.go#L147-L205)).
The sidebar/editor frame draws shared outer edges and junctions instead of
wrapping every child in an unrelated box
([`split_panel.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/split_panel.go#L42-L126)).

Transferable rule: major rectangles should meet on deliberate axes. A viewer
should be able to erase the labels and still identify sidebar, workbench,
bottom panel, and status from shape and proportion.

### 2. Border budget is structural

TTT draws borders where ownership changes: the outer workbench, sidebar/editor
divider, editor/panel divider, panel-tab divider, and modal boundary. It does
not draw a separate box around each file row, status segment, menu label, or
terminal line. Shared edges use tees/corners, which makes the screen feel
constructed rather than tiled.

Transferable rule: spend one line on a boundary only if it explains nesting,
resizing, modality, or selection. Border style (`sharp`, `rounded`, `double`,
`ascii`, or none) is themable/incidental
([`settings.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/config/settings.go#L9-L13)).

### 3. Density comes from stable one-row local surfaces

The global menu and status are one row. Sidebar modes and bottom-panel modes
each occupy one tab row plus one separator row. Labels get one cell of lateral
breathing room. Actions sit at the trailing edge instead of becoming separate
toolbars. This is compact, but it is not undifferentiated.

Transferable rule: use predictable local header/action rows and whitespace
groups. Avoid text-in-border titles when the region needs modes, actions, dirty
state, overflow, or keyboard focus.

### 4. Alignment carries more hierarchy than color

The sidebar divider is continuous. Editor and panel share left/right edges.
The panel header spans its content. Status uses left/right alignment. Scrollbars
live at the content edge and do not create another panel. Repeated baselines and
vertical axes make neutral themes work.

Transferable rule: define a small alignment grid at shell level; do not let
component-local padding create one-column drifts between tabs, content,
scrollbars, and resize handles.

### 5. Focus is local and restrained

Active tabs use brighter/bold text, inactive tabs use muted text, focused trees
show a selected-row background, the editor uses an active-line background, and
dialogs use one selected row. The entire panel does not flash a saturated
outline just because focus moved. Theme fields distinguish active/inactive
tabs, selection, borders, semantic states, and active line without forcing
unrelated accents
([`theme.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/config/theme.go#L1-L65)).

Transferable rule: focus must be visible at both region and immediate-action
level, but only one or two signals should dominate at a time. Use active tab,
local selection/cursor, and perhaps one boundary change—not a glow on every
ancestor.

### 6. The sidebar is a workspace, not merely a file list

`Explore`, `Find`, `Changes`, and `Outline` share the same stable region; tabs
overflow, local actions remain at the right edge, and the contents below change
without changing the shell
([`sidebar_widget.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/sidebar_widget.go#L9-L59),
[`tabs.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/widgets/tabs.go#L81-L250)).
The default 30-column width is user-resizable and clamped
([`split_panel.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/split_panel.go#L10-L15)).

Transferable rule: give the Fresh explorer a durable panel identity and room
for future local modes/actions. The exact labels, 30-column default, and
always-visible behavior are not part of the rule.

### 7. Editor tabs create document/workbench depth

TTT's current editor tab renderer spends three rows: top line, tab-label row,
and baseline. The active tab has vertical sides and opens a gap in the baseline,
visually connecting the tab to its document. Overflow arrows and a trailing
more action reserve stable zones, and hit testing explicitly reuses render
geometry
([`tabbar_widget.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/tabbar_widget.go#L71-L238),
[`tabbar_widget.go` hit testing](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/tabbar_widget.go#L240-L330)).

Transferable rule: tabs must read as document selection and expose stable close,
overflow, and action geometry. The sculpted three-row form is a product choice,
not a requirement of the grammar.

### 8. The bottom panel is an intentional utility region

The panel is a sibling below the editor, separated by one draggable line. It
has its own `Terminal`, `Diagnostics`, `References`, and `Output` tabs plus
trailing actions. Content begins after a dedicated separator. Default height is
15 rows and resizing routes through the shared split geometry
([`content_split.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/content_split.go#L9-L88),
[`bottom_panel.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/bottom_panel.go#L9-L58)).
Terminal instances then nest a narrow vertical tab strip inside the region
([`terminal_panel.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/terminal_panel.go#L120-L150)).

Transferable rule: the shell designates/reveals one region and its focus;
terminal, problems, and references remain real reusable contents. This aligns
with Fresh's existing `UtilityDock` content primitive, but TTT's panel spans
only the editor side whereas Fresh's root utility split naturally spans the
full split-tree width. That difference must be decided, not hidden.

### 9. Status and command surfaces have different jobs

The status row fills one line, groups segments with open spacing, reserves
left/right sides, hides the right group when it would collide, and temporarily
replaces the row for notifications/actions
([`statusbar_widget.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/statusbar_widget.go#L30-L123)).
The command line is a framed three-row modal dock immediately above status;
the command palette is instead a centered overlay that is 60% wide, capped at
60 columns, and clamped to the terminal
([`commandline_widget.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/commandline_widget.go#L10-L107),
[`selectdialog_widget.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/selectdialog_widget.go#L114-L169)).

Transferable rule: persistent state, transient commands, and modal discovery
must not compete on one overloaded line. Each surface needs a stable semantic
role and collision policy.

### 10. Overlays preserve context and clamp to the frame

Palette and context menus draw one bounded surface over the scene, keep the
underlying layout visible, constrain themselves to terminal bounds, and use a
single selected-row treatment. Context menus calculate from content and clamp
away from right/bottom edges
([`contextmenu_widget.go`](https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/internal/ui/contextmenu_widget.go#L68-L160)).

Transferable rule: overlays should feel attached to the shell and preserve
spatial context. Exact double/single borders and a 60-column cap are incidental.

## Transferable grammar vs. TTT-specific choices

| Transfer to Fresh | Treat as evidence, not specification |
|---|---|
| One coherent shell silhouette | Go/tcell widget architecture |
| Stable regions with local modes/actions | Exact menu labels and keybindings |
| Shared axes and joined separators | Three-row sculpted editor tabs |
| Restrained border budget | Rounded/sharp/double/ASCII glyph sets |
| Active/inactive contrast hierarchy | Default-dark hex values |
| Bottom panel as presentation around reusable content | 15-row default height |
| Rendered geometry reused for pointer hit testing | TTT's exact grab-zone dimensions |
| Centered, clamped contextual overlays | 60% width / 60-column maximum |
| Status priority and collision policy | Git blame wording and segment order |
| Responsive survival rules stated explicitly | Keeping a 30-column sidebar at 60x16 |
| Unicode-width-safe, no-special-font baseline | Particular arrows, dots, `»`, and `⋮` |
| Mouseable visible controls with keyboard parity | Vertical terminal-number strip |

## Concrete contrast with current Fresh

The comparison baseline is Fresh's committed `Comprehensive UI A/B` visual
flow, especially
[`Comprehensive_UI_A_01_state_a.svg`](../../../docs/visual-regression/screenshots/Comprehensive_UI_A_01_state_a.svg)
and its authoritative
[`insta` text snapshot](../../../crates/fresh-editor/tests/common/snapshots/e2e_tests__common__visual_testing__Comprehensive%20UI%20A__state_a.snap).
The SVG is review evidence, not a mechanically compared image baseline; see
[#3X38](../3X38-map-the-visual-and-interaction-proof-strategy/README.md).

| Surface | Current Fresh pattern | TTT evidence / migration opportunity |
|---|---|---|
| Explorer | A standalone all-sides box with `File Explorer (Ctrl+E)` embedded in its top border and a close glyph | A durable sidebar region with local modes, trailing actions, and content below a dedicated divider. Keep Fresh's richer tree behavior; replace the provisional panel identity. |
| Workbench frame | Explorer terminates as its own box; editor content is comparatively unframed, so the two read as adjacent renderers | Major regions share one outer silhouette and joined separators. Fresh needs shell-owned axes around the existing split renderer. |
| Editor tabs | Efficient one-row colored labels separated by background cells | Stronger document/content connection and stable overflow/action zones. Do not assume this requires copying the three-row contour. |
| Split hierarchy | Strong content machinery, but separators and per-leaf tabs do not yet sit inside a larger desktop frame | Keep `SplitRenderer`; use the shell to establish primary workbench, sibling editor panes, and utility-region hierarchy. |
| Bottom utility | Terminal/virtual buffers are normal split contents; no persistent, generally presented bottom panel | A named, tabbed, resizable utility region. Reuse Fresh `UtilityDock`; add shell presentation and policy, not a second terminal runtime. |
| Status | Dense pipe-separated segments, vivid blocks, and a persistent `Palette: Ctrl+P` hint | Open spacing, left/right priority, local click targets, and whole-row notifications make the bar quieter. Fresh can retain its information while editing hierarchy and collision policy. |
| Command palette | Large bottom list plus a separate prompt row consumes much of the lower frame and obscures panel/workbench hierarchy | A centered bounded modal preserves scene context and creates its own input/list hierarchy. This is a composition choice, not just border polish. |
| Focus | Bright active tab and rich editor selections, but shell regions have little shared focus language | Coordinate active tab, local selection/cursor, and one regional signal so editor/sidebar/panel focus is obvious without saturating the screen. |
| Narrow layout | Existing behavior is not yet governed by a desktop-shell region priority policy | TTT supplies useful failure evidence: coherent shapes are insufficient when secondary chrome leaves only two editing rows. Fresh should test 120x35, 80x24, and 60x16 with explicit collapse priorities. |

The anti-pattern to avoid is a local makeover: rounding the explorer border,
changing tab colors, and drawing a panel header while leaving every rectangle
independently aligned. That would copy TTT's nouns without its grammar.

## Tier-C decisions for Justin and the orchestrator

These are the only choices found that materially change product silhouette or
architecture. Everything else above can become measurable visual-language
rules without repeated human taste review.

1. **Document-tab silhouette:** should Fresh spend three rows on TTT-like
   sculpted/connected tabs at normal sizes, or express the same active-document
   hierarchy in a flatter one-row/two-row desktop tab strip? This determines a
   defining visual signature and the vertical budget, especially at 80x24.
2. **Bottom-panel span:** should the panel live only beneath the editor region,
   keeping the sidebar full-height like TTT, or span the whole workbench width,
   matching Fresh's existing root-level `UtilityDock` seam? The former more
   directly matches the reference silhouette; the latter reuses current split
   geometry with less structural divergence.
3. **Small-terminal priority:** at 60x16, should the shell preserve sidebar and
   open panel as TTT does, or automatically collapse secondary regions in a
   named order to protect a minimum editor surface? This must be product policy
   before screenshot goldens freeze the constrained state.

The follow-on visual-constitution task #9M0A should record these answers, turn
the transferable rules into fixed scene/style contracts, and attach the
canonical R1/R2 references to its independent visual-critic rubric.

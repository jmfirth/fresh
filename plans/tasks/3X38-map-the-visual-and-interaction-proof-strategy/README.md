---
id: 3X38
title: Map the visual and interaction proof strategy
status: complete
priority: P0
complexity: medium
touches:
- plans/tasks/3X38-map-the-visual-and-interaction-proof-strategy/README.md
opened: 2026-07-23
started: 2026-07-23T01:11:58.639566-04:00
closed: 2026-07-23
active_form: Mapping visual proof infrastructure
---
Read-only testing investigation for #CE7T. Map Fresh fixed-size rendering, insta snapshots, SVG generation, screenshot documentation, theme screenshot CI, mouse/geometry E2E helpers, and exact targeted commands. Assess which existing tests can freeze the old shell during migration and how to add desktop-shell baselines without committing to permanent dual support. Propose a minimal visual/interaction matrix including constrained terminal sizes and focus/hover/panel states. Return evidence with file/line pointers and a staged proof strategy. Do not edit source or update baselines.

## Conclusion

Fresh has enough deterministic, fixed-cell infrastructure to start proving the
desktop-shell migration immediately. Its authoritative current golden is the
committed `insta` **text** snapshot, not the SVG. That distinction matters:
the two checked-in SVGs are regenerated every visual-test run and are useful
review artifacts, but are not themselves compared against an expected image.
Consequently, text/layout regressions can be caught today; color-only,
focus-ring, hover, and spacing polish need either direct focused assertions or
a small style-aware snapshot addition before they become mechanically guarded.

Do not wait for the planned whole-renderer `StyleScenario` extraction. It is
explicitly a skeleton with a 2–3 day prerequisite refactor. Start with the
existing harness, then add a narrow style-aware visual snapshot helper only if
the desktop chrome makes repeated color/focus regressions likely.

## Existing proof machinery

### Fixed-size text snapshots plus checked-in SVG documentation

- `EditorTestHarness::{new,with_temp_project,with_temp_project_and_config}`
  creates a deterministic Ratatui `TestBackend` at caller-supplied cell
  dimensions; isolated temporary project roots make paths stable
  ([harness.rs](../../../crates/fresh-editor/tests/common/harness.rs#L791-L864)).
  `resize()` changes both the virtual terminal and editor viewport, then
  renders ([harness.rs](../../../crates/fresh-editor/tests/common/harness.rs#L2531-L2542)).
- `visual_regression.rs` currently exercises two fixed flows: A at **100x30**
  with explorer/diagnostic/multicursor/scroll state, and B at **120x30** with
  split/command-palette/horizontal-scroll state
  ([visual_regression.rs](../../../crates/fresh-editor/tests/e2e/visual_regression.rs#L13-L155),
  [#L158-L265](../../../crates/fresh-editor/tests/e2e/visual_regression.rs#L158-L265)).
- `capture_visual_step()` renders, obtains the hardware cursor coordinate, and
  sends the Ratatui buffer to `VisualFlow`
  ([harness.rs](../../../crates/fresh-editor/tests/common/harness.rs#L2740-L2752)).
  `VisualFlow::step()` snapshots only joined cell symbols with
  `insta::assert_snapshot!`, then writes an SVG to
  `docs/visual-regression/screenshots/` and records step documentation under
  `docs/visual-regression/tests/`
  ([visual_testing.rs](../../../crates/fresh-editor/tests/common/visual_testing.rs#L57-L93),
  [#L102-L145](../../../crates/fresh-editor/tests/common/visual_testing.rs#L102-L145)).
- The two snapshot references and their SVG/docs are committed:
  `crates/fresh-editor/tests/common/snapshots/e2e_tests__common__visual_testing__Comprehensive UI {A,B}__state_{a,b}.snap`,
  `docs/visual-regression/screenshots/`, and
  `docs/visual-regression/tests/`. This makes them suitable migration
  baselines for cell geometry and glyph hierarchy.

### SVG and screenshot-gallery paths

- The visual SVG renderer emits per-cell background/text plus a cursor at a
  fixed 9x18 cell scale ([visual_testing.rs](../../../crates/fresh-editor/tests/common/visual_testing.rs#L183-L292)).
- `BlogShowcase` is the richer, **generated-only** SVG/gallery path: it adds
  key and mouse overlays, writes frame metadata, and places output in
  `docs/blog/<name>/` ([blog_showcase.rs](../../../crates/fresh-editor/tests/common/blog_showcase.rs#L52-L123),
  [#L148-L197](../../../crates/fresh-editor/tests/common/blog_showcase.rs#L148-L197)).
  `docs/blog/.gitignore` ignores frames and `showcase.json`, so it is review
  material rather than a committed golden.
- The ignored `theme_screenshot_gallery` runs a broad scene suite at **120x35**
  and writes generated frames under `docs/blog/theme-gallery/<theme>/`
  ([theme_screenshots.rs](../../../crates/fresh-editor/tests/e2e/theme_screenshots.rs#L707-L772)).
  Its scenes already cover explorer, split, palette, menus, overlays,
  settings, and an optional terminal ([theme_screenshots.rs](../../../crates/fresh-editor/tests/e2e/theme_screenshots.rs#L281-L340),
  [#L585-L621](../../../crates/fresh-editor/tests/e2e/theme_screenshots.rs#L585-L621)).
- Theme PR CI is intentionally narrow: it runs only for changes under
  `crates/fresh-editor/themes/**`, the gallery test, or its workflow; it
  launches ignored `theme_diff_gallery` and uploads the generated
  before/after artifact ([theme-screenshots.yml](../../../.github/workflows/theme-screenshots.yml#L1-L15),
  [#L51-L89](../../../.github/workflows/theme-screenshots.yml#L51-L89)).
  The test builds both sides from the same scene sequence
  ([theme_screenshots.rs](../../../crates/fresh-editor/tests/e2e/theme_screenshots.rs#L707-L733),
  [#L1255-L1265](../../../crates/fresh-editor/tests/e2e/theme_screenshots.rs#L1255-L1265)).

### Mouse, geometry, and terminal-faithful helpers

- The harness sends production `MouseEvent`s for click, move, wheel, and an
  interpolated drag, then renders ([harness.rs](../../../crates/fresh-editor/tests/common/harness.rs#L1229-L1387)).
  It can locate visible text by **cell** column safely, including Unicode box
  glyphs ([harness.rs](../../../crates/fresh-editor/tests/common/harness.rs#L449-L473),
  [#L1759-L1778](../../../crates/fresh-editor/tests/common/harness.rs#L1759-L1778)).
  That is the preferred way for a desktop-shell E2E to click what was drawn,
  instead of encoding a fragile pixel/cell constant.
- The test harness also supports a real ANSI/Crossterm-to-`vt100` round trip
  and comparison against the direct TestBackend buffer
  ([harness.rs](../../../crates/fresh-editor/tests/common/harness.rs#L1498-L1566)).
  Use it only for terminal-output/cursor behavior; it is unnecessary for
  ordinary shell layout snapshots.
- The application already caches paint-derived hit geometry. `TabLayout`
  returns rendered tab/close/scroll/new-tab rectangles and hit-tests those
  rectangles ([tabs.rs](../../../crates/fresh-editor/src/view/ui/tabs.rs#L35-L156));
  `WindowLayoutCache` retains explorer, content, split, separator, scrollbar,
  and tab geometry ([layout.rs](../../../crates/fresh-editor/src/app/types/layout.rs#L221-L252)).
  Existing tab-drag tests demonstrate using these real tab/split rectangles
  ([tab_drag.rs](../../../crates/fresh-editor/tests/e2e/tab_drag.rs#L27-L115)).
- Existing black-box-like patterns are better examples for new shell tests:
  locate the rendered `+` and menu text, click those cells, and assert the
  rendered result ([tab_new_button.rs](../../../crates/fresh-editor/tests/e2e/tab_new_button.rs#L28-L59),
  [#L90-L140](../../../crates/fresh-editor/tests/e2e/tab_new_button.rs#L90-L140));
  locate a menu item and use its drawn row for a hover assertion
  ([menu_bar.rs](../../../crates/fresh-editor/tests/e2e/menu_bar.rs#L583-L613)).
- Existing hover tests prove direct Ratatui-cell styles can be checked today
  (tab-close and scrollbar examples at
  [mouse.rs](../../../crates/fresh-editor/tests/e2e/mouse.rs#L1010-L1075),
  [#L2255-L2313](../../../crates/fresh-editor/tests/e2e/mouse.rs#L2255-L2313)).
  Keep such checks narrowly scoped to a visible style contract; otherwise
  follow `CONTRIBUTING.md`'s E2E rule to drive input and assert screen output
  ([CONTRIBUTING.md](../../../CONTRIBUTING.md#L62-L70)).

## Current limitations and unreliable assumptions

1. **The SVG is not a regression assertion.** `should_update_image()` returns
   `Ok(true)` even when the image exists ([visual_testing.rs](../../../crates/fresh-editor/tests/common/visual_testing.rs#L165-L181)).
   Every `VisualFlow` run rewrites its SVG and markdown; a passing test proves
   only the `insta` text reference. Do not describe the checked-in SVG as a
   pixel baseline until this policy changes.
2. **Text snapshots omit style.** `buffer_to_string()` joins only
   `cell.symbol()` ([visual_testing.rs](../../../crates/fresh-editor/tests/common/visual_testing.rs#L147-L163)).
   A palette-only chrome change, a subtle inactive/focused contrast regression,
   or hover with unchanged glyphs will pass the current goldens.
3. **The planned style answer is not available.** `StyleScenario` deliberately
   panics because layout/style/emit have not yet been separated
   ([style_scenario.rs](../../../crates/fresh-editor/tests/common/scenario/style_scenario.rs#L1-L44),
   [#L91-L105](../../../crates/fresh-editor/tests/common/scenario/style_scenario.rs#L91-L105)).
   It is a roadmap opportunity, not a usable dependency for the first desktop
   milestone.
4. **Theme CI does not cover shell-source changes.** The existing workflow's
   path filter will not run for `app/render.rs`, layout, tabs, explorer, or
   status code. A future desktop-specific visual job must be explicitly wired
   (or the main CI must invoke a fast desktop visual test).
5. **Documentation points to a missing file.**
   `docs/troubleshooting.md` refers to `docs/VISUAL_REGRESSION_TESTING.md`, but
   that file is absent. The live reference is `docs/internal/testing.md` §10.
6. **Some older E2Es inspect internal state or hard-code legacy rows/columns.**
   For example, tab drag reads layout internals and the legacy tab-row model;
   the current `plus` tests assume a tab row of 1. These are useful seam
   evidence, but should not constrain desktop composition. New tests should
   derive click points from rendered labels or use a unit test at the geometry
   seam, never freeze legacy row numbers as product behavior.

## Staged migration proof strategy

### 0. Establish a temporary legacy witness before changing the shell

Keep the existing `visual_comprehensive_a` and `visual_comprehensive_b`
snapshots as the first legacy witnesses. Before a large compositor cutover,
add only the missing migration-critical old-shell state(s): an open integrated
terminal/split and a click-derived tab/menu flow if the compatibility gate
changes input routing. Label the test/module `legacy_migration_*` and write its
deletion condition in the desktop-shell roadmap: delete it when the old shell
and its migration config gate are removed.

This is temporary rollback proof, not a permanent two-preset test matrix. The
same behavior-level tests for editing, splits, terminal I/O, LSP, and explorer
continue to run unmodified through the shared core. Only the old chrome's
visual witness is transient.

### 1. Land a small desktop-shell visual suite with the first vertical slice

Add a dedicated `desktop_shell_visual_regression.rs` (or a clearly named
section in the existing visual module) using the same `VisualFlow`/`insta`
path. Commit its text snapshots and SVG/doc artifacts only after direct visual
review. The desktop suite becomes the permanent shell suite after the legacy
one expires.

Minimal fixed-size visual matrix:

| Case | Size | State and proof |
|---|---:|---|
| Desktop frame | 120x35 | Project explorer, multi-tab bar, status/command surface, active editor focus. Captures the intended hierarchy. |
| Split + bottom panel | 120x35 | Two editor splits and the intended terminal/bottom panel open; capture both editor-focused and panel-focused states if focus changes chrome. |
| Overlay coexistence | 120x35 | Command palette or completion popup over the desktop shell; proves overlay z-order and status/prompt allocation. |
| Constrained frame | 80x24 | Explorer/panel visible where feasible; otherwise the intentional collapse/priority behavior. This is the mandatory narrow baseline. |
| Extreme narrow policy | 60x16 | One explicit survival case only: no panic, no out-of-frame hit areas, and a legible primary editing/prompt path. Do not snapshot every feature at this size. |

### 2. Add interaction witnesses with every newly interactive chrome surface

For each visible control, drive a rendered-coordinate click/drag and assert a
visible result. The minimum desktop interaction matrix is:

| Interaction | Required assertion |
|---|---|
| Explorer row / explorer focus | Click the rendered label; file opens or focus visibly moves without corrupting editor content. |
| Tab activate and close | Click rendered label/close glyph; active content or tab disappears as drawn. Include overflow at 80x24 if the desktop design retains tab overflow. |
| Split divider | Drag the drawn divider; snapshot/visible content proves both panes remain allocated and usable. |
| Bottom-panel toggle and focus | Keyboard and click route to the same visible open/focused state; panel input cannot leak to the editor. |
| Hover affordance | `mouse_move` over one tab/divider/panel control; assert its local visual change and that an adjacent cell/control does not change. |
| Resize | Resize normal ↔ constrained while explorer/panel/split are open; assert primary content survives and no stale old-frame geometry accepts a click. |

Prefer the `find_text_on_screen` approach over `get_tab_layouts` in E2Es. If
the property is specifically that renderer and hit tester share a rectangle,
put the rectangle contract in a focused unit test at the shell-layout seam and
use the E2E to verify the drawn control performs its action.

### 3. Strengthen only the style evidence the shell actually needs

At first, use existing direct `get_cell_style()` checks for a few explicit,
high-value contracts: active-vs-inactive tab, focused-vs-unfocused panel
border, one hover affordance, and divider/background continuity in both dark
and light themes. Do not create a full theme matrix for temporary legacy
chrome.

If recurring review finds style-only regressions, add a **small normalized
style snapshot** to `VisualFlow` (cell symbol plus foreground, background, and
modifiers) alongside its existing text snapshot. That is materially cheaper
and less invasive than unblocking `StyleScenario`; it should be a separately
scoped task. The longer-term structural `StyleScenario` remains desirable but
must not gate the shell project.

### 4. Make visual review visible in CI once desktop chrome is live

The normal committed `insta` desktop suite should run with ordinary E2E tests.
Add a path-filtered desktop screenshot-gallery job for shell/layout/theme
touches that uploads generated SVGs for human inspection. It should be
artifact-only like theme-diff CI; do not auto-accept or rewrite committed
baselines in CI. At old-shell deletion, remove the legacy gallery/witness and
leave this desktop job plus the permanent desktop snapshots.

## Targeted commands

Run these from the repository root. They are intentionally ordered from fast
and deterministic to optional artifact review.

```sh
# Existing committed text goldens plus regenerated local SVG/doc artifacts.
cargo test -p fresh-editor --test e2e_tests visual_comprehensive -- --nocapture

# Existing black-box-ish interaction witnesses most relevant to shell chrome.
cargo test -p fresh-editor --test e2e_tests tab_new_button -- --nocapture
cargo test -p fresh-editor --test e2e_tests terminal_resize -- --nocapture
cargo test -p fresh-editor --test e2e_tests test_tab_close_button_hover_changes_color -- --nocapture
cargo test -p fresh-editor --test e2e_tests test_scrollbar_track_hover_highlights_single_cell -- --nocapture

# Generate an inspectable (ignored) single-theme gallery. This writes ignored
# docs/blog/theme-gallery artifacts; review them, then discard unless intended.
FRESH_THEME=dark cargo nextest run --package fresh-editor --test e2e_tests \
  -E 'test(theme_screenshot_gallery)' --run-ignored ignored-only --no-capture

# The existing before/after theme CI equivalent; only useful for a theme change.
FRESH_THEME_BASE_REF=origin/master cargo nextest run --package fresh-editor \
  --test e2e_tests -E 'test(theme_diff_gallery)' \
  --run-ignored ignored-only --no-capture
```

For normal desktop-shell implementation work, replace the first command's
filter with the new desktop suite name and add the specific new interaction
test names. Treat any changed `.snap` or checked-in SVG as a review event;
never use a blanket snapshot-accept operation as proof of polish.

---
id: TNBM
title: Rebase the locked full-gate witnesses on the continuous desktop frame
status: complete
priority: P0
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/tests/common/harness.rs
- crates/fresh-editor/tests/common/scenario/input_event.rs
- crates/fresh-editor/tests/common/scenario/layout_scenario.rs
- crates/fresh-editor/tests/common/scenario/render_snapshot.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/semantic
- crates/fresh-editor/tests/semantic_tests.rs
- crates/fresh-editor/tests/integration_tests.rs
- docs/desktop-shell/daily-driver-qualification.md
- plans/STATUS.md
opened: 2026-07-26
started: 2026-07-26T19:29:36.328786-04:00
closed: 2026-07-26
---
HSF1 exact locked run 4f26e95b-2f09-4683-91a6-b14004903db4 at integrated 733db3128 scheduled 8,598 tests: 8,444 passed, 146 failed, 8 timed out, 171 skipped. The failure list clusters around rendered-coordinate assumptions after the accepted continuous outer frame, adaptive multi-mode sidebar, and utility chrome: Explorer rect/divider/drag, folding and scrollbar coordinates, line wrap/rulers, settings trees, menu/tab rows, semantic migrated fixtures, and literal/structural waits. Diagnose from shared observation/layout helpers first; do not mass-adjust magic constants or accept snapshots blindly. Reproduce by coherent failure clusters, fix semantic test geometry against cached rendered rectangles, preserve original failures, and file separate owning blockers for any genuine product defect. Acceptance is the exact locked cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets passing from a stable integrated candidate, plus focused cluster reruns, fmt/check, and an honest updated HSF1 evidence ledger. Browser-only parity remains out of scope.

## 2026-07-26 witness rebase ledger

An initial attempt to regenerate a name-only locked inventory was interrupted
during a cold all-features compile after 33.96 seconds when root recovered the
preserved failure names. No tests ran; it is not qualification evidence.

The Explorer cluster traced to four stale observation assumptions: comparing
sidebar placement to the pre-frame `main` origin, measuring minimum width from
an absolute border column, finding the global Explorer menu item instead of the
sidebar-local mode row, and splitting rows at the first `│` even though the new
outer frame now owns column zero. Tests now consume cached shell/sidebar
rectangles and assert their relationships. The nested-repository decoration
timeout reproduced sequentially for the full 180-second nextest limit while
the screen visibly showed `inner.py M`; scoping its predicate to the cached
sidebar rect reduced the same test to 0.53 seconds. The inactive terminal-theme
header unit witness now expects the explicitly configured inactive-tab
background already painted by production.

Focused Explorer rerun `4cab28c3-5a82-4915-910b-d11bb7a107c8` passed 8/8;
unit rerun `142fc493-8bab-4b4d-bd73-d6cec5073d60` passed 1/1. No production
behavior changed.

The wrapped-content semantic cluster had the same two shared stale
assumptions. Rendered-row witnesses excluded adaptive chrome vertically but
still admitted the continuous left/right perimeter, so gutter matchers treated
the frame `│` as the line-number separator. The snapshot projection now masks
cells outside the cached active content rectangle on both axes while preserving
terminal-absolute row/column indices. Mouse witnesses also targeted
`terminal_width - 1`; that cell is now the frame, not the vertical scrollbar.
The scenario DSL now resolves primary-scrollbar clicks, drags, and visibility
against the cached painted scrollbar rectangle. Cursor/margin parity includes
the cached content origin, and the fixed 80×24 triple-click fixture accounts for
the one-cell desktop perimeter. The 40-column virtual-line witness uses shorter
sentinels from both halves because the frame legitimately makes either 32-cell
half cross a wrap boundary.

Focused semantic evidence:

- `33773ab4-31db-4b77-a517-cc01b5fe796e`: hanging-wrap cluster 5/5.
- `01f38af7-957f-4b23-84b6-03e0dadb9c57`: diagnostic cluster run before the
  scrollbar projection fix, 65/85, preserving the exact remaining failures.
- `522fb159-ec44-4b43-9e20-af372cc3a836`: 78/81 after the shared projection
  fix; its three remaining direct-harness/raw-near-top witnesses were then
  rebased on the same cached rectangle.
- `b8dfa6b5-8685-4791-98a7-d958e2fbb0e0`: those final 3/3 passed.

No production behavior changed in this cluster.

The direct E2E mouse/scroll/ruler cluster repeated those raw-coordinate
assumptions in local helpers. Diagnostic run
`69396e4d-8a07-4daa-af2f-801957949fad` preserved 36 failures across 140 tests.
Scrollbar extraction, clicks, drags, hover, and small-buffer checks now consume
the cached scrollbar rectangle; ruler/cursor X assertions add the cached split
origin; wrapped-line clicks derive the last text cell and available width from
the painted content/scrollbar rectangles; tab-close hover consumes the
published close-button hit rectangle; viewport-fit counts derive from cached
height; and the leftover-character scan slices rows to active content before
classifying gutter text. Follow-up run
`f24f4ee2-153a-4f0a-8597-c521ebc91881` passed 129/132, with the final three
projection adjustments passing 3/3 in
`12c01bac-f425-49e3-b851-22d88d08de3f`. The leftover-character witness passed
1/1 in `58807dd8-d8e4-41eb-8d1a-28a4480ab024`. No production behavior changed.

The framed-modal/settings/large-file cluster exposed terminal-column
assumptions in helpers that treated UTF-8 byte offsets as display columns.
Settings tree and button probes now convert byte indices with Unicode display
width, highlight counting is scoped to visible section rows, and the focus
marker is asserted relative to the located label rather than at the legacy
modal origin. Keybinding scrollbar coordinates now model the 120×40 desktop
frame body instead of the whole terminal. Large-file gutter probes begin at the
cached content origin and traverse Unicode cells rather than slicing a string
at a terminal-column byte index. The nested settings button witness records the
initial focus before advancing through the cycle. Diagnostic run
`b578b184-a921-4831-b58a-0d185243678c` reduced the original 15 failures to 6;
the complete focused cluster passed 21/21 in
`06f8fcf9-56a7-48cb-a9af-1931b695b6f1`, and the final nested-button probe
passed independently without seeding its observed focus in
`646505b2-d9a4-4209-86b8-26a4fbf79063`. No production behavior changed.

A fresh full E2E diagnostic after the first four checkpoint clusters,
`de606a2f-931b-44b7-bd2f-d53124fe2dbe`, scheduled 3,222 tests: 3,152 passed,
62 failed, 8 timed out, and 159 were skipped in 784.260 seconds. The preserved
residuals now cluster around folding/gutters, inline diagnostics and popups,
markdown scrolling/borders, menus and prompt geometry, plugin/live-diff
gutters, theme/settings rendering, and a smaller set of interaction witnesses.
This is diagnostic evidence, not the locked acceptance run.

The folding cluster still clicked and sampled terminal column zero, which is
now the continuous outer frame rather than the active split's fold gutter.
Folding, issue #1568 restore, and issue #1571 lag witnesses now derive the
gutter column from the cached active content rectangle. The folded
gutter/content parity helper likewise removes the frame prefix before finding
the split-local `│` separator. Focused run
`e58dc5c4-df6b-440d-8791-2d49c86ef987` passed 62/62 (including the entire
folding cluster and both issue reproductions). No production behavior changed.

Inline-diagnostic witnesses now derive their first painted cell, scrolling
target, and truncation boundary from the cached active content rectangle. The
LSP status popup witness anchors its top border to the popup title instead of
mistaking the desktop frame's earlier `┐` for popup chrome, and compares the
popup edge to the cached scrollbar column rather than the terminal's legacy
last column. Diagnostic run `714a0bba-c1d0-4d64-b1f3-fcd87b177c78`
preserved the two inline failures; combined focused run
`f29192fe-1aba-4cd4-8c0d-286e68a840e4` passed 11/11. No production behavior
changed.

Cursor, ANSI-style, large-file gutter, and visual-selection witnesses added the
active content rectangle's X origin to their split-local gutter offsets. The
large-file parser also removes the continuous frame prefix before splitting at
the gutter separator. Diagnostic run
`98787707-2739-4dfa-b0e8-f60889c2e90f` preserved six failures across the 65
movement/rendering/selection tests; the six corrected probes passed 7/7
(including one same-name multibyte witness) in
`9e952ec3-fd93-474e-97a3-bf52c9c631b4`, and the complete three-module rerun
`ace23408-b625-4c5f-85bc-0097877a30ac` passed 65/65. No production behavior
changed.

The command-palette witnesses now assert suggestions and rejection prefixes
that remain visible inside the framed modal viewport instead of requiring
clipped suffixes or an item below the fold. Quickfix retention recognizes the
dock's rendered `Quickfix:` heading rather than the old buffer-style
`*Quickfix*` name. The language-settings sibling assertion uses a visible,
untouched nullable sibling, and the bracket-color probe adds the active content
origin to its buffer-local columns. Diagnostic run
`bd3a2732-df89-41eb-8149-4b449df85df2` preserved five failures across 102
tests; focused correction run `f9217814-5125-4c47-b092-e8f17bbdbce7` passed
4/5, the remaining settings witness passed 1/1 in
`eba7d880-edd3-4771-8386-da36c3414e3f`, and the complete cluster rerun
`f23c2baa-3352-4458-9d85-a00485d15404` passed 102/102. No production behavior
changed.

The next full E2E inventory,
`8f90c44d-c072-4264-94cf-00c00af181af`, scheduled 3,232 tests: 3,190 passed,
35 failed, 7 timed out, and 159 were skipped in 740.957 seconds. This reduces
the prior 62 failures and 8 timeouts to 35 and 7 while preserving the exact
remaining names. Residuals are concentrated in issue #1574 wrap sweeps,
Markdown compose scrolling, menu goldens, plugin gutter/live-diff waits,
search-replace docks, and a handful of geometry/theme probes. This remains
diagnostic evidence, not the locked acceptance run.

Eight direct framed-layout witnesses now consume the cached content,
scrollbar, tab, desktop-frame, workbench, menu, prompt, and status rectangles
instead of assuming terminal origins or an unframed 100%/30% Explorer base.
The first six corrected probes passed 5/6 in
`e7683f87-545d-45b1-8c00-b3a3bcc92a51`; the remaining Ctrl+End probe passed in
`41d3da36-48f2-4efd-b334-4e649c1d83c5`. Settings width passed in
`80e86a30-e666-4601-9b5d-7798f0b4beaa`, seven of the combined eight passed in
`6b3ffc16-4be4-448f-aa4c-d0a41a6a19de`, and the final frame-boundary prompt
witness passed in `13237f73-9ea6-4483-a384-87cce98f2051`. No production
behavior changed.

Menu witnesses now identify the dropdown's inner border beside its first item
instead of extending through the continuous frame's earlier left and later
right corners. The golden preserves the frame-inset menu-bar padding while
continuing to compare the dropdown itself byte-for-byte. Diagnostic run
`33f48e23-763d-4cb1-85ef-4f1478ff217e` preserved both failures; combined
focused run `504d288a-814f-4f99-979e-11612ffabbb7` passed 2/2. No production
behavior changed.

The final framed-witness clusters repeated the same observation drift in local
helpers. Markdown scrollbar drags now use the cached painted scrollbar;
issue #1574 preserves its pre-frame content grid and slices only the active
content body; table and gutter probes ignore the continuous perimeter; and
live-diff markers are scoped to the active gutter. Compose diagnostics,
occurrence highlights, palette swatches, vi-mode text, Git-log panes, popup
borders, and References/Search utilities now observe their rendered content,
split roles, or buffer ownership instead of terminal-edge columns and legacy
tab labels. The settings UTF-8 regression exercises the original proven
146-column truncation boundary and its 143–150 desktop-frame neighborhood,
rather than timing out while resizing through 211 unrelated widths. Focused
evidence includes `b4aa549f-7ca7-4f74-bffc-4985c34190ed` (3/4 before the
palette divider correction), `ff5f1de6-0f60-4cd9-a2ce-4db0955afae1` (2/2),
`dc449741-b84d-4dae-be5a-3c845d976ee3` (4/5 before the popup-frame
correction), and `f711b107-8581-4cf6-ac8a-21356cbe4b77` (the final menu and
Search utility cluster, 5/5). The live-diff pair also passed 2/2 under the
focused libtest filter. No production behavior changed.

Fresh full-E2E inventory `426c7197-aae7-41fe-bc70-ccbf3c25367e` from
committed checkpoint `afd54d8d6` scheduled 3,222 tests: 3,219 passed, two
failed, one timed out, and 159 were skipped in 570.369 seconds. The exact three
residuals were the View-menu extractor anchoring every menu on `New File` and
two Search/Replace assertions looking for the retired buffer-style tab label.
All three were rebased on the active menu item and utility split/buffer
ownership, then passed in focused run
`f711b107-8581-4cf6-ac8a-21356cbe4b77`. This is the final diagnostic inventory
before the exact locked all-features/all-targets acceptance run.

Exact locked gate `ab66e1f6-53c9-4411-94a8-8440b676cb54` from committed tip
`d60309a7d` scheduled 8,598 tests across 64 binaries: 8,595 passed, two failed,
one timed out, and 171 were skipped in 794.126 seconds. Its three residuals
were test-witness defects exposed only by the broader concurrent gate: the
large-output formatter completed and applied its result but crossed a brittle
wall-clock threshold; the no-selection formatter unnecessarily kept a fake LSP
shell alive and timed out under process-heavy contention; and the integration
diagnostic overlay sampled the pre-frame content column. The large-output
witness now asserts the semantic result (the pre-fix pipe deadlock instead
times out and cannot apply it), the no-selection case isolates the external
formatter it actually specifies, and the overlay consumes the cached content
origin. Locked all-target focused run
`d349c5bf-c146-46f7-9687-6f8f96b3d23b` passed these three 3/3. No production
behavior changed.

The next exact locked gate, `7fb548b4-5aeb-477c-aea1-536d6edf1b24`, from
committed tip `ea8859803` cleared all three corrections and scheduled the same
8,598 tests: 8,597 passed, one timed out, and 171 were skipped in 765.184
seconds. The sole timeout was the unrelated named-daemon terminal-rail
detach/reattach integration, which passed in the preceding exact locked gate
and then passed 1/1 in 0.344 seconds under the identical locked/all-features/
all-targets build in focused run `4c2dcd03-4472-4ab0-a280-06e3f61d925a`.
This is retained as honest flaky-gate evidence; no production or witness change
was made for a one-off test that already has nextest's external timeout.

Final exact locked acceptance run
`a20b90a6-60d7-486a-958c-7fefa807696b`, started from clean committed tip
`a68e6ad50`, scheduled 8,598 tests across 64 binaries: all 8,598 passed, one
was slow, and 171 were skipped in 728.500 seconds. The previously intermittent
named-daemon terminal-rail detach/reattach integration passed in this run. This
closes the continuous-desktop-frame witness rebase with the required
`cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets`
gate green and no production behavior changes.

Independent review correctly found three remaining observation-quality defects
despite the green gate. Two wrapping witnesses subtracted a scrollbar width
from the cached content rectangle even though that rectangle already excludes
the scrollbar; they now derive text width directly from the content rectangle
minus the left gutter and explicitly prove that the computed text span reaches
the cached right edge. The stale-cell scan now inspects the full cached content
width rather than omitting its final real cell. Finally,
`active_content_area()` resolves geometry by `effective_active_split()` instead
of the active buffer ID, so two leaves showing the same buffer no longer select
whichever leaf was cached first. A new same-buffer/two-leaf focus regression
proves that switching focus selects each leaf's distinct cached rectangle.
Locked all-feature/all-target focused run
`a2f43be6-71e6-4ce5-8da6-a4c2c33e652f` passed the two wrapping witnesses and
new focus regression 3/3. Run `179fb4fa-f076-4833-9968-6444d6f9a15c`
reported the widened stale-cell witness 1/1, but second independent review
proved that result vacuous: the detected last-content row equalled the cached
bottom, so zero blank rows and zero cells were scanned. It is retained as
diagnostic history, not right-edge acceptance evidence. No production behavior
changed.

The first corrected exact gate,
`485eb3a0-e0e4-4021-9783-56887e2cf0e9`, started from clean committed tip
`8312957d6` and scheduled 8,599 tests: 8,598 passed, one timed out, and 171
were skipped in 721.207 seconds. Its sole timeout was the unrelated live-diff
commit-clearing witness, which had passed in the preceding exact gate and then
passed 1/1 in 1.126 seconds under the identical locked/all-features/all-targets
build in focused run `7e157e93-ea38-4aae-ae23-9cc7e554a38f`. No change was
made for this isolated contention timeout.

The exact retry, `10a7622c-8bb4-491e-b78b-1b3facc4aff2`, ran from the same
clean committed corrected tip and passed all 8,599 tests, with three slow and
171 skipped, in 744.655 seconds. This is the final acceptance evidence after
independent-review corrections for the required
`cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets`
gate. No production behavior changed.

Second independent review corrected that vacuous stale-cell witness. The test
now renders the long fixture to seed the viewport, replaces it with two short
lines, drives ten mouse-scroll renders past EOF, and locates the final real
line by the rendered Ctrl+End cursor row instead of ambiguous frame/gutter
glyphs. It asserts nonzero rows and cells, exact row-width accounting, and
explicitly observes `content_area.right() - 1`. Locked all-feature/all-target
focused run `9d9cf1c0-60f7-4fc8-b44c-4e49aa8d9003` passed 1/1. Its uncaptured
focused execution observed 18 genuinely blank cached-content rows, 1,386
classified cells, and cached right-edge column 77 after scrolling. No
production behavior changed.

Final exact locked acceptance run
`40b30f9f-448a-464a-8aab-e67a6f55c7c8`, from clean committed tip
`648658447`, passed all 8,599 tests with 171 skipped in 557.052 seconds. The
non-vacuous stale-cell witness passed within that gate. This is the definitive
acceptance evidence after both independent-review rounds; no production
behavior changed.

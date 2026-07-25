---
id: 56C4
title: Make the persistent workbench feel like one real desktop editor
status: complete
priority: P0
complexity: hard
tracks:
- interaction-polish
- visual-language
touches:
- docs/desktop-shell/visual-language.md
- docs/desktop-shell/PERSISTENT_WORKBENCH_56C4_TARGET.md
- crates/fresh-editor/themes/dark.json
- crates/fresh-editor/themes/light.json
- crates/fresh-editor/src/view/theme/types.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/status_bar.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/src/partial_config.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/e2e/file_explorer.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
opened: 2026-07-23
started: 2026-07-23T17:59:53.730559-04:00
closed: 2026-07-25
active_form: Unifying Fresh into one quiet desktop editor
chrome_refinement_proof_commit: cc828eb87c6750073970a19164a97a763f288496
chrome_refinement_review_handoff: 11e52024bb9d77297805002cbf9c64a3228c2782
chrome_refinement_source_commit: 90fd738367d4c7ae32e25b5ae2b671c28acd1e57
correction_source_commit: ed09688fa7b3844172aeb0068addcf02c230b75c
proof_commit: 7ea29537c390cfd748705e633a11932513aa606d
review_handoff: 658e232df44f20a9b8285fc61dd77326192d46ee
source_commit: 2ba6b04fa92e571c1b09e842dfa6247322475492
tab_depth_correction_source_commit: f034a51c8157f9e446b8659c3aaad7e38b7c0b86
tab_depth_proof_commit: 5b66128b91a6434a252bbac98b3139960758b668
tab_depth_review_handoff: 0fca70c0f91cd46d0e8596bfabf39f6774a834c1
tab_depth_source_commit: 92e8e5ffd19db40fa3aea65fcd3b25e5cd9dca74
---
Justin's direct comparison of TTT's real desktop behavior with Fresh rejects
the geometry-first #56C4 implementation. The palette and transient surfaces
already moved into the intended visual class, but the persistent editor still
looks like independently styled terminal widgets. The correct goal is not
"more shell" or "more borders." It is the closest terminal-native
approximation of a real desktop editor: one quiet application surface whose
sidebar, documents, splits, utility panel, menus, and status remain coherent
through interaction.

This task is the P3 visual critical path. #HSF1 must not qualify the product
until this task passes Justin's live-build judgment.

## Rejected direction — evidence only, never merge

The prior Tier-C target `c763397a2`, implementation `e8145fc94`, proof pack
`07a07baa5`, correction `cb49508e8`, and republished proof `f2cb8b5a6` are a
**WON'T MERGE** design attempt. They proved useful geometry techniques, but
mistook explicit perimeter/junction structure for TTT's design philosophy.
The rounded outer frame, prominent box-drawing assembly, `EXPLORER ×` header,
and retained Fresh component styling do not solve the owning product problem.

Do not cherry-pick that branch or treat its one-look gate as accepted product
evidence. Reuse an implementation idea only after independently showing it
serves the revised target. The integrated baseline for this attempt is the
`desktop-shell` branch, not the rejected worktree.

## Reference evidence — inspect before editing

Read `docs/desktop-shell/PERSISTENT_WORKBENCH_56C4_TARGET.md` completely. Then
inspect all three local artifacts directly; do not rely on prose alone:

- `/Users/jfirth/Desktop/ttt.png` — TTT's quiet overlay-closed editor frame.
- `/Users/jfirth/Desktop/ttt.mp4` — 24.84 seconds of editing, multicursor,
  menus, Changes/diff, theme switching, bottom-panel resize/focus, terminal,
  and modal behavior.
- `/Users/jfirth/Desktop/fresh-demo2.gif` — 25.16 seconds of the Fresh
  sidebar/editor presentation that remains the negative comparison.

Generate local one-frame-per-second contact sheets and enlarge the meaningful
states. The reference files are evidence supplied by Justin and are not copied
into product assets. Record their hashes and the exact sampled timestamps in
the proof report so review is reproducible.

## Design philosophy

TTT's beauty is not primarily a palette, border glyph set, or collection of
components. It has a disciplined hierarchy:

1. **One application surface.** Editor, sidebar, and utility regions live on
   near-continuous base surfaces. Ownership edges and small value changes
   explain structure; contrasting background slabs do not.
2. **State becomes clearer, not louder.** Active line, selected tree row,
   active tab, focused pane, and chosen menu entry gain one restrained cue.
   Ordinary focus does not flood a region with accent color.
3. **Meaning earns contrast.** Diff additions/removals, diagnostics, and real
   semantic states may be strong. Inactive chrome, separators, tab bars, and
   status should recede.
4. **Stable composition through behavior.** Explore/Changes, one editor/two
   editors, panel closed/open, terminal focus, menus, modals, selections, and
   theme changes all remain recognizably the same application.
5. **Typography, spacing, and alignment do most of the work.** Borders appear
   only where ownership changes. Empty space is intentional. Labels align to
   content axes. The UI does not outline every widget.
6. **The editor remains dominant.** Chrome never competes with code. Line
   numbers, gutter, active line, selections, tabs, scrollbars, and status form
   a quiet depth hierarchy around the document.

Fresh currently violates this with independently boxed regions, filled tab
blocks, abrupt editor/sidebar/tab/status backgrounds, bright selection slabs,
and status/prompt surfaces that dominate the code. Merely replacing those
colors with nicer ones is insufficient; merely surrounding them with joined
rules is also insufficient.

## Product outcome

Deliver a coherent persistent desktop editor while preserving Fresh's superior
file-tree behavior and mature editor engine:

- Keep the Explorer's navigation, decorations, loading/error states, remote
  behavior, configurable width, and mouse semantics. Replace the typographic
  `>`/mismatched `▼` defaults with a width-safe matched caret pair such as
  `▸`/`▾`, with the existing configurability preserved.
- Give the sidebar a quiet local identity and action treatment without turning
  it into a separately filled box. Explorer-only remains sufficient for
  cutover; do not invent TTT's Find/Changes products merely to copy labels.
- Make document tabs belong to their editor surface. Active, inactive, dirty,
  close, overflow, preview, and focused states need a restrained hierarchy;
  avoid unrelated bright blocks and avoid spending three rows unless the
  evidence proves the vertical cost is necessary.
- Make editor panes look like sibling documents, not terminal boxes. Preserve
  the renderer, gutter, cursors, selections, diagnostics, scrolling, and split
  tree while tuning surface assignments, active-line treatment, and separator
  emphasis at the presentation owner.
- Make the bottom utility panel feel like the same application when closed,
  opening, resized, focused, terminal-backed, or showing another utility.
  Preserve `UtilityDock`, PTY, focus-return, MRU, and persistence behavior.
- Make menu, status, prompt, popup, and modal surfaces participate in the same
  value hierarchy. Preserve the already-accepted centered transient behavior;
  do not regress it while unifying its palette relationship to the workbench.
- Retain the excellent newer semantic palette direction, but audit which
  surface owns each color. The task is about contrast relationships and state
  hierarchy across bundled dark and light themes, not copying TTT hex values.

## Acceptance matrix

The proof must use identical Fresh fixture content, terminal dimensions, theme,
and focus for before/after captures. It must include rendered-output assertions
where behavior is testable and direct visual inspection for taste.

### Persistent and interaction scenes

At minimum capture:

1. 120x35 dark: editor + Explorer, editor focused.
2. 120x35 dark: Explorer focused with selected row and nested expanded/collapsed
   directories showing the matched caret pair.
3. 120x35 dark: two editor panes, focus transferred between them.
4. 120x35 dark: multicursor and multi-line selection without a wall of accent
   color.
5. 120x35 dark: bottom panel closed, open/editor-focused, open/panel-focused,
   and resized; include a real terminal grid.
6. 120x35 dark: a semantic high-contrast scene such as diff or diagnostics to
   prove meaning can remain strong while ordinary chrome stays quiet.
7. 120x35 dark: menu and centered modal over the persistent workbench.
8. Equivalent representative light-theme scenes.
9. 80x24 constrained editor/sidebar/panel scenes.
10. 60x16 survival with editor-first collapse and no stranded chrome.

### Hard visual gates

- **One-surface gate:** with labels mentally removed, the scene reads as one
  editor application, not adjacent independently themed widgets.
- **Border-removal gate:** if box-drawing glyphs are mentally removed, surface
  values, spacing, tabs, focus, and selection still express the hierarchy.
- **Grayscale gate:** active document, focused region, current line, selection,
  and inactive chrome remain distinguishable without hue alone.
- **Ordinary-state restraint:** no ordinary inactive region is more visually
  dominant than code; no full-width status/prompt/tab fill becomes the first
  thing seen.
- **Behavioral stability:** transitions among sidebar, split, panel, menu,
  modal, terminal, and theme states do not make the application appear to
  switch design systems.
- **Reference classification:** a reviewer must name at least five visible
  relationships shared with the supplied TTT evidence and at least five Fresh
  anti-patterns removed from the supplied Fresh GIF. "Nicer palette" alone is
  an automatic REWORK.

### Geometry and behavior gates

- Paint and pointer hit testing continue consuming authoritative rectangles.
- Tabs, close/overflow actions, Explorer caret rows/actions/resize, split
  dividers, panel resize/actions, status clicks, modal precedence, terminal
  translation, and PTY sizing retain discriminating tests.
- Preserve the established 40-column/8-row editor-first survival policy unless
  a new Tier-C checkpoint is explicitly approved.
- Preserve editing, LSP, navigation, terminal, utility, plugin, restore,
  remote, daemon, huge-file, Unicode-width, and no-special-font behavior.
- `web-ui/` remains outside scope and must not be edited or used as a gate.

## Implementation boundary

Fix the owning presentation layer. Prefer a small semantic surface/style
mapping over scattered hard-coded colors. Existing theme fields may be
reassigned when their semantics fit; add serialized theme roles only when a
real relationship cannot otherwise be expressed across dark/light and
terminal-adaptive themes. If theme types change, regenerate schema and prove
fallback loading for existing user themes.

Do not duplicate the buffer, viewport, tree, split, terminal, LSP, plugin, or
navigation models. Do not port the UI, add an activity bar, add core Output,
invent sidebar modes, restyle `web-ui`, or build a permanent preset system.
The temporary legacy shell remains rollback scaffolding until #3BDF.

## Validation and review

Run focused unit/geometry/interaction tests, the non-ignored visual regression
suite, `cargo fmt --all -- --check`, relevant `cargo check`/`clippy`, and any
theme schema/type generation required by the actual diff. Inspect every new or
changed SVG directly; snapshot generation is not visual review.

The author must commit source and proof in a clean isolated worktree and update
this task with exact commands/results, reference timestamps, before/after
commits, and artifact paths. One independent Sol `medium` reviewer will audit
source plus evidence. Justin/root owns the final live-build product judgment.

## Bail conditions

Stop and return to root if the result depends chiefly on a palette swap, adds
prominent perimeter decoration, requires a new editor/tree/content model,
cannot preserve shared input geometry, or needs a permanent row/column outside
the accepted responsive budget. A coherent mockup that cannot be expressed
through Fresh's existing Rust/Ratatui presentation seam is a product decision,
not permission to fork the editor core silently.

## 2026-07-23 implementation and proof handoff

The revised candidate is ready for the required independent Sol review and
Justin/root live-build judgment. Keep this task active until those judgments
land.

### Commits and implementation

- Before: `04af40f49de9ecacada29c839c7f6d59e6d96ed2`
- Source: `2ba6b04fa92e571c1b09e842dfa6247322475492`
- Proof: `4f00b96700972fdcdceab1c17d4563b8aafad1b6`
- Reassigned existing bundled dark/light theme roles into a near-continuous
  document surface family. The editor, post-EOF area, active document tab, and
  terminal now share one base surface; inactive tab rails and chrome recede.
- Made active-document ownership palette-independent with bold + underline on
  only the focused split's active tab. Focused Explorer and utility panel edges
  remain thin and quiet; the local header/selection/cursor carries focus.
- Simplified desktop Explorer identity, retained loading/search/remote/action
  behavior, and changed configurable defaults to the width-safe matched
  `▸`/`▾` pair. Default post-EOF tilde markers are now off but remain
  configurable.
- No layout rectangle, pointer target, buffer/tree/split/terminal model, theme
  type, serialized theme role, or `web-ui/` code changed. Theme schema/type
  generation was therefore not required.

### Reference evidence

One-frame-per-second contact sheets were generated locally under
`/tmp/fresh-56c4-evidence/`; the meaningful states below were enlarged and
inspected directly.

- `ttt.png` SHA-256
  `16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e`
- `ttt.mp4` SHA-256
  `fe09fd0f2315bad5e16cb79034647b2e11337a984b911a9b0d8ef383f1b4ec72`;
  inspected `03.500`, `04.500`, `05.500`, `07.500`, `09.500`, `11.500`,
  `14.500`, `16.500`, and `22.500` seconds.
- `fresh-demo2.gif` SHA-256
  `31ef71464e9748ce446fe8506129dde7d69c025b9a26b159e59a13721dcd402b`;
  inspected `00.500`, `07.500`, `08.500`, `12.500`, `15.500`, `21.500`,
  and `24.500` seconds.

Visible relationships shared with the supplied TTT evidence:

1. Sidebar, document, and utility regions read as neighboring parts of one
   near-continuous application surface.
2. The active document is clearer through typography and a local cursor, not a
   saturated tab slab.
3. Current line and ordinary selections use restrained neutral value changes.
4. Thin ownership edges explain splits and the panel without outlining every
   widget.
5. Menus, the centered command surface, status, and persistent chrome stay in
   one subdued surface family while the document remains dominant.
6. The diagnostic witness retains stronger semantic contrast than ordinary
   focus or chrome.

Fresh anti-patterns removed from the supplied GIF comparison:

1. Bright filled active-tab blocks no longer detach tabs from documents.
2. Post-EOF tildes and a differentiated empty-document slab no longer make the
   editor look like a terminal canvas.
3. The mismatched `>`/`▼` tree markers are replaced by `▸`/`▾`.
4. Focus no longer turns Explorer or panel separators cursor-white or heavy.
5. The real terminal no longer reads as an unrelated black region inside the
   editor shell.
6. Menu, status, prompt, popup, and selection fills no longer compete with code
   as independent high-contrast slabs.

### Published artifacts and inspection

- Canonical/task SVGs:
  `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_*.svg`
  (21 files: 12 canonical scenes, the required extra light modality scene,
  and 8 interaction steps).
- Review reports/manifests:
  `crates/fresh-editor/docs/visual-regression/tests/Persistent_Workbench_#56C4_*`.
- Text snapshots:
  `crates/fresh-editor/tests/common/snapshots/*Persistent Workbench #56C4*`.
- The four refreshed non-ignored SVGs (`Comprehensive UI A/B` and both
  `Legacy Migration` witnesses) were also rasterized and inspected directly.
- All 21 task SVGs were rasterized and inspected in a full-resolution contact
  sheet. The intended dark composition, multicursor selection, diagnostic,
  menu, real terminal panel, and representative light scene were additionally
  enlarged. Direct review caught a still-bright focused panel edge; source was
  corrected so both focused and unfocused panel boundaries use the quiet
  separator style before the final pack was published.

### Exact validation results

- `cargo fmt --all -- --check` — pass.
- `cargo test -p fresh-editor --lib test_tree_indicators_defaults_use_a_matched_width_safe_pair`
  — 1 passed.
- `cargo test -p fresh-editor --lib bundled_workbench_themes_keep_document_surfaces_continuous`
  — 1 passed.
- `cargo test -p fresh-editor --lib active_tab_uses_typography_to_connect_only_the_focused_document`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests test_file_explorer_custom_tree_indicators -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests test_enter_toggles_directory -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests canonical_desktop_fixture_realizes_the_representative_editor_scene -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests canonical_desktop_panel_focus_has_non_color_header_and_local_cursor -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test layout_geometry -- --nocapture` — 63
  passed, including authoritative panel resize/collapse, PTY grid, focus return,
  plugin utility, and survival geometry witnesses.
- `cargo test -p fresh-editor --test e2e_tests visual_regression -- --nocapture`
  — 14 passed, 7 publisher tests intentionally ignored.
- `INSTA_UPDATE=always FRESH_56C4_REVIEW_AFTER_COMMIT=2ba6b04fa92e571c1b09e842dfa6247322475492 cargo test -p fresh-editor --test e2e_tests persistent_workbench_publish_review_pack -- --ignored --nocapture`
  — 1 passed and published the final SHA-pinned pack.
- `cargo check -p fresh-editor --all-targets` — pass with existing repository
  warnings.
- `cargo clippy -p fresh-editor --all-features --all-targets` — pass with
  existing repository warnings (126 warnings in the broad E2E target).

## 2026-07-23 independent-review correction

The independent Sol-medium review accepted the core dark hierarchy and all
required TTT/Fresh relationship classifications, then returned REWORK on three
bounded omissions. They are corrected without changing the accepted palette,
focus grammar, sparse edges, Explorer carets, EOF policy, semantic contrast,
or any hit geometry.

### Correction commits

- Correction source: `ed09688fa7b3844172aeb0068addcf02c230b75c`
- Corrected proof: `7ea29537c390cfd748705e633a11932513aa606d`

### Corrections

1. Updated the stale Explorer default doc comments and regenerated all schemas
   with the repository-authoritative `./scripts/gen_schema.sh`. Only
   `crates/fresh-editor/plugins/config-schema.json` changed: both root defaults
   and property defaults now publish `show_tilde: false`, collapsed `▸`, and
   expanded `▾`.
2. Painted the authoritative five-cell document split-control rail with
   `tab_separator_bg` before overlaying the unchanged maximize/close icon
   cells. A light rendered-style test proves all five cells own the surface,
   the maximize target remains `rail.x + 1`, the close target remains
   `rail.x + 3`, both document rails are exercised, and every target remains
   pairwise disjoint.
3. Added and published
   `Persistent_Workbench_#56C4_light-modality-120x35-command-palette_01_command-palette_focused.svg`.
   The task-specific witness reuses the identical canonical fixture without
   broadening the permanent 9-dark/3-light matrix.

### Corrected visual inspection

All 21 #56C4 SVGs were rasterized and directly inspected again in
`/tmp/fresh-56c4-evidence/correction-contact.png`. The corrected light
editor-focused panel, light panel-focused panel, and new light command palette
were enlarged individually. The light document headers now show one continuous
neutral control rail with no Reset/black holes, while the centered palette uses
the same restrained light surface hierarchy. The two non-ignored SVGs changed
by rail painting (`Comprehensive UI B` and `Legacy Migration Terminal Split`)
were also rasterized and inspected individually.

### Correction validation

- `./scripts/gen_schema.sh` — pass; a second run was byte-for-byte idempotent.
- Generated config schema SHA-256:
  `29616eae4e4b7cbc90c801ee969ec3c01b2139d8b69f1e3efa09baf8755c60e2`.
- `jq -e` assertions over the generated root defaults and property defaults for
  `show_tilde`, `tree_indicator_collapsed`, and `tree_indicator_expanded` —
  pass.
- `cargo test -p fresh-editor --test e2e_tests light_desktop_split_control_rail_owns_its_complete_surface -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test layout_geometry -- --nocapture` — 63
  passed.
- `cargo test -p fresh-editor --test e2e_tests visual_regression -- --nocapture`
  — 15 passed, 7 publisher tests intentionally ignored.
- `INSTA_UPDATE=always FRESH_56C4_REVIEW_AFTER_COMMIT=ed09688fa7b3844172aeb0068addcf02c230b75c cargo test -p fresh-editor --test e2e_tests persistent_workbench_publish_review_pack -- --ignored --nocapture`
  — 1 passed and published 13 canonical/task scenes plus the 8-step
  interaction flow.
- `cargo fmt --all -- --check` — pass.
- `cargo check -p fresh-editor --all-targets` — pass with existing warnings.
- `cargo clippy -p fresh-editor --all-features --all-targets` — pass with the
  existing 126 broad E2E warnings.

## Independent verdict and integration

The bounded independent Sol-medium re-review returned **PASS** at
`658e232df44f20a9b8285fc61dd77326192d46ee`. It directly verified generated
schema/default agreement, all five light control-rail cells and unchanged
maximize/close geometry, corrected light SVGs, the new light command palette,
and all 21 task SVG / 14 manifest provenance relationships. The detached review
worktree remained clean.

The branch fast-forwarded into `desktop-shell` without conflict. Combined-tree
validation passed:

- `cargo fmt --all -- --check`;
- light split-control rail regression: 1 passed;
- `cargo test -p fresh-editor --test layout_geometry -- --nocapture`: 63 passed;
- `cargo test -p fresh-editor --test e2e_tests visual_regression -- --nocapture`:
  15 passed, 7 intentional publisher ignores; and
- `cargo build -p fresh-editor --bin fresh`.

The integrated candidate binary is `target/debug/fresh`. Keep #56C4 active
until Justin's live-build product judgment; a PASS there unlocks #HSF1.

## 2026-07-23 live-build refinement

Justin's live-build judgment is **targeted REWORK**: the one-surface hierarchy
is substantially better and must be preserved, but the persistent chrome still
needs a deliberate finishing pass in four areas:

1. **Frame borders:** use thin, square, low-contrast ownership edges where TTT
   uses them to make the application frame and sibling regions feel finished.
   Do not resurrect the rejected rounded perimeter, heavy junction sculpture,
   or borders around every rectangle. Borders must remain subordinate to code.
2. **Title areas:** compose the Explorer identity and other persistent local
   headers as intentional title/action surfaces rather than underlined text
   floating on the base. Focus must be clear without making the whole header a
   bright slab. Remote/search/loading variants must remain coherent.
3. **Document and utility tabs:** refine active/inactive/dirty/preview/close/
   overflow/action treatment so tabs visibly belong to their document or panel.
   The current bold underline is an improvement but not the finished desktop
   tab silhouette. Follow TTT's depth relationship without copying its exact
   three-row implementation or spending an unapproved permanent row.
4. **Toolbar spacing:** audit the menu bar, Explorer header/action rail,
   document tab/action rail, and utility header/actions for consistent one-cell
   padding and breathing room. Controls should group clearly and never collide,
   float awkwardly, or consume the protected constrained editor budget.

Publish identical before/after 120x35 dark editor/Explorer, two-pane,
panel-open, menu, and light scenes plus 80x24/60x16 witnesses. Add rendered and
pointer assertions for every width or action-rail change. The hard one-surface,
border-removal, grayscale, restraint, and behavioral-stability gates still
apply: this refinement must improve finish without turning the UI border-first
or fragmenting the accepted surface family.

## 2026-07-23 live-build refinement handoff

The targeted persistent-chrome refinement is ready for root/Justin live-build
review. Keep this task active until that product judgment lands.

### Commits and implementation

- Integrated before: `acce29b50cc504cb36eb337fe87d14586ab91960`
- Refinement source: `90fd738367d4c7ae32e25b5ae2b671c28acd1e57`
- Refinement proof: `cc828eb87c6750073970a19164a97a763f288496`
- Proof-provenance correction: `816db542a9a2c710fd1f5eb24fd8d6a470144972`
- Explorer chrome now composes its existing one-row identity as a quiet titled
  rule joined squarely to the authoritative workbench-facing divider. Its
  unchanged three-cell action group paints balanced ` × ` spacing, with the
  glyph rect derived from the group's middle cell and tested through the
  rendered glyph. Left and right sidebar orientations share the same computed
  ownership geometry; loading and settled tree states retain identical chrome.
- Active document and utility tabs connect to their content through surface
  depth and bold typography instead of an underline. One-cell `│` boundaries
  separate peer tabs; close actions recede to line-number contrast and gain a
  local hover surface; overflow uses width-safe `‹`/`›` affordances without an
  orphaned boundary after the left affordance.
- The existing menu, document, utility, and action rows retain their accepted
  heights and rectangle budgets. No permanent row/column, theme role, schema,
  buffer/tree/split/terminal model, or `web-ui/` change was introduced.

### Reference evidence and visual judgment

The supplied evidence was re-read directly before editing and retained its
previously recorded hashes:

- `ttt.png` SHA-256
  `16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e`.
- `ttt.mp4` SHA-256
  `fe09fd0f2315bad5e16cb79034647b2e11337a984b911a9b0d8ef383f1b4ec72`;
  inspected `03.500`, `04.500`, `05.500`, `07.500`, `09.500`, `11.500`,
  `14.500`, `16.500`, and `22.500` seconds.
- `fresh-demo2.gif` SHA-256
  `31ef71464e9748ce446fe8506129dde7d69c025b9a26b159e59a13721dcd402b`;
  inspected `00.500`, `07.500`, `08.500`, `12.500`, `15.500`, `21.500`, and
  `24.500` seconds.

All 25 affected SVGs were rasterized and inspected directly under
`/tmp/fresh-56c4-final.yc4urf/`: the 21 #56C4 scenes plus Comprehensive UI A/B
and both Legacy Migration witnesses. The 120x35 dark composition keeps code
dominant while the Explorer rule and raised active document supply finish; the
two-pane and utility states use the same quiet boundary/tab grammar; menu and
palette scenes preserve the accepted restrained overlay hierarchy. At 80x24,
the left overflow affordance no longer strands a separator. At 60x16, the
sidebar and panel still yield to a single-row document strip. The representative
light scenes retain the same depth order without black holes or accent slabs.

The one-surface and border-removal gates remain intact: deleting the sparse
title/divider/between-tab rules still leaves surface depth, typography, local
cursors, selected rows, and active lines to explain ownership. Grayscale and
ordinary-state restraint remain intact because no new hue-dependent cue or
high-contrast inactive slab was added. Behavioral stability remains intact
across sidebar focus, split focus transfer, panel focus/resize/collapse, menu,
palette, terminal, light theme, and constrained survival witnesses.

### Published artifacts

- Task SVGs:
  `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_*.svg`
  (21 files).
- SHA-pinned review reports/manifests:
  `crates/fresh-editor/docs/visual-regression/tests/Persistent_Workbench_#56C4_*`.
- Text snapshots:
  `crates/fresh-editor/tests/common/snapshots/*Persistent Workbench #56C4*`.
- Shared-chrome witnesses: Comprehensive UI A/B and both Legacy Migration SVGs;
  the corresponding changed snapshots are included where the flow snapshots
  text output.

### Exact validation results

- `cargo test -p fresh-editor --lib active_tab_uses_document_depth_and_subordinates_its_close_action -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --lib wide_grapheme_scroll_uses_one_normalized_offset_for_paint_and_hits -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --lib file_explorer_layout_names_every_painted_left_sidebar_region -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests test_file_explorer_rendered_close_button_click_closes_panel -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests test_file_explorer_right_side_left_border_drag_resizes -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests test_file_explorer_shows_placeholder_during_slow_build -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests canonical_desktop_fixture_realizes_constrained_pressure_inputs -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test e2e_tests canonical_desktop_panel_focus_uses_surface_depth_and_local_cursor -- --nocapture`
  — 1 passed.
- `cargo test -p fresh-editor --test layout_geometry -- --nocapture` — 63
  passed, including bottom-panel action, overflow, modal precedence, resize,
  collapse, PTY, focus-return, plugin, and survival geometry witnesses.
- `cargo test -p fresh-editor --test e2e_tests visual_regression -- --nocapture`
  — 15 passed, 7 publisher tests intentionally ignored. This includes the
  rendered-coordinate Legacy Migration chrome click.
- `INSTA_UPDATE=always FRESH_56C4_REVIEW_AFTER_COMMIT=90fd738367d4c7ae32e25b5ae2b671c28acd1e57 cargo test -p fresh-editor --test e2e_tests persistent_workbench_publish_review_pack -- --ignored --nocapture`
  — 1 passed and published the exact source-pinned 21-scene pack.
- `cargo fmt --all -- --check` — pass.
- `cargo check -p fresh-editor --all-targets` — pass with existing warnings.
- `cargo clippy -p fresh-editor --all-features --all-targets` — pass with
  existing repository warnings (126 warnings in the broad E2E target).

### Provenance correction

The initially recorded refinement source SHA contained a transcription error
and did not resolve as a Git object. The normal publisher was rerun with the
actual source commit `90fd738367d4c7ae32e25b5ae2b671c28acd1e57`.
All 14 #56C4 manifests now publish that exact `after_commit`; their reports,
SVGs, and snapshots remained byte-stable. `git cat-file -e` resolves the actual
source as a commit object, the invalid value is absent from the manifests and
this task, and `planner check` passes.

## 2026-07-23 independent refinement review and integration

Independent Sol-medium review returned **PASS** on the UI/source refinement.
The reviewer directly inspected all 25 changed SVGs plus the supplied TTT and
Fresh references, and verified that the Explorer title/action/divider rule is
sparse and square; tab depth, quiet closes, peer boundaries, and overflow remain
one-row and width-safe; and cached Explorer layout remains the shared authority
for render and pointer behavior across left, right, narrow, and loading states.

Root review caught the proof-only source-SHA transcription defect before
integration. Correction `816db542a9a2c710fd1f5eb24fd8d6a470144972`
regenerated the review pack against exact source
`90fd738367d4c7ae32e25b5ae2b671c28acd1e57`; all manifest SHAs resolve, and no
source code, SVG pixels, or snapshots changed in that correction. The corrected
branch fast-forwarded at `11e52024bb9d77297805002cbf9c64a3228c2782`.

Combined-tree validation passed: `cargo fmt --all -- --check`; focused active
tab, wide-grapheme overflow, rendered Explorer close, and right-side resize
tests; all 63 `layout_geometry` tests; visual regression with 15 passed and 7
intentional publisher ignores; `cargo build -p fresh-editor --bin fresh`; and
`planner check`. The debug candidate is `target/debug/fresh`. Keep #56C4 active
until Justin gives the live-build product judgment.

## 2026-07-24 constrained live-build tab-system rework

Justin's phone-width Mosh screenshot accepts the Explorer frame improvement but
returns the persistent tab system to **REWORK**. The screenshot is primary
acceptance evidence because it shows the real default `high-contrast` theme,
terminal focus, three sibling editor panes, overflow, split controls, and an
open utility dock together. Earlier dark/light fixture proof missed the actual
out-of-box failure.

The visible defects are concrete:

- the focused utility tab becomes a saturated yellow slab under the default
  theme and dominates both code and terminal content;
- document tabs still read as labels separated by pipes rather than documents
  connected to their panes;
- dirty, close, new-tab, overflow, maximize, and close-split affordances crowd
  together without a stable grouping rhythm;
- left clipping can expose debris such as `‹…e] 1 ×` instead of a legible
  semantic tab/overflow state; and
- document and utility strips do not yet feel like one tab grammar at the
  constrained widths used in real remote/mobile sessions.

The next pass must preserve the accepted sidebar, palette restraint, one-row
budget, and authoritative hit rectangles while rebuilding tabs as one semantic
component. Add the default high-contrast theme to the visual gate alongside
dark/light. Active tabs must connect through structure, surface depth, and
typography rather than saturated fill; inactive peers and action rails must
recede; utility tabs must use the same grammar at lower visual priority; and
overflow must prefer whole semantic tabs or a clear affordance over clipped
fragments. The phone screenshot is not copied into repository assets, but its
state must be represented by a deterministic constrained fixture.

### 2026-07-24 working-tree candidate

The screenshot-driven rework now treats document and utility tabs as one
semantic component. Active tabs use the document surface, bold label, and a
quiet trailing ownership edge; a first tab borrows its pane's existing frame
instead of producing a double rule. Inactive peers use one-cell breathing room
instead of visible pipe separators. Modified buffers use a compact `●`, virtual
terminal labels no longer expose metadata asterisks, close actions remain
subordinate, and overflow normalizes to whole tab ranges instead of revealing
label or close-button debris.

The default `high-contrast` theme is now an explicit 80x24 panel-focused proof
theme. Its passive menu strip, status palette hint, and scrollbars use a neutral
grayscale hierarchy; yellow and cyan remain available for semantic and
interactive states rather than dominating the ordinary editor frame. The
active tab uses the black document surface instead of the former yellow slab.

Focused validation on the working-tree candidate: all 12 tab unit tests pass;
the high-contrast loading assertion and both themed scrollbar tests pass; the
non-ignored visual-regression suite passes 15/15 with seven publisher tests
intentionally ignored; and the 14-scene #56C4 publisher passes. The constrained
high-contrast SVG was rasterized and directly compared with Justin's live-build
screenshot and the supplied TTT reference. Keep the task active for another
live-build product judgment.

### 2026-07-24 shared header/tab baseline follow-up

Justin's next live-build screenshot accepted the palette and semantic-tab
improvement, then identified the remaining composition defect: the Explorer
header and document tabs still looked like unrelated decorations. TTT's useful
lesson is a single aligned baseline—the sidebar header closes onto it, inactive
tab space continues it, and the selected tab interrupts it to open into the
document.

The working-tree follow-up implements that relationship within the existing
one-row and hit-rectangle budgets. A shared underline-colored strip style now
paints the Explorer header, inactive tabs, overflow/action cells, and remaining
tab-bar space. Active tab spans explicitly remove the inherited baseline. The
Explorer's old mid-cell `────` title rule and `┐` junction are removed, leaving
one padded title/action row whose bottom rule meets the pane divider and tab
strip. This is presentation-only: header height, tab widths, close targets,
overflow targets, split geometry, and content rectangles are unchanged.

### 2026-07-25 tab depth and spacing follow-up

Justin accepted the shared baseline and identified the next precise defect:
the selected tabs still had no visible top edge and the menu-to-workspace stack
was vertically cramped. The candidate now uses a two-row desktop chrome band at
workbench heights of 18 rows or more. The first row is quiet breathing room in
the Explorer and carries a selected tab's `┌───┐` top edge; the second row owns
the aligned Explorer identity, tab label/sides, actions, and shared baseline.
At 17 rows or fewer the same component deterministically compacts to the
one-row grammar, preserving the 60x16 survival budget.

The height decision is computed once from complete workbench height and fed to
every split, buffer-group layout, terminal PTY projection, bottom-panel
geometry, and Explorer layout. Label-row hit targets moved with their painted
cells; tab widths and horizontal hit ranges remain unchanged. The first raster
review at dark 120x35 and default high-contrast 80x24 shows a real open document
tab, aligned Explorer/header baseline, and deliberate air below the menu rather
than another filled toolbar slab.

The selected tab's vertical edge now carries the shared underline style on its
label row, forming a real side-to-baseline joint without substituting a corner
glyph whose horizontal stroke would sit at the cell midline. The label itself
remains un-underlined and visually open to the document surface. Final focused
validation passed formatting, Explorer/tab/split layout units, rendered panel
focus and control-rail checks, all 63 layout-geometry tests, all 15 non-ignored
visual-regression tests single-threaded, `planner check`, and a fresh
`cargo build -p fresh-editor --bin fresh`.

### 2026-07-25 independent-review correction

The final Sol-medium audit returned **REWORK** on one concrete geometry witness:
the shared E2E harness still defined the document content origin as fixed row 2.
At normal desktop height the adaptive band moves content to row 3, so the fold
gutter double-click test targeted the preceding rendered line. The correction
removes the fixed origin and derives the active content range, tab label row,
status row, and prompt row from Fresh's cached rendered geometry. Folding,
cursor, and click tests now consume that rectangle; the fixed 80×24 declarative
triple-click fixture records its actual row 3 origin.

Focused correction validation passes the original failing fold test, all 19
folding E2E tests, issue #1568, both issue #1571 tests, the cursor/menu modality
test, four migrated triple-click scenarios, formatting, and `planner check`.
The bounded independent Sol-medium re-review returned **PASS** at handoff
`0fca70c0f`: it also exercised 60×16 survival/restoration, verified that no
stale fixed content-origin consumers remain, confirmed all 15 manifests pin the
exact correction source `f034a51c8`, and proved SVG/snapshot bytes were unchanged
by the test-harness correction. Justin accepted the live candidate; #56C4 is
ready to close and unblock daily-driver qualification.

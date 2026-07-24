---
id: 56C4
title: Make the persistent workbench feel like one real desktop editor
status: active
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
active_form: Unifying Fresh into one quiet desktop editor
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

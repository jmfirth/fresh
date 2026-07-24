---
id: 56C4
title: Make the persistent workbench unmistakably desktop-class
status: active
priority: P0
complexity: hard
tracks:
- interaction-polish
- visual-language
touches:
- docs/desktop-shell/visual-language.md
- docs/desktop-shell/PERSISTENT_WORKBENCH_56C4_TARGET.md
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/status_bar.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
opened: 2026-07-23
started: 2026-07-23T17:59:53.730559-04:00
active_form: Recomposing the persistent desktop workbench
---
Justin's live repo-build review is a product NO-GO: the palette reaches the intended visual class, but the always-visible editor still reads as polished Fresh rather than a TTT-class terminal desktop application. Recompose the persistent shell and repair the acceptance rubric so this cannot pass through subtle chrome changes again.

This supersedes the earlier 19/20 persistent-shell score. That review proved
internal coherence and regression coverage, but its rubric did not require a
meaningful enough one-look identity change. With every overlay closed, the
workbench itself must now read as a terminal desktop application—not merely as
Fresh with a stronger palette.

## Product outcome

Create an unmistakable persistent workbench silhouette while preserving the
editor engine and the authoritative geometry already landed:

- a continuous workspace sidebar whose header, tree, selection/focus state,
  and lower edge read as one owned region;
- a compact document tab strip visibly joined to the editor surface, with
  clear active-document and dirty/close hierarchy;
- structural split separators and a restrained, non-color-only cue for the
  focused pane;
- a workbench-width bottom dock that reads as an intentional sibling of the
  workspace above, with a composed header/body and aligned action rail;
- a quiet, grouped status/command surface rather than unrelated text at the
  terminal edge; and
- aligned ownership boundaries across sidebar, workspace, dock, and status.

Use cells for hierarchy, grouping, alignment, and focus. Do not add an activity
bar, new sidebar modes, a core Output product, or decorative boxes around every
widget. The Orchestrator widget dock remains available but is excluded from the
canonical shell. Explorer is the only canonical sidebar product; mirrored
right placement may continue as noncanonical configuration. `web-ui/` is out
of scope and must not be edited or used as an acceptance gate.

## Required target checkpoint

Before production edits, compare the current integrated branch and the pinned
TTT reference at the same fixture, theme, and 120x35 grid. Publish
`docs/desktop-shell/PERSISTENT_WORKBENCH_56C4_TARGET.md` containing:

1. at least five concrete persistent-frame deltas visible with overlays closed;
2. annotated cell-level target wireframes for 120x35 and 80x24, plus the
   intended 60x16 survival behavior;
3. the ownership boundaries, aligned axes, semantic theme roles, focus cues,
   and pointer/resize rectangles affected; and
4. an explicit non-goals and preservation list covering editor/LSP/buffer,
   terminal, plugin, navigation, restore, and remote behavior.

Commit and report this target checkpoint to root before implementation. This is
a Tier-C composition gate: a plausible implementation is not permission to
silently choose a different silhouette.

## Acceptance and proof

- Make overlay-closed persistent scenes the primary visual evidence: editor
  only, explorer focused, split focus, dock open/closed, and dark/light at the
  canonical 120x35, 80x24, and 60x16 sizes.
- Publish before/after captures at identical fixture, size, and theme. The
  structural delta must remain legible without relying on hue alone.
- Add a persistent-shell identity gate to the visual constitution and review
  rubric. A reviewer must make a one-look classification and name the new
  region-ownership cues; palette-only or subtle chrome changes cannot pass.
- Keep one geometry authority for paint, mouse hit testing, focus, divider
  resize, panel translation, and terminal PTY sizing. Add discriminating tests
  for every changed rectangle or interaction target.
- Preserve existing editing, LSP, navigation, terminal, utility, plugin,
  restore, remote, and constrained-terminal behavior. Run the focused geometry,
  interaction, snapshot, and visual suites plus the appropriate source gate.
- Require independent Sol-medium source/proof review and direct inspection of
  the regenerated SVGs. Justin/root owns one final live-build product judgment
  at the milestone boundary; autonomous review should eliminate pixel-by-pixel
  supervision before that point.

Bail and return to the target checkpoint if the overlay-closed frame still
reads as the old Fresh shell, if the design requires duplicating editor/core
behavior, or if it requires a new UI framework or content model. Escalate before
adding permanent rows/columns outside the approved wireframes.

## Target checkpoint outcome

Root approved the Tier-C target in commit `c763397a2` on 2026-07-23. The
approved cell budget is the shared main perimeter, sidebar and document
baselines, joined split/panel axes, panel header/body assembly, and lower edge
specified in `PERSISTENT_WORKBENCH_56C4_TARGET.md`. Production must implement
that structural silhouette; substituting a lighter decoration-only treatment
requires returning to this checkpoint.

## First implementation review

The first production handoff is `e8145fc94` with 12-scene proof pack
`07a07baa5`. Independent Sol-medium review returned **REWORK**, while explicitly
passing the hard one-look identity gate: the new frame reads as one terminal
desktop workbench through the shared perimeter/lower edge, continuous sidebar
axis, connected active-document baseline, and joined split/dock assembly. The
visual direction is therefore retained; do not roll back to decoration-only
chrome.

Required corrections before integration:

- mirror shell junction ownership correctly for a right-side explorer and
  restore its focused E2E witnesses;
- enforce the protected 40 editor-content columns after perimeter and scrollbar
  subtraction, not before;
- prevent the shell perimeter pass from overwriting the sidebar baseline's
  left tee, and add the missing endpoint assertion;
- replace repeated pipe-delimited constrained status grouping with the approved
  whitespace hierarchy;
- update the bottom-panel minimum for the added baseline so four real content
  rows remain; and
- consume the authoritative `frame_left`, `frame_right`, and `frame_bottom`
  rectangles instead of reconstructing their coordinates in paint.

Review worktree was clean and production correction is required. Keep this task
active through exact-SHA correction review and Justin/root's live-build
judgment.

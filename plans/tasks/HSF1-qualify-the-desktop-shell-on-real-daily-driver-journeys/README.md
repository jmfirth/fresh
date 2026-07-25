---
id: HSF1
title: Qualify the desktop shell on real daily-driver journeys
status: active
priority: P0
complexity: hard
tracks:
- daily-driver-cutover
blocked_by:
- 56C4
touches:
- docs/desktop-shell/daily-driver-qualification.md
- crates/fresh-editor/tests/e2e/daily_driver.rs
- crates/fresh-editor/tests/e2e/mod.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/visual_testing.rs
- crates/fresh-editor/docs/visual-regression
- plans/STATUS.md
opened: 2026-07-23
started: 2026-07-25T03:25:14.544960-04:00
active_form: Qualifying the desktop daily-driver candidate
---
Prove the default desktop shell can carry representative editing, navigation,
LSP, terminal, utility, restore, constrained-size, and pointer journeys without
using `editor.legacy_shell`. Combine deterministic gates with the
Justin-approved dogfood window and defect threshold, then publish an explicit
GO/NO-GO that is the sole evidence gate for #3BDF.

This is qualification, not a late implementation grab bag. If a journey finds
a product or correctness defect, file the smallest owning-layer follow-up in
the earliest honest phase, block this task on it, and keep the original failing
witness. Do not repair unrelated findings inside the qualification patch.

## Candidate and journey matrix

Pin one candidate commit and record toolchain/platform/terminal facts. The
matrix must exercise the desktop default with no config override:

1. **Local editing:** cold project open; explorer keyboard/mouse navigation and
   preview promotion; Quick Open; edit/save/dirty close; horizontal and vertical
   splits; tab overflow/close/reorder; search/replace; completion, diagnostics,
   references, and result navigation with a deterministic mock LSP.
2. **Integrated utility:** create two terminals; type and scroll; enter/leave
   terminal mode; select/copy; resize; collapse/reveal; Problems and References
   arbitration; close active/inactive/final targets; return to the MRU editor;
   verify process/buffer identity survives non-destructive presentation changes.
3. **Lifecycle:** save and restore a workspace whose selected runtime utility
   sits over durable editor/terminal tabs; preserve desired/effective sidebar
   and panel state, preferred dimensions, focus return, dirty buffers, and
   terminal history. Exercise direct launch and daemon detach/reattach. Use
   Fresh's remote filesystem/process test abstractions for an SSH-shaped journey;
   do not require public network access for the deterministic gate.
4. **Composition:** replay representative journeys at 120x35, 80x24, and
   60x16; switch dark/light; traverse editor/sidebar/panel/overlay focus by
   keyboard and mouse; resize both dividers; prove modal precedence and
   restoration without focus steal.
5. **Presentation integrity:** run the canonical persistent-workbench and
   transient-surface review packs, shared TUI scene/geometry/action witnesses,
   and the bottom-panel mouse/action routes. The browser UI is not a product or
   cutover target for this fork.

## Cutover evidence

- Add a rendered-output E2E journey module that composes the high-value steps
  above and discriminates the desktop default from the rollback shell. It must
  fail if the candidate enables `legacy_shell` or silently skips a required
  surface; model-only checks remain in focused unit/integration tests.
- Run the focused journey, `cargo nextest run --locked --all-features
  --all-targets`, all canonical visual/geometry/scene gates, plugin type checks
  when relevant. Record exact commands and results. Browser-only suites and
  failures do not gate this TUI qualification.
- Publish `docs/desktop-shell/daily-driver-qualification.md` with candidate
  commit, environments, matrix results, inspected artifact paths, open-defect
  ledger, known platform limitations, and an explicit GO or NO-GO. Never
  convert an unexercised environment into a passing cell.
- Complete the Justin-ratified dogfood window using the desktop default only.
  Record real session dates and journeys, not elapsed idle time. Authorization
  requires the ratified severity threshold and Justin/root's explicit GO.
- Require one independent Sol `medium` audit of source-neutral evidence,
  discriminating witnesses, failure ledger, and reproducibility. Justin/root
  owns the final product judgment; the reviewer cannot average away a known
  correctness or visual-contract failure.

The task is complete only with GO evidence. A NO-GO leaves it pending/blocked
on concrete follow-ups. Defer core Output invention, additional sidebar modes,
plugin utility persistence/namespacing, GUI backend restyling, browser pixel
or semantic work, and unrelated upstream-core improvements unless Justin explicitly makes
one a cutover prerequisite.

---
id: TN80
title: Repair stale desktop rendered-coordinate E2E witnesses
status: complete
priority: P0
complexity: medium
tracks:
- daily-driver-cutover
blocked_by:
- 8JD8
- STGF
touches:
- crates/fresh-editor/tests/common/harness.rs
- crates/fresh-editor/tests/e2e/preview_tabs.rs
- crates/fresh-editor/tests/e2e/buffer_lifecycle.rs
- crates/fresh-editor/tests/e2e/command_palette.rs
- crates/fresh-editor/tests/e2e/crash_repro.rs
- crates/fresh-editor/tests/e2e/dock_panel_routing.rs
- crates/fresh-editor/tests/e2e/explorer_bugs.rs
- crates/fresh-editor/tests/e2e/explorer_context_menu.rs
opened: 2026-07-25
started: 2026-07-25T03:46:50.351245-04:00
closed: 2026-07-25
---
HSF1 qualification on candidate `d737190d2` found a cluster of stale
rendered-coordinate/text E2E witnesses after the accepted adaptive two-row
desktop band. The product frames visibly contain the expected tabs, Explorer
rows, and status/prompt state, but fixed rows and non-OSC-safe extraction read
mojibake or click the wrong surface. This makes the deterministic cutover gate
non-reproducible and can turn semantic waits into hangs.

The smallest standalone reproducer is
`e2e::preview_tabs::editing_preview_promotes_it_to_permanent`: the screen
renders the promoted `alpha.txt` tab, dirty marker, and desktop separators, but
`preview_tabs::tab_bar` returns mojibake such as
`File Explorer Ã...pha.txt...`, failing both nextest `-j=4` and standalone
`cargo test`. The interrupted full all-features/all-targets nextest run exposed
the same ownership problem in `buffer_lifecycle`, `command_palette`,
`crash_repro`, `dock_panel_routing`, `explorer_bugs`, and
`explorer_context_menu`: 23 failures plus four tests still waiting after
60 seconds when the run was stopped at 3,651/8,515 tests. Representative
screens already showed the expected content at the accepted shifted rows.

Audit the named modules for fixed tab/content/status/prompt rows, mojibake-prone
row extraction, and pointer coordinates that bypass cached rendered geometry.
Consume the harness's cached content/tab/status/prompt and last-rendered hit
rectangles, or add one shared OSC-safe rendered helper where geometry alone is
insufficient. Preserve real keyboard/mouse actions and rendered-output-only
assertions; do not inspect model state or change product behavior to green the
suite.

Acceptance:

- the original preview-promotion reproducer passes standalone and under
  nextest `-j=4` without weakening its promotion assertion;
- every failure/hang from the recorded HSF1 full-run prefix is replayed and
  passes through semantic waits;
- the named modules pass in parallel;
- the full locked all-features/all-targets nextest gate can complete and any
  remaining failure is classified independently rather than folded into this
  task.


## 2026-07-25 repair findings

The shared owner was `EditorTestHarness` row reconstruction. `screen_to_string` and geometry-aware tab/status/prompt accessors eventually read raw ratatui cell symbols; OSC 8 chunks and byte-wise stripping corrupted Unicode and shifted rendered text. The repair reconstructs all rows through one UTF-8-preserving OSC-safe helper, makes area text lookup cell-coordinate safe, and lets preview/Explorer/context-menu witnesses consume cached painted rectangles or locate the actual rendered action label. No production code changed.

Validation on this blocked checkpoint:

- Standalone `editing_preview_promotes_it_to_permanent`: PASS, 1/1 in 0.32s.
- Repaired nextest `-j=4` witness set: PASS, 13/13 in 2.615s, wall 3.12s. This includes the preview owner, close-last-buffer lifecycle wait, crash scroll witness, four Explorer bug witnesses, and six context-menu action/root witnesses.
- Bounded named-module replay excluding the two policy fossils: 142 passed, 7 failed, 3192 skipped in 13.321s, wall 13.83s. All preview_tabs, crash_repro, explorer_bugs, explorer_context_menu, and non-fossil dock_panel_routing tests passed. Remaining fast failures were three quit-save-chain buffer_lifecycle assertions and four command-palette keyboard/tab semantic assertions; they are recorded as independent current-contract mismatches, not coordinate hangs.
- Harness OSC unit: PASS, 1/1. `cargo fmt --all -- --check`: PASS, wall 4.67s. `planner check`: PASS, wall 0.01s.

Two HSF1 waits were misclassified as coordinate failures and remain blocking under #8JD8. The goto-line test clicks the correct painted LINE78 cell, but current floating overlays intentionally consume outside clicks. The dock test cannot create its precondition because current product policy renders `Cannot maximize the utility dock`. TN80 remains active/blocked and is not complete.

## 2026-07-25 closure

#8JD8 replaced both obsolete policy witnesses with rendered journeys for the
accepted modal-capture and UtilityDock-maximize-rejection contracts. #STGF,
#9XG2, and #A0R2 reconciled the independent quit-save, palette viewport, and
Quick Open Tab failures. #PK53 then classified the remaining full-suite
residual, repaired shared stale shell assumptions without sleeps or blind
snapshot updates, and completed the exact locked all-features/all-targets gate
with 8,516 passed, 164 skipped, and zero failures/timeouts. The original preview
promotion reproducer, all named coordinate modules, parallel semantic waits,
and combined full gate now satisfy TN80 acceptance.

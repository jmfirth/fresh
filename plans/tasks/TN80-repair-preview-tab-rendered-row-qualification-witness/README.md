---
id: TN80
title: Repair stale desktop rendered-coordinate E2E witnesses
status: active
priority: P0
complexity: medium
tracks:
- daily-driver-cutover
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

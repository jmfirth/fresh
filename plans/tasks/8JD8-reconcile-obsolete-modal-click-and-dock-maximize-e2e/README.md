---
id: 8JD8
title: Reconcile obsolete modal-click and dock-maximize E2E witnesses
status: complete
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/command_palette.rs
- crates/fresh-editor/tests/e2e/dock_panel_routing.rs
- docs/desktop-shell/daily-driver-qualification.md
opened: 2026-07-25
started: 2026-07-25T04:12:28.570182-04:00
closed: 2026-07-25
---
TN80 proved that two HSF1 waits are not rendered-coordinate failures. test_quick_open_goto_line_live_preview_mouse_click_commits clicks the correct painted LINE78 cell, but the accepted floating-overlay policy intentionally swallows all clicks outside the modal card. test_open_file_while_split_maximized_reveals_buffer cannot establish its precondition because the current product renders Cannot maximize the utility dock. Decide and encode current intended journeys with discriminating rendered assertions, or explicitly reopen the product policies. Do not change either policy merely to preserve the fossil witnesses. This decision blocks TN80 closure and the HSF1 full-gate replay.


Acceptance:

- Replace the goto-line fossil with a rendered-output E2E witness proving a click outside the floating overlay is consumed, does not fall through to editor content, and Esc restores the preview snapshot.
- Replace the UtilityDock-maximize fossil with a rendered-output E2E witness proving dock maximize is rejected, or construct the intended non-dock editor-split maximization precondition and prove opening a different file reveals its owning split.
- Preserve real keyboard and mouse routes, semantic waits, and current production policy; add no sleeps or model-state assertions.
- Replay the two replacements under nextest -j=4 and the full locked all-features/all-targets gate, then update the HSF1 qualification ledger.

## Resolution

Replaced both fossils without production changes:

- `test_quick_open_goto_line_outside_click_is_consumed_and_escape_restores`
  clicks the painted `LINE78` editor cell beneath the centered goto-line card,
  proves the card remains open and retains keyboard focus, proves Esc restores
  the rendered line-1 editor scene, and separately commits line 80 with Enter.
- `test_utility_dock_maximize_is_rejected_without_layout_or_focus_change`
  invokes Toggle Maximize Split through Quick Open with Search/Replace focused,
  requires the visible UtilityDock rejection, compares painted editor/panel
  rows and maximize glyphs, and proves subsequent input remains in Search.

Validation on base `94b055a270b54fde824ee085c8d1b836229e875e`:

- Both replacements standalone: PASS (1/1 each).
- Both replacements under `cargo nextest run --locked -j=4`: PASS (2/2).
- Canonical rendered modal precedence, three split-maximize tests, all three
  dock-routing tests, and all three `daily_driver` tests under nextest `-j=4`:
  PASS (10/10).
- `cargo fmt --all -- --check`: PASS.
- `planner check`: PASS.

The full locked all-features/all-targets replay is deliberately deferred rather
than misreported: #STGF still owns seven known current-contract failures (three
quit-save and four palette keyboard/tab witnesses). The neighboring validation
also exposed a deterministic pre-assertion model-state failure in
`prompt::quick_open_swallows_outside_clicks_before_all_underlying_surfaces`;
#8G72 owns its public-action/rendered-output replacement. The qualification
ledger records both deferrals and does not claim the full gate is green.

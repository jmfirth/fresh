---
id: 8JD8
title: Reconcile obsolete modal-click and dock-maximize E2E witnesses
status: active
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
---
TN80 proved that two HSF1 waits are not rendered-coordinate failures. test_quick_open_goto_line_live_preview_mouse_click_commits clicks the correct painted LINE78 cell, but the accepted floating-overlay policy intentionally swallows all clicks outside the modal card. test_open_file_while_split_maximized_reveals_buffer cannot establish its precondition because the current product renders Cannot maximize the utility dock. Decide and encode current intended journeys with discriminating rendered assertions, or explicitly reopen the product policies. Do not change either policy merely to preserve the fossil witnesses. This decision blocks TN80 closure and the HSF1 full-gate replay.


Acceptance:

- Replace the goto-line fossil with a rendered-output E2E witness proving a click outside the floating overlay is consumed, does not fall through to editor content, and Esc restores the preview snapshot.
- Replace the UtilityDock-maximize fossil with a rendered-output E2E witness proving dock maximize is rejected, or construct the intended non-dock editor-split maximization precondition and prove opening a different file reveals its owning split.
- Preserve real keyboard and mouse routes, semantic waits, and current production policy; add no sleeps or model-state assertions.
- Replay the two replacements under nextest -j=4 and the full locked all-features/all-targets gate, then update the HSF1 qualification ledger.
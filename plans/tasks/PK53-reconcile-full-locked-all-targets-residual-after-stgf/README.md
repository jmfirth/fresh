---
id: PK53
title: Reconcile full locked all-targets residual after STGF
status: complete
priority: P0
complexity: hard
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/plugins/audit_mode.ts
- crates/fresh-editor/plugins/live_diff.ts
- crates/fresh-editor/src/app/buffer_close.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/view/controls/number_input/mod.rs
- crates/fresh-editor/tests/common/**
- crates/fresh-editor/tests/e2e/**
- crates/fresh-editor/tests/integration_tests.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/semantic/**
opened: 2026-07-25
started: 2026-07-25T09:01:52.680410-04:00
closed: 2026-07-25
commit: bcd9b391c
tests:
- cargo fmt --all -- --check
- cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
- planner check
---
The final STGF exact gate on integrated base 59a441fb0 plus the painted-viewport witness ran cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets to completion. Nextest scheduled 8,516 tests across 64 binaries with 164 skipped; the command failed after test execution wall 3,322.84s (nextest run id 4183e3f3-420d-4317-8adb-2484e787055e). STGF-owned evidence is green: the exact seven witnesses pass 7/7 and the combined command_palette, buffer_lifecycle, nonignored live_grep, 8JD8/8G72 modality, and daily_driver matrix passes 99/99. The full gate exposes a broad independent residual: immediate rendered-coordinate/chrome/theme/semantic failures plus many 180s timeouts. Observed categories include gutter/live-diff/review/theme-editor plugins, search-replace, terminal/context menus, prompt/rendering/current-line/scroll/search/settings/theme/toggle-bars/unicode/window-switch E2E, CRLF syntax integration, scene parity, and migrated semantic wrap/recenter/diff-scroll tests. A generated Comprehensive_UI_B_01_state_b.svg cursor/cell artifact was reverted and is not product evidence. Own a reproducible classification pass with machine-readable aggregate output, split systemic causes from stale witnesses, file narrower owning-layer defects as needed, and restore the exact full locked gate. Do not widen STGF witness work or accept generated visual artifacts blindly.

## Resolution

Reconciled the residual against the desktop shell's live geometry and palette rather than weakening the qualification matrix. The dominant causes were old fixed-row assumptions (the desktop tab occupies two rows), shell chrome leaking into semantic snapshots, stale hard-coded dark/light colors, and waits whose predicates observed obsolete toolbar/status text. Tests now derive content rows and theme colors from the harness/editor, wait on semantic state, and use the current group/panel interaction paths.

Owning-layer defects found during reconciliation were fixed alongside their witnesses: file-browser overlay double-click routing now precedes generic overlay swallowing; closing a host buffer preserves an already-active group instead of synthesizing `[No Name]`; line-level review actions use explicit past-tense translation keys; live-diff UTF-16 scanning preserves surrogate pairs; and number-input selection uses the text-input selection palette. Generated cursor-cell changes in both visual SVGs were inspected and reverted because they were not product evidence.

Qualification evidence:

- `cargo fmt --all` — pass.
- Focused residual batches and the complete 12-test live-diff plugin suite — pass.
- Bounded diagnostic full matrix — 8,516 passed, 164 skipped, 0 failed/timeouts (532.391s).
- Exact required gate, `cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets` — 8,516 passed, 164 skipped, 0 failed/timeouts (543.294s).
- `planner check` — pass before completion.

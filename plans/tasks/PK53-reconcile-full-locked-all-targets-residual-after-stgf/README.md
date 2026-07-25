---
id: PK53
title: Reconcile full locked all-targets residual after STGF
status: pending
priority: P0
complexity: hard
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/**
- crates/fresh-editor/tests/semantic/**
- crates/fresh-editor/tests/scene_parity.rs
opened: 2026-07-25
---
The final STGF exact gate on integrated base 59a441fb0 plus the painted-viewport witness ran cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets to completion. Nextest scheduled 8,516 tests across 64 binaries with 164 skipped; the command failed after test execution wall 3,322.84s (nextest run id 4183e3f3-420d-4317-8adb-2484e787055e). STGF-owned evidence is green: the exact seven witnesses pass 7/7 and the combined command_palette, buffer_lifecycle, nonignored live_grep, 8JD8/8G72 modality, and daily_driver matrix passes 99/99. The full gate exposes a broad independent residual: immediate rendered-coordinate/chrome/theme/semantic failures plus many 180s timeouts. Observed categories include gutter/live-diff/review/theme-editor plugins, search-replace, terminal/context menus, prompt/rendering/current-line/scroll/search/settings/theme/toggle-bars/unicode/window-switch E2E, CRLF syntax integration, scene parity, and migrated semantic wrap/recenter/diff-scroll tests. A generated Comprehensive_UI_B_01_state_b.svg cursor/cell artifact was reverted and is not product evidence. Own a reproducible classification pass with machine-readable aggregate output, split systemic causes from stale witnesses, file narrower owning-layer defects as needed, and restore the exact full locked gate. Do not widen STGF witness work or accept generated visual artifacts blindly.
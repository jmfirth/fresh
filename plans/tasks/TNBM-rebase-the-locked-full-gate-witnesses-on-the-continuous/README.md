---
id: TNBM
title: Rebase the locked full-gate witnesses on the continuous desktop frame
status: active
priority: P0
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/common/harness.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/semantic_tests.rs
- crates/fresh-editor/tests/integration_tests.rs
- docs/desktop-shell/daily-driver-qualification.md
- plans/STATUS.md
- crates/fresh-editor/src/view/ui/file_explorer.rs
opened: 2026-07-26
started: 2026-07-26T19:29:36.328786-04:00
---
HSF1 exact locked run 4f26e95b-2f09-4683-91a6-b14004903db4 at integrated 733db3128 scheduled 8,598 tests: 8,444 passed, 146 failed, 8 timed out, 171 skipped. The failure list clusters around rendered-coordinate assumptions after the accepted continuous outer frame, adaptive multi-mode sidebar, and utility chrome: Explorer rect/divider/drag, folding and scrollbar coordinates, line wrap/rulers, settings trees, menu/tab rows, semantic migrated fixtures, and literal/structural waits. Diagnose from shared observation/layout helpers first; do not mass-adjust magic constants or accept snapshots blindly. Reproduce by coherent failure clusters, fix semantic test geometry against cached rendered rectangles, preserve original failures, and file separate owning blockers for any genuine product defect. Acceptance is the exact locked cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets passing from a stable integrated candidate, plus focused cluster reruns, fmt/check, and an honest updated HSF1 evidence ledger. Browser-only parity remains out of scope.

## 2026-07-26 witness rebase ledger

An initial attempt to regenerate a name-only locked inventory was interrupted
during a cold all-features compile after 33.96 seconds when root recovered the
preserved failure names. No tests ran; it is not qualification evidence.

The Explorer cluster traced to four stale observation assumptions: comparing
sidebar placement to the pre-frame `main` origin, measuring minimum width from
an absolute border column, finding the global Explorer menu item instead of the
sidebar-local mode row, and splitting rows at the first `│` even though the new
outer frame now owns column zero. Tests now consume cached shell/sidebar
rectangles and assert their relationships. The nested-repository decoration
timeout reproduced sequentially for the full 180-second nextest limit while
the screen visibly showed `inner.py M`; scoping its predicate to the cached
sidebar rect reduced the same test to 0.53 seconds. The inactive terminal-theme
header unit witness now expects the explicitly configured inactive-tab
background already painted by production.

Focused Explorer rerun `4cab28c3-5a82-4915-910b-d11bb7a107c8` passed 8/8;
unit rerun `142fc493-8bab-4b4d-bd73-d6cec5073d60` passed 1/1. No production
behavior changed.

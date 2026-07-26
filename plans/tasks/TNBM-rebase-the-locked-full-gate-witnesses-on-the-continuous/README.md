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
opened: 2026-07-26
started: 2026-07-26T19:29:36.328786-04:00
---
HSF1 exact locked run 4f26e95b-2f09-4683-91a6-b14004903db4 at integrated 733db3128 scheduled 8,598 tests: 8,444 passed, 146 failed, 8 timed out, 171 skipped. The failure list clusters around rendered-coordinate assumptions after the accepted continuous outer frame, adaptive multi-mode sidebar, and utility chrome: Explorer rect/divider/drag, folding and scrollbar coordinates, line wrap/rulers, settings trees, menu/tab rows, semantic migrated fixtures, and literal/structural waits. Diagnose from shared observation/layout helpers first; do not mass-adjust magic constants or accept snapshots blindly. Reproduce by coherent failure clusters, fix semantic test geometry against cached rendered rectangles, preserve original failures, and file separate owning blockers for any genuine product defect. Acceptance is the exact locked cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets passing from a stable integrated candidate, plus focused cluster reruns, fmt/check, and an honest updated HSF1 evidence ledger. Browser-only parity remains out of scope.
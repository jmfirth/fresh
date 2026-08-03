---
id: CJRT
title: Relayout when leaving a buffer-group tab
status: complete
priority: P0
touches:
- crates/fresh-editor/src/app/active_focus.rs
- crates/fresh-editor/tests/e2e/plugins/review_diff_hunk_parity.rs
- plans/STATUS.md
opened: 2026-08-03
started: 2026-08-03T00:21:24.236887-04:00
closed: 2026-08-03
closed_reason: Group-to-buffer activation now reports the geometry transition and applies a window-local relayout; ordinary buffer tabs remain on the no-relayout fast path. Review Help opens/closes in the rendered E2E flow.
commits:
- a44a0694c
---
The locked gate exposed that opening a regular virtual buffer from Review Diff cleared group selection in state but retained the grouped presentation without a layout pass. Preserve ordinary tab speed while treating group-to-buffer activation as a window-local geometry transition.
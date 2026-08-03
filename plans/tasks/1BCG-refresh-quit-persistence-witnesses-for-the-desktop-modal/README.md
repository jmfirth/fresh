---
id: 1BCG
title: Refresh quit persistence witnesses for the desktop modal
status: complete
priority: P0
touches:
- crates/fresh-editor/tests/e2e/unnamed_buffer_persistence.rs
- plans/STATUS.md
opened: 2026-08-02
started: 2026-08-02T23:44:56.563898-04:00
closed: 2026-08-02
closed_reason: Rendered modal assertions now cover save, discard, cancel, and recoverable hot-exit decisions; exact tests pass 3/3.
commits:
- 93ba836fb
---
Focused qualification found three unnamed-buffer persistence tests still asserting the retired command-row quit prose. Update them to observe the rendered desktop quit modal and its available decisions without inspecting model state.
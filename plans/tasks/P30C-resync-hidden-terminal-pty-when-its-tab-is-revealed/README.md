---
id: P30C
title: Resync hidden terminal PTY when its tab is revealed
status: complete
priority: P0
touches:
- crates/fresh-editor/src/app/active_focus.rs
- crates/fresh-editor/tests/e2e/terminal.rs
- plans/STATUS.md
opened: 2026-08-02
started: 2026-08-02T23:56:59.768053-04:00
closed: 2026-08-03
closed_reason: Revealing a hidden live terminal now resizes only visible PTYs from cached layout geometry, preserving the no-global-relayout tab fast path. Exact all-features nextest and focused E2E regression pass.
commits:
- 30505178b
---
The locked all-features qualification gate exposed that the tab-switch latency optimization no longer resizes an already-live hidden terminal when it becomes visible after a host resize. Preserve the no-global-relayout fast path while resizing PTYs for the newly visible active layout.
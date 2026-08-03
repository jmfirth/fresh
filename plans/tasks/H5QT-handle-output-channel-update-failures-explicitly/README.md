---
id: H5QT
title: Handle Output channel update failures explicitly
status: complete
priority: P0
complexity: trivial
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/src/app/utility_dock.rs
- plans/STATUS.md
opened: 2026-08-02
started: 2026-08-02T23:39:07.790255-04:00
closed: 2026-08-02
closed_reason: Output append/replace failures are explicitly logged, empty-state bookkeeping advances only after successful replacement, owner tests and all-features Clippy pass.
commits:
- d23be063c
---
The all-features Clippy gate for the current daily-driver candidate finds two denied let_underscore_must_use violations in the host-owned Output path. Handle append/replace failures explicitly, preserve empty-state bookkeeping only after successful replacement, and validate the Output owner tests plus all-features Clippy.
---
id: JNBY
title: Freeze temporary legacy shell migration witnesses
status: pending
priority: P0
complexity: medium
tracks:
- shell-foundation
- visual-language
touches:
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- docs/visual-regression/screenshots
- docs/visual-regression/tests
opened: 2026-07-23
active_form: Freezing legacy shell witnesses
---
Add the minimum temporary witnesses needed to detect accidental legacy-shell breakage while the new shell is built: one integrated-terminal/split visual state and one rendered-coordinate chrome interaction flow where current coverage is insufficient. Reuse the existing deterministic harness and authoritative insta text snapshots; SVGs are human-review artifacts, not assertions. Name tests legacy_migration_* and state their deletion condition: remove them with the old shell and migration gate at daily-driver cutover. Do not add a permanent classic/desktop matrix or accept unrelated snapshot churn. Validate the exact targeted commands, inspect generated artifacts, and record the frozen test names in the task.
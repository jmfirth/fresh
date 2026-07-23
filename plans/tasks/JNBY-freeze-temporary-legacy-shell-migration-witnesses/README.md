---
id: JNBY
title: Freeze temporary legacy shell migration witnesses
status: complete
priority: P0
complexity: medium
tracks:
- shell-foundation
- visual-language
touches:
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression/screenshots
- crates/fresh-editor/docs/visual-regression/tests
opened: 2026-07-23
started: 2026-07-23T01:38:53.883623-04:00
closed: 2026-07-23
active_form: Freezing legacy shell witnesses
---
Add the minimum temporary witnesses needed to detect accidental legacy-shell breakage while the new shell is built: one integrated-terminal/split visual state and one rendered-coordinate chrome interaction flow where current coverage is insufficient. Reuse the existing deterministic harness and authoritative insta text snapshots; SVGs are human-review artifacts, not assertions. Name tests legacy_migration_* and state their deletion condition: remove them with the old shell and migration gate at daily-driver cutover. Do not add a permanent classic/desktop matrix or accept unrelated snapshot churn. Validate the exact targeted commands, inspect generated artifacts, and record the frozen test names in the task.

## Outcome

Frozen temporary witnesses:

- `legacy_migration_terminal_split_visual` captures a 120×35 editor/terminal
  split. Its terminal uses a deterministic `/bin/cat` fixture and an explicit
  marker, so the text snapshot does not inherit a host-shell prompt. It is
  fail-closed on supported Unix: a missing PTY or `/bin/cat` is an explicit
  test failure; Windows remains explicitly ignored because the fixture is
  Unix-only.
- `legacy_migration_chrome_click_uses_rendered_coordinates` locates the drawn
  `+` control and the resulting `New File` menu item with
  `find_text_on_screen`, clicks both production hit targets, and snapshots the
  opened menu.

The generated SVGs under `crates/fresh-editor/docs/visual-regression/` were
inspected as review artifacts. They show the expected existing legacy frame:
the terminal and editor occupy distinct split panes, and the click witness
shows the menu anchored to the rendered new-tab control. The authoritative
assertions remain the two `insta` text snapshots.

## Review correction

The terminal marker deliberately appears twice: once from canonical TTY echo
and once from `/bin/cat`. The witness now waits until the rendered screen has
**exactly two** marker occurrences before capturing, rather than accepting the
first intermediate echo. Two consecutive focused test runs passed without
changing either snapshot, proving the committed frame is the final
deterministic state rather than a scheduling accident.

These witnesses are migration scaffolding only. **Delete both tests, their
snapshots, SVGs, and generated markdown with the old shell and migration gate
at the daily-driver cutover.** They must not turn into a permanent
classic/desktop test matrix.

## Validation

Passed from the repository root:

```sh
cargo fmt --all -- --check
cargo test -p fresh-editor --test e2e_tests legacy_migration -- --nocapture
cargo test -p fresh-editor --test e2e_tests legacy_migration -- --nocapture
planner check
```

Each focused test command ran both frozen witnesses and passed: `2 passed; 0
failed`. Existing compiler warnings in `tty_input.rs`, `main.rs`, and an
unrelated test helper remained unchanged.

---
id: ZFX5
title: Remove command-palette keystroke-to-frame latency
status: complete
priority: P0
complexity: medium
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/src/input/quick_open/mod.rs
- crates/fresh-editor/src/input/quick_open/providers.rs
- crates/fresh-editor/tests/e2e/command_palette.rs
- plans/STATUS.md
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/mod.rs
opened: 2026-08-01
started: 2026-08-01T00:41:07.228385-04:00
closed: 2026-08-02
closed_reason: Real Mosh dogfood confirmed both command-palette opening and filtering are immediate after removing overlay-triggered layout work.
commits:
- 6fb0429e7
---
Daily-driver retest after #RVW1 still finds visible typing latency in the command palette. Profile the complete synchronous keystroke-to-frame path rather than fuzzy filtering in isolation. Current prime suspect: update_quick_open_suggestions rebuilds a broad QuickOpenContext and invokes global relayout on every character even for an overlay whose shell geometry is invariant. Fix the owning layer without changing ranking, command availability, keybinding labels, provider semantics, goto-line preview, legacy non-overlay prompt geometry, or mouse behavior. Add deterministic regression evidence that overlay command-palette typing does not invoke geometry/PTY work and retain rendered interaction coverage. Acceptance: typing filters immediately in a realistic running editor; focused tests and daily-driver journey pass.

## Progress

Desktop overlay prompt replacement and Quick Open filtering now skip layout
entirely; row-based legacy prompts retain active-window relayout. A monotonic
per-window layout-application diagnostic gives deterministic unit proof that
opening the palette and typing `open file` perform zero pane/PTY layout
applications. The existing measurement harness reports realistic filtering
below 0.4ms per character and an amplified 2,200-command population around
7ms per character, confirming global layout was the visible cost. Validation:
formatting; all-target check; deterministic regression 1/1; serial palette
slice 78 passed, one ignored; daily-driver binary rebuilt. A parallel
name-filtered palette run exposed existing global-test interference (two
failures followed by SIGSEGV); both failures pass individually and the entire
slice passes serially. Real Mosh dogfood confirmed both opening and filtering
are immediate: “absolutely NAILED it!!!”

---
id: 8G72
title: Replace model-state Quick Open modality fossil with rendered witness
status: complete
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/prompt.rs
- docs/desktop-shell/daily-driver-qualification.md
opened: 2026-07-25
started: 2026-07-25T04:21:58.465541-04:00
closed: 2026-07-25
---
The deterministic test prompt::quick_open_swallows_outside_clicks_before_all_underlying_surfaces panics at prompt.rs:305 before exercising modality because its model-state setup cannot find a visible inactive tab. It fails standalone and under nextest -j=4 on base 94b055a270b54fde824ee085c8d1b836229e875e. Replace or repair the witness using only public keyboard/mouse actions and rendered output; preserve the accepted Quick Open mouse-modal policy, add no sleeps or model-state assertions, replay the exact test plus canonical rendered modal precedence and daily_driver modal coverage, and update the qualification ledger. This is separate from #8JD8, whose rendered goto-line replacement and canonical modal owner pass.

## Resolution

Replaced the precondition panic with a source-neutral rendered journey. The
fixture opens an inactive document tab through Quick Open, exposes Explorer
through its shortcut, opens the Search/Replace UtilityDock through its shortcut,
and focuses the editor by clicking painted content. It then locates painted
editor, sidebar, panel, status, and inactive-tab targets, clicks each while
Quick Open is active, and types a distinct suffix after every click to prove the
modal retained keyboard ownership. Escape must restore the exact prior rendered
frame. No product source, sleep, fixed row, geometry/model accessor, or
model-state assertion was added.

Validation on base `47266a2c066c3471abaf31b99c7e3e90a4ab16ad`:

- exact standalone test: PASS (1/1)
- locked nextest `-j=4` matrix containing the exact witness, #8JD8 goto-line
  witness, canonical palette modal-click witness, and daily-driver modal
  journey: PASS (4/4)
- `cargo fmt --all -- --check`: PASS
- `planner check`: PASS

The full locked all-features/all-targets suite remains intentionally deferred
until #STGF, as required by the dispatch brief.

---
id: 8G72
title: Replace model-state Quick Open modality fossil with rendered witness
status: active
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/prompt.rs
- docs/desktop-shell/daily-driver-qualification.md
opened: 2026-07-25
started: 2026-07-25T04:21:58.465541-04:00
---
The deterministic test prompt::quick_open_swallows_outside_clicks_before_all_underlying_surfaces panics at prompt.rs:305 before exercising modality because its model-state setup cannot find a visible inactive tab. It fails standalone and under nextest -j=4 on base 94b055a270b54fde824ee085c8d1b836229e875e. Replace or repair the witness using only public keyboard/mouse actions and rendered output; preserve the accepted Quick Open mouse-modal policy, add no sleeps or model-state assertions, replay the exact test plus canonical rendered modal precedence and daily_driver modal coverage, and update the qualification ledger. This is separate from #8JD8, whose rendered goto-line replacement and canonical modal owner pass.
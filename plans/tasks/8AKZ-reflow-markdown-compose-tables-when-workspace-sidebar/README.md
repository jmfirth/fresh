---
id: 8AKZ
title: Reflow Markdown compose tables when workspace sidebar changes width
status: active
priority: P0
complexity: medium
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/plugins/markdown_compose.ts
- crates/fresh-editor/src/app/file_explorer.rs
- crates/fresh-editor/tests/e2e/markdown_compose.rs
opened: 2026-07-26
started: 2026-07-26T18:02:07.487506-04:00
---
HSF1 final qualification uncovered a real rendered regression previously masked by a stale File Explorer title wait. Repro: run cargo test -p fresh-editor --test e2e_tests test_compose_mode_table_width_clamped_when_sidebar_opens -- --nocapture. At 90 columns, set Markdown compose width to 80, then open the accepted Explore/Find/Changes sidebar. The editor viewport narrows, but table column allocation remains at the old/configured width and separator/content rows wrap across the editor pane. The existing plugin effectiveComposeWidth() intends to clamp to the live viewport and app/file_explorer.rs calls relayout(), so trace whether the plugin resize hook, viewport width supplied to compose, or table layout cache fails to invalidate. Preserve the failing rendered-output witness; fix the owning layer and prove sidebar open/close plus width changes reflow without breaking compose-width behavior. This is a product defect and blocks HSF1 cutover qualification.

The source-neutral HSF1 replay also exposes the same owning defect in
`test_compose_mode_table_width_respects_file_explorer`: its separator row
already wraps beyond the continuous editor frame at 120 columns before the
sidebar opens. Reproduce both owners together with:

```text
cargo nextest run -j=1 --no-fail-fast -p fresh-editor --test e2e_tests \
  -E 'test(/(test_compose_mode_table_width_respects_file_explorer|test_compose_mode_table_width_clamped_when_sidebar_opens)/)'
```

HSF1 run `b619ee4f-d196-46c7-ba1a-4c1796c8a386` preserved both rendered
failures. Acceptance requires both to pass without weakening their one-line
fit oracle, followed by the exact locked HSF1 gate.

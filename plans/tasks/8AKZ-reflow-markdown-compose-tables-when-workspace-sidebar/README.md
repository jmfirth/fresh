---
id: 8AKZ
title: Reflow Markdown compose tables when workspace sidebar changes width
status: complete
priority: P0
complexity: medium
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/plugins/markdown_compose.ts
- crates/fresh-editor/tests/e2e/markdown_compose.rs
opened: 2026-07-26
started: 2026-07-26T18:02:07.487506-04:00
closed: 2026-07-26
implementation_commit: 72d160e32
tests:
- exact owners 2/2
- markdown compose 44/44
- daily driver 3/3
- cargo check -p fresh-editor --all-targets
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

## 2026-07-26 implementation and evidence

The defect was a renderer-boundary off-by-one, not stale viewport delivery or
table caching. `editor.getViewport().width` followed the live split rectangle
through sidebar open/close and terminal resize, and the File Explorer toggle
already called `relayout()`. However, Rust's compose wrapping path reserves one
final content cell for the end-of-line cursor while `allocatedFor()` spent the
plugin's full reported width on table delimiters and cells. The closing table
border therefore wrapped by exactly one cell. Table allocation now mirrors the
renderer reservation before distributing column widths.

The two rendered owners still require a complete multi-column table frame and
one-line separator. Their coverage now also proves that closing the sidebar
restores the original allocation, terminal narrowing shrinks it, terminal
restoration grows it again, and an explicit compose width remains an upper
bound rather than a stale fixed width. The accepted continuous application
frame exposed several old assertions that counted shell borders, scrollbar
cells, or framed padding as Markdown content; those observers were scoped to
the editor row and split geometry without changing product behavior or the
table-fit oracle.

Evidence:

- Untouched-base reproduction: nextest run
  `89f6b0a5-196f-4497-8ba3-24b32fb8ab87`, 0/2 owners passed.
- Corrected exact owners: run `1fb688d4-b3f5-4290-bcea-51f93e1c32c6`, 2/2
  passed.
- Full Markdown compose module: run
  `06e1fa7e-cb92-4198-8a50-59de93a62558`, 43/43 passed.
- Source-neutral daily-driver journeys: run
  `1f283e79-48d2-4e90-a4ca-874dac2bcef0`, 3/3 passed.
- `cargo check -p fresh-editor --all-targets` passed; `cargo fmt --all --
  --check` and `git diff --check` passed.
- The checked-in `check-types.sh markdown_compose.ts` stopped before reading
  the plugin because its `--moduleResolution node` flag is incompatible with
  the environment's fetched TypeScript 7.0.2 (`TS5108`). The same strict
  TypeScript 7.0.2 invocation with the repository's `bundler` resolution
  passed for `markdown_compose.ts`. No plugin API or generated type changed.

The exact locked all-features HSF1 qualification remains an integration-tree
gate owned by HSF1/root; this task does not claim or alter that product verdict.

## 2026-07-26 review correction

Review accepted the production diagnosis and table-width correction but found
that the new compose cursor observer subtracted two columns from
`get_split_areas()`'s content rectangle. That rectangle already excludes the
scrollbar and outer frame, so the subtraction could hide a real secondary
cursor in the final two editor columns. The observer now resolves the exact
content rectangle for the active buffer and retains every secondary candidate
inside its half-open `(x..right, y..bottom)` bounds; primary retention remains
explicit.

A pure boundary witness proves that `(right - 1, bottom - 1)` remains visible
while candidates at `right` or `bottom` are excluded. The witness passed in
nextest run `83e7bd18-1d61-4493-9d4d-24e0dbddbc35`; both cursor regressions
passed in run `bc159c79-353b-4b79-851c-21b8743d6829`; the expanded Markdown
compose module passed 44/44 in run
`c7bb15a6-714b-41eb-830f-977dd646c2dd`; and daily-driver journeys passed 3/3
in run `2e9a4bd9-73ab-4c54-83e1-57d7b4a67dff`. `cargo check -p fresh-editor
--all-targets`, formatting, diff, and Planner checks also passed. No production
source changed in this review correction.

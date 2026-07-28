---
id: RVW1
title: Make command-palette interaction latency imperceptible
status: complete
priority: P0
complexity: medium
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/input/command_registry.rs
- crates/fresh-editor/src/input/quick_open/providers.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/tests/e2e/command_palette.rs
- crates/fresh-editor/benches
- docs/desktop-shell/daily-driver-qualification.md
- plans/STATUS.md
opened: 2026-07-27
started: 2026-07-27T23:23:45.265855-04:00
closed: 2026-07-27
closed_reason: Command-palette work was reduced at the registry/provider seam with deterministic amplified-population and rendered interaction coverage.
---
Daily-driver qualification found the command palette perceptibly and unnecessarily slow. Measure open-to-first-render and per-keystroke filtering with the real built-in/plugin command population. Trace the synchronous hot path before changing it. Likely evidence: CommandRegistry::filter clones all commands, rebuilds fuzzy_match state for each name/description despite FuzzyMatcher being the documented loop API, relocalizes labels, repeatedly scans history, and resolves keybindings on each input. Fix the owning layer without changing ranking, contexts, disabled-state, history, plugin override, or remote behavior. Add deterministic performance/work bounds and rendered interaction tests; no sleeps or machine-fragile wall-clock-only acceptance. Acceptance: palette opens and filters without visible input lag at realistic/high command counts, semantic results remain identical, focused tests and qualification journey pass.

## Implementation ledger

### Trace and measurements

The synchronous path was `CommandProvider::suggestions` ->
`CommandRegistry::filter`. Every open and input event cloned the complete
built-in/plugin registry, relocalized both labels for every visible command,
constructed a fuzzy matcher independently for each name and description,
linearly scanned the 50-entry history for each match, and scanned keybindings
again for every result. Selection repeated the complete clone/localization
pass.

The ignored diagnostic harness measures initial empty-query suggestions
separately from five successive typed queries. Debug-build results from the
same machine and workload were:

| population | phase | before | after | change |
|---|---:|---:|---:|---:|
| 200 commands | 25 opens | 33.172 ms | 28.420 ms | -14.3% |
| 200 commands | 125 filters | 134.311 ms | 44.265 ms | -67.0% |
| 2,200 commands | 25 opens | 339.054 ms | 289.288 ms | -14.7% |
| 2,200 commands | 125 filters | 2.684 s | 870.674 ms | -67.6% |

These timings are diagnostic evidence only. Regression acceptance is based on
deterministic work counters and rendered interaction tests.

### Owning-layer fix

- Registry mutations now prepare localized search metadata once. Locale refresh
  rebuilds built-ins and plugin metadata, while plugin registration/hot reload
  replaces only the affected prepared entry.
- Filtering borrows the registry, creates one reusable `FuzzyMatcher` per input
  event, performs constant-time history lookups, and clones only matched result
  fields.
- Palette-open prepares keybinding labels once for the current context. Typed
  queries reuse them; registry/context changes invalidate them, and reopening
  refreshes configuration reloads.
- Selection resolves the prepared localized label directly in the historical
  built-in-first palette order, avoiding a second full-registry pass.
- Ranking, recency tie-breaking, visibility/disabled rules, source labels,
  plugin replacement, terminal bypass, and action execution remain unchanged.

### Regression evidence

- Deterministic unit coverage uses 2,000 plugin commands and proves zero
  per-keystroke metadata preparation, one matcher per input, one keybinding
  snapshot per palette session, and one-or-two target matches per visible
  command. It also covers hot reload and localized selection semantics.
- A provider test proves keybinding labels remain stable while typing and update
  on the next empty-query open after resolver reload.
- A rendered E2E registers 1,000 distractors plus an exact plugin command,
  filters it, and verifies Enter executes the selected action.

Validation:

- `cargo fmt --all -- --check` — pass.
- `cargo check -p fresh-editor --all-targets` — pass (pre-existing warnings).
- `cargo test -p fresh-editor --lib input::command_registry::tests -- --nocapture`
  — 20 passed, 1 ignored diagnostic harness.
- focused provider cache/reload unit test — pass.
- `cargo test -p fresh-editor --test e2e_tests command_palette -- --nocapture`
  — 77 passed, 1 ignored.
- `cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture`
  — 3 passed.
- `cargo clippy -p fresh-editor --all-targets` is blocked by two unrelated
  existing denied `let_underscore_must_use` diagnostics in
  `app/utility_dock.rs`; strict mode additionally fails on existing dependency
  warnings. No RVW1 source diagnostic was emitted.

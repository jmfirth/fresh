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

| population | phase | before | corrected tip | change |
|---|---:|---:|---:|---:|
| 200 commands | 125 filters | 134.311 ms | 41.888 ms | -68.8% |
| 2,200 commands | 125 filters | 2.684 s | 829.613 ms | -69.1% |

The corrected-tip open diagnostics were 34.631 ms for 25 realistic opens
(1.39 ms/open) and 367.932 ms for 25 amplified opens (14.72 ms/open). The
earlier opening comparison was removed after review because its paired baseline
was not retained as reproducible evidence. All timings remain diagnostic;
regression acceptance is deterministic work bounds and rendered interactions.

### Owning-layer fix

- Registry mutations now prepare localized search metadata once. A central i18n
  generation covers runtime locale changes and plugin-string registration;
  registry reads coherently rebuild built-ins and plugin metadata only when that
  generation advances. Plugin registration/hot reload otherwise replaces only
  the affected prepared entry.
- Filtering borrows the registry, creates one reusable `FuzzyMatcher` per input
  event, uses a score-only path whose target/DP storage is matcher-owned scratch,
  performs constant-time history lookups, and clones only matched result fields.
- Palette-open prepares keybinding labels once for the current context. Typed
  queries reuse them; registry/context changes invalidate them, and reopening
  refreshes configuration reloads. Labels are keyed by command name plus
  source/action identity, so a stale snapshot cannot attach positional labels
  to a concurrently hot-reloaded command.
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
- A stale-snapshot/hot-reload test changes an identically named plugin command
  from Save to Copy and proves filtering resolves the new action's label rather
  than the old positional label.
- Score-only fuzzy tests prove score/ranking equivalence with the full matcher
  across single-term, multi-term, path, case-boundary, and Unicode inputs, then
  prove all target/DP scratch capacities stay fixed across repeated accepted
  targets after warm-up.
- The plugin-i18n integration now checks the full `Comando Español` result row
  after public runtime `set_locale`, so the typed `Comando` prompt cannot make
  the witness vacuous.
- A rendered E2E registers 1,000 distractors plus an exact plugin command,
  filters it, and verifies Enter executes the selected action.

Validation:

- `cargo fmt --all -- --check` — pass.
- `cargo check -p fresh-editor --all-targets` — pass (pre-existing warnings).
- `cargo test -p fresh-editor --lib input::command_registry::tests -- --nocapture`
  — 21 passed, 1 ignored diagnostic harness.
- `cargo test -p fresh-editor --lib input::fuzzy:: -- --nocapture` — 43 passed.
- focused provider cache/reload unit test — pass.
- `cargo test -p fresh-editor --test test_plugin_i18n --features plugins -- --nocapture`
  — 33 passed, including the non-vacuous translated result/action journey.
- `cargo test -p fresh-editor --test e2e_tests 'e2e::command_palette::' --
  --nocapture --test-threads=1` — 51 passed.
- focused built-in runtime-locale palette witness — pass.
- `cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture`
  — 3 passed.
- `cargo clippy -p fresh-editor --all-targets` is blocked by two unrelated
  existing denied `let_underscore_must_use` diagnostics in
  `app/utility_dock.rs`; strict mode additionally fails on existing dependency
  warnings. No RVW1 source diagnostic was emitted.

---
id: A0R2
title: Restore Quick Open Tab acceptance without clobbering Live Grep
status: complete
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/src/view/prompt.rs
- crates/fresh-editor/src/view/prompt_input.rs
- crates/fresh-editor/tests/e2e/command_palette.rs
- crates/fresh-editor/tests/e2e/live_grep.rs
- docs/features/command-palette.md
- docs/desktop-shell/daily-driver-qualification.md
opened: 2026-07-25
started: 2026-07-25T04:54:34.204283-04:00
closed: 2026-07-25
---
STGF public-key replay on desktop base 09b803085 confirms a production interaction regression, not a stale Tab witness. Ctrl+P opens Quick Open with PromptType::QuickOpen and overlay=true. For enabled selected suggestions, typing open f, save file, or undo paints Open File, Save File, or Undo as the selected first result, but Tab leaves the query unchanged. This contradicts docs/features/command-palette.md, which specifies Tab accepts the top suggestion, and Prompt.overlay documentation, which defines overlay as presentation-only. Source history identifies the accidental broadening: b9de176a53 added an if self.overlay Tab no-op specifically because Live Grep Finder values are opaque indices; desktop Quick Open later became an overlay and inherited that Live-Grep-only exception. Fix at the prompt semantic boundary: Quick Open Tab must accept the selected enabled suggestion while preserving the prefix and keeping keyboard focus in the input; disabled selected suggestions must not be accepted or executed, and the route must expose an honest rendered enabled/disabled behavior. Live Grep Tab must continue not to clobber its query with opaque identity. Preserve public keyboard/rendered assertions, no model inspection or sleeps. Acceptance: the three STGF Tab witnesses are rewritten only as needed to discriminate enabled selection acceptance and disabled rejection/skip; add/retain a Live Grep regression witness; run exact tests, full command_palette and relevant live-grep modules, modal replacements, daily_driver, fmt, planner check, and relevant locked gate. The separate palette viewport-boundary witness remains STGF-owned.

## Resolution

Tab acceptance now routes through one semantic `PromptType` policy instead of
the presentation-only `Prompt::overlay` flag. Ordinary completion providers,
including desktop Quick Open, accept selected enabled suggestion values;
Live Grep preserves its visible query because Finder uses suggestion values as
opaque result identity. Existing disabled styling remains the rendered source
of truth, Tab leaves a disabled selection/query unchanged, and Enter renders
the provider's not-available rejection without executing it.

The three STGF Tab witnesses now distinguish visible enabled selection,
prefix-preserving completion, retained keyboard input focus, and disabled
rejection through public keys/rendered output. A new real-plugin Live Grep
witness waits semantically for a painted result and proves Tab cannot replace
the labelled query row with Finder id `0`; no model inspection or sleeps were
added.

Validation:

- Exact three palette witnesses plus Live Grep Tab witness: PASS 4/4.
- Full command-palette, non-ignored Live Grep, #8JD8/#8G72 modal, and all three
  daily-driver owners, excluding only STGF's explicitly separate stale
  viewport witness: PASS 73/73.
- The unexcluded owner run reproduced only that documented STGF viewport
  failure; its reconciliation and subsequent 8,500-test locked gate remain
  STGF-owned.
- `cargo check --all-targets`: PASS.
- `cargo clippy --all-features --all-targets`: PASS with pre-existing warnings.
- `cargo fmt --all -- --check`: PASS.

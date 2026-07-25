---
id: A0R2
title: Restore Quick Open Tab acceptance without clobbering Live Grep
status: active
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/src/view/prompt_input.rs
- crates/fresh-editor/tests/e2e/command_palette.rs
- crates/fresh-editor/tests/e2e/live_grep.rs
- docs/features/command-palette.md
opened: 2026-07-25
started: 2026-07-25T04:54:34.204283-04:00
---
STGF public-key replay on desktop base 09b803085 confirms a production interaction regression, not a stale Tab witness. Ctrl+P opens Quick Open with PromptType::QuickOpen and overlay=true. For enabled selected suggestions, typing open f, save file, or undo paints Open File, Save File, or Undo as the selected first result, but Tab leaves the query unchanged. This contradicts docs/features/command-palette.md, which specifies Tab accepts the top suggestion, and Prompt.overlay documentation, which defines overlay as presentation-only. Source history identifies the accidental broadening: b9de176a53 added an if self.overlay Tab no-op specifically because Live Grep Finder values are opaque indices; desktop Quick Open later became an overlay and inherited that Live-Grep-only exception. Fix at the prompt semantic boundary: Quick Open Tab must accept the selected enabled suggestion while preserving the prefix and keeping keyboard focus in the input; disabled selected suggestions must not be accepted or executed, and the route must expose an honest rendered enabled/disabled behavior. Live Grep Tab must continue not to clobber its query with opaque identity. Preserve public keyboard/rendered assertions, no model inspection or sleeps. Acceptance: the three STGF Tab witnesses are rewritten only as needed to discriminate enabled selection acceptance and disabled rejection/skip; add/retain a Live Grep regression witness; run exact tests, full command_palette and relevant live-grep modules, modal replacements, daily_driver, fmt, planner check, and relevant locked gate. The separate palette viewport-boundary witness remains STGF-owned.
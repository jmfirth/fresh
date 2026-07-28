---
id: RVW1
title: Make command-palette interaction latency imperceptible
status: pending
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
---
Daily-driver qualification found the command palette perceptibly and unnecessarily slow. Measure open-to-first-render and per-keystroke filtering with the real built-in/plugin command population. Trace the synchronous hot path before changing it. Likely evidence: CommandRegistry::filter clones all commands, rebuilds fuzzy_match state for each name/description despite FuzzyMatcher being the documented loop API, relocalizes labels, repeatedly scans history, and resolves keybindings on each input. Fix the owning layer without changing ranking, contexts, disabled-state, history, plugin override, or remote behavior. Add deterministic performance/work bounds and rendered interaction tests; no sleeps or machine-fragile wall-clock-only acceptance. Acceptance: palette opens and filters without visible input lag at realistic/high command counts, semantic results remain identical, focused tests and qualification journey pass.
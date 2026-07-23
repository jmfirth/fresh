---
id: QPSD
title: Unify utility selection and reveal policy in the bottom panel
status: draft
priority: P1
complexity: hard
tracks:
- bottom-panel
blocked_by:
- 8YZW
touches:
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/plugin_commands.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/types/bottom_panel.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/tests/e2e
opened: 2026-07-23
active_form: Unifying bottom-panel utility policy
---
Extend the proven terminal-first panel policy to diagnostics/problems, references, output, quickfix, search/replace, and plugin virtual buffers that already target SplitRole::UtilityDock. Define one arbitration rule for selecting/reusing tabs, whether each command reveals and/or focuses the panel, returning to the previous utility, close behavior, and grouped utility buffers. Preserve existing buffers, plugin modes, scroll state, and singleton role. Add command-by-command behavior tests and do not introduce shell-specific copies of utility content or widget-dock semantics.
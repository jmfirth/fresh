---
id: 732W
title: Give UtilityDock intentional bottom-panel presentation state
status: active
priority: P0
complexity: hard
tracks:
- bottom-panel
blocked_by:
- 4E8X
touches:
- crates/fresh-editor/src/app/types/bottom_panel.rs
- crates/fresh-editor/src/app/types/mod.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/app/input.rs
opened: 2026-07-23
started: 2026-07-23T08:59:19.303148-04:00
active_form: Modeling bottom-panel presentation state
---
Introduce one BottomPanelPresentation policy around the existing SplitRole::UtilityDock leaf; do not create a terminal/pane runtime or stack a shell header above split tabs. Desired open state is distinct from effective visibility. Collapse preserves the utility leaf, contents, last selected utility, preferred height, and focus-return history; reveal reuses them. User collapse/reveal and survival auto-collapse are distinct so space returning can restore desired regions without stealing focus. The focused-panel collapse target is the most recently focused editor leaf. Persist desired visibility, preferred row height, and selected utility per workspace; config supplies only first-use defaults. Preferred height is row-based and clamped to retain the constitution’s eight editor-content-row minimum; choose a conservative default through evidence and record it. Define toggle semantics and utility-command reveal/focus behavior, preserving current commands during migration. Prove workspace round-trip, no buffer/PTY destruction on collapse, focus restoration, resize auto-collapse/reappearance, and singleton UtilityDock invariants. This task owns behavior/state, not desktop panel painting; bail on a need to change terminal runtime or the ratified silhouette.
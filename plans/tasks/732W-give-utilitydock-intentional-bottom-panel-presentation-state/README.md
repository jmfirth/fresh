---
id: 732W
title: Give UtilityDock intentional bottom-panel presentation state
status: complete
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
- crates/fresh-editor/src/app/active_focus.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/view/split.rs
- crates/fresh-editor/src/view/ui/split_rendering/mod.rs
- crates/fresh-editor/src/view/ui/split_rendering/orchestration/mod.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/tests/layout_geometry.rs
opened: 2026-07-23
started: 2026-07-23T08:59:19.303148-04:00
closed: 2026-07-23
active_form: Modeling bottom-panel presentation state
---
Introduce one BottomPanelPresentation policy around the existing SplitRole::UtilityDock leaf; do not create a terminal/pane runtime or stack a shell header above split tabs. Desired open state is distinct from effective visibility. Collapse preserves the utility leaf, contents, last selected utility, preferred height, and focus-return history; reveal reuses them. User collapse/reveal and survival auto-collapse are distinct so space returning can restore desired regions without stealing focus. The focused-panel collapse target is the most recently focused editor leaf. Persist desired visibility, preferred row height, and selected utility per workspace. Workspace state overrides the documented product first-use default (desired open with a conservative 10 total leaf rows); user-configurable first-use defaults are intentionally deferred until real panel UI/use demonstrates a need. Preferred height is row-based and clamped to retain the constitution’s eight editor-content-row minimum. Define toggle semantics and utility-command reveal/focus behavior, preserving current commands during migration. Prove pure default and legacy-workspace fallback, workspace round-trip, no buffer/PTY destruction on collapse, focus restoration, resize auto-collapse/reappearance, and singleton UtilityDock invariants. This task owns behavior/state, not desktop panel painting; bail on a need to change terminal runtime or the ratified silhouette.


## Outcome

- Added Window-owned, runtime-ID-free BottomPanelPresentation state around the existing UtilityDock leaf. Effective visibility is derived from ShellLayout plus split content geometry; hidden projection removes the dock leaf and its separator without touching tree, tabs, buffers, or PTY ownership.
- Documented the intentional product first-use default: desired-open, ten total leaf rows. Persisted workspace state overrides it; legacy workspaces retain it; user-configurable defaults are deferred until panel UI/use makes them warranted.
- Preserved selected dock tab only as an honest SerializedTabRef (terminal/file/unnamed); virtual/plugin utilities serialize as None pending utility-policy work.
- Validated with cargo test -p fresh-editor --lib --quiet (3016 passed, 3 ignored) and cargo test -p fresh-editor --test layout_geometry --quiet (38 passed). cargo clippy -p fresh-editor --all-targets completed with existing warnings; all-features -D warnings remains blocked by unrelated fresh-gui and fresh-plugin-runtime lint debt.
---
id: 8YZW
title: Deliver the terminal-first desktop bottom panel
status: draft
priority: P0
complexity: epic
tracks:
- bottom-panel
- visual-language
blocked_by:
- 732W
- ETV8
touches:
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
opened: 2026-07-23
active_form: Delivering the terminal-first bottom panel
---
Render and interact with the first intentional desktop bottom panel using BottomPanelPresentation and the existing UtilityDock/TerminalBuffer machinery. The panel spans only the workbench, adapts the utility leaf’s one tab strip into its compact header, and shares that rendered geometry for selection, collapse, actions, focus cues, resize drag, and mouse hit testing. Opening Terminal in Dock reveals/reuses the panel; collapse retains PTY/buffer state and restores editor focus. Terminal grid and mouse reporting must match final content geometry across resize and auto-collapse. Capture paired editor-focused/panel-focused 120x35 scenes, constrained 80x24, desired-open 60x16 effective collapse, dark matrix and representative light focus/boundary assertions. Require independent visual critic PASS. Do not generalize Problems/References/Output arbitration yet or add a second terminal model.
---
id: 3BDF
title: 'P4: Delete the legacy shell migration gate at daily-driver cutover'
status: draft
priority: P1
complexity: medium
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/plugins/config-schema.json
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/src/partial_config.rs
- crates/fresh-editor/src/app/editor_init.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/settings_actions.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/src/view/ui/mod.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/configuration.md
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/tests/e2e/sessions.rs
opened: 2026-07-23
---
Remove editor.legacy_shell, ShellPresentation::Legacy, the old-shell composition branch, and the explicitly named legacy migration visual/click witnesses after the desktop shell reaches daily-driver cutover. Collapse callers onto the desktop geometry path, delete rollback-only snapshots and documentation, regenerate schemas/config docs, and verify no permanent dual-shell configuration or test matrix remains.
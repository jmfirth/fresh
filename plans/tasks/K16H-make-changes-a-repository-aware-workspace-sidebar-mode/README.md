---
id: K16H
title: Make Changes a repository-aware workspace-sidebar mode
status: active
priority: P0
complexity: epic
tracks:
- interaction-polish
- daily-driver-cutover
blocked_by:
- S01H
touches:
- crates/fresh-editor/keymaps
- crates/fresh-editor/locales
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/app/file_explorer.rs
- crates/fresh-editor/src/app/file_operations.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/mod.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/prompt_actions.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/app/window_actions.rs
- crates/fresh-editor/src/app/workspace.rs
- crates/fresh-editor/src/app/workspace_changes.rs
- crates/fresh-editor/src/input/actions.rs
- crates/fresh-editor/src/input/commands.rs
- crates/fresh-editor/src/input/keybindings.rs
- crates/fresh-editor/src/services/async_bridge.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/workspace.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/fixtures/large.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-26T09:08:27.460417-04:00
commits:
- 9f14d42b3
- a1c5419b9
tests:
- cargo check -p fresh-editor --all-targets
- cargo test -p fresh-editor workspace_changes --lib
- cargo test -p fresh-editor view::ui::layout::tests:: --lib
- cargo test -p fresh-editor --test layout_geometry
- cargo test -p fresh-editor --test e2e_tests e2e::workspace_changes
- cargo test -p fresh-editor --test e2e_tests visual_regression
- FRESH_K16H_REVIEW_AFTER_COMMIT=a1c5419b9 cargo test -p fresh-editor --test e2e_tests changes_sidebar_publish_review_pack -- --ignored
- cargo build -p fresh-editor
review_artifacts:
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-intended-composition-120x35.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-mosh-composition-92x40.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-utility-80x24.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-survival-60x16.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_opaque-dark-intended-composition-120x35.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_opaque-light-focus-80x24.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_opaque-high-contrast-survival-60x16.md
---
Add a real Changes mode to the workspace sidebar. Present staged, unstaged, and untracked repository files with status and refresh behavior; open the existing diff/editor journey from selection; support safe file-level stage and unstage; and reuse ProcessSpawner, filesystem, diff, and plugin seams. Defer commit UI and destructive discard/revert actions. Preserve remote-aware authority and never shell out through std::process.

Source candidate `a1c5419b9` and its eight-frame/seven-scene review pack are
ready for independent review and live judgment. Every generated SVG was
inspected directly: the active Changes peer opens into the accepted baseline;
group hierarchy, selected-row focus, Unicode paths, editor preview, utility
composition, opaque palettes, and 60x16 editor-first survival remain coherent.
Task status intentionally stays active until that review and integration land.

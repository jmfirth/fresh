---
id: K16H
title: Make Changes a repository-aware workspace-sidebar mode
status: complete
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
- crates/fresh-editor/plugins/audit_mode.ts
- crates/fresh-editor/src/test_api.rs
- crates/fresh-editor/tests/common/harness.rs
opened: 2026-07-25
started: 2026-07-26T09:08:27.460417-04:00
closed: 2026-07-26
commits:
- 9f14d42b3
- a1c5419b9
- 36e8b0059
- c9b96fa2a
- 8.8785e65
- 8e9b69e80
- ae24746d4
- dfec62e38
- 24f1221b1
- b500aaba9
review_artifacts:
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-intended-composition-120x35.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-mosh-composition-92x40.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-utility-80x24.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_terminal-host-blue-survival-60x16.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_opaque-dark-intended-composition-120x35.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_opaque-light-focus-80x24.md
- crates/fresh-editor/docs/visual-regression/tests/Changes_Sidebar_#K16H_opaque-high-contrast-survival-60x16.md
tests:
- cargo check -p fresh-editor --all-targets
- cargo test -p fresh-editor workspace_changes --lib
- 'cargo test -p fresh-editor view::ui::layout::tests:': --lib
- cargo test -p fresh-editor --test layout_geometry
- cargo test -p fresh-editor --test e2e_tests e2e::workspace_changes
- cargo test -p fresh-editor --test e2e_tests visual_regression
- FRESH_K16H_REVIEW_AFTER_COMMIT=a1c5419b9 cargo test -p fresh-editor --test e2e_tests changes_sidebar_publish_review_pack -- --ignored
- cargo build -p fresh-editor
- jq empty crates/fresh-editor/locales/*.json
- cargo test -p fresh-editor workspace_changes --lib
- cargo test -p fresh-editor --test e2e_tests workspace_changes -- --test-threads=1
- cargo check -p fresh-editor --all-targets
- INSTA_UPDATE=always FRESH_K16H_REVIEW_AFTER_COMMIT=8e9b69e80 cargo test -p fresh-editor --test e2e_tests changes_sidebar_publish_review_pack -- --ignored
- cargo test -p fresh-editor active_frame_ --lib
- 'cargo test -p fresh-editor view::ui::layout::tests:': --lib
- cargo test -p fresh-editor --test e2e_tests workspace_changes::changes_header_and_file_rows_use_real_mouse_geometry -- --test-threads=1
- cargo test -p fresh-editor --test e2e_tests workspace_changes::constrained_sidebar_keeps_balanced_mode_tab_joints -- --test-threads=1
- INSTA_UPDATE=always FRESH_K16H_REVIEW_AFTER_COMMIT=dfec62e38 cargo test -p fresh-editor --test e2e_tests changes_sidebar_publish_review_pack -- --ignored
- cargo test -p fresh-editor view::ui::file_explorer::tests::right_explore_frame_borrows_adjacent_perimeter_at_all_widths --lib
- cargo test -p fresh-editor --test e2e_tests right_sidebar_mode_tabs_join_cached_perimeter -- --test-threads=1
- INSTA_UPDATE=always FRESH_K16H_REVIEW_AFTER_COMMIT=b500aaba9470531969c479099df4a9e64e79299a cargo test -p fresh-editor --test e2e_tests changes_sidebar_publish_review_pack -- --ignored
---
Add a real Changes mode to the workspace sidebar. Present staged, unstaged, and untracked repository files with status and refresh behavior; open the existing diff/editor journey from selection; support safe file-level stage and unstage; and reuse ProcessSpawner, filesystem, diff, and plugin seams. Defer commit UI and destructive discard/revert actions. Preserve remote-aware authority and never shell out through std::process.

Corrected candidate `8e9b69e80` with review evidence `088785e61` and final
provenance manifests `ae24746d4` is ready for
integration and live judgment. Activation now enters the existing Review Diff
composite on the exact selected Git identity and returns to the MRU editor leaf;
the replacement evidence frame proves deleted-file old-side truth. Literal
pathspec mutations have real-Git coverage for metacharacter names, rename/copy,
deletion, dual state, and unborn branches. Wheel input consumes cached sidebar
geometry, authority/error behavior is covered with a fake ProcessSpawner, and
coalesced refreshes, stale results, and mutation failures have direct seam
tests. All new UI strings are translated across the 14 locales. The replacement
SVG was inspected directly; the stale raw-preview SVG/snapshot were removed.
The task intentionally remains active until integration and Justin's live
judgment.

Live-review correction `dfec62e38` gives the selected workspace mode a balanced
three-sided frame without changing either cached hit rectangle. A non-leading
Changes tab now uses `┌…┐`, `│…│`, and `┘…└`, while leading Explore continues
the sidebar perimeter with `│…└`; both open into one shared baseline. Unit and
rendered tests pin Explore-active and Changes-active cells at normal and
constrained widths. Evidence `24f1221b1` was regenerated against the corrected
source, and the terminal-native 120x35 SVG was directly inspected.

Mirrored-side correction `b500aaba9` now selects the leading frame treatment
from the cached tab and sidebar rectangles instead of the Explore enum. A
right-side Explore tab borrows the shell perimeter at `outer.x`, so its header
uses the existing `┬`, `│`, and `┼` joints without painting a doubled vertical
one cell inward; Changes remains a balanced internal peer on either side.
Rendered cell-exact witnesses cover Explore-active and Changes-active states at
normal and 14-column constrained widths on both sides. Regenerating the K16H
review pack changed only source-provenance manifests; all SVG and snapshot bytes
remained stable.

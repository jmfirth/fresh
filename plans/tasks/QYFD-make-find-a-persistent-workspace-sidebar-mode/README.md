---
id: QYFD
title: Make Find a persistent workspace-sidebar mode
status: complete
priority: P0
complexity: hard
tracks:
- interaction-polish
- daily-driver-cutover
blocked_by:
- S01H
touches:
- crates/fresh-core/src/api.rs
- crates/fresh-core/src/hooks.rs
- crates/fresh-plugin-runtime/src/backend/quickjs_backend.rs
- crates/fresh-plugin-runtime/src/ts_export.rs
- crates/fresh-editor/plugins/live_grep.ts
- crates/fresh-editor/plugins/lib/fresh.d.ts
- crates/fresh-editor/locales
- crates/fresh-editor/src/app/workspace_find.rs
- crates/fresh-editor/src/app/workspace_changes.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/editor_accessors.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/input
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/test_api.rs
- crates/fresh-editor/tests/common/harness.rs
- crates/fresh-editor/tests/e2e/workspace_find.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-26T14:34:05.257976-04:00
closed: 2026-07-26
commits:
- a4adc86d7
- d00cb9bab
review_artifacts:
- crates/fresh-editor/docs/visual-regression/tests/Find_Sidebar_#QYFD_terminal-host-blue-intended-composition-120x35.md
- crates/fresh-editor/docs/visual-regression/tests/Find_Sidebar_#QYFD_terminal-host-blue-mosh-composition-92x40.md
- crates/fresh-editor/docs/visual-regression/tests/Find_Sidebar_#QYFD_terminal-host-blue-utility-80x24.md
- crates/fresh-editor/docs/visual-regression/tests/Find_Sidebar_#QYFD_terminal-host-blue-survival-60x16.md
- crates/fresh-editor/docs/visual-regression/tests/Find_Sidebar_#QYFD_opaque-light-focus-80x24.md
tests:
- cargo test -p fresh-editor workspace_find --lib
- "cargo test -p fresh-editor view::ui::layout::tests:: --lib"
- "cargo test -p fresh-editor --test e2e_tests workspace_find:: -- --test-threads=1"
- cargo test -p fresh-plugin-runtime write_fresh_dts_file -- --ignored
- cargo check -p fresh-editor --all-targets
- jq empty crates/fresh-editor/locales/*.json
- INSTA_UPDATE=always FRESH_QYFD_REVIEW_AFTER_COMMIT=a4adc86d7f0b087f0d9a9792bd29db64ddd021d6 cargo test -p fresh-editor --test e2e_tests find_sidebar_publish_review_pack -- --ignored --test-threads=1
---
Add a real Find mode to the workspace sidebar. Reuse Live Grep provider, cancellation, filtering, ignore, and result-navigation behavior rather than creating a second search engine. Keep query and results available while editing, route activation into the MRU editor, preserve keyboard/mouse access and constrained layouts, and make mode state honest across project/workspace changes. Do not ship an inert header label.

## Outcome

Find is now a real third workspace-sidebar mode beside Explore and Changes.
Per-window Rust state retains its query, result list, selection, and scroll
position while the bundled Live Grep plugin remains the single search/provider
engine. Generation, window, and root identities reject stale asynchronous
responses; workspace-authority swaps invalidate the projection.

Keyboard text entry (including spaces), Backspace/Escape, arrows, paging,
refresh, and Enter share the existing explorer context. Mouse selection,
double-click activation, wheel scrolling, mode switching, left/right placement,
and constrained layouts consume the cached `FileExplorerLayout` rectangles.
Activation enters the exact line and column in the MRU editor leaf. Empty,
searching, no-result, and provider-error states are explicit, and all new
strings are translated across the 14 locales.

The five-scene review pack contains seven directly inspected SVG steps spanning
120x35 results, 92x40 right-sidebar/utility coexistence, 80x24 utility and light
theme, and 60x16 editor-first survival. The TypeScript plugin declaration is
generated from the new typed core API. The repository-wide strict-clippy probe
is still stopped by the pre-existing `add_conceal` and `add_soft_break`
argument-count warnings; no QYFD diagnostic was emitted before that stop.

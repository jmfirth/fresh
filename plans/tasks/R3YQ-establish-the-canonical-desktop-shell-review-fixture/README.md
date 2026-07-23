---
id: R3YQ
title: Establish the canonical desktop-shell review fixture
status: complete
priority: P0
complexity: hard
tracks:
- desktop-frame
- visual-language
blocked_by:
- SF7T
touches:
- crates/fresh-editor/tests/common/visual_testing.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
opened: 2026-07-23
started: 2026-07-23T08:59:19.292284-04:00
closed: 2026-07-23
active_form: Establishing the desktop-shell review fixture
closed_reason: 'Hardened the canonical fixture after independent review: survival stages a live PTY/sidebar at 120x35 before 60x16, accepts independent mixed effective states during migration, proves each desired region/content restores roomily, and verifies each target behavior repeats independently. Explorer/dirty witnesses use authoritative regions, split styling uses rendered/hit-test geometry, and exact integrated collapse plus status-collision evidence is deferred to #ETV8. Default/runtime canonical, formatting, diff, and Planner gates pass; no visual artifacts changed.'
validation:
- cargo test -p fresh-editor --test e2e_tests canonical_desktop_
- cargo test -p fresh-editor --test e2e_tests canonical_scene_builds_honest_manifest_context_and_artifact_paths
- cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests
- cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests --no-default-features --features runtime
- cargo test -p fresh-editor --test layout_geometry common::visual_testing::tests
- cargo test -p fresh-editor --test e2e_tests e2e::visual_regression
- cargo check --all-targets
- cargo clippy --all-features --all-targets
- cargo fmt -- --check
- git diff --check
- planner check
---
Implement the deterministic project/state fixture and review-pack metadata required by the visual constitution without freezing the current legacy composition as the desktop baseline. Provide reusable builders for the named 120x35, 80x24, and 60x16 scenes: three documents with one dirty tab, selected explorer row, side-by-side split plus UtilityDock terminal, editor/sidebar/panel focus variants, forced tab overflow, palette overlay, desired-open constrained survival, dark matrix and representative light focus/boundary assertions. Status-collision evidence is deliberately deferred to #ETV8, where the coherent desktop status surface and its real pressure inputs will exist; R3YQ does not claim an unused descriptor flag as proof. It is acceptable to land fixture machinery and temporary assertions before the desktop frame, but permanent desktop snapshots are captured only after the first coherent frame exists. Review-pack output must name before/after commit, artifact paths, grid/scene/focus, reference, and constitution clauses. Preserve insta text authority and treat SVGs as review artifacts.

## Deferred evidence and known feature-matrix behavior

The fixture intentionally emits no permanent snapshots, SVGs, Markdown reports,
or manifests until #ETV8 supplies the coherent desktop frame. #ETV8 consumes the
named cases for authoritative Ratatui text captures and adds the real
status-collision pressure/evidence; #732W supplies the live desired/effective
panel state. R3YQ stages the live terminal and selected explorer row at 120x35
before shrinking, permits independent panel/sidebar effective states during the
migration, and proves each region's content restores at a roomy grid before its
own 60x16 state repeats. #ETV8 owns the final integrated `(panel hidden, sidebar
hidden)` target assertion once both policies and the coherent desktop frame
exist.

The realizer uses public actions for explorer focus and constrains the selected
row witness to the sidebar columns. Dirty state is proven by the exact
`commands.rs*` workbench tab, and split-boundary styling is read from Fresh's
authoritative rendered/hit-test separator geometry rather than a generic glyph
scan.

The runtime-only full visual module has an existing feature-dependent failure in
`Comprehensive UI B__state_b`: with plugins compiled out, Quick Open contains a
different command population. The shared visual helper tests pass in that feature
set, every new canonical realizer test passes there, and the default-feature full
visual module passes. No baseline was accepted or regenerated for that unrelated
matrix difference.

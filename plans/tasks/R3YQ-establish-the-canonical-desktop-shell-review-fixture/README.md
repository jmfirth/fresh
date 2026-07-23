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
closed_reason: 'Landed a harness-neutral canonical project/scenario contract with nine dark and three representative light cases, hardened review-context construction, and one public-action realizer. Fixed-grid witnesses cover documents/dirty state/explorer selection, overflow pressure, palette, real UtilityDock PTY, and dark/light focus-boundary structure. Permanent desktop text/SVG captures and rendered 60x16 effective-collapse proof remain deliberately deferred to #ETV8/#732W; no baseline artifacts changed.'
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
Implement the deterministic project/state fixture and review-pack metadata required by the visual constitution without freezing the current legacy composition as the desktop baseline. Provide reusable builders for the named 120x35, 80x24, and 60x16 scenes: three documents with one dirty tab, selected explorer row, side-by-side split plus UtilityDock terminal, editor/sidebar/panel focus variants, forced tab overflow/status collision, palette overlay, desired-open constrained survival, dark matrix and representative light focus/boundary assertions. It is acceptable to land fixture machinery and temporary assertions before the desktop frame, but permanent desktop snapshots are captured only after the first coherent frame exists. Review-pack output must name before/after commit, artifact paths, grid/scene/focus, reference, and constitution clauses. Preserve insta text authority and treat SVGs as review artifacts.

## Deferred evidence and known feature-matrix behavior

The fixture intentionally emits no permanent snapshots, SVGs, Markdown reports,
or manifests until #ETV8 supplies the coherent desktop frame. #ETV8 consumes the
named cases for authoritative Ratatui text captures; #732W supplies the live
desired/effective panel state needed to prove the rendered 60x16 survival result.

The runtime-only full visual module has an existing feature-dependent failure in
`Comprehensive UI B__state_b`: with plugins compiled out, Quick Open contains a
different command population. The shared visual helper tests pass in that feature
set, every new canonical realizer test passes there, and the default-feature full
visual module passes. No baseline was accepted or regenerated for that unrelated
matrix difference.

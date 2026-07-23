---
id: R3YQ
title: Establish the canonical desktop-shell review fixture
status: active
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
active_form: Establishing the desktop-shell review fixture
---
Implement the deterministic project/state fixture and review-pack metadata required by the visual constitution without freezing the current legacy composition as the desktop baseline. Provide reusable builders for the named 120x35, 80x24, and 60x16 scenes: three documents with one dirty tab, selected explorer row, side-by-side split plus UtilityDock terminal, editor/sidebar/panel focus variants, forced tab overflow/status collision, palette overlay, desired-open constrained survival, dark matrix and representative light focus/boundary assertions. It is acceptable to land fixture machinery and temporary assertions before the desktop frame, but permanent desktop snapshots are captured only after the first coherent frame exists. Review-pack output must name before/after commit, artifact paths, grid/scene/focus, reference, and constitution clauses. Preserve insta text authority and treat SVGs as review artifacts.
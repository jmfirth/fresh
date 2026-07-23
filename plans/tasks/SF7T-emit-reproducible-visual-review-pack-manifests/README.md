---
id: SF7T
title: Emit reproducible visual review-pack manifests
status: complete
priority: P0
complexity: medium
tracks:
- shell-foundation
- visual-language
touches:
- crates/fresh-editor/tests/common/visual_testing.rs
opened: 2026-07-23
started: 2026-07-23T02:53:55.946936-04:00
closed: 2026-07-23
active_form: Emitting visual review-pack manifests
closed_reason: 'Combined-gate follow-up: shared visual-testing expectations now derive the producer module from their own compile-time module path and assert the exact integration-crate/common::visual_testing structure, so exact snapshot paths stay honest under e2e_tests, layout_geometry, and other integration targets without normalizing away the path. Evidence: cargo test -p fresh-editor --test layout_geometry (28 common-helper tests passed through a temporary same-name compatibility target because this isolated branch predates the real geometry target); both focused e2e visual configurations passed 16 tests; cargo fmt -- --check; git diff --check; planner check; no snapshot or visual-regression artifact diff. Existing publication guarantees remain unchanged: same-directory rename offers old-or-new complete-file visibility where destination replacement is supported, without directory-sync, crash-durability, or cross-artifact atomicity claims.'
validation:
- cargo test -p fresh-editor --test layout_geometry
- cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests --no-default-features --features runtime
- cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests
- cargo fmt -- --check
- git diff --check
- planner check
---
Controlled Luna trial. Extend the existing VisualFlow harness with an optional typed review context and a deterministic machine-readable manifest adjacent to each flow report. Preserve every existing VisualFlow::new call and current insta/SVG/Markdown behavior when no context is supplied. Context must explicitly name before_commit, after_commit, cell grid, scene, focus owner, reference identifiers/URLs, and constitution clauses. The emitted manifest must include those fields plus derived Markdown/SVG/snapshot artifact identifiers for captured steps in stable order. Reject empty required context rather than silently producing an unauditable pack. Add isolated unit tests for exact serialization, artifact derivation, validation, and legacy no-context behavior without rewriting existing visual baselines. Update docs/desktop-shell/visual-language.md only if one concise invocation example is necessary. Validate focused tests, fmt, diff check, and Planner check. Bail if this requires redesigning VisualFlow, changing snapshot authority, or bulk-regenerating artifacts.

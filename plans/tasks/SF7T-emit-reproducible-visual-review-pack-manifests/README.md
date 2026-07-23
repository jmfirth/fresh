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
validation:
- cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests --no-default-features --features runtime
- cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests
- cargo fmt -- --check
- git diff --check
- planner check
closed_reason: 'Corrected after independent review: context-bearing VisualFlow now panics on legacy finalize or Drop after capture, while legacy no-context finalize/Drop behavior remains byte-compatible. Each captured step records the active Insta snapshot_path, prepend_module_to_snapshot, suffix, effective identifier, and actual derived path; the manifest also declares its configured output root. An isolated non-default-settings test proves the manifest follows a temp snapshot root with module prefix disabled and a suffix. The injected rename-failure witness reaches the synced temporary file, preserves an existing manifest byte-for-byte, and removes the temporary file. Evidence: cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests --no-default-features --features runtime (16 passed); cargo test -p fresh-editor --test e2e_tests common::visual_testing::tests (16 passed); cargo fmt -- --check; git diff --check; planner check; no snapshot or visual-regression artifact diff. Limitation: on platforms where same-directory rename replaces a destination, readers see the old or new complete manifest; no parent-directory sync, cross-artifact transaction, or crash-durability guarantee is made.'
---
Controlled Luna trial. Extend the existing VisualFlow harness with an optional typed review context and a deterministic machine-readable manifest adjacent to each flow report. Preserve every existing VisualFlow::new call and current insta/SVG/Markdown behavior when no context is supplied. Context must explicitly name before_commit, after_commit, cell grid, scene, focus owner, reference identifiers/URLs, and constitution clauses. The emitted manifest must include those fields plus derived Markdown/SVG/snapshot artifact identifiers for captured steps in stable order. Reject empty required context rather than silently producing an unauditable pack. Add isolated unit tests for exact serialization, artifact derivation, validation, and legacy no-context behavior without rewriting existing visual baselines. Update docs/desktop-shell/visual-language.md only if one concise invocation example is necessary. Validate focused tests, fmt, diff check, and Planner check. Bail if this requires redesigning VisualFlow, changing snapshot authority, or bulk-regenerating artifacts.

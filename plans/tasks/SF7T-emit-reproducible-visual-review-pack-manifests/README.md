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
closed_reason: Implemented typed optional ReviewContext validation and deterministic .manifest.json emission; focused visual-testing tests, cargo fmt -- --check, git diff --check, and planner check pass. No baselines regenerated.
---
Controlled Luna trial. Extend the existing VisualFlow harness with an optional typed review context and a deterministic machine-readable manifest adjacent to each flow report. Preserve every existing VisualFlow::new call and current insta/SVG/Markdown behavior when no context is supplied. Context must explicitly name before_commit, after_commit, cell grid, scene, focus owner, reference identifiers/URLs, and constitution clauses. The emitted manifest must include those fields plus derived Markdown/SVG/snapshot artifact identifiers for captured steps in stable order. Reject empty required context rather than silently producing an unauditable pack. Add isolated unit tests for exact serialization, artifact derivation, validation, and legacy no-context behavior without rewriting existing visual baselines. Update docs/desktop-shell/visual-language.md only if one concise invocation example is necessary. Validate focused tests, fmt, diff check, and Planner check. Bail if this requires redesigning VisualFlow, changing snapshot authority, or bulk-regenerating artifacts.
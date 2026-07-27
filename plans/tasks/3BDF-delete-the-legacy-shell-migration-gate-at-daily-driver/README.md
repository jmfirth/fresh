---
id: 3BDF
title: 'P4: Delete the legacy shell migration gate at daily-driver cutover'
status: draft
priority: P0
complexity: hard
tracks:
- daily-driver-cutover
blocked_by:
- HSF1
touches:
- crates/fresh-editor/plugins/config-schema.json
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/src/partial_config.rs
- crates/fresh-editor/src/app/editor_init.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/settings_actions.rs
- crates/fresh-editor/src/app/toggle_actions.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/src/view/ui/mod.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/e2e/sessions.rs
- crates/fresh-editor/tests/e2e/toggle_bars.rs
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/configuration/index.md
opened: 2026-07-23
active_form: Deleting the legacy shell migration gate
---
After #HSF1 records an explicit daily-driver GO, remove
`editor.legacy_shell`, `ShellPresentation::Legacy`, the old-shell composition
branch, and every explicitly named legacy migration visual/click witness.
Collapse callers onto the desktop geometry path, delete rollback-only snapshots
and documentation, regenerate schemas/config docs, and leave no permanent
dual-shell configuration or test matrix.

## Deletion contract

- Remove the field from full/partial config, schema, Settings, live-window
  reload, session plumbing, and docs. A pre-cutover JSONC file containing the
  now-unknown key must still start safely into the desktop shell; it must not
  resurrect compatibility state.
- Make desktop geometry unconditional and remove the presentation enum/branches,
  legacy explorer layout selection, legacy prompt/popup routing, and rollback
  only render/hit-test code. Preserve reusable upstream editor behavior; do not
  rename unrelated APIs merely to erase the word `legacy` globally.
- Delete only the named Legacy Migration snapshots/SVG/Markdown witnesses and
  migration-only assertions. Re-home any behavior witness that still protects
  terminal, split, prompt, or click correctness on the desktop path.
- Apply the Tier-C config decision ratified in #ZQ8N/#HSF1 for the now-misleading
  `show_status_bar` and `show_prompt_line` settings/actions. The accepted shell
  keeps status persistent and the command row transient; either delete stale
  controls with the gate or document/test honest desktop semantics. Do not
  silently leave Settings controls that cannot change the rendered product.
- Update user documentation and upgrade notes. This fork has one shell after
  this task; do not add a replacement preset, environment switch, hidden CLI
  escape hatch, or permanent baseline comparison mode.

## Acceptance and review

1. `rg` over source/config/schema/docs/tests/artifacts finds no product
   `legacy_shell`, `ShellPresentation::Legacy`, legacy migration flow, or stale
   config control. Classify unrelated historical/protocol uses rather than
   deleting by string match.
2. Replay #HSF1's desktop-default journey, canonical review packs, geometry,
   scene parity, prompt/session tests, schema generation, plugin
   type checks, fmt/clippy/check, and full nextest gate on the deletion commit.
3. Prove an old config containing `editor.legacy_shell: true` cannot select old
   composition and that workspace/session restore still preserves desktop
   sidebar/panel/focus state.
4. Require one independent Sol `medium` source/evidence review. Artifact
   deletions need deterministic path/manifest verification; direct visual
   review is required only if surviving rendered bytes change. Any unexpected
   visible delta returns to the appropriate canonical pack.

Bail if qualification is not GO, a required editor behavior exists only in the
legacy branch, or removal would change the ratified shell silhouette/focus/
survival contract. File owning-layer work rather than retaining an indefinite
compatibility branch.

## Open cutover-control policy (Tier-C)

This decision belongs to #3BDF rather than #HSF1. In the current desktop path,
rendering forces the global status row visible regardless of
`show_status_bar`; the command row is transient, `show_prompt_line` cannot
reserve an idle row, and an active prompt opens the row regardless. The two
settings and their actions are therefore legacy controls with misleading
desktop state.

Exact question for Justin/root after HSF1 GO: **delete both
`show_status_bar` and `show_prompt_line` from full/partial config, Settings,
actions, schema, docs, and rollback-only tests (recommended), or define new
honest desktop semantics and require visible behavior tests?** No answer is
ratified by qualification evidence.

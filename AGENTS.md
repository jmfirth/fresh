# Fresh fork — what every agent needs to know

This repository is Justin's personal fork of [Fresh](https://github.com/sinelaw/fresh), a full-featured terminal editor written in Rust. The fork exists to turn Fresh into the editor Justin wants to use every day.

This file is the universal context layer. Keep it short enough to read at the start of every session. Product direction and durable work state belong in `plans/`; implementation detail belongs in code and `docs/`.

## Working mode

Default to pair programming with Justin. Investigate, explain what you found, make reviewable changes, and keep him in the loop.

Only enter multi-agent orchestration when the top-level user explicitly invokes `ORCHESTRATOR.md` or asks for delegation/parallel agents. A spawned agent owns the one task it was given and does not spawn more agents.

Do not commit or push unless Justin explicitly asks or an orchestrator dispatch brief explicitly requires a worktree commit. Never push an agent branch.

## Cold-session orientation

Read these in order:

1. `AGENTS.md`
2. `planner guide agent`
3. `plans/STATUS.md`
4. `planner status`
5. If you have a task, `planner brief <id>` and `planner task show <id>`
6. The relevant track README under `plans/tracks/`, when one exists

Then inspect the current code. Planner state, plans, and old reports are evidence about prior intent, not a substitute for verifying the live tree.

## Product direction

The north star is:

> **Fresh's power, ttt's taste.**

Fresh already has the editor foundation we want: project editing, LSP, navigation, splits, integrated terminals, remote-aware filesystem/process abstractions, mouse support, plugins, and a serious test suite. We are not rewriting that core.

The main product effort is a desktop-style shell inspired by `ttt`: cleaner chrome, stronger hierarchy, intentional panels, and the feel of a polished GUI application living inside a terminal. This is the intended Fresh experience for this fork, not a permanently optional skin beside the old shell.

The goal is not a pixel-perfect `ttt` clone. `ttt` is evidence that terminal UI can have taste. The target is closer to VS Code, Zed, or Sublime in composition while remaining terminal-native and unmistakably Fresh.

The **terminal UI is the product surface for this fork**. `web-ui/` is outside
the desktop-shell roadmap and cutover gate: do not spend implementation or
review effort on browser parity, browser pixels, or browser-only failures unless
Justin explicitly reopens that scope. Preserve unrelated existing web code; do
not make it a shadow acceptance matrix for TUI work.

This is a **hard product/UX fork with an upstream-tracking editor core**. Upstreamable seams and reviewable commits are valuable because they keep the mature engine easy to update; likely upstream acceptance does not determine the product. Generic fixes, tests, and refactors may still flow upstream independently. If we later propose work upstream, branch rewriting can omit `AGENTS.md`, `ORCHESTRATOR.md`, `.planner/`, and `plans/`; those files are still committed here because they are how this project operates.

The old Fresh shell may remain temporarily while the new shell reaches functional parity, because comparison and rollback are useful during migration. It is scaffolding with an expiry, not a second supported product. The roadmap must name when it can be removed. Do not accept permanent abstraction cost, configuration surface, or test matrices whose only purpose is keeping both shells alive.

## Product and architecture invariants

1. **Preserve the editor; evolve the shell.** Layout and chrome work must not fork or duplicate editing, LSP, buffer, terminal, navigation, plugin, or remote behavior.

2. **Stay in Fresh's Rust/Ratatui architecture.** Do not port the UI to Bubble Tea, Lip Gloss, or another framework without concrete evidence that Fresh's existing layer cannot support the design.

3. **There is one destination.** Build the desktop shell as the future product, not as one member of a permanent preset system. A temporary feature/config gate is allowed for safe migration, but it carries a deletion condition.

4. **Diverge at the shell boundary.** Keep buffer, LSP, terminal, filesystem, navigation, plugin, and editing internals close enough to upstream to continue absorbing improvements. Product divergence belongs primarily in composition, presentation, and interaction policy.

5. **Geometry is behavior.** Rendering and hit testing must share the same computed rectangles. Any changed tab, divider, panel, close button, resize handle, or focus marker needs corresponding mouse and narrow-terminal consideration.

6. **Hierarchy beats decoration.** Spend cells on structure: grouping, alignment, focus, spacing, and restrained contrast. Borders and glyphs are tools, not the design.

7. **Terminal constraints are real.** Designs must work with one-cell granularity, Unicode-width rules, limited color environments, resizing, small terminals, and terminals without special fonts.

8. **Visual claims need visual proof.** A polished UI is subjective at the goal level but testable at the implementation level. Use fixed-size rendered snapshots, SVG baselines, interaction tests, and direct visual review.

9. **Incremental does not mean indefinite coexistence.** Land coherent vertical slices that can be evaluated in the running editor. Avoid both a long abstraction campaign with no visible improvement and compatibility layers that survive after migration.

10. **Fix the owning layer.** Trace regressions from rendered symptom through layout, renderer, state, and input geometry before deciding where the fix belongs.

## Current UI seams

These are routing pointers, not frozen architecture:

| Surface | Current home |
|---|---|
| Top-level frame composition | `crates/fresh-editor/src/app/render.rs` |
| Layout and hit-test helpers | `crates/fresh-editor/src/view/ui/layout.rs`, `crates/fresh-editor/src/app/click_geometry.rs`, `crates/fresh-editor/src/app/click_handlers.rs` |
| File explorer chrome/tree | `crates/fresh-editor/src/view/ui/file_explorer.rs` |
| Tabs and tab hit areas | `crates/fresh-editor/src/view/ui/tabs.rs` |
| Status bar and command/prompt row | `crates/fresh-editor/src/view/ui/status_bar.rs`, `crates/fresh-editor/src/view/prompt.rs` |
| Splits, separators, gutters, per-split tabs | `crates/fresh-editor/src/view/ui/split_rendering/` |
| Popups and overlays | `crates/fresh-editor/src/app/render.rs`, `crates/fresh-editor/src/view/overlay.rs`, `crates/fresh-editor/src/view/popup.rs` |
| Integrated terminal behavior | `crates/fresh-editor/src/app/terminal.rs`, `crates/fresh-editor/src/services/terminal/` |
| Presentation configuration | `crates/fresh-editor/src/config.rs`, `crates/fresh-editor/src/partial_config.rs` |
| E2E/visual harness | `crates/fresh-editor/tests/common/`, `crates/fresh-editor/tests/e2e/visual_regression.rs` |

Today an integrated terminal is a buffer shown in a split. An IDE-style persistent bottom panel is not yet a general shell primitive. Do not quietly conflate those models; decide the desired behavior in the roadmap first.

## Repository map

| Path | Purpose |
|---|---|
| `crates/fresh-editor/` | Main editor library, TUI application, plugins, themes, and most tests |
| `crates/fresh-core/` | Shared core and plugin-facing types |
| `crates/fresh-gui/` | Optional winit/wgpu GUI backend |
| `crates/fresh-languages/` | Language definitions and grammars |
| `crates/fresh-plugin-runtime/` | QuickJS plugin runtime |
| `crates/fresh-input-parser/`, `crates/fresh-winterm/` | Terminal input and Windows terminal support |
| `docs/` | User and internal documentation, visual-regression SVGs |
| `scripts/` | Existing build, schema, release, and screenshot helpers |
| `web-ui/` | Existing browser/native-web presentation surface; outside this fork's desktop-shell product and cutover scope |
| `.planner/` | Committed pointer telling Planner that its root is `plans/` |
| `plans/` | Committed roadmap, tasks, tracks, generated index, and project journal |

Read `CONTRIBUTING.md` before changing editor behavior. Its filesystem, process-spawning, E2E-observation, test-isolation, and generated-schema rules apply to this fork.

## Planner is the work ledger

`planner` is installed on `PATH`; its source checkout is `../markdown-planner`. Run `planner --help`, `planner guide agent`, or `planner guide orchestrator` instead of guessing its schema.

All durable project work goes through Planner. Do not hand-create task directories or manually maintain `plans/INDEX.md`.

```sh
# Orient
planner status
planner attention
planner task next

# Read
planner task show <id>
planner brief <id>
planner track show <slug>
planner track sequence <slug>

# Create with a useful collision footprint
planner task new --no-edit --title "..." --priority P1 \
  --touches 'path/a.rs,path/b.rs' --body "..."

# Work the lifecycle
planner task set <id> --status pending --no-edit
planner task start <id> --no-edit
planner task complete <id> --no-edit

# Validate/regenerate
planner check
planner index
```

New tasks default to `draft`; promote them to `pending` only when they are specified well enough to execute. `blocked` is derived from `blocked_by`, not a task status.

Declare specific expected files in `touches` at task creation. This makes collision and wave planning useful. Update the footprint if investigation discovers the real owning files.

Home roadmap work by **implementation/value order**, not merely by topic. The roadmap's ordered phases are the coarse priority signal that survives incomplete dependency metadata; `blocked_by` records hard prerequisites we actually know. When creating a task, put it in the earliest phase where it should compete for implementation attention, then give it an honest task priority within that phase. Do not invent blockers just to simulate ordering.

Planner artifacts are intentionally committed. An isolated sub-agent works in its own git worktree, reads the same plans at its branch point, updates its task there, and may create follow-up tasks there. The orchestrator integrates those changes. If generated `plans/INDEX.md` conflicts, resolve the source task files first and run `planner index` once in the integrated tree.

On task completion:

- Run the relevant validation.
- Record durable findings and follow-ups in Planner, not only in chat.
- Add commit/test metadata to the task frontmatter when applicable; Planner preserves unknown fields.
- Complete the task only when its acceptance criteria are actually met.
- Update `plans/STATUS.md` when the project narrative materially changes.

## Validation

Match validation to the changed surface. The repository's CI and `CONTRIBUTING.md` are authoritative.

Fast source checks:

```sh
cargo fmt -- --check
cargo check --all-targets
cargo clippy --all-features --all-targets
```

Relevant UI work normally also needs targeted tests under `crates/fresh-editor/tests/e2e/`, plus the visual regression flow when pixels/cells change:

```sh
cargo test -p fresh-editor --test e2e_tests visual_regression
```

The full CI test shape uses `cargo nextest run --locked --all-features --all-targets`. Do not pay that cost reflexively for a documentation-only edit, but do not substitute a narrow test for the relevant full gate before a substantial integration or requested commit.

For visual work:

- Test at fixed terminal dimensions, including at least one constrained size.
- Extend the existing `insta` text snapshots and SVG visual-regression artifacts.
- Drive user flows through keyboard/mouse events and assert rendered output, following `CONTRIBUTING.md`.
- Inspect the rendered artifact; snapshot generation alone is not visual review.

## Editing discipline

- Preserve unrelated user changes in a dirty worktree.
- Prefer small, named abstractions over boolean parameters threaded through the render tree.
- Keep layout computation and painting separable where practical; input geometry should consume the computed layout.
- Do not use `std::fs` in editor behavior; use Fresh's `FileSystem` abstraction.
- Do not use `std::process::Command` in editor behavior; use `ProcessSpawner`.
- Avoid full-buffer work in render paths; Fresh is designed for huge files.
- Do not add time-based sleeps to tests; wait on semantic state.
- Do not accept stale visual baselines blindly.

When in doubt, optimize for the editor Justin will enjoy opening tomorrow while preserving the parts of Fresh that already make it powerful.

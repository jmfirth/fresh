---
id: VYAF
title: Establish Output, Issues, and Terminal as first-class utility modes
status: complete
priority: P0
complexity: epic
tracks:
- bottom-panel
- daily-driver-cutover
blocked_by:
- S01H
touches:
- crates/fresh-editor/locales
- crates/fresh-editor/src/app/editor_accessors.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/types/hover.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/src/app/utility_dock.rs
- crates/fresh-editor/src/input/actions.rs
- crates/fresh-editor/src/input/commands.rs
- crates/fresh-editor/src/input/keybindings.rs
- crates/fresh-editor/src/view/scene.rs
- crates/fresh-editor/src/view/ui/split_rendering/orchestration/mod.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/webui/mod.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
- crates/fresh-editor/src/app/buffer_close.rs
- crates/fresh-editor/src/app/virtual_buffers.rs
- crates/fresh-editor/src/app/window/mod.rs
- crates/fresh-editor/src/view/ui/split_rendering/mod.rs
opened: 2026-07-25
started: 2026-07-25T22:19:14.540914-04:00
closed: 2026-07-26
commits:
- f921360cf
- 4dbf9892e
- 57fe396eb
- 26df2d862
- e2bcef014
tests:
- view::ui::tabs::tests (18 passed)
- layout_geometry (68 passed)
- scene_parity --features web (8 passed)
- diagnostics_panel E2E (7 passed)
- visual_regression (20 passed, 11 ignored)
- utility_modes_publish_review_pack (1 passed; ignored publisher run explicitly)
- cargo fmt -- --check
- cargo check -p fresh-editor --all-targets
- utility_mode_commands_remain_executable_from_non_editor_focus (1 passed; Terminal, Explorer, Dock)
- cargo build -p fresh-editor --bin fresh
- planner check
---
Replace the flat UtilityDock buffer strip with stable top-level Output, Issues, and Terminal modes. Issues must present linter and LSP diagnostics coherently; Output must be a real host-owned surface with honest channel/update semantics; Terminal selects the existing live PTY collection. Preserve QPSD identity, reveal, focus, close, MRU, and persistence behavior without duplicating editor or terminal runtimes.

## Source-complete candidate awaiting review

Source commit `f921360cf` replaces the UtilityDock's flat target strip with
stable `Output`, `Issues`, and `Terminal` selectors while retaining one dock
leaf and the existing buffer/PTY identities beneath it.

- `Output` has a host-owned named-channel seam with stable identity,
  append/update behavior, an honest empty state, background writes that do not
  steal focus, and explicit reveal through the existing QPSD policy.
- `Issues` selects the MRU diagnostics target and otherwise invokes Fresh's
  existing diagnostics producer; selecting an issue still navigates into the
  MRU editor through the existing diagnostics machinery.
- `Terminal` selects the MRU live PTY already owned by Fresh and creates a
  terminal only when none exists. Session presentation remains nested work for
  #CFCX; this slice does not duplicate the terminal runtime.
- Paint, pointer hit-testing, hover, close, add-terminal, collapse, scene
  projection, and compact/normal chrome consume shared mode geometry. The
  selected mode uses the accepted adaptive baseline-opening grammar.
- The command palette exposes all three modes and localized action labels.

The deterministic review pack covers 120x35, Mosh-like 92x40, constrained
80x24, survival 60x16, opaque dark/light, and high-contrast themes. Every
visible-panel scenario captures all three real selections through production
actions. The generated manifests and SVGs live under
`crates/fresh-editor/docs/visual-regression/`; their snapshots live under
`crates/fresh-editor/tests/common/snapshots/`.

The source candidate and review artifacts have been directly inspected. The
task remains active for independent source/visual review, integration, and
Justin's live terminal acceptance.

Validation on the source-plus-evidence tree:

- `cargo fmt -- --check`
- `cargo check -p fresh-editor --all-targets`
- 18 focused tab/unit tests
- all 68 `layout_geometry` tests
- all eight web-feature `scene_parity` tests
- all seven diagnostics-panel E2E tests
- 20 non-ignored visual-regression tests
- the ignored #VYAF publisher replayed exactly against committed snapshots
- `planner check` and `git diff --check`

## Independent-review correction

Independent review scored the direction 18/20 but returned REWORK on five
bounded contract defects. Source correction `57fe396eb` and republished proof
`26df2d862` address each one without changing the accepted silhouette:

- Mode selection now treats the live active target as the first MRU entry,
  making repeated selection idempotent. Two-Terminal and two-Output tests prove
  newest-target return and live fallback after close.
- Output append now inserts only the incoming suffix through the existing
  piece-tree buffer primitive. It never converts or replaces accumulated
  content. Explicit replace is a separate operation that retains channel
  identity; background updates retain focus. A 256×4 KiB append witness covers
  the scalability seam. No silent truncation or retention bound exists.
- Utility-mode hit rectangles map to a semantic hover target. Active and
  inactive selectors use the existing restrained tab-hover background, and
  native paint plus scene export consume the same cached geometry.
- Constrained allocation reserves the active mode's full label first, then
  allocates peers in canonical Output/Issues/Terminal order. Rectangles narrower
  than a padded meaningful glyph are neither painted as selectors nor exported
  as hit targets; the action rail remains disjoint.
- The proof pack now contains an honest named Build channel sequence showing
  empty, appended, and replaced content, plus a populated Issues surface built
  by the shipped diagnostics plugin from three real fake-LSP diagnostics with
  navigation metadata. Broader size/Mosh/palette coverage remains intact and
  its descriptions now distinguish intentionally empty fixture targets.

Review against QPSD confirms References, Quickfix, Search/Replace, grouped
targets, modified/writable close guards, and their close/MRU arbitration remain
on the existing code paths. PTY creation, sizing, input translation, and live
terminal ownership are unchanged. Terminal sessions remain nested scope for
#CFCX.

## Live command-palette correction

Justin's first integrated run exposed a command-registration contradiction:
the three mode actions were allowed to bypass terminal capture, but their
palette definitions were restricted to `Normal`. With a terminal, Explorer,
or Dock focused, the palette therefore rendered them disabled and Enter did
nothing. Commit `e2bcef014` makes the three application-level selectors
available from every focus context and adds an exact registry regression test
covering Terminal, Explorer, and Dock. The direct mode-selection geometry test
and rebuilt root binary remain green. The task stays active for a corrected
live verdict.

## Live acceptance

Justin accepted the corrected integrated build on 2026-07-26. The real iPhone
/ Mosh capture shows a populated `Issues` mode driven by live JavaScript LSP
diagnostics, with the active selector joined cleanly into the panel baseline,
the three stable modes and trailing actions remaining legible, and the editor
and Explorer preserving the accepted continuous-frame hierarchy above it.
#VYAF is complete. The `Terminal` mode is now the fixed host for #CFCX's nested
vertical session rail; that follow-up must not flatten sessions back into the
top-level utility selector.

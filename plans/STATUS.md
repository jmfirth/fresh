# Project Status

## 2026-07-23

- Product direction ratified: this is a hard product/UX fork with an upstream-tracking editor core. The desktop shell is the destination; the old Fresh shell is temporary migration scaffolding, not a permanent parallel layout.
- Wave 1 closed: `ShellLayout` is the pure, cached outer-geometry authority;
  deterministic legacy terminal/split and rendered-coordinate witnesses protect
  migration; the pinned TTT evidence dossier and independently reviewed visual
  constitution are complete.
- The visual constitution fixes the destination silhouette: compact one-row
  desktop tabs, a workbench-width bottom panel backed by the existing
  `UtilityDock` leaf, editor-first axis-aware auto-collapse, and explicit
  120x35/80x24/60x16 proof scenes.
- Wave 2 closed: relayout and PTY sizing, semantic web-scene export, and
  file-explorer paint/pointer routing now consume authoritative rendered
  geometry. The canonical visual-review manifest path is typed, auditable,
  harness-neutral, and covered by combined-tree gates.
- Wave 3 closed: the canonical 120x35/80x24/60x16 review fixture and
  behavior-only `BottomPanelPresentation` state are integrated. Desired/effective
  panel visibility, focus-safe survival collapse, singleton utility routing,
  persisted row preference, and symmetric terminal focus transitions are
  composition-tested together.
- Wave 4 closed: #ETV8 delivers the first coherent visible desktop workbench
  frame as the default shell. Its continuous sidebar, semantic compact tabs,
  prioritized status, centered modal Quick Open, editor-first survival, and
  non-color focus grammar share authoritative TUI/mouse/PTY/web geometry. The
  permanent 9-dark/3-light review pack passed independent source review and a
  19/20 visual critique. The retained `editor.legacy_shell` escape hatch is
  temporary P4 scaffolding tracked for deletion by #3BDF.
- Wave 5 closed: #8YZW turns the existing UtilityDock into the terminal-first
  desktop bottom panel. Its one-row semantic tab header has a stable `+` / `▾`
  action rail, nondestructive collapse, shared native/web geometry, exact PTY
  resize and mouse translation, pointer-driven evidence, and editor-first
  survival. Independent source review passed and visual review scored 19/20.
- Wave 6 closed: #QPSD gives the accepted panel one host-owned utility identity,
  reveal/select/focus, close/MRU, and persistence policy across Terminal,
  Problems, References, Quickfix, Search/Replace, and existing plugin utility
  producers. Source proof passed independent review; the regenerated 13-scene
  visual pack passed independent direct SVG review at 19/20, with every hard
  visual axis at 2/2. The panel’s terminal-first hierarchy and shell silhouette
  remain intact.
- Wave 7 closed: #4659 unifies the existing command row, centered file/project
  picker, anchored popup/context-menu semantics, and explorer transitional
  states under the desktop grammar without a second layout authority. A source
  review caught and the correction proved FileOpenState wheel ownership and
  full overlay-before-terminal modality. The final six-scene pack passed
  independent direct SVG review at 19/20, with all hard visual axes at 2/2.
- The full web browser suite exposed two baseline-identical terminal interaction
  witness failures at both `6eaeadcdd` and the integrated panel tree. #E070 is a
  P3 interaction-polish task to investigate and stabilize the owning timing/state
  boundaries; the new bottom-panel DOM actions themselves pass.
- The proposed post-panel tail is intentionally small: #4659 authors the common
  transient desktop surfaces; #E070 closes the disjoint browser stability debt;
  #HSF1 qualifies one pinned desktop-default candidate through deterministic and
  Justin-approved real-use proof; only its explicit GO unlocks #3BDF deletion.
- Tier-C review is still required for the dogfood threshold, web cutover scope,
  Orchestrator widget-dock coexistence, Explorer-only/right-side sidebar scope,
  core Output deferral, and retirement of legacy-era status/prompt toggles.
  #ZQ8N remains active until root/Justin reviews those calls and the backlog.
- Work is paused after Wave 7 at Justin's direction. #E070 remains pending and
  is reserved as the next bounded Luna Max trial when work resumes; it owns the
  known terminal browser repeatability failures and must not be folded into
  desktop-surface acceptance.

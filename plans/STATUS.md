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
- Current critical path: #ETV8, the first coherent visible desktop workbench
  frame. Desktop is the default destination; any retained legacy shell is a
  temporary P4-deletion escape hatch, not a permanent preset.

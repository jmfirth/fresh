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
- Current wave: build the canonical 120x35/80x24/60x16 desktop review fixture
  and introduce behavior-only `BottomPanelPresentation` state around the
  existing singleton `UtilityDock`. These independent fronts unblock the first
  coherent desktop frame and terminal-first bottom panel respectively.

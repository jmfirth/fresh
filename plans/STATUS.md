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
- Justin's live repo-build review is a decisive persistent-shell NO-GO. The new
  palette and transient surfaces look excellent, but with overlays closed the
  editor still reads as polished Fresh rather than a TTT-class terminal desktop
  application. The prior 19/20 persistent-shell rubric proved coherence but not
  a sufficiently meaningful identity change; that score is superseded.
- #56C4 reopens the P3 persistent workbench as the current critical path. It
  requires an explicit cell-level target checkpoint before production, stronger
  sidebar/tab/split/dock/status region ownership, identical before/after proof,
  and a one-look identity gate that palette-only or subtle chrome cannot pass.
- Justin removed `web-ui` from product and cutover scope. #E070 is cancelled;
  browser parity, pixels, and browser-only failures no longer consume desktop
  shell implementation or qualification effort.
- Three Tier-C calls are ratified: preserve but exclude the Orchestrator widget
  dock from the canonical shell; accept Explorer-only with right placement
  noncanonical; and defer a core Output product. The #HSF1 dogfood threshold and
  #3BDF treatment of legacy status/prompt controls remain open human decisions.
- Work resumed. The ordered tail is #56C4 persistent-workbench correction,
  #HSF1 daily-driver qualification, then #3BDF legacy-shell deletion only after
  an explicit GO.
- #56C4's Tier-C target is approved in `c763397a2` and its first production
  handoff is `e8145fc94` plus proof pack `07a07baa5` on
  `agent/56c4-impl`. Independent review gave the important split verdict:
  **the hard one-look identity gate passes** (shared perimeter, continuous
  sidebar axis, connected document baseline, and joined split/dock assembly),
  but the handoff is **REWORK** before integration. The blocking correction
  perimeter is right-side explorer junction mirroring, protected 40-column
  width after perimeter/scrollbar subtraction, the overwritten left sidebar
  tee, whitespace-grouped constrained status, the panel minimum after its new
  baseline, authoritative edge rectangles, and the two stale right-explorer
  E2E witnesses. Main remains at `f8c7eeadb`; do not cherry-pick the handoff
  until those findings pass correction review.
- Immediate next action: correct the existing `agent/56c4-impl` worktree,
  regenerate the affected proof, review the correction at its exact SHA, then
  integrate and ask Justin for the single live-build product judgment. #56C4
  remains active; #HSF1 remains blocked.
- Session-only harness caveat: this orchestrator still receives a stale
  higher-priority 60-second blocking-wait cap even though Justin removed its
  project source. This is not Fresh policy and must not be copied into
  `AGENTS.md` or `ORCHESTRATOR.md`. A fresh orchestrator should use long,
  interruptible agent waits when its active instruction stack permits them.

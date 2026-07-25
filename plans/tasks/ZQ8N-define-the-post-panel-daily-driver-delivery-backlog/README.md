---
id: ZQ8N
title: Define the post-panel daily-driver delivery backlog
status: active
priority: P0
complexity: hard
tracks:
- bottom-panel
blocked_by:
- 'human: Choose the #HSF1 dogfood duration and allowed defect threshold.'
- 'human: At legacy-shell deletion, remove show_status_bar/show_prompt_line or define new desktop semantics for them.'
touches:
- plans/tracks/roadmap/README.md
- plans/tracks/interaction-polish/README.md
- plans/tracks/daily-driver-cutover/README.md
- plans/STATUS.md
- plans/tasks
opened: 2026-07-23
started: 2026-07-23T14:48:33.402229-04:00
active_form: Defining the post-panel daily-driver backlog
---
Synthesize the completed shell foundation, desktop frame, and terminal-first panel work plus the active QPSD policy seam into an implementation-ordered P3/P4 daily-driver backlog. This is product/architecture planning, not code. Inspect live outcomes, accepted visual evidence, test debt, known E070 browser instability, and all existing tracks/tasks. Produce a minimal, value-ordered set of executable tasks: each must have a concrete user-visible outcome, honest phase placement, priority, complexity, file footprint, known blockers only, empirical acceptance criteria, review shape, and explicit deferrals. Define phase exit criteria and the daily-driver cutover evidence that justifies deleting editor.legacy_shell. Do not create speculative microtasks, duplicate active QPSD/E070/3BDF work, or dispatch implementation. Surface genuine Tier-C choices for Justin rather than deciding them silently. Update Planner docs/tasks/index in your isolated worktree and commit the planning result for root review.

## Live-tree findings

- #ETV8 and #8YZW are real vertical slices, not planning labels: the default
  desktop path has shared TUI/mouse/PTY/web geometry, a permanent 12-scene
  review matrix, focus/survival witnesses, and an intentional terminal-first
  UtilityDock panel. The accepted 19/20 evidence shows a coherent destination
  silhouette at 120x35/80x24/60x16.
- #QPSD already owns heterogeneous utility identity, reveal/focus arbitration,
  close/MRU behavior, and durable fallback serialization. Creating Problems,
  References, Output, or persistence tasks beside it would duplicate active
  work.
- Core prompt, popup, context-menu, explorer loading/error, resize, LSP, remote,
  daemon, and terminal behaviors have substantial existing tests. The remaining
  product gap is not a speculative behavior rewrite: permanent desktop visual
  proof stops at Quick Open and the main shell, while common transient surfaces
  still span older presentations. #4659 is one coherent Tier-B polish slice.
- Justin's repo-build review supersedes the earlier persistent-shell visual
  score: transient surfaces and palette are strong, but the overlay-closed
  workbench remains too recognizably old Fresh. #56C4 is now the P3 critical
  path and the rubric must require a one-look structural identity change.
- `editor.legacy_shell` still selects a real composition branch and keeps two
  migration visual packs. Desktop also makes status persistent and the command
  row transient while legacy-era `show_status_bar` / `show_prompt_line`
  controls remain in schema/Settings. #3BDF must remove or make those controls
  honest after a ratified product choice; leaving inert toggles is not cutover.

## Minimal executable backlog

Implementation/value order is:

1. **P2 — #QPSD (P1, hard, active):** finish the already-ratified utility
   arbitration policy. No new bottom-panel content or Output model is added.
2. **P3 — #4659 (P0, epic, pending):** make prompts, pickers, popups, context
   menus, and representative empty/loading/error states read as one desktop
   shell. It owns the visible polish critical path.
3. **P3 — #56C4 (P0, hard, pending):** recompose the persistent workbench
   behind a reviewed target checkpoint and strengthen the visual identity gate.
4. **P4 — #HSF1 (P0, hard, pending):** qualify one pinned candidate through
   deterministic local/LSP/terminal/utility/restore/daemon/remote-shaped,
   constrained, pointer, and visual journeys plus the ratified human
   dogfood window. Findings become owning-layer follow-ups; GO is evidence, not
   a declaration.
5. **P4 — #3BDF (P0, hard, draft):** only after #HSF1 GO, delete the legacy
   selector/branch/witnesses and replay the qualification matrix desktop-only.

Web UI is outside product/cutover scope and #E070 is cancelled. No additional
microtasks are justified by the live evidence. P3 findings and
dogfood defects should become tasks only when a failing journey identifies an
owning layer and reproducible outcome.

## Tier-C choices for Justin/root

The answered choices remain here as decision context; only items 1 and 6 are
still unresolved:

1. **Dogfood authorization:** choose the minimum real-use window and allowed
   defect severity for #HSF1. Recommendation: at least three substantive coding
   sessions across two days, zero open crash/data-loss/input-trap/correctness
   defects, and no known visual-constitution violation; cosmetic follow-ups may
   remain only when explicitly accepted.
2. **Cutover scope of web — answered:** browser UI is outside product and
   cutover scope. Do not require browser semantic, action, or pixel parity.
3. **Orchestrator widget dock — answered:** it may coexist as a separate
   optional outer dock, must merge into the workspace sidebar, or is excluded
   from the canonical daily-driver candidate. Recommendation: exclude it from
   canonical silhouette scoring while preserving existing behavior; plan a
   later composition slice only if Justin uses it in the qualification window.
4. **Sidebar destination — superseded by dogfood:** Explorer-only is no longer
   sufficient. Justin requires a correctly framed local mode bar plus real
   Explore, persistent Find, and repository-aware Changes modes. Right-side
   placement remains supported but noncanonical.
5. **Output product — superseded by dogfood:** Output is now a required
   top-level utility mode beside Issues and Terminal. #VYAF must define honest
   host-owned channel/update semantics rather than presenting an inert label or
   duplicating terminal output.
6. **Legacy-era bar controls:** decide whether `show_status_bar` and
   `show_prompt_line` are deleted at #3BDF or the constitution is amended to
   define meaningful desktop behavior. Recommendation: delete the stale
   controls/actions; persistent status and a zero-height-when-closed command row
   are already ratified Tier-C contracts.

Until these choices are ratified, #HSF1 remains executable up to the human GO
boundary and #3BDF remains draft. Record accepted decisions here or in the
visual constitution before dispatch changes that depend on them.

## Decisions

- **Ratify the six Tier-C daily-driver-cutover calls: dogfood threshold, web scope, widget-dock coexistence, Explorer/right-sidebar scope, Output deferral, and legacy status/prompt controls (recommendations are recorded in this task).** → Justin ratified: web UI is outside product/cutover scope; exclude the Orchestrator widget dock from the canonical shell while preserving it; Explorer-only is sufficient and right placement remains noncanonical; defer a core Output product. Dogfood threshold and legacy bar-control deletion remain open. _(answered 2026-07-23)_
- **Supersede the Explorer-only and Output-deferral calls after real Mosh dogfood.** → Justin requires Explore, Find, and Changes sidebar modes; Output, Issues, and Terminal utility modes; nested vertical terminal-session tabs; and one quiet square frame around the workspace body with menu/status aligned as global chrome. These are cutover blockers, not post-cutover polish. _(answered 2026-07-25)_

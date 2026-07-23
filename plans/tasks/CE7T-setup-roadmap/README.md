---
id: CE7T
title: Setup roadmap
status: complete
priority: P0
complexity: medium
tracks:
- shell-foundation
blocked_by:
- NKV6
- 2V42
- 3X38
touches:
- AGENTS.md
- ORCHESTRATOR.md
- plans/STATUS.md
- plans/tracks/roadmap/README.md
- plans/tracks/shell-foundation/README.md
- plans/tracks/desktop-frame/README.md
- plans/tracks/bottom-panel/README.md
- plans/tracks/interaction-polish/README.md
- plans/tracks/daily-driver-cutover/README.md
- plans/tracks/visual-language/README.md
opened: 2026-07-23
started: 2026-07-23T00:33:57.140375-04:00
closed: 2026-07-23
active_form: Setting up roadmap
---
Establish the operating and planning foundation for the Fresh desktop-shell fork. Replace the imported Firebox instructions with Fresh-specific agent and orchestrator guidance, capture the personal-fork product thesis, inventory the existing UI/layout seams, and turn the north star into an ordered desktop-shell track with reviewable milestones.

The roadmap must encode the ratified fork boundary: this is a hard product/UX fork with an upstream-tracking editor core. The desktop shell is the single destination. The old shell may remain temporarily for comparison, rollback, and functional-parity migration, but it is not a permanent supported preset; the roadmap must name its removal milestone and avoid generalized dual-shell infrastructure.

Its direct phase tracks must be ordered by implementation priority/product value, not used as a topic taxonomy. That phase order is the robust swarm prior when future tasks and blocker edges are still unknown: `--roadmap` should produce a sensible phase-first, then task-priority queue even with incomplete metadata. Use `after`/`blocked_by` only for known hard prerequisites, and use orthogonal domain tracks for cross-phase categories.

Planner artifacts are committed project state and must remain usable from isolated agent worktrees. Done when the standing guides are accurate, the initial track/roadmap expresses this migration and deletion strategy, and the next implementation task is clear.


## Outcome

Established the Fresh-specific agent/orchestrator contract, committed Planner as the swarm control plane, ratified the hard UX-fork boundary, mapped the shell/dock/visual-proof seams, and created the phase-ordered roadmap. The first implementation wave is #45J3, #24YA, and #JNBY; known follow-ups #4E8X and #9M0A are explicitly blocked on their prerequisites.

---
id: '3852'
title: Render repository history as an ASCII Git DAG
status: complete
priority: P1
complexity: hard
tracks:
- adoption-workflows
touches:
- crates/fresh-editor/plugins/git_log.ts
- crates/fresh-editor/plugins/lib/git_history.ts
- crates/fresh-editor/plugins/git_log.i18n.json
- crates/fresh-editor/tests/e2e/plugins
- docs/features/git.md
- crates/fresh-editor/docs/visual-regression
opened: 2026-08-03
started: 2026-08-03T01:50:20.273787-04:00
closed: 2026-08-03
---
Evolve the existing Git Log inspection workspace into a branch-aware terminal graph rather than create a competing Git client. Render topology lanes, merges, HEAD, local/remote refs, and tags with Unicode/ASCII-safe glyphs and restrained theme colors; retain live commit detail/diff preview, keyboard and pointer navigation, authority-aware Git spawning, and responsive incremental loading. Keep mutation commands out of scope. Acceptance: deterministic repositories prove linear, branch, merge, ref/tag, empty, large-history, and constrained-width presentations; graph topology is asserted semantically and inspected visually; navigation does not rebuild or transmit the entire view per keystroke.
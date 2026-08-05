---
id: VBHK
title: Make current-file history a first-class Git view
status: complete
priority: P1
complexity: medium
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
started: 2026-08-03T02:14:40.659642-04:00
closed: 2026-08-03
---
Finish the existing Git Log (Current File) capability as a clearly identified file-history workspace sharing the repository DAG presentation and live diff inspection. Resolve the active file relative to its repository, follow renames where Git can do so honestly, distinguish file scope in the title/header, preserve fast navigation/caching, and provide discoverable entry points from file/editor context. No branch or commit mutation. Acceptance: rendered E2E journeys cover ordinary history, rename history, untracked/no-history files, nested repositories, pointer/keyboard navigation, and constrained layouts.
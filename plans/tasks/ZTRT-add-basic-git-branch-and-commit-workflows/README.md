---
id: ZTRT
title: Add basic Git branch and commit workflows
status: draft
priority: P2
complexity: hard
tracks:
- adoption-workflows
touches:
- crates/fresh-editor/plugins/git_log.ts
- crates/fresh-editor/plugins/lib/git_history.ts
- crates/fresh-editor/plugins
- crates/fresh-editor/tests/e2e/plugins
- docs/features/git.md
opened: 2026-08-03
---
Deferred follow-up after the inspection surfaces are accepted. Add staging/unstaging, ordinary commit creation, and branch create/switch with explicit repository-state feedback. Merge, rebase, amend, reset, force-push, destructive branch deletion, and conflict sequencers remain excluded until separately designed and authorized.
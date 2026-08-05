---
id: 2KVA
title: Add Debug Adapter Protocol workflows
status: draft
priority: P2
complexity: epic
tracks:
- adoption-workflows
touches:
- crates/fresh-editor/plugins
- crates/fresh-editor/src/services
- crates/fresh-editor/src/view
- crates/fresh-editor/tests/e2e
- docs/features
opened: 2026-08-03
---
Deferred follow-up. Design a hybrid DAP service and plugin-owned workflow for launch/attach, breakpoint lifecycle, stack/threads/scopes, variables, watches, console, and session teardown. Reuse host virtualization and utility surfaces for high-volume data. Do not implement until Justin reopens debugger scope.
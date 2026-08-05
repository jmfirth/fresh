---
id: AA1S
title: Add an authority-aware Workspace Doctor
status: complete
priority: P0
complexity: hard
tracks:
- adoption-workflows
touches:
- crates/fresh-editor/plugins/workspace_doctor.ts
- crates/fresh-editor/plugins/workspace_doctor.i18n.json
- crates/fresh-editor/plugins/lib/fresh.d.ts
- crates/fresh-editor/src/services/plugins/bridge.rs
- crates/fresh-editor/src/app/plugin_dispatch.rs
- crates/fresh-editor/tests/e2e/plugins
- docs/features
- crates/fresh-core/src/api.rs
- crates/fresh-plugin-runtime/src/backend/quickjs_backend.rs
- crates/fresh-editor/src/services/async_bridge.rs
- crates/fresh-editor/src/app/async_dispatch.rs
- crates/fresh-editor/src/app/async_messages.rs
opened: 2026-08-03
started: 2026-08-03T01:21:18.086969-04:00
closed: 2026-08-03
---
Deliver a discoverable Doctor command that renders one inspection surface for the active workspace authority. Report the effective authority and executable environment; configured language servers and whether each command resolves there; relevant formatter/linter commands when discoverable; and actionable install/remediation guidance without executing installation. Reuse existing LSP command probes and install-hint knowledge rather than creating a second truth. Work locally, over SSH, and in container authorities through ProcessSpawner/authority seams. Acceptance: rendered E2E evidence covers healthy, missing-tool, and non-local authority states; probes never block the UI; no shell-specific PATH fabrication; visual review at normal and constrained sizes.

---
id: VJZR
title: Refresh utility-selector literals after K7FY spacing cutover
status: active
priority: P1
complexity: trivial
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/dock_panel_routing.rs
opened: 2026-07-28
started: 2026-07-28T00:39:13.581731-04:00
---
Qualification candidate 7e804119c renders K7FY quiet utility selectors as `Output Issues Terminal`, but three routing observers still search for the obsolete double-spaced `Output  Issues  Terminal` literal. The locked HSF1 run bd9813aa-b6e3-4d36-8606-e3a00502ab81 therefore recorded exactly three failures in dock_panel_routing.rs.

Acceptance:
- Rebase only the stale utility-header observer literals/comments onto the accepted K7FY presentation.
- Preserve the routing, maximize-target, geometry, and focus assertions; do not weaken behavior coverage.
- Run the three named dock_panel_routing tests and the exact locked full gate.
- Record run IDs, counts, durations, and any failures/timeouts.
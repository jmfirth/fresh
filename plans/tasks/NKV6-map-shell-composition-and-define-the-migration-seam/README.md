---
id: NKV6
title: Map shell composition and define the migration seam
status: active
priority: P0
complexity: hard
touches:
- plans/tasks/NKV6-map-shell-composition-and-define-the-migration-seam/README.md
opened: 2026-07-23
started: 2026-07-23T01:11:58.628547-04:00
active_form: Mapping the shell migration seam
---
Read-only architecture investigation for #CE7T. Trace the live top-level render/composition path, layout geometry ownership, split rendering, config flow, hit-test coupling, recompute/offscreen layout paths, and any web/scene-parity consumers. Identify the smallest durable shell boundary for a hard product fork: one desktop destination, old shell only temporary migration scaffolding, editor behavior reused. Return an evidence-backed map with file/line pointers, risks, rejected seam locations, and a recommended first keystone. Do not edit source. Record the full report in this task README and complete the task. Bail if the investigation requires running destructive or deployment workflows.
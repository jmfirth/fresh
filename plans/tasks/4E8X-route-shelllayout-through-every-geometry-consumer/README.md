---
id: 4E8X
title: Route ShellLayout through every geometry consumer
status: draft
priority: P0
complexity: hard
tracks:
- shell-foundation
blocked_by:
- 45J3
touches:
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/event_loop.rs
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/types/layout.rs
- crates/fresh-editor/src/view/ui/webui.rs
- crates/fresh-editor/src/view/ui/webui/scene.rs
- crates/fresh-editor/src/view/ui/webui/window.rs
opened: 2026-07-23
active_form: Routing shell geometry through every consumer
---
Finish the geometry unification after the keystone ShellLayout lands. Route PTY sizing, relayout paths, macro replay, web-scene export, and window consumers through the same authoritative shell geometry and remove duplicated arithmetic. Preserve behavior while proving every consumer agrees at normal, constrained, and chrome-hidden sizes. This is deliberately blocked on #45J3 so the first implementation stays reviewable.
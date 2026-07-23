---
slug: interaction-polish
title: Interaction and polish — make every state feel authored
status: active
after:
- desktop-frame
- bottom-panel
opened: 2026-07-23
type: phase
phase: P3
---
Complete the remaining authored interaction states across the integrated shell.
The frame and panel already prove mouse geometry, focus transfer, resizing, and
narrow survival; do not reopen those accepted contracts without a reproducer.

## Value order and P3 exit

1. #4659 makes the common command row, selection overlays, anchored popups,
   context menus, and core empty/loading/error states use the ratified desktop
   grammar, with discriminating keyboard/mouse and dark/light evidence.
2. #E070 independently closes the known browser terminal timing/state
   instability with repeatable semantic witnesses.

The lanes are intentionally disjoint and may run concurrently after P2. P3
exits when both pass their focused suites, shared geometry/scene/action parity,
canonical review requirements, and independent review, with no known
reproducible input trap, off-screen target, focus theft, or modal click-through
in the default desktop shell. New widget families, core Output, sidebar modes,
GUI styling, and browser pixel redesign are deferred.

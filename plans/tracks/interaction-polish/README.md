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

1. #4659 (complete) makes the common command row, selection overlays, anchored
   popups, context menus, and core empty/loading/error states use one desktop
   grammar.
2. #56C4 is the live-review-driven critical path: recompose the overlay-closed
   persistent workbench until its region ownership and silhouette are
   unmistakably desktop-class, and strengthen the rubric that previously let a
   subtle result score highly.

#E070 is cancelled because the browser UI is outside this fork's product and
cutover scope. P3 exits when #56C4 passes its target checkpoint, focused
geometry/interaction/visual suites, independent review, and Justin/root's
one-look live-build judgment, with no known reproducible input trap, off-screen
target, focus theft, or modal click-through. New widget families, core Output,
sidebar modes, GUI styling, and browser work are deferred.

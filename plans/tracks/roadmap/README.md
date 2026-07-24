---
slug: roadmap
title: Fresh Desktop Shell Roadmap — foundation to daily driver
status: active
composes:
- shell-foundation
- desktop-frame
- bottom-panel
- interaction-polish
- daily-driver-cutover
opened: 2026-07-23
type: roadmap
phase: all
---
The implementation-priority spine for the hard product/UX fork. Direct children are phases in value order; after-gates encode only known hard prerequisites. Orthogonal domain tracks such as visual-language carry taxonomy without distorting delivery order.

## Remaining delivery order

1. P2 utility arbitration (#QPSD) and the first P3 transient-surface slice
   (#4659) are complete.
2. In P3, #56C4 corrects the persistent-workbench visual NO-GO by replacing
   Fresh's independently styled widget surfaces with one restrained desktop
   editor hierarchy. The earlier geometry-first attempt is rejected; palette,
   surface continuity, state restraint, and behavioral stability are the
   current critical path.
3. In P4, qualify one pinned desktop-default candidate in #HSF1.
4. Only an explicit #HSF1 GO unlocks #3BDF legacy-gate deletion.

The browser UI is outside this fork's product and cutover scope; #E070 is
cancelled and browser parity is not a hidden roadmap lane.

This is deliberately the whole planned tail. New work enters the earliest
phase where a reproduced user journey makes it valuable; phase tracks are not
catch-all inventories for every possible polish idea.

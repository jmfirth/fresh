---
slug: daily-driver-cutover
title: Daily-driver cutover — delete the old shell and live in it
status: active
after:
- interaction-polish
opened: 2026-07-23
type: phase
phase: P4
---
Make the desktop shell the sole product, delete migration gates and legacy witnesses, preserve the upstream-tracking editor core, and dogfood until the editor is the thing Justin reaches for every day.

## Value order and P4 exit

1. #5JKR resolves terminal-aware background composition across the complete
   desktop workbench and obtains direct visual acceptance. The host terminal's
   palette must not be accidentally replaced by opaque black, while explicit
   custom and accessibility palettes remain authoritative.
2. #HSF1 pins and qualifies a desktop-default candidate through deterministic
   editing, navigation, LSP, split, terminal, utility, lifecycle,
   constrained-size, pointer, and visual journeys plus the
   Justin-ratified real-use window. It publishes reproducible evidence and an
   explicit GO/NO-GO; failures create owning-layer work and keep the gate shut.
3. #3BDF is dispatchable only after GO. It removes `editor.legacy_shell`, the
   old composition branch, rollback-only witnesses, and dishonest migration
   configuration, then replays the qualification matrix on the desktop-only
   tree.

P4 exits when one shell remains in source/schema/Settings/docs/tests; an old
config cannot resurrect it; the full source, canonical visual, geometry,
scene/action, schema, and upgrade gates pass; and Justin/root accepts
the desktop-only candidate. Cutover does not require inventing core Output,
additional sidebar modes, plugin utility persistence, GUI restyling, or browser
work unless Justin explicitly reopens that product scope.

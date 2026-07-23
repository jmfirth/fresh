---
id: E070
title: Stabilize web terminal interaction witnesses
status: pending
priority: P1
complexity: medium
tracks:
- interaction-polish
touches:
- web-ui/test/drive.mjs
- web-ui/js/80-input.js
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/app/terminal_mouse.rs
opened: 2026-07-23
started: 2026-07-23T14:46:42.306049-04:00
active_form: Stabilizing web terminal interaction witnesses
---
The full headless browser suite is not deterministic at the pre-#8YZW baseline or integrated #8YZW tree. Two repeated failures are baseline-identical: Ctrl+Space resumes terminal scrollback one frame/action late, and Alt+drag produces an empty native SVG selection. One additional Ctrl+Space drop and Ctrl-hover underline failure appeared only on the first integrated run and passed on rerun. Investigate owning timing/state boundaries rather than increasing sleeps blindly. Build isolated repeatable witnesses for terminal mode toggling, native Alt selection, and Ctrl-hover link decoration; then make the full web-ui/test/run.sh suite deterministic. Evidence: baseline 6eaeadcdd = 156 passed/2 failed; integrated 17e774c88 rerun = 160 passed/2 failed; new #8YZW bottom-panel DOM actions passed in both integrated runs.
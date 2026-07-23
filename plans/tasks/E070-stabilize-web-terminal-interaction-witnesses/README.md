---
id: E070
title: Stabilize web terminal interaction witnesses
status: cancelled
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
closed: 2026-07-23
active_form: Stabilizing web terminal interaction witnesses
closed_reason: Justin explicitly removed web UI from product and cutover scope; these browser-only terminal witness failures no longer deliver product value.
---
The full headless browser suite is not deterministic at the pre-#8YZW baseline or integrated #8YZW tree. Two repeated failures are baseline-identical: Ctrl+Space resumes terminal scrollback one frame/action late, and Alt+drag produces an empty native SVG selection. One additional Ctrl+Space drop and Ctrl-hover underline failure appeared only on the first integrated run and passed on rerun. Investigate owning timing/state boundaries rather than increasing sleeps blindly. Build isolated repeatable witnesses for terminal mode toggling, native Alt selection, and Ctrl-hover link decoration; then make the full web-ui/test/run.sh suite deterministic. Evidence: baseline 6eaeadcdd = 156 passed/2 failed; integrated 17e774c88 rerun = 160 passed/2 failed; new #8YZW bottom-panel DOM actions passed in both integrated runs.

## Acceptance and review

- First preserve an isolated failure witness for each of terminal-mode resume,
  native Alt selection, and Ctrl-hover decoration. Drive semantic state or
  protocol acknowledgement; do not add fixed sleeps, broad retries, or weaken
  the visible assertion.
- Fix the owning Rust state/event boundary or browser input/render boundary.
  The accepted bottom-panel rectangles and terminal runtime are constraints,
  not alternate implementations to bypass.
- Run each isolated witness at least 25 consecutive times and the complete
  `web-ui/test/run.sh` suite three consecutive times from a clean server start.
  Record pass counts and the before/after failure signature in this task.
- Preserve terminal-relative mouse coordinates, native selection text/SVG,
  Ctrl+Space mode/status behavior, Ctrl-hover link decoration, and the #8YZW
  panel DOM actions.
- Require one independent Terra `high` source/evidence review. Re-review only
  the correction perimeter unless production bytes move elsewhere.

Defer terminal UX, shell geometry, selection styling, and new browser features.
Bail if the observed failure is no longer baseline-identical, requires changing
the accepted terminal/panel interaction policy, or cannot be reproduced without
an external timing dependency after the isolated semantic witnesses exist.

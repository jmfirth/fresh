---
id: 99CJ
title: Finish ttt-style document and sidebar header rhythm
status: complete
priority: P0
complexity: medium
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/tests/e2e/desktop_shell.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- docs/visual-regression
- plans/STATUS.md
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/tests/e2e/file_explorer.rs
- crates/fresh-editor/tests/e2e/workspace_changes.rs
- crates/fresh-editor/src/app/types/hover.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/tests/common/snapshots
opened: 2026-08-02
started: 2026-08-02T16:13:47.712895-04:00
closed: 2026-08-02
closed_reason: Accepted TTT comparison pass integrated with source-identified 120x35, 80x24, and 60x16 visual evidence.
commits:
- cbe4e0a56
- 29200a8bd
---
Direct comparison with the original ttt reference after the desktop-shell framing cutover found one final chrome-rhythm pass. Give active document tabs real inner padding on both sides while keeping paint, scroll widths, close hit areas, and baseline joints identical. Make workspace-sidebar mode selection bright/bold rather than accent-colored. Under narrow width, preserve access to hidden Find/Changes modes through a compact overflow affordance and move the close action behind a quiet trailing menu/action treatment instead of presenting Explore + ×. Review the desktop default sidebar width so normal desktop geometry can show the full header, without forcing wide chrome at constrained sizes. Preserve the accepted continuous frame, baseline, terminal-theme bleed-through, utility behavior, and constrained-density policy. Acceptance requires fixed 120x35, 80x24, and 60x16 rendered evidence plus pointer/geometry coverage.
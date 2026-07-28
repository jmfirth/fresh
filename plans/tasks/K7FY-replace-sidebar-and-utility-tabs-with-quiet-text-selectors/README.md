---
id: K7FY
title: Replace sidebar and utility tabs with quiet text selectors
status: active
priority: P0
complexity: hard
tracks:
- interaction-polish
- desktop-frame
touches:
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/click_geometry.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/daily-driver-qualification.md
- plans/STATUS.md
opened: 2026-07-27
started: 2026-07-27T23:01:33.461337-04:00
---
Daily-driver visual review accepts the shell in broad strokes but rejects tab-shaped treatment for workspace modes and utility modes. Follow ttt grammar: Explore/Find/Changes and Output/Issues/Terminal are fixed-position text selectors, not framed tabs; active state uses restrained foreground/emphasis (bold or equivalent) and optional quiet text highlight, with no tab box or baseline opening. Preserve real document tabs as tabs. Remove the unnecessary horizontal rule above the editor/document tab band that currently connects from the sidebar across the pane; the editor right perimeter should begin at the pane/tab baseline relationship rather than outlining empty chrome above tabs. Recompute and cache exact selector/header rectangles; mouse hit testing must consume them. Preserve constrained layouts, focus/hover legibility, theme contrast, and terminal-cell portability. Produce fixed-size SVG evidence at populated 120x35, 80x24, and 60x16 plus pointer tests. Compare directly with the accepted ttt reference grammar; hierarchy and spacing over decoration.
---
id: K7FY
title: Replace sidebar and utility tabs with quiet text selectors
status: complete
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
closed: 2026-07-27
closed_reason: Fixed-position quiet selectors, corrected document-frame joints, pointer geometry, and inspected 120x35/80x24/60x16 evidence are complete.
commits:
- 08afa9ba8
- 176cf3627
- 0af515942
- 97f94ab85
tests:
- cargo fmt -- --check
- cargo check -p fresh-editor --all-targets
- cargo clippy -p fresh-editor --all-features --all-targets (blocked only by pre-existing deny-level utility_dock.rs let_underscore_must_use findings; no K7FY errors)
- workspace_find (14 passed)
- workspace_changes (8 passed)
- file_explorer (99 passed, 1 corrected stale geometry expectation, 5 ignored); corrected test rerun passed
- visual_regression (21 passed, 15 ignored)
- quiet_selectors_publish_review_pack (1 passed; ignored publisher run explicitly)
- independent correction: utility unit set (10 passed)
- independent correction: layout_geometry (69 passed)
- independent correction: visual_regression (21 passed, 15 ignored)
- independent correction: cargo fmt --all -- --check; cargo check -p fresh-editor --all-targets
---
Daily-driver visual review accepts the shell in broad strokes but rejects tab-shaped treatment for workspace modes and utility modes. Follow ttt grammar: Explore/Find/Changes and Output/Issues/Terminal are fixed-position text selectors, not framed tabs; active state uses restrained foreground/emphasis (bold or equivalent) and optional quiet text highlight, with no tab box or baseline opening. Preserve real document tabs as tabs. Remove the unnecessary horizontal rule above the editor/document tab band that currently connects from the sidebar across the pane; the editor right perimeter should begin at the pane/tab baseline relationship rather than outlining empty chrome above tabs. Recompute and cache exact selector/header rectangles; mouse hit testing must consume them. Preserve constrained layouts, focus/hover legibility, theme contrast, and terminal-cell portability. Produce fixed-size SVG evidence at populated 120x35, 80x24, and 60x16 plus pointer tests. Compare directly with the accepted ttt reference grammar; hierarchy and spacing over decoration.

## Candidate outcome and evidence (2026-07-27)

Explore, Find, and Changes now occupy fixed canonical text-selector rectangles,
as do Output, Issues, and Terminal. Selection changes typography only: the
active peer is bold, inactive peers remain quiet on the shared header surface,
and pointer hover adds a restrained underline without a background slab.
Selectors never paint top/side walls or open the normal-height baseline. At
narrow widths only complete leading selectors are published, so hidden labels
cannot leave clipped pointer targets; selection never reflows the surviving
rectangles. Paint, hover, and click all consume the same cached geometry.

Real document tabs retain their raised contours and open baseline. The body
frame now stops the sidebar top with a real corner, leaves empty editor chrome
above document tabs unoutlined, and begins the editor side rail with a real
corner at the document baseline. The compact one-row form protects exact
selector/action rectangles while filling only the surrounding outer-frame
gaps, preserving both padding and the accepted continuous silhouette.

The permanent dark review pack is under
`crates/fresh-editor/docs/visual-regression/screenshots/Quiet_Selectors_#K7FY_*`
with matching Markdown/provenance manifests and text snapshots at 120x35,
80x24, and 60x16. The manifests identify source commit
`0af51594225a24eda15268b75312cee921d1fafc` and the pinned TTT still. Direct
inspection accepts the 120x35 normal-height hierarchy, the populated compact
80x24 composition, and the 60x16 editor-first survival scene. The inspection
also caught and corrected two issues before acceptance: dangling `│` glyphs at
the sidebar-top/editor-baseline turns, and inherited compact-tab underlines on
inactive selectors. The final witnesses show real corners, quiet inactive text,
bold active text, uninterrupted normal-height baselines, and no horizontal rule
across empty editor chrome.

## Independent review correction (2026-07-28)

Independent review accepted the design and published artifacts but found two
contradictory hover assertions left behind by the earlier tab treatment. The
renderer contract is now explicit in both its unit witness and cached-geometry
integration witness: an active selector remains bold and visually unchanged
when hovered, while an inactive hovered peer adopts the restrained active
foreground plus underline. Both states retain the shared separator background,
so neither paints a hover slab. The geometry witness also proves the sampled
cell belongs only to Issues, remains clear of the action rail, and leaves the
active Output selector untouched.

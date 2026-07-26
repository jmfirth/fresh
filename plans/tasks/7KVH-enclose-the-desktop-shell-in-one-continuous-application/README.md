---
id: 7KVH
title: Enclose the desktop shell in one continuous application frame
status: complete
priority: P0
complexity: epic
tracks:
- interaction-polish
- daily-driver-cutover
touches:
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/src/app/click_geometry.rs
- crates/fresh-editor/src/app/click_handlers.rs
- crates/fresh-editor/src/view/prompt.rs
- crates/fresh-editor/src/view/ui/layout.rs
- crates/fresh-editor/src/view/ui/shell_layout.rs
- crates/fresh-editor/src/view/ui/file_explorer.rs
- crates/fresh-editor/src/view/ui/tabs.rs
- crates/fresh-editor/src/view/ui/status_bar.rs
- crates/fresh-editor/src/view/ui/split_rendering
- crates/fresh-editor/tests/e2e
- crates/fresh-editor/tests/layout_geometry.rs
- crates/fresh-editor/tests/scene_parity.rs
- crates/fresh-editor/tests/common/snapshots
- crates/fresh-editor/docs/visual-regression
- docs/desktop-shell/visual-language.md
- plans/STATUS.md
opened: 2026-07-25
started: 2026-07-25T19:08:44.417417-04:00
closed: 2026-07-25
active_form: Reviewing the continuous application-frame candidate
commits:
- 23cd8de49
- 4d3184009
- ef57fc015
- 474f05ffa
- 12c0ca0bb
- 750e76d09
tests:
- shell_layout unit tests (8 passed)
- desktop_application_frame_shares_the_adaptive_chrome_top_axis (1 passed)
- layout_geometry (63 passed)
- context_menu_paint_and_hit_clamp_to_offset_body_interior (1 passed)
- explorer_context_menu (28 passed)
- visual_regression (20 passed, 9 ignored)
- frame_junctions_encode_only_connected_directions (1 passed)
- desktop_frame_uses_actual_arms_at_split_to_utility_boundary (1 passed; left/right Explorer)
- compact_frame_explorer_top_divider_has_no_upward_arm (1 passed; left/right Explorer)
- scene_parity --features web (8 passed)
- application_frame_publish_review_pack (1 passed; ignored publisher run explicitly)
- cargo fmt -- --check
- cargo check -p fresh-editor --all-targets
- cargo clippy -p fresh-editor --all-features --all-targets (pre-existing warnings only)
---
Make the terminal viewport read as one framed desktop application. Add one
quiet square perimeter around the workspace body; join sidebar, editor,
utility-panel, and split separators into it; align the menu above and the status
footer below to its interior axes; and make ShellLayout authoritative for every
inset, junction, hit target, editor viewport, scrollbar, overlay clamp, and PTY
size. This is one structural boundary, not a return to independently boxed
widgets or the rejected rounded border assembly.

The normal-height result must visibly preserve the TTT relationship: quiet
global menu, framed body, and low-noise status footer. The footer uses open
spacing and left/right collision priority rather than a filled band or its own
box. Transient command input may replace or sit immediately above that footer
without breaking the frame silhouette. Compact and 60x16 survival retain safe
geometry and never expose stale mouse or PTY rectangles.

Publish fixed 120x35, 92x40 Mosh-like, 80x24, and 60x16 evidence with sidebar
left/right, utility open/closed, editor/sidebar/panel focus, terminal-native and
explicit opaque themes, status pressure, prompt open, and modal overlay. Direct
visual review must compare against `/Users/jfirth/Desktop/ttt.png` and reject a
result whose only visible change is more border glyphs.

## Fixed-cell target checkpoint (2026-07-25)

Pinned against `ttt.png`, the 0–24s TTT video contact sheet, and Fresh's
accepted terminal-host-blue 120x35/92x40 captures before production edits:

- At 120x35 with menu and status visible and no prompt, row 0 is the global
  menu, rows 1–33 are the square body perimeter, and row 34 is the open status
  footer. The perimeter content plane is `Rect(1, 1, 118, 32)`: its top row is
  intentionally shared with the existing selected-tab top-edge/air row, so
  the frame does not add a fourth stacked chrome row. With a one-row
  prompt, the perimeter becomes rows 1–32, prompt row 33, and status row 34;
  its content plane is `Rect(1, 1, 118, 31)`.
- At 92x40 the same relationship is menu row 0, perimeter rows 1–38, status
  row 39, with content `Rect(1, 1, 90, 37)`. At 80x24 it is menu row 0,
  perimeter rows 1–22, status row 23, with content `Rect(1, 1, 78, 21)`.
  At 60x16 it is menu row 0, perimeter rows 1–14, status row 15, with interior
  `Rect(1, 1, 58, 13)`; editor-first collapse still decides which optional
  regions inhabit that interior.
- `ShellLayout.main` is the body perimeter and `body_content` reserves its
  left/right/bottom cells while sharing the top adaptive-chrome axis.
  Explorer/workbench splitting happens only inside that plane. Status, prompt,
  and menu align to its left/right axes rather
  than spanning the terminal canvas. Zero/narrow geometry saturates safely.
- Painting uses exactly one `┌─┐ / │ │ / └─┘` boundary. The Explorer divider,
  editor split separators, and UtilityDock boundary terminate into it with
  square tees/corners where their axes meet. Existing tab baselines may replace
  perimeter cells only at deliberate joins; no nested region receives another
  full box.
- The body border consumes cells rather than overlaying content. Therefore
  split content, scrollbars, Explorer rows/actions/resize, overlay clamps,
  terminal mouse projection, and PTY rows/columns all derive from the inset
  workbench/explorer rectangles. The status remains unboxed and keeps its
  current left/right collision priority.

Reference observations: the TTT still places its menu wholly above the frame,
keeps the status wholly below it, and joins the sidebar/editor divider into the
frame at square top/bottom tees. Video samples at 2s (editing), 6s
(multicursor), 10s (Changes/diff), 14s (panel), 18s (terminal), and 22s
(modal/theme) retain that outer relationship while internal surfaces change.

## Candidate outcome and evidence (2026-07-25)

The candidate implements the checkpoint without adding a shell mode or a
second layout authority. `ShellLayout.body_content` is the shared inset for the
Explorer/workbench split and for native overlay clamps. The frame painter adds
one square side/bottom perimeter, joins the Explorer divider and split/panel
axes into it, and shares the first adaptive-chrome row as the top axis. The menu
and open status footer align to the same interior x-axis. Context-menu paint,
hover, click, and right-click placement all consume the cached body rectangle.

The permanent review pack contains 14 SVGs across 10 flows under
`crates/fresh-editor/docs/visual-regression/screenshots/Application_Frame_#7KVH_*`,
with matching Markdown transcripts and provenance manifests under
`crates/fresh-editor/docs/visual-regression/tests/` and text snapshots under
`crates/fresh-editor/tests/common/snapshots/`. It covers 120x35, 92x40,
80x24, and 60x16; Explorer left/right; UtilityDock open/closed and editor/panel
focus; prompt and modal states; terminal-host-blue and opaque dark/light/high
contrast themes; and pressured status content. The manifests identify source
commit `12c0ca0bb75357c425c9d56b47b468dc32156c0b` and the pinned TTT still/video
samples.

Direct inspection against the TTT references accepts the expanded composition:
the global menu remains above one quiet body, the unboxed footer remains below,
and internal axes read as subdivisions rather than independently boxed widgets.
Compact scenes intentionally express the shared top perimeter through its
corners, joins, and the accepted spaced/underlined one-row chrome instead of
filling every blank header cell with `─`; filling those cells was rejected
because it fused labels such as `File Explorer` and overwrote local tab styles.

The Comprehensive UI A/B baseline deltas are classified as intentional frame
geometry. Both add the side/bottom rails and inset the usable viewport; A joins
the Explorer axis into the perimeter, while B joins the split separator and
keeps the command palette centered and clamped within the body. The small A
status-tail text change is the expected two-column viewport-pressure result.
No unrelated content, theme, or interaction-state delta was observed.

The implementation and deterministic evidence gates are green. The task stays
active for independent/root review and Justin's live terminal judgment; those
Tier-C judgments are not claimed by the producing agent.

### Junction-review correction

Independent review of `18108d7ed` found two exact cell defects: an editor
vertical split ended into the UtilityDock boundary as plain `─`, and the compact
Explorer divider used `┼` on the top perimeter despite having no upward arm.
Commit `12c0ca0bb` replaces endpoint-specific substitutions with a deterministic
connection map. Perimeter, Explorer, adaptive-chrome baseline, and split spans
contribute their actual up/right/down/left arms; only cells with three or four
arms are repainted with the corresponding tee or cross.

Raw-cell witnesses cover the 120x35 vertical-split/UtilityDock `┴` and compact
Explorer-top `┬` in both left- and right-sidebar arrangements. The existing
panel-boundary witness now requires `┴` only where a vertical split terminates
and `─` elsewhere. Regenerated canonical evidence changes only Comprehensive UI
A's erroneous `┼` to `┬`. Regenerated #7KVH evidence also exposes and accepts
the resulting real connections: expanded header baselines meet side rails as
`├`/`┤`, crossings use `┼`, and UtilityDock terminations use `┴`. The 120x35
UtilityDock, compact 80x24, and mirrored 92x40 right-sidebar SVGs were directly
inspected rather than accepted from snapshot output alone.

### Live acceptance

Justin accepted the rebuilt root candidate in the real terminal on 2026-07-25:
“this was what I had in mind.” The first live capture exposed one final styling
defect: quiet `─` cells inserted into the shared top axis inherited the
terminal's bright default foreground. Commit `750e76d09` assigns those cells
the same `split_separator_fg` structural style as the perimeter and adds an
exact color witness. The corrected binary passed the targeted visual test and
Justin's second live review. #7KVH is therefore complete; subsequent sidebar
and utility modes must preserve this accepted frame grammar.

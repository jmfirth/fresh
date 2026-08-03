---
id: FRJ1
title: Make editor tab activation settle in one frame
status: complete
priority: P0
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/app/buffer_close.rs
- crates/fresh-editor/src/app/mouse_input.rs
- crates/fresh-editor/src/app/view_actions.rs
- plans/STATUS.md
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/tests/semantic/migrated_animation.rs
- crates/fresh-editor/src/app/active_focus.rs
opened: 2026-08-02
started: 2026-08-02T19:38:20.073742-04:00
closed: 2026-08-02
closed_reason: Mosh dogfood confirmed tab switching is now immediate after removing decorative animation and geometry-neutral global relayout.
commits:
- 6fb0429e7
---
Real Mosh dogfood observes a 1-2 second visible delay when changing editor tabs. The current keyboard and pointer paths start a 260ms full-pane SlideIn before activation; frame streaming amplifies that decorative transition remotely. Remove tab-switch animation from the product interaction, preserve instantaneous buffer/group activation and all tab hit/focus/terminal/plugin semantics, and add rendered evidence that one input followed by one render shows the selected tab/content with no tab animation started. If synchronous activation remains measurably slow after this correction, record and split the owning follow-up rather than conflating it with transport-amplified motion.

## Completion

Removed the 260ms full-pane SlideIn from keyboard and pointer tab activation. One-render semantic coverage proves next/previous, rapid switching, and group-to-file activation show target content without incrementing the animation counter. Validation: cargo fmt -- --check; cargo check -p fresh-editor --all-targets; cargo test -p fresh-editor --test semantic_tests semantic::migrated_animation -- --nocapture --test-threads=1 (7 passed); cargo build -p fresh-editor --bin fresh.

## Dogfood reopening

Real Mosh retest improved but retained a 500ms+ pause. The live fresh-78411.log shows a tab activation entering Editor::relayout and applying layout/tab visibility to BufferId(2)..BufferId(178) across every restored window, consuming roughly 200ms before a 9-23ms render. Remove geometry-neutral tab activation from the global relayout funnel; keep relayout only for actual split/terminal geometry transitions. Revalidate plugin activation state and file/terminal tab behavior.
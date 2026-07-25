---
id: STGF
title: Reconcile stale quit-save and palette interaction witnesses
status: active
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/buffer_lifecycle.rs
- crates/fresh-editor/tests/e2e/command_palette.rs
- docs/desktop-shell/daily-driver-qualification.md
opened: 2026-07-25
started: 2026-07-25T04:33:53.984515-04:00
---
TN80 bounded replay found seven fast rendered-contract failures after the coordinate and OSC repair. They are not hangs and the expected content is no longer the current interaction result.

Exact failures:

- buffer_lifecycle::test_quit_save_chain_cancel_aborts_quit
- buffer_lifecycle::test_quit_save_chains_save_as_for_multiple_unnamed_buffers
- buffer_lifecycle::test_quit_save_chains_save_as_for_unnamed_buffer
- command_palette::test_command_palette_keyboard_nav_inside_viewport_does_not_scroll
- command_palette::test_command_palette_tab_completion
- command_palette::test_command_palette_tab_on_disabled
- command_palette::test_command_palette_tab_skip_disabled

Observed mismatch: the three quit-save witnesses send s then Enter through the quit confirmation and expect a rendered Save as prompt, but the current route returns to the editor with the dirty unnamed tab and no Save as row. The three Tab-completion witnesses expect Tab to replace lowercase input with the selected command label, while the current desktop overlay leaves the query unchanged. The navigation witness assumes a fixed ten-row suggestion viewport, while the current centered card still renders Add Cursor Above after the tenth Down. Determine the intended current contracts before changing assertions; do not restore fossil behavior merely to green the suite.

Acceptance:

- Each quit-save journey drives the current real confirmation/save route and proves through rendered prompts/tabs plus saved files or retained dirty state that save, chaining, and cancellation cannot lose unnamed content.
- Palette Tab witnesses prove the intended overlay focus/completion behavior for enabled and disabled suggestions through rendered input, focus, and suggestion state.
- Palette navigation derives its boundary from the rendered palette viewport or otherwise proves scrolling exactly when selection leaves the painted list; no fixed old row count.
- Preserve semantic waits and rendered-output assertions, add no sleeps or model-state inspection, and change no production behavior without an explicit product decision.
- Replay all seven under nextest -j=4 and the full locked all-features/all-targets gate; update the HSF1 qualification ledger with results.
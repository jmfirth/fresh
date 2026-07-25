---
id: STGF
title: Reconcile stale quit-save and palette interaction witnesses
status: active
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
blocked_by:
- A0R2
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

## 2026-07-25 bail finding

Public-action reproduction on base `a29b744514c02e9d19c2acd09ac9454baef888ec`
confirmed an owning-layer defect, not a stale quit witness. With
`editor.hot_exit=false`, a dirty unnamed buffer renders the quit confirmation;
`Ctrl+Q`, `s`, `Enter` consumes it, leaves `should_quit=false`, and visibly
retains the dirty tab/content, but paints no Save As surface. There is therefore
no supported continuation for the requested save-and-quit chain.

Source tracing found that ordinary `Action::Save` / `Action::SaveAs` initialize
`FileOpenState` after creating `PromptType::SaveFileAs`, while
`start_next_quit_save_as` creates the prompt without that required state. The
desktop renderer returns early for Save As when `file_open_state` is absent.
The existing three failing tests remain unchanged as public reproducers.

Per the task's data-loss bail rule, no test contract or production source was
changed, palette reconciliation and the full validation matrix were not run,
and #STGF is blocked by P0 owning-layer defect #9XG2.

## 2026-07-25 palette-resume bail finding

Integrated #9XG2 is green: locked nextest replayed the three quit-save public
journeys 3/3 in 0.548s. The four palette tests reproduced 0/4 in 0.138s.

The three Tab failures expose a second production regression. The accepted
Quick Open contract in `docs/features/command-palette.md` says Tab accepts the
top suggestion, and `Prompt::overlay` is documented as presentation-only.
Commit `b9de176a53` added the current `if self.overlay` no-op specifically to
protect Live Grep from copying opaque Finder result ids into its query. Desktop
Quick Open later adopted `overlay=true` for presentation and accidentally
inherited that Live-Grep-only behavior. Public rendering confirms enabled
selected `Open File`, `Save File`, and `Undo` results remain selected while Tab
leaves their lowercase queries unchanged.

Per the correctness-defect bail rule, no palette witness or production source
was changed, the viewport witness was not reconciled, and the remaining
validation matrix/full gate were not run. P0 #A0R2 owns restoring enabled
Quick Open Tab acceptance, honest disabled rejection/skip, and Live Grep query
protection; #STGF is blocked pending that correction.

---
id: 9XG2
title: Restore desktop Save As initialization in quit-save chaining
status: complete
priority: P0
complexity: easy
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/src/app/file_operations.rs
- crates/fresh-editor/src/app/prompt_lifecycle.rs
- crates/fresh-editor/tests/e2e/buffer_lifecycle.rs
- crates/fresh-editor/src/app/input.rs
- crates/fresh-editor/src/app/prompt_actions.rs
- docs/desktop-shell/daily-driver-qualification.md
opened: 2026-07-25
started: 2026-07-25T04:41:27.141834-04:00
closed: 2026-07-25
---
STGF public-action reproduction at base a29b744514c02e9d19c2acd09ac9454baef888ec found an owning-layer data-safety defect. With editor.hot_exit=false, create a dirty unnamed buffer, press Ctrl+Q, type s, then Enter. The rendered quit confirmation is consumed; should_quit remains false and the dirty tab/content remain visible, but no Save As surface is painted, so there is no supported continuation for the requested save-and-quit chain. The existing failing witnesses test_quit_save_chains_save_as_for_unnamed_buffer, test_quit_save_chains_save_as_for_multiple_unnamed_buffers, and test_quit_save_chain_cancel_aborts_quit preserve the reproducer. Source trace: ordinary Action::Save and Action::SaveAs start PromptType::SaveFileAs and then call init_file_open_state. start_next_quit_save_as in app/file_operations.rs starts the same prompt without init_file_open_state. The desktop renderer in app/render.rs returns from the OpenFile/SwitchProject/SaveFileAs branch when file_open_state is None, leaving the prompt invisible and its file-browser input route inactive. Fix the owning prompt/file-open lifecycle so every desktop Save As entry point initializes one coherent FileOpenState, without duplicating rendering or weakening the save/cancel chain. Acceptance: all three existing quit-save witnesses drive public keys and prove visible Save As, exact distinct file contents, final quit only after all writes, and Escape cancellation retaining dirty content; ordinary Save and Save As remain covered; no sleeps or model-state-only claims; run the focused tests, full buffer_lifecycle module, three daily_driver journeys, fmt, and relevant locked gate. Do not discard unnamed content or silently fall back to quit.

## 2026-07-25 completion evidence

Cause confirmed at the owning boundary: `PromptType::SaveFileAs` is only an
active desktop file browser when `FileOpenState` also exists. Rendering and
file-browser input both gate on that state. Ordinary Save and explicit Save As
initialized it manually, while quit-save chaining did not; inspection also
found the same half-initialized risk in unnamed save-and-close.

The correction adds one `start_save_as_prompt` lifecycle entry point that
creates the localized prompt with initial text and immediately initializes the
browser through Fresh's existing `FileSystem`-backed state. Ordinary unnamed
Save, explicit Save As, unnamed save-and-close, and quit-save chaining now all
use it. No renderer or input route was duplicated. `cancel_prompt` remains the
single lifecycle cleanup authority for `file_open_state`, browser geometry,
and the pending quit queue, so Escape cannot leak state or resume a cancelled
quit.

Discriminating evidence on base `d281b8a2a8ace9bf5750a6d7e64963bb3763ab67`:

- Before the fix, locked nextest `test(/quit_save_chain/)` reproduced all three
  failures: 0 passed, 3 failed.
- After the fix, the same three public-key journeys pass (3/3), including
  visible Save As, distinct exact file contents, final quit only after writes,
  and Escape retaining dirty content.
- Ordinary unnamed Save, explicit Save As, and prompt cancellation owners pass
  (3/3).
- The full `buffer_lifecycle` module passes (25/25).
- All three `daily_driver` journeys pass (3/3).
- `cargo check --all-targets` passes.
- `cargo clippy --all-features --all-targets` passes with pre-existing warnings.
- `cargo fmt --all -- --check` and `planner check` pass.
- The full 8,500-test all-features/all-targets suite is intentionally deferred;
  #STGF still owns four known palette failures and its combined replay follows
  this unblock.

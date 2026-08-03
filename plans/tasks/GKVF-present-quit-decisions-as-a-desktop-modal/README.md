---
id: GKVF
title: Present quit decisions as a desktop modal
status: complete
priority: P0
tracks:
- interaction-polish
touches:
- crates/fresh-editor/src/app/lifecycle.rs
- crates/fresh-editor/src/app/popup_actions.rs
- crates/fresh-editor/src/app/input_dispatch.rs
- crates/fresh-editor/src/view/popup.rs
- crates/fresh-editor/tests/e2e/buffer_lifecycle.rs
- crates/fresh-editor/tests/e2e/issue_2030_quit_confirm_and_disable.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- plans/STATUS.md
- crates/fresh-editor/src/app/popup_dialogs.rs
- crates/fresh-editor/src/app/input.rs
opened: 2026-08-02
started: 2026-08-02T19:50:00.574939-04:00
closed: 2026-08-02
closed_reason: Desktop quit decisions use one centered modal while preserving shared save/discard/recovery semantics and the temporary legacy witness.
commits:
- 68059c886
---
Desktop-shell dogfood exposes the legacy bottom command-row prompt when Quit needs confirmation or modified-buffer decisions. Replace clean-session and modified-buffer quit prompts with one centered, focused, modal popup that offers the same semantic outcomes: save and quit, discard and quit, hot-exit recoverable quit when enabled, and cancel; clean confirm_quit offers quit/cancel. Preserve localized labels/keys where applicable, unnamed-buffer Save As chaining, recovery semantics, keybinding disable behavior, modal precedence, keyboard navigation/Enter/Escape, and pointer behavior. Acceptance requires rendered E2E flows proving the command row stays closed and the centered popup executes each owning quit path.

## Completion

Desktop quit now opens one focused global PopupResolver::QuitDecision modal while legacy_shell retains its command-row witness. Save, discard, recoverable hot exit, cancel, clean quit, unnamed Save As chaining, localized mnemonics, arrows/Enter/Escape, Explorer-focus capture, and pointer rows reuse centralized quit semantics. Validation: cargo fmt -- --check; cargo check -p fresh-editor --all-targets; focused buffer_lifecycle quit suite (11 passed before the added legacy witness, with the legacy witness then passing 1/1); issue_2030 confirm_quit suite (2 passed); cargo build -p fresh-editor --bin fresh.
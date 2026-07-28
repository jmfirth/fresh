---
id: FB2E
title: Make configured macOS command-key bindings reach the TUI
status: complete
priority: P0
complexity: medium
tracks:
- daily-driver-cutover
- interaction-polish
touches:
- crates/fresh-input-parser/src/lib.rs
- crates/fresh-input-parser/src/tests.rs
- crates/fresh-editor/src/input/keybindings.rs
- crates/fresh-editor/tests/e2e/mod.rs
- crates/fresh-editor/tests/e2e/command_key_shortcuts.rs
- docs/configuration/keyboard.md
opened: 2026-07-27
started: 2026-07-27T23:15:16.176531-04:00
closed: 2026-07-27
closed_reason: Preserved Kitty/CSI-u Super/Hyper/Meta without conflating xterm Meta; parser, resolver, and editor E2E coverage pass.
commits:
- 592b8f52a
- b606813c5
tests:
- cargo test -p fresh-input-parser (63 passed)
- macos_gui_resolves_command_copy_paste_and_inherited_ctrl_fallbacks (1 passed)
- macos_gui_command_copy_and_paste_reach_editor_actions (1 passed)
- cargo fmt --all -- --check
- cargo check -p fresh-input-parser --all-targets
- cargo check -p fresh-editor --all-targets
---
Daily-driver report: Settings shows active_keybinding_map macos-gui (user), Ctrl-C/V inherited fallbacks work, but Cmd-C/V do nothing; user reports vanilla Fresh respects the bindings. Diagnose from raw terminal/GUI key ingress through fresh-input-parser/crossterm KeyEvent normalization, resolver context, and clipboard action. Do not assume terminal limitation without same-environment comparison. Current evidence: macos-gui correctly binds Super+C/V and inherits macos/default; custom terminal input parser modifier decoding appears to construct only Shift/Alt/Ctrl and may discard kitty/xterm Super bits. Establish whether the failing environment is iPhone/Mosh, local TUI, GUI, or more than one; capture deterministic encoded-key fixtures where possible. Fix the owning layer so a selected keymap is behaviorally honest, preserving terminal capability boundaries and avoiding silent Cmd-to-Ctrl remaps. Add parser/resolver/end-to-end regression tests and clear capability guidance. Acceptance: supported Super events resolve to Copy/Paste under macos-gui, fallback profiles remain unchanged, unsupported terminal paths explain rather than falsely imply support.

## 2026-07-27 implementation outcome

The loss was in Fresh's Unix/session-server raw input parser. Kitty/CSI-u
Command+C (`CSI 99;9u`) reached the shared keyboard modifier decoder, but that
decoder retained only Shift, Alt, and Control and silently discarded the
protocol's Super, Hyper, and Meta bits. The TTY relay, key translator,
`macos-gui` keymap, resolver normalization, and action dispatch already preserve
and understand crossterm's `SUPER` modifier. SGR mouse modifiers use their own
decoder and were intentionally left unchanged.

Protocol-specific decoders now preserve all six supported Kitty/CSI-u
modifiers while retaining xterm's distinct Shift/Alt/Control/Meta table for
modifyOtherKeys and ambiguous legacy CSI forms. Kitty's lock-state bits are
ignored without dropping supported modifiers, and the full valid modifier
parameter range through 256 is accepted. Parser fixtures cover Command+C/V,
all-modifier and lock-bit combinations, xterm Meta, and legacy arrow, editing,
and function-key paths.
Resolver coverage proves `macos-gui` maps Super+C/V to Copy/Paste, keeps the
inherited Ctrl+C/V fallbacks, and maps Super+V to TerminalPaste. A host-isolated
editor E2E journey selects, copies, and pastes through actual `SUPER` events.

The keyboard guide now uses the real `active_keybinding_map` setting and makes
the capability boundary explicit: local terminals, mobile clients, tmux, SSH,
and Mosh must deliver a Super-bearing enhanced-keyboard sequence. Fresh does not
guess Command from Ctrl or an unmodified character; Debug Keyboard Events is
the deterministic way to distinguish a Fresh failure from a captured or
transport-dropped chord.

## 2026-07-27 protocol-table correction

Independent review caught two protocol-boundary errors in the first source
commit: xterm modifier parameter 9 means Meta rather than Kitty's Super, and a
`u8` parse rejected Kitty's valid maximum parameter 256. Commit `b606813c5`
separates the decoders, parses Kitty modifiers as `u16`, masks unsupported Caps
Lock and Num Lock bits, and documents why unnegotiated legacy CSI retains the
conservative xterm interpretation. The focused parser, resolver, E2E, format,
and check gates above were rerun after this correction.

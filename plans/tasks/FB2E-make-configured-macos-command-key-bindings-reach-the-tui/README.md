---
id: FB2E
title: Make configured macOS command-key bindings reach the TUI
status: pending
priority: P0
complexity: medium
tracks:
- daily-driver-cutover
- interaction-polish
touches:
- crates/fresh-input-parser/src/lib.rs
- crates/fresh-input-parser/src/tests.rs
- crates/fresh-editor/src/services/tty_input.rs
- crates/fresh-editor/src/input/keybindings.rs
- crates/fresh-editor/keymaps/macos-gui.json
- crates/fresh-editor/tests/e2e
- docs/configuration/keyboard.md
- docs/desktop-shell/daily-driver-qualification.md
- plans/STATUS.md
opened: 2026-07-27
---
Daily-driver report: Settings shows active_keybinding_map macos-gui (user), Ctrl-C/V inherited fallbacks work, but Cmd-C/V do nothing; user reports vanilla Fresh respects the bindings. Diagnose from raw terminal/GUI key ingress through fresh-input-parser/crossterm KeyEvent normalization, resolver context, and clipboard action. Do not assume terminal limitation without same-environment comparison. Current evidence: macos-gui correctly binds Super+C/V and inherits macos/default; custom terminal input parser modifier decoding appears to construct only Shift/Alt/Ctrl and may discard kitty/xterm Super bits. Establish whether the failing environment is iPhone/Mosh, local TUI, GUI, or more than one; capture deterministic encoded-key fixtures where possible. Fix the owning layer so a selected keymap is behaviorally honest, preserving terminal capability boundaries and avoiding silent Cmd-to-Ctrl remaps. Add parser/resolver/end-to-end regression tests and clear capability guidance. Acceptance: supported Super events resolve to Copy/Paste under macos-gui, fallback profiles remain unchanged, unsupported terminal paths explain rather than falsely imply support.
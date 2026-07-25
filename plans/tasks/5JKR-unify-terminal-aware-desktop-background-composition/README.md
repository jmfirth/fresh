---
id: 5JKR
title: Unify terminal-aware desktop background composition
status: active
priority: P0
complexity: hard
tracks:
- visual-language
- daily-driver-cutover
touches:
- crates/fresh-editor/src/config.rs
- crates/fresh-editor/src/partial_config.rs
- crates/fresh-editor/src/view/theme/**
- crates/fresh-editor/src/view/ui/**
- crates/fresh-editor/src/app/render.rs
- crates/fresh-editor/tests/e2e/**
- crates/fresh-editor/tests/common/**
- crates/fresh-editor/docs/visual-regression/**
- docs/desktop-shell/visual-language.md
- docs/desktop-shell/daily-driver-qualification.md
- docs/configuration/index.md
opened: 2026-07-25
started: 2026-07-25T12:33:19.820902-04:00
---
The accepted desktop shell still does not compose honestly with the host terminal palette. In normal use, editor and utility content can paint an opaque black background even when the terminal's configured background or transparency should remain visible, breaking the intended continuous workbench look. Fresh already exposes editor.use_terminal_bg, a terminal-inheriting built-in theme, theme.editor_bg, and theme.terminal_bg, but those controls and surface-specific render paths do not yet form one deliberate product contract.\n\nTrace background resolution through the desktop shell, editor buffers/gutters/after-EOF, Explorer/tree empty space, tab/header bands, UtilityDock and embedded terminals, status/prompt rows, overlays, selections, syntax spans, and clearing/fill operations. Define the intended interaction among the host terminal default, bundled dark/light/high-contrast themes, the terminal theme, custom themes, and use_terminal_bg. Preserve readable hierarchy: inheriting the host background must not erase restrained chrome separation, focus, selection, diagnostics, or accessibility contrast.\n\nAcceptance:\n- Publish a concise background-composition policy in the visual language docs, including which surfaces inherit, which intentionally tint, and what the existing theme/config controls mean. Avoid overlapping or contradictory switches.\n- Make the default desktop experience avoid an unwanted full-black content slab when the host terminal background is different, while keeping explicit opaque custom-theme backgrounds honored.\n- Editor, after-EOF, Explorer, UtilityDock/embedded terminal, tabs, prompt/status, and overlay behavior must be internally consistent at 120x35, 80x24, and 60x16.\n- Add fixed rendered witnesses for terminal-default inheritance and explicit opaque dark/light/high-contrast/custom palettes. Exercise at least one non-black host background and ensure selections/focus remain legible.\n- Rendering and clearing paths must not leave black seams or stale cells during resize, panel/sidebar collapse, overlay dismissal, or theme reload.\n- Inspect SVG/screenshot artifacts directly and obtain Justin's visual acceptance before qualification GO. TUI only; web-ui is outside scope.\n- Run focused theme/render/geometry tests, cargo fmt/check/clippy, and the exact locked all-features/all-targets gate before completion.\n\nBail rather than silently changing semantics if terminal transparency cannot be represented consistently by Ratatui/Color::Reset or if a custom theme's explicit background cannot be distinguished from a defaulted value; record the product choice needed.
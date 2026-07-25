---
id: 5JKR
title: Unify terminal-aware desktop background composition
status: complete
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
- crates/fresh-editor/src/app/editor_init.rs
- crates/fresh-editor/src/app/terminal.rs
- crates/fresh-editor/src/config_io.rs
- crates/fresh-editor/src/view/settings/**
- crates/fresh-editor/plugins/config-schema.json
- docs/internal/config-themes-settings.md
opened: 2026-07-25
started: 2026-07-25T12:33:19.820902-04:00
closed: 2026-07-25
proof_commit: d8d182868
source_commits:
- bdc70d8701790cdf8c83773207ee3479a7e2bfc6
- 40350e08c6e917ba545bf43389df44aeada8f7ed
- b7ad75854088738bfcbcd79bb9a85f93273cae88
- 7f75773c00a51937f881401e07cbc78cf714f1fe
- 18f22a64e
- 72966f626
- e7585799f
validation:
- cargo fmt -- --check
- cargo check --all-targets
- cargo clippy --all-features --all-targets
- 49 theme unit tests
- 51 config resolver tests (1 ignored)
- 22 theme E2E tests
- 63 layout-geometry tests
- 6 Explorer renderer unit tests
- palette-independent focus test including terminal theme
- 17 non-ignored visual-regression tests (publisher tests ignored)
- desktop_content_backgrounds_follow_one_resolved_policy
- generated config/theme/package schemas
- cargo nextest run --locked --all-features --all-targets (8524 passed, 165 skipped; run 56273503-f83b-4f89-bdbb-896b8428b436)
- cargo build -p fresh-editor --bin fresh
---
The accepted desktop shell still does not compose honestly with the host terminal palette. In normal use, editor and utility content can paint an opaque black background even when the terminal's configured background or transparency should remain visible, breaking the intended continuous workbench look. Fresh already exposes editor.use_terminal_bg, a terminal-inheriting built-in theme, theme.editor_bg, and theme.terminal_bg, but those controls and surface-specific render paths do not yet form one deliberate product contract.\n\nTrace background resolution through the desktop shell, editor buffers/gutters/after-EOF, Explorer/tree empty space, tab/header bands, UtilityDock and embedded terminals, status/prompt rows, overlays, selections, syntax spans, and clearing/fill operations. Define the intended interaction among the host terminal default, bundled dark/light/high-contrast themes, the terminal theme, custom themes, and use_terminal_bg. Preserve readable hierarchy: inheriting the host background must not erase restrained chrome separation, focus, selection, diagnostics, or accessibility contrast.\n\nAcceptance:\n- Publish a concise background-composition policy in the visual language docs, including which surfaces inherit, which intentionally tint, and what the existing theme/config controls mean. Avoid overlapping or contradictory switches.\n- Make the default desktop experience avoid an unwanted full-black content slab when the host terminal background is different, while keeping explicit opaque custom-theme backgrounds honored.\n- Editor, after-EOF, Explorer, UtilityDock/embedded terminal, tabs, prompt/status, and overlay behavior must be internally consistent at 120x35, 80x24, and 60x16.\n- Add fixed rendered witnesses for terminal-default inheritance and explicit opaque dark/light/high-contrast/custom palettes. Exercise at least one non-black host background and ensure selections/focus remain legible.\n- Rendering and clearing paths must not leave black seams or stale cells during resize, panel/sidebar collapse, overlay dismissal, or theme reload.\n- Inspect SVG/screenshot artifacts directly and obtain Justin's visual acceptance before qualification GO. TUI only; web-ui is outside scope.\n- Run focused theme/render/geometry tests, cargo fmt/check/clippy, and the exact locked all-features/all-targets gate before completion.\n\nBail rather than silently changing semantics if terminal transparency cannot be represented consistently by Ratatui/Color::Reset or if a custom theme's explicit background cannot be distinguished from a defaulted value; record the product choice needed.


## 2026-07-25 implementation handoff

The state is representable without a new switch. The selected theme is authoritative; the factory theme is now the existing terminal-native theme. `editor.use_terminal_bg = true` is an explicit content-only override. One theme-layer resolver supplies editor/gutter/post-EOF/compose, Explorer, and live PTY painters while leaving tab/header, status/prompt, overlay, selection, current-line, diagnostic, and search colors theme-owned.

The corrected 16-SVG review pack projects `Color::Reset` onto non-black `#182a3d` at 120x35, 80x24, and 60x16. It includes focused/blurred Explorer selection, UtilityDock PTY, survival, overlay-open/dismissed, theme-reload, and resize-restored frames plus opaque dark/light/high-contrast scenes. A paired rendered custom RGB witness proves explicit `#07111b` content remains intact unless the override is enabled. Exact cell-by-cell transition and bottom-perimeter assertions replace the earlier dominant-color thresholds. Direct inspection is recorded in `crates/fresh-editor/docs/visual-regression/TERMINAL_BACKGROUND_5JKR_REVIEW.md`.

The independent review's four findings are corrected at `b7ad75854`: Explorer selection consumes the terminal theme's reversed modifier in focused and blurred states; reload/dismiss/resize checks use authoritative rectangles and exact perimeters; the custom theme is rendered both opaque and overridden; and the default resolver path returns a borrowed `Theme` through `Cow` rather than cloning per frame.

Final proof hardening at `7f75773c0` removes palette-wide normalization entirely. Each reload, dismiss, resize-restoration, opaque override, and custom-theme result is compared cell-for-cell against an independently rendered fresh oracle after both are focused onto the same deterministic regular editor leaf. Raw rectangles and background values must match exactly; there are no semantic-color or coordinate exemptions. The 16 rendered SVG/snapshot bytes remain unchanged, and only the seven manifest provenance hashes were regenerated.

Source and bounded gates pass. Per dispatch, the exact locked all-features/all-targets gate is deferred to root after integration and visual acceptance. Justin’s live visual acceptance is still required before this task and #HSF1 can close; there is no unresolved Tier-C product choice in the implementation.

## 2026-07-25 live-review refinement

Justin ratified a three-row normal-height grammar after reviewing the live terminal build: a quiet top edge, a padded label row with vertical sides, and a true baseline whose `┘ ... └` opening connects the active label to content. Commit `18f22a64e` first applied that form at 30+ workbench rows. The subsequent live decision removed the intermediate two-row grammar: named session policy now defaults to `Auto`, which chooses the three-row form at 30+ usable rows and the honest one-row compact form below it. `Toggle Compact Chrome` switches `Auto` to forced `Compact` at any size and back, with no default shortcut and no persisted setting. Compact tabs use spaced labels, active emphasis/actions, and a quiet shared underline without half-height side glyphs or a fake framed joint. Shell layout publishes the resolved height to Explorer, document/UtilityDock paint and hit geometry, content layout, and PTY sizing.

The fixed 92x40 Mosh-like witness covers left and right Explorer placement through the production side-toggle action, one document region, the live UtilityDock, exact `┘ ... └` openings, horizontal continuation outside each active tab, and pointer clicks through the published document/panel tab geometry. The refreshed evidence pack now contains 19 directly inspected SVGs across eight manifest-backed flows. Normal, constrained, survival, theme reload, overlay dismissal, resize restoration, terminal-default, opaque bundled-theme, and explicit custom-theme compositions all remain visually coherent. Final product acceptance still requires Justin's live-build judgment.

The exact locked all-features/all-targets gate is green at `e7585799f`: 8,524 tests passed and 165 were skipped in nextest run `56273503-f83b-4f89-bdbb-896b8428b436`. Compatibility tests that previously assumed a fixed tab row now consume published geometry; fixed-capacity bottom-panel witnesses enter Compact through the user-facing palette action. The rebuilt `target/debug/fresh` is ready for the remaining live visual judgment.

## 2026-07-25 live acceptance

Justin reviewed the integrated root binary in the real constrained iPhone/Mosh
environment with the terminal-native factory theme, left Explorer, active
document, and open UtilityDock. He accepted the result as **“Gorgeous!”** The
frame visibly preserves the host background as one continuous content plane,
the File Explorer title owns its aligned header row, and document/terminal tabs
open into content through the ratified padded three-row `┘ … └` baseline. This
direct judgment satisfies the final visual acceptance gate. The exact locked
gate remains 8,524 passed with 165 skipped; #5JKR is complete.

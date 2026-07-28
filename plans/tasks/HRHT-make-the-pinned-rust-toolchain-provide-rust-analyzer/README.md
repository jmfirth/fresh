---
id: HRHT
title: Make the pinned Rust toolchain provide rust-analyzer
status: complete
priority: P1
complexity: easy
tracks:
- daily-driver-cutover
touches:
- rust-toolchain.toml
- docs/features/lsp.md
opened: 2026-07-27
started: 2026-07-27T23:02:15.726708-04:00
closed: 2026-07-27
closed_reason: Pinned rust-analyzer is now provisioned with Rust 1.95, documented for rustup, package-manager, remote/container, and custom-command use, and verified through an isolated Fresh Rust session that rendered LSP (on) while running the pinned analyzer.
commits:
- b2f8ea6fe
source_commit: b2f8ea6fe08aa431ea7958547202ac7eb94a2669
tests:
- cargo fmt -- --check
- cargo metadata --locked --no-deps --format-version 1
- rustup component availability and installed-component checks for 1.95-aarch64-apple-darwin
- isolated 120x35 Fresh Rust journey reached rendered LSP (on) with pinned rust-analyzer child
---
On macOS arm64 the repo-pinned official 1.95 toolchain exposes the rust-analyzer rustup proxy but does not install the component, producing Unknown binary rust-analyzer in official toolchain 1.95-aarch64-apple-darwin when Fresh starts Rust LSP. The immediate local repair is rustup component add rust-analyzer --toolchain 1.95-aarch64-apple-darwin. Make fresh toolchain provisioning honest and reproducible, likely by declaring rust-analyzer in rust-toolchain.toml, and document verification/fallback for package-manager or custom command paths without hard-coding a host path. Validate the pinned component and Fresh LSP launch/status path. Do not broaden into LSP architecture changes.

## Outcome

- `rust-toolchain.toml` now requests `rust-analyzer` alongside `rustfmt` and
  `clippy`, so rustup provisions the analyzer matching the repository's pinned
  compiler instead of leaving an unusable proxy.
- The LSP guide now documents checkout-local verification and repair, plus
  package-manager `PATH`, remote/container authority, custom executable, and
  status-popup guidance without embedding a real host path.
- Shared qualification and project-status documents were deliberately left
  untouched; this bounded provisioning repair does not change their product
  narrative.

## Evidence

- The worktree selected `1.95-aarch64-apple-darwin`; both the available and
  installed component lists reported `rust-analyzer-aarch64-apple-darwin`, and
  `rust-analyzer --version` reported `rust-analyzer 1.95.0 (59807616
  2026-04-14)`.
- `cargo metadata --locked --no-deps --format-version 1` accepted the updated
  toolchain manifest.
- A clean 120x35 TUI smoke journey launched Fresh on a tiny Cargo project with
  the same pinned manifest. The rendered status advanced from the LSP spinner
  to `LSP (on)`. Fresh PID 10022 directly spawned PID 10048 as
  `.../.rustup/toolchains/1.95-aarch64-apple-darwin/bin/rust-analyzer`; the
  isolated session was stopped and its temporary state was moved to Trash.
- Two pre-existing ignored real-analyzer tests were not usable as this proof.
  `test_find_references_with_rust_analyzer` failed before editor construction
  because its copied plugin omits the imported `lib/finder.ts`.
  `test_rust_analyzer_rename_content_modified` opened its Rust buffer with the
  test-default server set to `auto_start=false`, rendered `LSP (off)`, and then
  failed its rename assertion. Neither failure exercised analyzer discovery or
  the new manifest; the isolated TUI journey above covers the requested launch
  and rendered-status path.

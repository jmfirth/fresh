---
id: HRHT
title: Make the pinned Rust toolchain provide rust-analyzer
status: pending
priority: P1
complexity: easy
tracks:
- daily-driver-cutover
touches:
- rust-toolchain.toml
- docs/features/lsp.md
- docs/desktop-shell/daily-driver-qualification.md
- plans/STATUS.md
opened: 2026-07-27
---
On macOS arm64 the repo-pinned official 1.95 toolchain exposes the rust-analyzer rustup proxy but does not install the component, producing Unknown binary rust-analyzer in official toolchain 1.95-aarch64-apple-darwin when Fresh starts Rust LSP. The immediate local repair is rustup component add rust-analyzer --toolchain 1.95-aarch64-apple-darwin. Make fresh toolchain provisioning honest and reproducible, likely by declaring rust-analyzer in rust-toolchain.toml, and document verification/fallback for package-manager or custom command paths without hard-coding a host path. Validate the pinned component and Fresh LSP launch/status path. Do not broaden into LSP architecture changes.
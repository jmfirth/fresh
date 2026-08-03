---
id: K3A9
title: Make comprehensive palette visual capture deterministic
status: complete
priority: P1
touches:
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/docs/visual-regression/screenshots/Comprehensive_UI_B_01_state_b.svg
opened: 2026-08-03
started: 2026-08-03T00:21:24.252851-04:00
closed: 2026-08-03
closed_reason: The fixed comprehensive palette witness disables animations and reproduces the original inspected SVG byte-for-byte across consecutive runs.
commits:
- 40c84bffe
---
The comprehensive palette SVG alternates two cursor/background cells across focused and full-suite runs. Disable animation in this fixed visual witness and retain the stable inspected baseline so qualification leaves the tree clean.
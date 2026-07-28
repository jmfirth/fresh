---
id: VJZR
title: Refresh utility-selector literals after K7FY spacing cutover
status: complete
priority: P1
complexity: trivial
tracks:
- daily-driver-cutover
touches:
- crates/fresh-editor/tests/e2e/dock_panel_routing.rs
opened: 2026-07-28
started: 2026-07-28T00:39:13.581731-04:00
closed: 2026-07-28
correction_commit: 389f523239dc08bd7e304e01501c1da1eabd386e
gate_result: 8606-passed-173-skipped-2-slow
nextest_run_id: 3b00ccc1-443a-41b5-91de-0563d057660b
---
Qualification candidate 7e804119c renders K7FY quiet utility selectors as `Output Issues Terminal`, but three routing observers still search for the obsolete double-spaced `Output  Issues  Terminal` literal. The locked HSF1 run bd9813aa-b6e3-4d36-8606-e3a00502ab81 therefore recorded exactly three failures in dock_panel_routing.rs.

Acceptance:
- Rebase only the stale utility-header observer literals/comments onto the accepted K7FY presentation.
- Preserve the routing, maximize-target, geometry, and focus assertions; do not weaken behavior coverage.
- Run the three named dock_panel_routing tests and the exact locked full gate.
- Record run IDs, counts, durations, and any failures/timeouts.

## 2026-07-28 completion evidence

The base focused run reproduced exactly the three HSF1 failures: 0/3 passed,
and each stopped at the obsolete double-spaced selector lookup. Correction
`389f523239dc08bd7e304e01501c1da1eabd386e` replaces those full-row literals
with one ordered semantic-label observer for `Output`, `Issues`, and
`Terminal`. This avoids coupling routing behavior to typography while
preserving the original main-vs-dock row geometry, ordinary-file exclusion,
clicked maximize target, dock maximize rejection, unchanged coordinates,
restore-glyph exclusion, and Search-field focus proof.

Focused command:

```text
cargo test -p fresh-editor --test e2e_tests dock_panel_routing -- --nocapture
PASS: 3 passed; 0 failed; 0 ignored; 3,383 filtered out; 0.98s.
```

Exact locked gate, run alone from the clean committed correction tip:

```text
cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
PASS: 8,606 run; 8,606 passed; 173 skipped; 2 slow; 0 failures/timeouts;
893.137s.
Run: 3b00ccc1-443a-41b5-91de-0563d057660b
```

No product source or visual artifact changed. VJZR clears the deterministic
HSF1 blocker; the qualification verdict remains CONDITIONAL / NO-GO only for
the unratified/unrecorded substantive session and explicit Justin/root cutover
decision.

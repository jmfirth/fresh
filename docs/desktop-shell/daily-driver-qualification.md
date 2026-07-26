# Desktop daily-driver qualification

## Verdict

**NO-GO for legacy-shell deletion.** The final accepted desktop shell is
visually and functionally strong, and its focused shell journeys are green, but
the refreshed qualification uncovered a real Markdown compose reflow defect.
#8AKZ owns that product correction and blocks #HSF1. No production repair was
made in this qualification branch.

Even after #8AKZ is corrected and the exact locked gate is green, #HSF1 remains
the explicit cutover gate. Justin's real TypeScript/LSP iPhone/Mosh use and
“honestly, gd amazing” judgment are strong product acceptance; they are not
silently rewritten into permission to delete `editor.legacy_shell`.

## Candidate and provenance

The integrated accepted product base is
`e814356d10b94b5c4cc2ec2a2c7dd67e83129053`. Qualification witness maintenance
ends at `01b23d3b7` and changes only E2E files plus evidence/Planner records.
Production files under `crates/fresh-editor/src/` and
`crates/fresh-editor/plugins/` are unchanged.

Three witness-only corrections precede the ledger update:

- `7fa240708` consumes cached framed sidebar geometry in the daily-driver
  journey instead of reconstructing the pre-frame rectangle.
- `1849ee320` updates old Search/Replace flat-tab and Explore-tab joint
  assertions to the accepted Output/Issues/Terminal and Explore/Find/Changes
  grammars.
- `3b19382bb` derives Explorer scroll capacity from rendered rows instead of a
  pre-shell hard-coded height.
- `01b23d3b7` replaces removed `File Explorer` title waits with semantic
  sidebar visibility and accepted `Explore` chrome witnesses.

These changes repair test observation only. The failing compose witnesses were
preserved and routed to #8AKZ.

## Accepted shell matrix

| Surface | Deterministic owner | Result |
|---|---|---|
| Continuous application frame and status alignment | `daily_driver`, `layout_geometry`, `visual_regression` | PASS |
| Explore | `daily_driver`, `file_explorer` | PASS after witness refresh |
| Find | `workspace_find` | PASS, 14/14 |
| Changes | `workspace_changes` | PASS, 8/8 |
| Output / Issues / Terminal | `layout_geometry`, `visual_regression` | PASS |
| Vertical terminal-session rail | `terminal_panel`, `daily_driver`, `visual_regression` | PASS |
| 120x35, 92x40, 80x24, 60x16 and theme compositions | `visual_regression` | PASS, 20 active / 14 publishers ignored |
| Markdown compose under current frame/sidebar width | `markdown_compose` | **FAIL — #8AKZ** |

No additional rendered journey was needed: the listed owners already exercise
every final shell surface. Qualification strengthened stale observers rather
than duplicating them.

## Commands and results

Run from
`/Users/jfirth/projects/fresh/.worktrees/agent-hsf1-final-qualification` on
Apple Silicon macOS with Rust 1.95.0.

```text
cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture
PASS: 3 passed; wall 23.25s after witness correction.

cargo test -p fresh-editor --test e2e_tests workspace_find -- --test-threads=1
PASS: 14 passed; wall 20.79s.

cargo test -p fresh-editor --test e2e_tests workspace_changes -- --test-threads=1
PASS: 8 passed; wall 4.62s.

cargo test -p fresh-editor --test e2e_tests terminal_panel -- --test-threads=1
PASS: 2 passed; wall 2.26s.

cargo test -p fresh-editor --test layout_geometry -- --nocapture
PASS: 69 passed; wall 8.27s.

cargo test -p fresh-editor --test e2e_tests visual_regression -- --test-threads=1
PASS: 20 active passed; 14 publishers ignored; wall 19.35s.

cargo nextest run -j=1 --no-fail-fast -p fresh-editor --test e2e_tests \
  -E '<13 refreshed Explorer/chrome owners>'
RESULT: 11 passed, 2 failed, 3,367 skipped; run
b619ee4f-d196-46c7-ba1a-4c1796c8a386; wall 5.43s.
FAILURES:
- markdown_compose::test_compose_mode_table_width_clamped_when_sidebar_opens
- markdown_compose::test_compose_mode_table_width_respects_file_explorer
```

The first compose failure renders an 80-column table across the narrowed editor
after opening the accepted sidebar at 90 terminal columns. The second shows
that the same table grammar already overflows the continuous editor frame at
120 columns before the sidebar opens. Both are product behavior, not stale
text assertions; #8AKZ preserves the exact reproduction and owning footprint.

### Aborted exact-gate attempts

Neither interrupted run is represented as a valid exact gate:

1. Run `2ebaecf8-e218-4a13-8591-38470db59f63` was contaminated by concurrent
   focused recompilation/replays against the same target directory. It was
   interrupted after 3,880/8,597 scheduled tests: 3,857 passed, 20 failed,
   three timed out, 171 skipped, and 4,717 did not run. It exposed stale
   witness classes but is invalid qualification evidence.
2. Clean run `bfea5728-d03d-4e05-8704-21e3f5aa8518` was deliberately stopped
   after removed literal `File Explorer` waits held three tests beyond 120
   seconds. At interruption 3,824 passed, 10 were reported failed, 171 were
   skipped, and 4,763 had not run. The semantic witness correction resolves
   that false-timeout class, but the later focused replay then exposed the real
   compose defect.

The exact locked all-features/all-targets gate was therefore not rerun against
the final witness commit. It must run alone after #8AKZ is integrated.

## Inspected visual and real-use evidence

Directly inspected deterministic artifacts:

- `Application_Frame_#7KVH_terminal-host-blue-intended-composition-120x35_01_framed_body.svg`
- `Find_Sidebar_#QYFD_terminal-host-blue-intended-composition-120x35_02_persistent_results.svg`
- `Changes_Sidebar_#K16H_terminal-host-blue-intended-composition-120x35_01_repository_groups.svg`
- `Utility_Modes_#VYAF_vyaf-real-diagnostics-issues-120x35_01_populated.svg`
- `Terminal_Rail_#CFCX_terminal-host-blue-mosh-composition-92x40_01_two_sessions.svg`

Real-use evidence:

- accepted continuous frame screenshot
  `codex-clipboard-gayZ4v.png`, 1179x1169, SHA-256
  `8fb60a172925e8459d845fced27e62efaac44f9a8c4cc658a20211a36cd23fcd`;
- accepted final populated Issues/TypeScript/LSP iPhone/Mosh screenshot
  `codex-clipboard-t7yf3n.png`, 923x2000, SHA-256
  `2bda95eb81b9cbc7713603d5fdbece32dc2c05387cd3d9587a1abbd6cbeadfc1`;
- Justin accepted the integrated final shell as “honestly, gd amazing.”

This proves real iPhone/Mosh presentation and real TypeScript/LSP use. It does
not prove Linux, Windows/ConPTY, real SSH filesystem/process authority, other
terminal emulators, or a recorded-duration dogfood threshold.

## Open ledger

| Item | State | Disposition |
|---|---|---|
| Final shell visual composition | ACCEPTED | Continuous frame, Explore/Find/Changes, Output/Issues/Terminal, and terminal rail accepted in real use. |
| Stale shell witnesses | RESOLVED | Four test-only commits consume current geometry, modes, rendered viewport, and semantic visibility. |
| Markdown compose width/reflow | OPEN PRODUCT DEFECT | #8AKZ blocks HSF1; preserve both failing rendered witnesses. |
| Exact locked gate | NOT COMPLETE | Rerun alone after #8AKZ integration. |
| Explicit legacy-shell cutover | OPEN TIER-C | After deterministic blockers clear, ask: “GO to delete `editor.legacy_shell`, or NO-GO?” |

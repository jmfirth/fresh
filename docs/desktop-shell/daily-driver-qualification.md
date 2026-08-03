# Desktop daily-driver qualification

## Verdict

**CONDITIONAL / NO-GO for legacy-shell deletion.** The accepted desktop shell
now includes the TTT-rhythm, quit-modal, and dogfood latency refinements. The
current clean candidate passes all 8,611 scheduled tests and the focused
rendered journeys pass 3/3.

#HSF1 nevertheless remains active and #3BDF remains blocked. No recorded
substantive coding session satisfies a Justin-ratified duration and defect
threshold, and Justin/root has not issued the explicit cutover GO. Justin's
“I really like everything in broad strokes” judgment, real Mosh use, and the
four resolved feedback defects are not silently converted into either claim.

## Candidate and provenance

The refreshed integrated candidate is
`978a74a13e1616cc3213c8a9204c24874aa31125`. It descends from the previously
qualified continuous frame and integrates #99CJ, #GKVF, #FRJ1, #S1QJ, and
#ZFX5 plus the bounded qualification repairs #1BCG, #P30C, #CJRT, and #K3A9.
The earlier #HRHT, #K7FY, #FB2E, #RVW1, and #VJZR feedback repairs remain in
its ancestry.

The previous definitive qualification code/test tip was
`648658447903483b6e4f3a75b20144928b135ad3`; its green 8,599-test result remains
historical evidence for that tree, not a green claim for the refreshed
candidate. The earlier independent-review and evidence ledger landed at
`1cf9482ee03bc9f0e00964a7ca2d008570373c79`, and the former integrated
dispatch-ledger tip was
`1fa8b0ee8621775bfe63890ebb846f404a1cd7bd`.

```text
git merge-base --is-ancestor 648658447 7e804119c
PASS (exit 0)

git rev-parse HEAD
978a74a13e1616cc3213c8a9204c24874aa31125

git status --short
(empty before qualification)
```

## 2026-08-03 accepted-polish qualification

Justin accepted the integrated performance result in real Mosh use: tabs and
sidebar activation were reported substantially faster, and the final command
palette verdict was **“absolutely NAILED it!!!”** The accepted presentation
also includes the final TTT-inspired tab/sidebar rhythm and centered quit
decision modal.

Focused qualification results:

```text
command_palette: 77 passed; 1 ignored
file_explorer: 101 passed; 5 ignored
quit: 29 passed
daily_driver: 3 passed
visual_regression: 21 passed; 16 ignored publishers
```

Qualification exposed three real gaps. The old quit-row assertions were
rebased onto rendered modal decisions (#1BCG). A terminal hidden during host
resize now resyncs its PTY from cached geometry when its tab is revealed,
without restoring the global tab-switch relayout (#P30C). Leaving a grouped
Review Diff tab for an ordinary virtual buffer now performs the required
window-local geometry transition while ordinary tabs retain the fast path
(#CJRT). The comprehensive palette witness now disables animations and emits
the same inspected SVG byte-for-byte across consecutive runs (#K3A9).

Exact acceptance from the clean candidate:

```text
cargo nextest run --locked --all-features --all-targets
PASS: 8,611 run; 8,611 passed; 174 skipped; 0 failed; 0 timed out;
453.401s.
Run: c416e759-94b9-41a2-bba9-c3e398669ea0
Clean committed candidate: 978a74a13e1616cc3213c8a9204c24874aa31125

cargo fmt -- --check
cargo check --all-targets
cargo clippy --all-features --all-targets
cargo build -p fresh-editor --bin fresh
PASS (existing non-denied warnings remain)
```

The worktree inventory contains only the primary `desktop-shell` worktree; no
agent or stale worktree remains. Deterministic evidence and accumulated live
feedback are green. The remaining gate is explicitly human: decide whether the
recorded real-use sessions satisfy the dogfood contract, then issue GO or
NO-GO for deleting `editor.legacy_shell`.

## Integrated feedback outcome

Justin's broad product judgment was: **“I really like everything in broad
strokes.”** The defects reported alongside that judgment were treated as real
qualification feedback and resolved before this refresh:

| Feedback | Outcome | Honest boundary |
|---|---|---|
| Rust LSP unavailable in the active environment | #HRHT complete | The pinned Rust toolchain now provisions `rust-analyzer`; isolated real-Fresh evidence rendered `LSP (on)`. Remote/container authorities still need the tool installed in that authority. |
| Sidebar/utility quiet selectors and whole-frame joints needed refinement | #K7FY and #VJZR complete | Fixed-position, typographically quiet selectors and continuous document-frame joints are integrated with pointer geometry. The routing witnesses now locate the ordered semantic labels without coupling behavior to presentation spacing. |
| Command-key bindings appeared grey/inert | #FB2E complete | Kitty/CSI-u Super, Hyper, and Meta ingress is protocol-correct and distinct from xterm Meta. Fresh does not remap Command to Control; an iPhone terminal/Mosh path works only if the client and transport actually deliver a Super-bearing sequence. |
| Command palette filtering had perceptible latency | #RVW1 complete | Per-keystroke filtering, i18n generation, keybinding identity caching, and score-only fuzzy scratch were tightened; the measured palette path improved by about 69% in its owner evidence. This is not recast as a universal end-to-end latency benchmark. |

## Qualification matrix

| Area | State | Evidence and boundary |
|---|---|---|
| Desktop default vs rollback shell | PASS | The rendered daily-driver journey positively discriminates the continuous desktop frame from the same fixture with `editor.legacy_shell=true`. |
| Explore / Find / Changes | PASS | Daily-driver and focused owners cover navigation, persistent Find results, repository-aware Changes, pointer routing, and accepted adaptive chrome. |
| Output / Issues / Terminal | PASS | Geometry, visual, lifecycle, and live TypeScript/LSP evidence cover the stable modes and populated Issues. |
| Nested terminal sessions | PASS | Zero/one/plural PTY behavior, vertical rail, MRU close, resize/collapse, input translation, and restore are covered. |
| Editing, navigation, LSP, splits, lifecycle, remote-shaped behavior | PASS, bounded | Deterministic owners and the full gate pass. Mock LSP and Fresh's remote abstractions are not a real server/platform matrix or real SSH host. |
| 120x35 / 92x40 / 80x24 / 60x16 and themes | PASS | Canonical visual and geometry witnesses cover normal, Mosh-like, constrained, survival, terminal-native, opaque dark/light, and high-contrast compositions. |
| Markdown compose reflow | PASS / #8AKZ complete | Tables reserve the renderer-owned EOL cell and reflow through sidebar and terminal width changes; 44 compose tests and daily-driver 3/3 passed after independent correction review. |
| Refreshed continuous-frame full gate | PASS / #VJZR complete | Exact run from clean test tip `389f52323` passed 8,606/8,606 with 173 skipped, two slow, and no failure or timeout. The correction preserves routing, maximize-target, geometry, focus, and negative assertions. |
| Real local daemon detach/reattach | PASS, bounded | The previously audited isolated tmux journey preserved a dirty buffer across palette Detach/reattach, proved daemon liveness, killed it, and cleaned isolated state. This is local lifecycle evidence only. |
| Real iPhone/Mosh use | PASS, bounded | Justin exercised real TypeScript/LSP presentation and accepted the integrated shell. Duration, coding depth, and real SSH filesystem/process authority were not recorded. |
| Linux, Windows/ConPTY, real SSH, other terminals | UNEXERCISED | No passing cell is inferred from macOS, TestBackend, tmux, or Mosh. |
| Substantive coding-session dogfood | UNRATIFIED / UNRECORDED | Proposed contract below; no elapsed idle time or session claim is fabricated. |
| Explicit cutover authorization | NO-GO | Justin/root has not explicitly authorized deleting `editor.legacy_shell`. |

## Refreshed deterministic evidence

Exact locked acceptance from the clean committed observer-correction tip:

```text
cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
PASS: 8,606 run; 8,606 passed; 173 skipped; 2 slow; 0 failed; 0 timed out;
893.137s.
Run: 3b00ccc1-443a-41b5-91de-0563d057660b
Clean committed test tip: 389f523239dc08bd7e304e01501c1da1eabd386e
```

The immediately preceding locked run remains the exact failing reproducer:

```text
cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
FAIL: 8,606 run; 8,603 passed; 3 failed; 173 skipped; no timeout reported;
664.535s.
Run: bd9813aa-b6e3-4d36-8606-e3a00502ab81
Clean committed candidate: 7e804119c54ad4e6b7783a2dd2112aee01b8d0ed

Failures, all in e2e::dock_panel_routing:
- test_maximize_button_click_targets_clicked_split_not_active
- test_quick_open_after_search_replace_opens_in_main_split
- test_utility_dock_maximize_is_rejected_without_layout_or_focus_change
```

All three observers located `Output  Issues  Terminal`; the accepted #K7FY
selector row renders `Output Issues Terminal`. #VJZR corrected only the one
observer file: a shared helper locates `Output`, `Issues`, and `Terminal` in
semantic order without prescribing their spacing. The tests retain their
routing, maximize-target, row-geometry, focus-return, and negative assertions.
No product source changed.

Focused correction acceptance and the retained rendered daily-driver replay
are green:

```text
cargo test -p fresh-editor --test e2e_tests dock_panel_routing -- --nocapture
PASS: 3 passed; 0 failed; 0 ignored; 3,383 filtered out; 0.98s test time.

cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture
PASS: 3 passed; 0 failed; 0 ignored; 3,383 filtered out; 2.77s test time.
```

## Previous definitive deterministic evidence

Previous exact locked acceptance, retained as historical evidence for
`648658447`:

```text
cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
PASS: 8,599 passed; 171 skipped; 0 failed; 0 timed out; 557.052s.
Run: 40b30f9f-448a-464a-8aab-e67a6f55c7c8
Clean committed code/test tip: 648658447903483b6e4f3a75b20144928b135ad3
```

The first independent review found three observation defects despite an
earlier green gate: two wrapping tests double-subtracted scrollbar width, the
stale-cell scan omitted the cached rightmost cell, and
`active_content_area()` selected geometry by buffer identity rather than the
focused leaf. The corrections use the cached content rectangle directly and
add a same-buffer/two-leaf focus regression.

The second independent review found that the first widened stale-cell result
was vacuous: it scanned zero rows and zero cells. The final witness seeds a
long viewport, replaces it with two short lines, scrolls ten times past EOF,
uses the rendered Ctrl+End cursor row as the last real line, and requires
nonzero row/cell counts plus the cached right edge. It passed inside the
definitive locked run.

The final integrated-tree focused replay was:

```text
cargo test -p fresh-editor --test e2e_tests \
  test_leftover_characters_after_last_line -- --nocapture
PASS: 1/1; observed 18 blank rows, 1,386 classified cells, right-edge column 77.
Root combined-tree run: 77668ec4-251a-4ffd-9800-d4f27cab3e20 (1/1).
```

This packet's source-neutral refresh also replayed on `1fa8b0ee8`:

```text
cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture
PASS: 3/3.

cargo test -p fresh-editor --test e2e_tests \
  test_leftover_characters_after_last_line -- --nocapture
PASS: 1/1; 18 rows, 1,386 cells, right-edge column 77.
```

## Inspected visual and real-use evidence

The accepted deterministic pack includes the final continuous frame,
Explore/Find/Changes, Output/Issues/Terminal, and terminal-session rail at the
canonical sizes and theme variants. Representative directly reviewed
artifacts are:

- `Application_Frame_#7KVH_terminal-host-blue-intended-composition-120x35_01_framed_body.svg`
- `Find_Sidebar_#QYFD_terminal-host-blue-intended-composition-120x35_02_persistent_results.svg`
- `Changes_Sidebar_#K16H_terminal-host-blue-intended-composition-120x35_01_repository_groups.svg`
- `Utility_Modes_#VYAF_vyaf-real-diagnostics-issues-120x35_01_populated.svg`
- `Terminal_Rail_#CFCX_terminal-host-blue-mosh-composition-92x40_01_two_sessions.svg`

Real-use evidence includes the 923x2000 populated Issues/TypeScript/LSP
iPhone/Mosh screenshot with SHA-256
`2bda95eb81b9cbc7713603d5fdbece32dc2c05387cd3d9587a1abbd6cbeadfc1` and
Justin's acceptance of the integrated shell as “honestly, gd amazing.” This
proves the observed presentation and interaction only; it does not prove an
unrecorded duration, cross-host authority, or platform.

## Remaining Tier-C decisions

Proposed minimum dogfood contract, deliberately **not ratified**:

- One recorded 60-minute active coding session on the desktop default with no
  legacy-shell fallback. Idle time does not count.
- The session must edit and save real project files, use real LSP diagnostics
  or navigation, exercise Find or Changes, move through a split/tab, use the
  UtilityDock and at least one terminal, and include one resize or
  detach/reattach transition.
- Allowed cutover threshold: zero data-loss/corruption, crash, hang, P0, or P1
  defects; zero unworked-around P2 defect on the exercised core journey.
  Cosmetic P2/P3 findings may remain only if recorded and explicitly accepted
  by Justin for cutover.

After the ratified session is performed and recorded, Justin/root must answer:
**“GO to delete `editor.legacy_shell`, or NO-GO?”** Until both conditions are
satisfied, #HSF1 stays active and #3BDF stays blocked.

The `show_status_bar` / `show_prompt_line` decision is not an HSF1 evidence
gap. It belongs to #3BDF: desktop rendering already forces the global status
row on, makes the command row transient, ignores the idle prompt-line setting,
and shows active prompts regardless. The exact cutover question is whether to
delete both misleading settings/actions/schema entries with the legacy shell
(recommended), or define and test new honest desktop semantics. No choice is
ratified here.

## Next independent audit request

The final Sol-medium auditor should check out the committed evidence tip in a
separate worktree and:

1. verify the ancestry and byte-identity commands above;
2. confirm #8AKZ, #TNBM, and #VJZR are complete and no deterministic blocker
   remains open;
3. inspect the two independent-review corrections and ensure the final
   scroll-clearing witness cannot pass with zero rows/cells or omit the right
   edge;
4. rerun the three rendered daily-driver journeys and the focused corrected
   witness;
5. verify acceptance run `3b00ccc1-443a-41b5-91de-0563d057660b`, its
   8,606/8,606 result, clean test tip, preserved failing reproducer, platform
   boundaries, and absence of fabricated dogfood or GO claims; and
6. return PASS or actionable REWORK for this packet while preserving the
   overall **CONDITIONAL / NO-GO** product verdict until Justin/root acts.

# Desktop daily-driver qualification

## Verdict

**CONDITIONAL / NO-GO for legacy-shell deletion.** The accepted desktop shell
and its deterministic qualification matrix are green. The former product
blocker #8AKZ and full-gate witness blocker #TNBM are complete, and the
definitive locked run passed all 8,599 scheduled tests.

#HSF1 nevertheless remains active and #3BDF remains blocked. No recorded
substantive coding session satisfies a Justin-ratified duration and defect
threshold, and Justin/root has not issued the explicit cutover GO. Real Mosh
use and enthusiastic visual acceptance are not silently converted into either
claim.

## Candidate and provenance

The accepted shell product base is
`e814356d10ffd7b266764bf94fa820f75a745048`. The last product-behavior change
is #8AKZ's Markdown compose correction at
`ccabdc4526fddaef15d58d9372857aaedcfe578f`. Subsequent TNBM changes repair
test observation against the accepted continuous frame; the one change under
`src/` is a `#[cfg(test)]` inactive-tab style expectation, not runtime
behavior.

The definitive qualification code/test tip is
`648658447903483b6e4f3a75b20144928b135ad3`. The final acceptance run was
started from that clean committed tip. The independent-review and evidence
ledger then landed at `1cf9482ee03bc9f0e00964a7ca2d008570373c79`, and the
integrated dispatch-ledger tip is
`1fa8b0ee8621775bfe63890ebb846f404a1cd7bd`.

```text
git merge-base --is-ancestor 648658447 1fa8b0ee8
PASS (exit 0)

git diff --quiet 648658447..1fa8b0ee8 -- crates Cargo.toml Cargo.lock
PASS (exit 0)

git diff --name-only 648658447..1fa8b0ee8
plans/INDEX.md
plans/dispatch-log.md
plans/tasks/TNBM-rebase-the-locked-full-gate-witnesses-on-the-continuous/README.md
```

The 8,599-test result therefore applies to the final integrated code/test
tree. It was not rerun ceremonially after ledger-only integration.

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
| Continuous-frame full gate | PASS / #TNBM complete | Definitive locked run passed 8,599/8,599 with 171 skipped. No product behavior was changed by the witness rebase. |
| Real local daemon detach/reattach | PASS, bounded | The previously audited isolated tmux journey preserved a dirty buffer across palette Detach/reattach, proved daemon liveness, killed it, and cleaned isolated state. This is local lifecycle evidence only. |
| Real iPhone/Mosh use | PASS, bounded | Justin exercised real TypeScript/LSP presentation and accepted the integrated shell. Duration, coding depth, and real SSH filesystem/process authority were not recorded. |
| Linux, Windows/ConPTY, real SSH, other terminals | UNEXERCISED | No passing cell is inferred from macOS, TestBackend, tmux, or Mosh. |
| Substantive coding-session dogfood | UNRATIFIED / UNRECORDED | Proposed contract below; no elapsed idle time or session claim is fabricated. |
| Explicit cutover authorization | NO-GO | Justin/root has not explicitly authorized deleting `editor.legacy_shell`. |

## Definitive deterministic evidence

Final exact locked acceptance:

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
**“GO to delete `editor.legacy_shell`, or NO-GO?”** Until both steps occur,
#HSF1 stays active and #3BDF stays blocked.

The `show_status_bar` / `show_prompt_line` decision is not an HSF1 evidence
gap. It belongs to #3BDF: desktop rendering already forces the global status
row on, makes the command row transient, ignores the idle prompt-line setting,
and shows active prompts regardless. The exact cutover question is whether to
delete both misleading settings/actions/schema entries with the legacy shell
(recommended), or define and test new honest desktop semantics. No choice is
ratified here.

## Final independent audit request

The final Sol-medium auditor should check out the committed evidence tip in a
separate worktree and:

1. verify the ancestry and byte-identity commands above;
2. confirm #8AKZ and #TNBM are complete and no former blocker remains open;
3. inspect the two independent-review corrections and ensure the final
   scroll-clearing witness cannot pass with zero rows/cells or omit the right
   edge;
4. rerun the three rendered daily-driver journeys and the focused corrected
   witness;
5. verify the locked-run ID, counts, source tip, platform boundaries, and
   absence of fabricated dogfood or GO claims; and
6. return PASS or actionable REWORK for this packet while preserving the
   overall **CONDITIONAL / NO-GO** product verdict until Justin/root acts.

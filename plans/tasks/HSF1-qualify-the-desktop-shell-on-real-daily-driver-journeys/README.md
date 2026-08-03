---
id: HSF1
title: Qualify the desktop shell on real daily-driver journeys
status: active
priority: P0
complexity: hard
tracks:
- daily-driver-cutover
blocked_by:
- 56C4
- TN80
- 5JKR
- CFCX
- QYFD
- K16H
- 8AKZ
- TNBM
touches:
- docs/desktop-shell/daily-driver-qualification.md
- crates/fresh-editor/tests/e2e/daily_driver.rs
- crates/fresh-editor/tests/e2e/mod.rs
- crates/fresh-editor/tests/e2e/visual_regression.rs
- crates/fresh-editor/tests/common/visual_testing.rs
- crates/fresh-editor/docs/visual-regression
- plans/STATUS.md
opened: 2026-07-23
started: 2026-07-25T03:25:14.544960-04:00
active_form: Qualifying the desktop daily-driver candidate
candidate_commit: 978a74a13
deterministic_verdict: conditional-no-go-human-gates
---
Prove the default desktop shell can carry representative editing, navigation,
LSP, terminal, utility, restore, constrained-size, and pointer journeys without
using `editor.legacy_shell`. Combine deterministic gates with the
Justin-approved dogfood window and defect threshold, then publish an explicit
GO/NO-GO that is the sole evidence gate for #3BDF.

This is qualification, not a late implementation grab bag. If a journey finds
a product or correctness defect, file the smallest owning-layer follow-up in
the earliest honest phase, block this task on it, and keep the original failing
witness. Do not repair unrelated findings inside the qualification patch.

## Candidate and journey matrix

Pin one candidate commit and record toolchain/platform/terminal facts. The
matrix must exercise the desktop default with no config override:

1. **Local editing:** cold project open; explorer keyboard/mouse navigation and
   preview promotion; Quick Open; edit/save/dirty close; horizontal and vertical
   splits; tab overflow/close/reorder; search/replace; completion, diagnostics,
   references, and result navigation with a deterministic mock LSP.
2. **Integrated utility:** create two terminals; type and scroll; enter/leave
   terminal mode; select/copy; resize; collapse/reveal; Problems and References
   arbitration; close active/inactive/final targets; return to the MRU editor;
   verify process/buffer identity survives non-destructive presentation changes.
3. **Lifecycle:** save and restore a workspace whose selected runtime utility
   sits over durable editor/terminal tabs; preserve desired/effective sidebar
   and panel state, preferred dimensions, focus return, dirty buffers, and
   terminal history. Exercise direct launch and daemon detach/reattach. Use
   Fresh's remote filesystem/process test abstractions for an SSH-shaped journey;
   do not require public network access for the deterministic gate.
4. **Composition:** replay representative journeys at 120x35, 80x24, and
   60x16; switch dark/light; traverse editor/sidebar/panel/overlay focus by
   keyboard and mouse; resize both dividers; prove modal precedence and
   restoration without focus steal.
5. **Presentation integrity:** run the canonical persistent-workbench and
   transient-surface review packs, shared TUI scene/geometry/action witnesses,
   and the bottom-panel mouse/action routes. The browser UI is not a product or
   cutover target for this fork.

## Cutover evidence

- Add a rendered-output E2E journey module that composes the high-value steps
  above and discriminates the desktop default from the rollback shell. It must
  fail if the candidate enables `legacy_shell` or silently skips a required
  surface; model-only checks remain in focused unit/integration tests.
- Run the focused journey, `cargo nextest run --locked --all-features
  --all-targets`, all canonical visual/geometry/scene gates, plugin type checks
  when relevant. Record exact commands and results. Browser-only suites and
  failures do not gate this TUI qualification.
- Publish `docs/desktop-shell/daily-driver-qualification.md` with candidate
  commit, environments, matrix results, inspected artifact paths, open-defect
  ledger, known platform limitations, and an explicit GO or NO-GO. Never
  convert an unexercised environment into a passing cell.
- Complete the Justin-ratified dogfood window using the desktop default only.
  Record real session dates and journeys, not elapsed idle time. Authorization
  requires the ratified severity threshold and Justin/root's explicit GO.
- Require one independent Sol `medium` audit of source-neutral evidence,
  discriminating witnesses, failure ledger, and reproducibility. Justin/root
  owns the final product judgment; the reviewer cannot average away a known
  correctness or visual-contract failure.

The task is complete only with GO evidence. A NO-GO leaves it pending/blocked
on concrete follow-ups. Defer core Output invention, additional sidebar modes,
plugin utility persistence/namespacing, GUI backend restyling, browser pixel
or semantic work, and unrelated upstream-core improvements unless Justin explicitly makes
one a cutover prerequisite.

## 2026-07-25 deterministic qualification slice

Pinned accepted #56C4 closure
`d737190d23d1cd42f23ad5882c9e8d9d951e27a4`. The source-neutral journey module
adds three rendered-output compositions:

- `desktop_default_composes_local_editing_navigation_and_splits` drives a cold
  project through Explorer pointer preview, edit/save promotion, Quick Open,
  and horizontal/vertical splits. Its same-fixture legacy control positively
  discriminates the desktop default's continuous Explorer row from the boxed
  rollback shell.
- `desktop_default_composes_two_terminals_and_survival_restoration` creates two
  live `/bin/cat` terminals in UtilityDock, proves distinct output, 60x16
  presentation collapse, 120x35 restoration, and pointer selection of the
  original still-live target.
- `desktop_default_composes_modal_pointer_and_constrained_frames` holds the
  centered palette above populated 120x35, 80x24, and 60x16 frames, proves a
  border click does not fall through, and restores Explorer/editor content.

Focused results: the three journeys pass; the 15 non-ignored canonical visual
tests pass with seven artifact publishers ignored; ten of eleven selected
editing/LSP/utility/lifecycle/remote owner tests pass. The failing
`preview_tabs::editing_preview_promotes_it_to_permanent` reproduces standalone:
the product visibly renders the promoted tab, but the test's stale row reader
returns mojibake. The full locked all-features/all-targets nextest run then
broadened that finding: after 95 seconds of build, 3,651/8,515 tests ran in
144.061 seconds, with 3,628 passing (one leaky), 23 failing, 164 skipped, and
four rendered-coordinate waits killed after 62-102 seconds on interruption;
4,864 tests did not run. The affected prefix clusters in fixed tab/content/
status/prompt rows, mojibake-prone extraction, and pointer coordinates after the
accepted adaptive two-row band.

Follow-up #TN80 owns that shared E2E geometry/text correction and blocks this
task. No production behavior was changed to green qualification. Direct review
of representative committed persistent-workbench, bottom-panel, transient,
dark/light/high-contrast, 80x24, and 60x16 SVGs found no new product or visual
contract defect. Exact commands, environment facts, inspected artifact paths,
matrix states, and the open-defect ledger are published in
`docs/desktop-shell/daily-driver-qualification.md`.

Verdict remains **CONDITIONAL / NO-GO**. The deterministic evidence must be
replayed after #TN80; real daemon detach/reattach, real SSH/Mosh and cross-host
platform cells remain unexercised; the Justin-ratified dogfood threshold,
independent Sol-medium audit, and Justin/root explicit GO remain pending. Do not
complete HSF1 or dispatch #3BDF from this slice.

## 2026-07-25 final deterministic evidence pass

The candidate is repinned to integrated accepted product commit
`92c78975cf264fa3c0c4f704d8393af3570fb910`. Source and test bytes are
identical through dispatch base `82236f45d`: `git diff --quiet
92c78975c..82236f45d -- crates Cargo.toml Cargo.lock` exits zero, and the only
intervening paths are Planner records. The existing exact locked result is
therefore reused rather than rerun ceremonially: 8,524 passed, 165 skipped,
zero failures/timeouts, nextest run
`56273503-f83b-4f89-bdbb-896b8428b436`.

The replay is green on the desktop default: three source-neutral daily-driver
journeys; 17 non-ignored canonical visual tests (eight publishers ignored); all
63 layout/geometry/PTY/action tests; eight shared scene/action-geometry tests;
and a 210-test editing, LSP, terminal, panel, lifecycle, and remote-shaped owner
matrix. The matrix positively discriminates `editor.legacy_shell`, exercises
Auto and session-only Compact, covers 120x35/80x24/60x16 plus 92x40 Mosh-like
composition, and includes terminal/background/theme restoration. The first
210-test `-j=4` attempt passed 209 and missed one final predicate in
`test_terminal_drag_select_scroll_converts_to_explicit`; that exact witness then
passed 10/10 sequentially and in the repeated 210/210 replay, consistent with
the exact full gate. The intermittent observation remains disclosed but is not
currently a reproducible owning defect.

A real local, shell-backed tmux journey used a unique named Fresh daemon and
isolated XDG runtime/state/config directories. A dirty `HSF1_DAEMON_EDIT`
buffer rendered before palette-driven Detach, the daemon remained listed with
no client, and the dirty buffer rendered again after reattach. The daemon, tmux
session, and temporary state were explicitly cleaned up. This proves a local
daemon journey only, not cross-host persistence.

Justin's accepted real iPhone/Mosh screenshot at
`/var/folders/0n/dytjq2w52hq64qhln6r5_pcm0000gn/T/codex-clipboard-Acx3od.png`
is recorded as real Mosh presentation evidence (923x2000, SHA-256
`96132743b034ef4525a8957d8933459f9b3bd130369595de4a8b5ca9b3fe559b`).
His judgment was **“Gorgeous!”** This is not recast as a coding-session dogfood
pass or a real SSH filesystem/process pass. Linux, Windows/ConPTY, real SSH,
other terminal emulators, and sustained coding remain unexercised.

The current source-neutral audit packet, exact commands/results, inspected
artifacts, platform boundaries, and open-defect ledger are in
`docs/desktop-shell/daily-driver-qualification.md`. Verdict remains
**CONDITIONAL / NO-GO**. Do not complete HSF1 or dispatch #3BDF: the substantive
real coding-session threshold/allowed defect threshold and Justin/root's
explicit cutover GO remain Tier-C. The required independent Sol-medium audit
must review the committed packet; this authoring pass does not self-certify it.

## 2026-07-25 independent source-neutral audit

**PASS for the deterministic evidence packet; CONDITIONAL / NO-GO remains the
product verdict.** A separate Sol-medium audit at `ce86cb306` verified that the
full-gated source `e7585799f`, accepted candidate `92c78975c`, dispatch base
`82236f45d`, and current evidence HEAD have identical product/test bytes. The
auditor independently reran the three rendered daily-driver journeys (3/3),
confirmed their same-fixture legacy-shell discrimination, matched the Mosh
screenshot's 923x2000 dimensions and SHA-256, and preserved its
presentation-only claim boundary.

The audit initially returned REWORK because the daemon command ledger contained
a placeholder instead of the promised replayable transcript. The evidence
author recovered the exact original shell/tmux transcript without adding a new
claim. The auditor replayed it with fresh isolated XDG/project paths and unique
daemon/tmux names: initial render, dirty `HSF1_DAEMON_EDIT`, palette Detach,
client return, daemon liveness, dirty reattach, explicit kill, and absence from
the isolated daemon list all passed. The trap removed the audit tmux session and
temporary tree. The exact transcript and observed boundary are now durable in
`docs/desktop-shell/daily-driver-qualification.md`.

No hidden correctness or visual-contract failure was found. The disclosed
terminal scroll-selection concurrency miss remains OBSERVE rather than being
erased or promoted without reproduction. No human coding session or cutover GO
is fabricated. #HSF1 therefore remains active and #3BDF blocked solely on the
Tier-C substantive-session duration/defect threshold, the actual recorded
desktop-default session, and Justin/root's explicit GO/NO-GO.

## 2026-07-26 final accepted-shell refresh

Qualification repinned to integrated product base `e814356d1` and test-only
witness candidate `01b23d3b7`. Focused owners are green for the continuous
frame, Explore, Find (14/14), Changes (8/8), Output/Issues/Terminal, the
vertical terminal rail, layout geometry (69/69), and the 20 active visual
journeys. Direct review covered the final #7KVH, #QYFD, #K16H, #VYAF, and #CFCX
artifacts plus Justin's real populated Issues/TypeScript/LSP iPhone/Mosh
screenshot. His integrated verdict “honestly, gd amazing” is recorded as real
product acceptance, not silent permission to delete the rollback shell.

Four bounded test-only commits refresh observers that still reconstructed
pre-frame geometry, expected the removed flat Search/Replace utility tab,
hard-coded the old Explorer viewport height, or waited for the removed literal
`File Explorer` title. Production source and plugin bytes are unchanged.

Two exact locked attempts are preserved but invalid: run
`2ebaecf8-e218-4a13-8591-38470db59f63` was contaminated by concurrent focused
recompilation and interrupted after 3,880/8,597; clean run
`bfea5728-d03d-4e05-8704-21e3f5aa8518` was stopped after stale title waits held
three tests beyond 120 seconds, at 3,834/8,597. Neither is claimed as a gate.

The corrected 13-owner replay (run
`b619ee4f-d196-46c7-ba1a-4c1796c8a386`) passed 11 and exposed two genuine
Markdown compose overflow failures. One overflows the narrowed editor after
opening the accepted sidebar at 90 columns; the other already overflows the
continuous editor frame at 120 columns. #8AKZ owns the product correction and
blocks HSF1. Verdict is **NO-GO**; do not dispatch #3BDF or claim a final exact
gate until #8AKZ is integrated and the locked matrix is rerun alone.

## 2026-07-27 definitive deterministic refresh

#8AKZ and #TNBM are complete. The accepted shell product base is `e814356d1`,
the final product-behavior change is #8AKZ at `ccabdc452`, and the definitive
qualification code/test tip is `648658447`. Exact locked run
`40b30f9f-448a-464a-8aab-e67a6f55c7c8` started from that clean committed tip
and passed all 8,599 tests with 171 skipped, no failures or timeouts, in
557.052 seconds.

Independent review first corrected two wrapping witnesses that double-counted
scrollbar width, a stale-cell scan that omitted the cached right edge, and
active-content geometry that selected by buffer identity rather than focused
leaf. A same-buffer/two-leaf regression now proves distinct focused geometry.
Second review then rejected the widened stale-cell result as vacuous because it
scanned zero rows and cells. The final witness seeds a long viewport, replaces
it with two short lines, mouse-scrolls past EOF, locates the last real row by
the rendered Ctrl+End cursor, and requires nonzero row/cell counts plus the
right edge. It observed 18 blank rows, 1,386 cells, and column 77 and passed in
the definitive gate.

Evidence/ledger tips `1cf9482ee` and integrated `1fa8b0ee8` descend from the
gated tip. `git diff --quiet 648658447..1fa8b0ee8 -- crates Cargo.toml
Cargo.lock` exits zero; only Planner paths differ. Root's combined-tree focused
run `77668ec4-251a-4ffd-9800-d4f27cab3e20` passed the corrected witness 1/1.
This final source-neutral refresh independently replayed daily-driver 3/3 and
the corrected witness 1/1 on `1fa8b0ee8`, so no ceremonial second full gate is
needed.

The deterministic evidence is green and all concrete blockers are cleared.
The verdict remains **CONDITIONAL / NO-GO** because the remaining gates are
human: Justin has not ratified or completed a substantive dogfood contract and
Justin/root has not explicitly authorized legacy-shell deletion. Proposed,
not ratified: one recorded 60-minute active desktop-default coding session
covering real edits/saves, real LSP, Find or Changes, a split/tab, UtilityDock
and terminal use, and resize or detach/reattach; allow zero data-loss,
corruption, crash, hang, P0/P1, or unworked-around core-journey P2 defects.
Cosmetic P2/P3 findings require explicit acceptance. The final packet and
audit instructions are in `docs/desktop-shell/daily-driver-qualification.md`.

## 2026-07-28 integrated feedback qualification refresh

Qualification is repinned to clean committed candidate `7e804119c`, which
integrates four bounded daily-driver feedback repairs: #HRHT provisions
`rust-analyzer` through the pinned toolchain; #K7FY ratifies quiet fixed
sidebar/utility selectors and continuous frame joints; #FB2E preserves
protocol-correct Super/Hyper/Meta ingress without a dishonest Command-to-Control
remap; and #RVW1 tightens the measured command-palette filtering path. Justin's
judgment **“I really like everything in broad strokes”** is recorded as broad
product acceptance with those reported defects resolved, not as cutover GO.

The exact locked run
`bd9813aa-b6e3-4d36-8606-e3a00502ab81` ran 8,606 tests in 664.535 seconds:
8,603 passed, three failed, and 173 were skipped; no timeout was reported. All
three failures are in `dock_panel_routing.rs` and search for the obsolete
double-spaced `Output  Issues  Terminal` label after #K7FY intentionally moved
to `Output Issues Terminal`. #VJZR owns that one-file, test-only rebase and now
blocks HSF1. No product or test repair was folded into this qualification
patch. The separate rendered daily-driver replay passed 3/3 in 2.77 seconds.

The Mosh/Super boundary remains explicit: Fresh now parses supported enhanced
keyboard protocols correctly, but Command bindings work over a particular
client/Mosh route only when that route delivers a Super-bearing sequence.
Fresh does not claim that Mosh synthesizes one. The proposed 60-minute active
coding session remains unratified and unrecorded, and Justin/root has not
authorized rollback-shell deletion. Verdict remains **CONDITIONAL / NO-GO**;
#3BDF must not dispatch.

## 2026-07-28 VJZR deterministic closure

#VJZR corrects only the three stale `dock_panel_routing.rs` selector
observers, replacing the obsolete double-spaced full-row literal with ordered
semantic labels while preserving every routing, maximize-target, geometry,
focus, and negative assertion. The base focused run reproduced 0/3; correction
tip `389f52323` passes the same focused set 3/3 in 0.98 seconds.

Exact locked acceptance run `3b00ccc1-443a-41b5-91de-0563d057660b` started
alone from that clean committed tip and passed all 8,606 tests with 173
skipped, two slow, zero failures/timeouts, in 893.137 seconds. No product source
changed. The deterministic blocker is cleared. HSF1 remains **CONDITIONAL /
NO-GO** only because the proposed 60-minute session is unratified/unrecorded
and Justin/root has not issued explicit cutover GO; #3BDF remains blocked.

## 2026-08-03 accepted-polish qualification refresh

Qualification is repinned to clean committed candidate `978a74a13`. This tip
integrates the accepted TTT-rhythm pass (#99CJ), centered desktop quit modal
(#GKVF), and the dogfood-driven tab/sidebar/palette latency repairs (#FRJ1,
#S1QJ, #ZFX5). Justin's live Mosh verdict on the final palette path was
**“absolutely NAILED it!!!”**; that is recorded as real product evidence, not
silently converted into legacy-shell deletion authorization.

The focused qualification pass is green: command palette 77 passed with one
ignored publisher, Explorer 101 passed with five ignored publishers, quit
29/29, daily-driver 3/3, and visual regression 21 passed with 16 intentionally
ignored artifact publishers. The qualification run also found and repaired
three owning-layer gaps instead of waiving them: stale quit-prompt witnesses
(#1BCG), hidden terminal PTY resync after a host resize (#P30C), and the
group-to-buffer geometry transition used by Review Help (#CJRT). #K3A9 disables
animations in the comprehensive palette capture; consecutive focused runs now
emit the same inspected SVG byte-for-byte.

Exact locked run `c416e759-94b9-41a2-bba9-c3e398669ea0` started from the clean
candidate and passed all 8,611 tests, with 174 skipped, no failures or timeouts,
in 453.401 seconds. `cargo fmt -- --check`, `cargo check --all-targets`,
`cargo clippy --all-features --all-targets`, and
`cargo build -p fresh-editor --bin fresh` also pass; existing non-denied
warnings remain disclosed. There is one worktree and no stale agent worktree.

The deterministic and live-feedback evidence is coherent and green. HSF1
nevertheless remains **CONDITIONAL / NO-GO** because Justin/root has not
explicitly declared the accumulated real-use sessions sufficient under a
ratified dogfood threshold and has not issued the explicit GO to delete
`editor.legacy_shell`. #3BDF remains blocked on that product decision only.

# Desktop daily-driver qualification

## Verdict

**CONDITIONAL / NO-GO for legacy-shell deletion.** The deterministic desktop
qualification matrix is green on accepted candidate
`92c78975cf264fa3c0c4f704d8393af3570fb910` (`92c78975c`), including a real
local daemon detach/reattach journey and Justin's accepted real iPhone/Mosh
presentation. That acceptance is visual evidence for the real Mosh terminal
surface; it is not a fabricated coding session, dogfood duration, or real SSH
filesystem/process pass.

#HSF1 remains active and does not unblock #3BDF. The substantive real coding
session threshold, allowed defect threshold, and Justin/root's explicit cutover
GO are Tier-C decisions and remain pending. No GO is issued by this report.

## Candidate and provenance

The evidence branch began at `82236f45d`. Product and test bytes are identical
to the accepted candidate:

```text
git diff --quiet 92c78975c..82236f45d -- crates Cargo.toml Cargo.lock
PASS (exit 0)

git diff --name-only 92c78975c..82236f45d
plans/INDEX.md
plans/STATUS.md
plans/dispatch-log.md
plans/tasks/5JKR-unify-terminal-aware-desktop-background-composition/README.md
```

The exact locked gate already run against source `e7585799f` and recorded on
the identical integrated product at `92c78975c` remains applicable:
`cargo nextest run --locked --all-features --all-targets` passed 8,524 tests,
skipped 165, and had no failures or timeouts (nextest run
`56273503-f83b-4f89-bdbb-896b8428b436`). It was not rerun ceremonially for
this evidence-only pass.

#56C4, #TN80, #PK53, and #5JKR are complete. Their accepted source, repair,
and full-gate findings remain the provenance record; this source-neutral report
does not reinterpret them.

## Environments and boundaries

Recorded on 2026-07-25:

| Fact | Exact value |
|---|---|
| Host | Apple Silicon, `aarch64-apple-darwin` |
| OS | macOS 15.7.2 (24G325), Darwin 24.6.0 |
| Rust | `rustc 1.95.0 (59807616e 2026-04-14)`, LLVM 22.1.2 |
| Cargo | `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` |
| nextest | `cargo-nextest 0.9.137 (75ddba7e9 2026-05-26)` |
| Deterministic terminal | Ratatui `TestBackend`; 120x35, 80x24, 60x16, and 92x40 witnesses |
| Real local lifecycle | tmux 100x32, named Fresh daemon, isolated XDG dirs, no network |
| PTY fixtures | local `portable-pty`, `/bin/cat` and local shell |
| Real presentation | iPhone terminal over Mosh, accepted by Justin as “Gorgeous!” |

The real screenshot is
`/var/folders/0n/dytjq2w52hq64qhln6r5_pcm0000gn/T/codex-clipboard-Acx3od.png`,
a 923x2000 RGBA PNG with SHA-256
`96132743b034ef4525a8957d8933459f9b3bd130369595de4a8b5ca9b3fe559b`.
It visibly contains the terminal-native continuous workbench, Explorer,
document chrome, UtilityDock terminal, and Mosh badge. Justin's “Gorgeous!”
response accepts that presentation.

This pass does not claim Linux, Windows/ConPTY, another terminal emulator,
accessibility tooling, a real SSH filesystem/process authority, cross-host
persistence, or sustained editing. Mosh presentation is exercised; real SSH
filesystem/process authority remains unexercised.

## Qualification matrix

| Area | State | Evidence and boundary |
|---|---|---|
| Desktop default vs rollback shell | PASS | `desktop_default_composes_local_editing_navigation_and_splits` renders the same fixture under the default and `editor.legacy_shell=true`, requiring the continuous desktop Explorer row and boxed legacy title to differ. |
| Cold project, Explorer, edit/save, Quick Open, splits | PASS | The rendered daily-driver journey drives keyboard/mouse/action routes. All 12 preview-tab and 17 split-tab owners pass. |
| Dirty close and Save As lifecycle | PASS | All 25 `buffer_lifecycle` tests pass, including modified close, unnamed Save As, multi-buffer quit-save, cancellation, and dirty-state undo. |
| Search/replace | PASS | All selected Search/Replace owners pass, covering results, replacement, navigation, pointer input, undo, close/reopen, and persistence boundaries. |
| Mock LSP | PASS, bounded | Completion text, diagnostics, and References/Implementation UtilityDock delivery pass with the fake LSP. This is not a real language-server/platform matrix. |
| Tabs and Auto/Compact | PASS | Visual/geometry witnesses plus `toggle_compact_chrome_is_palette_only_and_round_trips_to_auto` prove the session-only action. Auto uses three rows when roomy and one-row survival below 30 rows; Compact forces one row. |
| UtilityDock and terminals | PASS | Daily-driver two-PTY, selected terminal owners, 63 layout/PTY/utility tests, and visual gates cover create/input/mode/selection/copy/scroll/resize/collapse/reveal/MRU/close. |
| Terminal scroll-selection observation | PASS with disclosed intermittent result | The first `-j=4` owner replay passed 209/210; `test_terminal_drag_select_scroll_converts_to_explicit` missed its final predicate once. It then passed 10/10 sequentially, in the repeated 210-test matrix, and in the 8,524-test gate. Preserve the next failure if it recurs. |
| Workspace and terminal restoration | PASS | Four server-session lifecycle tests, restored-terminal focus, terminal scrollback/active-buffer restore, and layout owners pass. |
| Real local daemon detach/reattach | PASS, bounded | A shell-backed tmux journey opened `journey.txt`, rendered dirty `HSF1_DAEMON_EDIT`, detached through the palette, left the daemon listed, and rendered the same edit after reattach. Daemon, tmux, and isolated temp/XDG state were cleaned up. |
| Remote-shaped filesystem | PASS, bounded | Four `remote_fs_test` owners pass against Fresh's deterministic abstraction. This is not a real SSH host. |
| 120x35 / 80x24 / 60x16 / 92x40 | PASS | Daily-driver, 17 visual, 63 layout, and Mosh-like composition witnesses cover modal precedence, pointer routing, survival, restoration, and tab openings. |
| Theme/background integrity | PASS | Terminal, dark, light, high-contrast, custom, palette-independent focus, and exact background oracles pass. |
| Shared TUI scene/action geometry | PASS | Eight `scene_parity` tests with `--features web` prove native geometry export/action cells. Browser UI itself remains outside product scope. |
| Real iPhone/Mosh presentation | PASS, visual only | Justin accepted the screenshot as “Gorgeous!” This does not prove editing depth, remote filesystem behavior, or dogfood duration. |
| Linux, Windows, real SSH, other terminals | UNEXERCISED | No claim is inferred from macOS/TestBackend/Mosh evidence. |
| Substantive coding-session dogfood | UNEXERCISED / Tier-C pending | No session or elapsed idle time is fabricated. |
| Independent source-neutral audit | PASS | A separate Sol-medium audit at `ce86cb306` verified source/test-byte provenance, reran the three rendered journeys, matched the screenshot hash/dimensions, restored and replayed the exact isolated daemon transcript, and found no fabricated dogfood or hidden GO claim. |
| Justin/root cutover decision | NO-GO / Tier-C pending | No explicit legacy-shell deletion GO has been issued. |

## Commands and results

Commands ran in
`/Users/jfirth/projects/fresh/.worktrees/agent-hsf1-final`.

```text
/usr/bin/time -p cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture
PASS: 3 passed, 0 failed, 3343 filtered; test 0.92s; wall 59.46s including artifact-lock/build wait.

/usr/bin/time -p cargo test -p fresh-editor --test e2e_tests visual_regression -- --test-threads=1
PASS: 17 passed, 0 failed, 8 ignored publishers, 3321 filtered; test 16.75s; wall 16.99s.

/usr/bin/time -p cargo test -p fresh-editor --test layout_geometry -- --nocapture
PASS: 63 passed, 0 failed; test 0.71s; wall 5.51s.

/usr/bin/time -p cargo test -p fresh-editor --features web --test scene_parity -- --nocapture
PASS: 8 passed, 0 failed; test 1.50s; wall 40.78s including feature build.

cargo nextest run --locked -j=4 --no-fail-fast -p fresh-editor \
  --test e2e_tests -E '<daily-driver/edit/LSP/terminal/panel/lifecycle/remote owner expression>'
FIRST: 209 passed, 1 failed, 3136 skipped; run 34608859-6d4e-47a8-a0da-e4a0069c1862; wall 16.90s.

for run_index in 1 2 3 4 5 6 7 8 9 10; do
  cargo test -q -p fresh-editor --test e2e_tests \
    test_terminal_drag_select_scroll_converts_to_explicit -- --nocapture
done
PASS: 10/10 sequential repetitions.

<same 210-test nextest expression>
PASS: 210 passed, 0 failed, 3136 skipped; run 7e1a28be-3757-4039-bcbc-48445757d39a; wall 18.14s.

set -eu
journey_root=$(mktemp -d /tmp/fresh-hsf1-daemon.XXXXXX)
runtime_dir="$journey_root/runtime"
state_dir="$journey_root/state"
config_dir="$journey_root/config"
project_dir="$journey_root/project"
mkdir -p "$runtime_dir" "$state_dir" "$config_dir" "$project_dir"
touch "$project_dir/journey.txt"

daemon_name="hsf1-final-$$"
tmux_name="hsf1-final-$$"
binary_path="$PWD/target/debug/fresh"
attach_cmd="env XDG_RUNTIME_DIR='$runtime_dir' XDG_STATE_HOME='$state_dir' XDG_CONFIG_HOME='$config_dir' '$binary_path' -a '$daemon_name' journey.txt"

cleanup() {
  env XDG_RUNTIME_DIR="$runtime_dir" XDG_STATE_HOME="$state_dir" XDG_CONFIG_HOME="$config_dir" "$binary_path" --cmd daemon kill "$daemon_name" >/dev/null 2>&1 || true
  tmux kill-session -t "$tmux_name" >/dev/null 2>&1 || true
  trash "$journey_root" >/dev/null 2>&1 || true
}
trap cleanup EXIT

tmux new-session -d -s "$tmux_name" -x 100 -y 32 -c "$project_dir" zsh
tmux set-option -t "$tmux_name" remain-on-exit on
tmux send-keys -t "$tmux_name" -l "$attach_cmd"
tmux send-keys -t "$tmux_name" Enter

for poll_index in $(seq 1 200); do
  first_frame=$(tmux capture-pane -ep -t "$tmux_name" -S - 2>/dev/null || true)
  printf '%s' "$first_frame" | rg -q 'journey.txt' && break
  [ "$poll_index" -eq 200 ] && exit 1
  sleep 0.05
done

tmux send-keys -t "$tmux_name" -l 'HSF1_DAEMON_EDIT'
for poll_index in $(seq 1 100); do
  edited_frame=$(tmux capture-pane -ep -t "$tmux_name" -S -)
  printf '%s' "$edited_frame" | rg -q 'HSF1_DAEMON_EDIT' && break
  [ "$poll_index" -eq 100 ] && exit 1
  sleep 0.05
done

tmux send-keys -t "$tmux_name" C-p
sleep 0.1
tmux send-keys -t "$tmux_name" -l 'Detach'
for poll_index in $(seq 1 100); do
  palette_frame=$(tmux capture-pane -ep -t "$tmux_name" -S -)
  printf '%s' "$palette_frame" | rg -q '>Detach' && break
  [ "$poll_index" -eq 100 ] && exit 1
  sleep 0.05
done

tmux send-keys -t "$tmux_name" Enter
for poll_index in $(seq 1 200); do
  detached_frame=$(tmux capture-pane -ep -t "$tmux_name" -S - 2>/dev/null || true)
  printf '%s' "$detached_frame" | rg -q 'Client exit: ServerQuit|Detached from daemon|fresh-hsf1-daemon' && break
  sleep 0.05
done

list_output=$(env XDG_RUNTIME_DIR="$runtime_dir" XDG_STATE_HOME="$state_dir" XDG_CONFIG_HOME="$config_dir" "$binary_path" --cmd daemon list)
printf '%s\n' "$list_output"
printf '%s' "$list_output" | rg -q "$daemon_name"

tmux send-keys -t "$tmux_name" -l "$attach_cmd"
tmux send-keys -t "$tmux_name" Enter
for poll_index in $(seq 1 200); do
  reattached_frame=$(tmux capture-pane -ep -t "$tmux_name" -S - 2>/dev/null || true)
  printf '%s' "$reattached_frame" | rg -q 'HSF1_DAEMON_EDIT' && break
  [ "$poll_index" -eq 200 ] && exit 1
  sleep 0.05
done

printf 'daemon=%s\nfirst_frame=PASS\ndirty_edit=PASS\ndetach_returned_to_shell=PASS\ndaemon_alive=PASS\nreattach_dirty_render=PASS\n' "$daemon_name"

env XDG_RUNTIME_DIR="$runtime_dir" XDG_STATE_HOME="$state_dir" XDG_CONFIG_HOME="$config_dir" "$binary_path" --cmd daemon kill "$daemon_name"
if env XDG_RUNTIME_DIR="$runtime_dir" XDG_STATE_HOME="$state_dir" XDG_CONFIG_HOME="$config_dir" "$binary_path" --cmd daemon list | rg -q "$daemon_name"; then
  exit 1
fi
printf 'cleanup_verified=PASS\n'

PASS: first frame, dirty edit, client return, daemon listed, dirty reattach,
and cleanup. `XDG_CONFIG_HOME` remained an empty isolated directory.

cargo nextest run --locked --all-features --all-targets
REUSED IDENTICAL-SOURCE PASS: 8,524 passed, 165 skipped, zero failures/timeouts; run 56273503-f83b-4f89-bdbb-896b8428b436.

/usr/bin/time -p cargo fmt --all -- --check
PASS; wall 8.40s.

/usr/bin/time -p planner check
PASS; wall 0.07s.
```

The exact 210-test expression was:

```text
test(/^e2e::(daily_driver|toggle_bars|preview_tabs|split_tabs|search_replace|dock_panel_routing|restored_terminal_focus|server_session_lifecycle|remote_fs_test|terminal|terminal_mouse|terminal_panel|buffer_lifecycle)::/)
| test(~test_lsp_completion_popup_text_not_mangled)
| test(~test_lsp_diagnostics_display)
| test(~lsp_actions_deliver_references_and_implementations_to_the_utility_dock)
```

Plugin API/types and schemas were unchanged, so generation/type checks are not
applicable to this evidence-only pass.

## Inspected evidence

- `crates/fresh-editor/docs/visual-regression/TERMINAL_BACKGROUND_5JKR_REVIEW.md`
- `crates/fresh-editor/docs/visual-regression/tests/Terminal_Background_#5JKR_terminal-host-blue-mosh-composition-92x40.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Persistent_Workbench_#56C4_dark-intended-composition-120x35-editor.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Persistent_Workbench_#56C4_dark-constrained-daily-use-80x24-editor.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Persistent_Workbench_#56C4_dark-survival-60x16-editor.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Persistent_Workbench_#56C4_high-contrast-focus-transfer-80x24-bottom-panel.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Transient_Surfaces_#4659_dark-60x16.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Bottom_Panel_#8YZW_Pointer_dark-utility-hierarchy-120x35-bottom-panel.manifest.json`
- `crates/fresh-editor/docs/visual-regression/tests/Utility_Policy_#QPSD_Arbitration_dark-utility-hierarchy-120x35-bottom-panel.manifest.json`
- the real iPhone/Mosh screenshot and hash recorded above

The visual test regenerated a known cursor-cell delta in
`Comprehensive_UI_B_01_state_b.svg`; it was inspected and reverted rather than
accepted. The final evidence diff contains no SVG/snapshot changes.

## Open-defect and cutover ledger

| Item | State | Disposition |
|---|---|---|
| #TN80 coordinates | RESOLVED | Preview promotion and selected coordinate owners pass; #PK53 and the full gate confirm the perimeter. |
| #9XG2 Save As | RESOLVED | All buffer lifecycle owners pass. |
| #A0R2 Quick Open Tab | RESOLVED | Included in the identical-source full gate; no recurrence in daily-driver/modal journeys. |
| #PK53 full residual | RESOLVED | The 8,524/165 exact result supersedes earlier incomplete and 8,516-test checkpoints. |
| Terminal scroll-selection witness | OBSERVE | One concurrency miss followed by 10/10 sequential, clean 210-test replay, and clean full gate. No reproducible owning defect exists in this pass. |
| Coding-session threshold | OPEN TIER-C | Justin must choose and perform the substantive session and define the allowed defect threshold. |
| Independent source-neutral audit | RESOLVED / PASS | Separate worktree audit at `ce86cb306` verified provenance and claim boundaries, reran the rendered journey pack (3/3), independently replayed the restored daemon transcript, and verified cleanup. |
| Explicit cutover GO | OPEN TIER-C | Justin/root must explicitly authorize legacy-shell deletion afterward. |

## Source-neutral audit packet

An auditor can reproduce the evidence without trusting product internals:

1. Check out `92c78975c`; verify the evidence commit changes only this document
   and Planner records.
2. Run the rendered daily-driver journeys and confirm positive legacy-shell
   discrimination.
3. Run the 17 visual, 63 layout, eight shared-scene, and exact 210-test owner
   matrices above.
4. Reuse run `56273503-f83b-4f89-bdbb-896b8428b436` only while product/test
   bytes remain identical.
5. Verify the screenshot dimensions/hash and limit its claim to presentation.
6. Treat real coding dogfood and explicit GO as absent. Do not complete #HSF1
   or dispatch #3BDF from deterministic evidence alone.

The smallest remaining decision request is: **Justin, choose one substantive
desktop-default coding session to perform (suggested minimum: 60 minutes using
editing, navigation, LSP, splits, and the terminal panel) and choose the allowed
cutover defect threshold (suggested: zero data-loss/correctness blockers and no
unworked-around P1 interaction defects).** The separate explicit GO/NO-GO call
follows the recorded session.

## Independent audit verdict

**PASS for the source-neutral evidence packet; overall cutover remains
CONDITIONAL / NO-GO.** A separate Sol-medium audit at evidence HEAD
`ce86cb306` established:

- `e7585799f`, accepted candidate `92c78975c`, dispatch base `82236f45d`,
  and evidence HEAD have identical `crates/`, `Cargo.toml`, and `Cargo.lock`
  bytes. Reusing locked run `56273503-f83b-4f89-bdbb-896b8428b436` is valid.
- The rendered daily-driver pack independently passes 3/3 and contains a
  positive same-fixture `editor.legacy_shell=true` control, rather than a
  model-only assertion that the desktop shell is active.
- The screenshot independently matches the recorded 923x2000 dimensions and
  SHA-256. Its claim remains presentation-only; sustained coding, real SSH,
  Linux, Windows/ConPTY, and other terminal emulators remain unexercised.
- The initially published daemon placeholder was an evidence reproducibility
  defect. The author recovered the exact transcript above without expanding
  its claim, and the auditor replayed it with fresh names and paths: first
  frame, dirty edit, detach return, daemon liveness, dirty reattach, kill, and
  absence from the isolated daemon list all passed. No audit-named tmux or
  temporary state remained.
- The open ledger discloses the one terminal scroll-selection concurrency miss
  and does not invent an owning product defect after its sequential, repeated
  matrix, and exact full-gate passes. It also does not fabricate a dogfood
  session or explicit GO.

Remaining Tier-C gates are unchanged: Justin must ratify the substantive
desktop-default coding-session duration and allowed defect threshold, perform
and record that real-use session, then issue an explicit GO/NO-GO. #HSF1 stays
active and #3BDF stays blocked until then.

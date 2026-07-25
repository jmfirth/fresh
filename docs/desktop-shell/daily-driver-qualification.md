# Desktop daily-driver qualification

## Terminal-background prerequisite (#5JKR)

Corrected candidate source `b7ad75854088738bfcbcd79bb9a85f93273cae88` makes the
terminal-native theme the factory default and resolves the existing
`editor.use_terminal_bg` option as an explicit content-only override. The
fixed Ratatui/style and 16-SVG review pack covers a simulated non-black host,
focused/blurred semantic Explorer selection, editor/Explorer/UtilityDock PTY
continuity, opaque dark/light/high-contrast and paired custom/override intent,
120x35/80x24/60x16, exact resize/collapse restoration, overlay dismissal, and
theme reload. Bounded source gates pass and direct
artifact inspection records PASS in
`crates/fresh-editor/docs/visual-regression/TERMINAL_BACKGROUND_5JKR_REVIEW.md`.

This remains a qualification prerequisite, not a GO: Justin must accept the
live visual result and root must replay the exact locked all-features/all-targets
gate after integration before #5JKR or #HSF1 closes.

## Verdict

**CONDITIONAL / NO-GO for legacy-shell deletion.** Candidate
`d737190d23d1cd42f23ad5882c9e8d9d951e27a4` (`d737190d2`) is the accepted
#56C4 closure and is pinned for this qualification. The new deterministic
desktop-default journeys pass and the canonical TUI visual suite passes, but
the preview-promotion owner witness is not reproducible (#TN80), the human
dogfood window and severity threshold are not ratified or exercised, the
independent source-neutral audit is pending, and Justin/root has not issued a
GO. #HSF1 therefore remains active and must not unblock #3BDF.

This report is source-neutral qualification evidence. The candidate's source,
proof, and live-acceptance provenance remains in Planner task #56C4; this
document does not reinterpret or replace it.

## Local environment

Recorded on 2026-07-25 in the isolated worktree at base
`7ff9f58ac6daccc6eef2c6b8a55e5c7beff18523`:

| Fact | Exact value |
|---|---|
| Host | Apple Silicon, `aarch64-apple-darwin` |
| OS | macOS 15.7.2 (24G325), Darwin 24.6.0 |
| Rust | `rustc 1.95.0 (59807616e 2026-04-14)`, LLVM 22.1.2 |
| Cargo | `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` |
| nextest | `cargo-nextest 0.9.137 (75ddba7e9 2026-05-26)` |
| Harness terminal | Ratatui `TestBackend`; fixed 120x35, 80x24, and 60x16 cells |
| Command environment | `TERM=dumb`, `COLORTERM=`; invoked inside tmux |
| PTY fixture | local `portable-pty`; deterministic `/bin/cat`; no public network |

The command environment is not a claim about a real user's terminal emulator.
macOS, Linux, Windows, real SSH/Mosh, and terminal-emulator coverage are
separate matrix cells and remain unexercised unless named below.

## Evidence states

`PASS` means the named behavior was exercised in this qualification and its
visible assertion passed. `FAIL` means an exercised required witness failed.
`UNEXERCISED` is neither pass nor fail. A row may contain both passing slices
and an unexercised or failing slice; its gate result follows the weakest
required slice.

| Area | State | Evidence and boundary |
|---|---|---|
| Desktop-default discrimination | PASS | `desktop_default_composes_local_editing_navigation_and_splits` renders the same fixture under default and `editor.legacy_shell=true`; it requires the default's continuous row-2 Explorer identity and the legacy control's boxed row-1 title. If the default flips to legacy, the rendered positions become equal and the test fails. |
| Cold local edit/save, Explorer pointer preview, Quick Open, horizontal/vertical splits | PASS | The same journey uses mouse clicks, typed editing, Save, Ctrl+P file mode, and split actions; assertions are rendered text/tab surfaces only. |
| Preview promotion owner gate | FAIL | `preview_tabs::editing_preview_promotes_it_to_permanent` fails standalone and under nextest: the product frame visibly contains the promoted `alpha.txt` tab and dirty marker, but its stale row reader returns mojibake (`Ã...pha.txt...`). Tracked by #TN80; no product code was changed. |
| Dirty close; tab overflow/close/reorder | UNEXERCISED in this run | Focused owner tests exist (`split_tabs`, canonical 80x24 overflow), but the full owner set was not separately replayed before this report. Canonical overflow itself passed below. |
| Search/replace | PASS | `search_replace::test_search_replace_executes_replacement` passed using the production plugin/panel flow. |
| Mock-LSP completion and diagnostics | PASS | `lsp::test_lsp_completion_popup_text_not_mangled` and `lsp::test_lsp_diagnostics_display` passed. |
| Mock-LSP References/Implementation routing | PASS | `plugins::lsp_find_references::lsp_actions_deliver_references_and_implementations_to_the_utility_dock` passed. |
| Two terminals, terminal input, bottom-panel collapse/reveal, identity across resize | PASS | `desktop_default_composes_two_terminals_and_survival_restoration` creates two live `/bin/cat` PTYs, renders distinct markers, collapses the panel at 60x16, restores at 120x35, and pointer-selects the first still-live target. |
| Terminal selection/copy/scroll; active/inactive/final close; heterogeneous MRU arbitration | UNEXERCISED in this run | Committed #8YZW pointer and #QPSD arbitration artifacts were inspected, but their ignored publishers are artifact writers rather than ordinary gates. Focused behavioral owner tests remain required in the final rerun. |
| Direct workspace/sidebar restoration | PASS | Both `explorer_closed_state_survives_relaunch` and `explorer_open_state_survives_relaunch` passed; `server_session_lifecycle::test_editor_server_initialize_restores_workspace` passed. |
| Restored terminal history/live focus | PASS | `restored_terminal_focus::test_focusing_restored_terminal_activates_terminal_mode` passed. |
| Daemon detach/reattach | UNEXERCISED | No real daemon process was started by this deterministic slice. Do not infer pass from direct server initialization. |
| SSH-shaped filesystem/process abstraction | PASS, bounded | `remote_fs_test::test_remote_file_explorer_anchored_at_working_dir` passed against Fresh's test abstraction. No public SSH endpoint was used. |
| 120x35 / 80x24 / 60x16, modal precedence, pointer, restoration | PASS | All three `daily_driver` journeys plus canonical constrained, modal-click, palette-independent focus, panel-focus, and survival tests passed. |
| Quick Open outside-click policy | PASS | `prompt::quick_open_swallows_outside_clicks_before_all_underlying_surfaces` constructs painted editor, Explorer, UtilityDock, status, and inactive-tab targets through public actions. Clicks over all five retain the visible Quick Open query and Esc restores the exact prior frame. The distinct #8JD8 goto-line witness still proves preview restoration and keyboard commit. |
| UtilityDock maximize policy | PASS | `dock_panel_routing::test_utility_dock_maximize_is_rejected_without_layout_or_focus_change` invokes Toggle Maximize Split through Quick Open while Search/Replace owns focus. The visible `Cannot maximize the utility dock` status appears, editor/panel rows and maximize glyph remain unchanged, and subsequent typing still paints in the Search field. |
| Dark/light/high-contrast presentation integrity | PASS, deterministic | The 15 non-ignored `visual_regression` tests passed; representative committed dark/light/high-contrast artifacts were directly inspected as listed below. |
| Linux, Windows, and real terminal emulators | UNEXERCISED | This run is macOS TestBackend only. Unix-only PTY tests are ignored on Windows by design. |
| Real SSH/Mosh | UNEXERCISED | Public network and real remote hosts are outside the deterministic gate. |
| Justin-ratified dogfood window | UNEXERCISED / PENDING | Duration and allowed defect threshold remain an open human decision. No sessions or elapsed idle time are fabricated here. |
| Independent Sol-medium source-neutral audit | UNEXERCISED / PENDING | Required after the evidence commit is available. |
| Justin/root final judgment | NO-GO / PENDING | No explicit GO has been issued. |

## Commands and results

Commands were run from the assigned worktree. Browser/web-ui output is outside
the TUI product gate, but no failure is hidden here.

```text
/usr/bin/time -p cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture
PASS: 3 passed, 0 failed, 3338 filtered out; test 0.83s; wall 1.07s

/usr/bin/time -p cargo test -p fresh-editor --test e2e_tests visual_regression -- --test-threads=1
PASS: 15 passed, 0 failed, 7 ignored artifact publishers, 3319 filtered out;
test 5.40s; wall 5.64s

/usr/bin/time -p cargo nextest run -j=4 --no-fail-fast --locked -p fresh-editor --test e2e_tests -E 'test(~test_lsp_completion_popup_text_not_mangled) | test(~test_lsp_diagnostics_display) | test(~lsp_actions_deliver_references_and_implementations_to_the_utility_dock) | test(~test_search_replace_executes_replacement) | test(~test_file_explorer_border_drag_resizes) | test(~editing_preview_promotes_it_to_permanent) | test(~test_close_tab_prompts_for_modified_buffer) | test(~test_focusing_restored_terminal_activates_terminal_mode) | test(~explorer_closed_state_survives_relaunch) | test(~explorer_open_state_survives_relaunch) | test(~test_editor_server_initialize_restores_workspace) | test(~test_remote_file_explorer_anchored_at_working_dir)'
FAIL: 10 passed, 1 failed, 3330 skipped; wall 2.32s.
Failure: e2e::preview_tabs::editing_preview_promotes_it_to_permanent.

cargo test -p fresh-editor --test e2e_tests editing_preview_promotes_it_to_permanent -- --nocapture
FAIL: 0 passed, 1 failed, 3340 filtered out; reproduced standalone in 0.31s.

/usr/bin/time -p cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
INCOMPLETE / FAIL: after a 95s all-features build, 3,651/8,515 tests ran:
3,628 passed (1 leaky), 23 failed, 164 skipped. Four tests remained running
for 62-102s and were killed when the run was interrupted; 4,864 tests did not
run. Test execution 144.061s; command wall 273.98s. The failures and waits
cluster in stale rendered row/text/pointer witnesses and are assigned to #TN80;
the full gate is not claimed as passed.

/usr/bin/time -p cargo fmt --all -- --check
PASS; wall 4.76s.

/usr/bin/time -p cargo test -p fresh-editor --test e2e_tests daily_driver -- --nocapture
PASS: 3 passed, 0 failed, 3338 filtered out; test 0.87s; wall 1.15s.

/usr/bin/time -p planner check
PASS; wall 0.01s.

#8JD8 bounded policy-witness reconciliation on base
`94b055a270b54fde824ee085c8d1b836229e875e`:

cargo test -p fresh-editor --test e2e_tests \
  test_quick_open_goto_line_outside_click_is_consumed_and_escape_restores -- --nocapture
PASS: 1 passed, 0 failed, 3340 filtered out; test 0.40s.

cargo test -p fresh-editor --test e2e_tests \
  test_utility_dock_maximize_is_rejected_without_layout_or_focus_change -- --nocapture
PASS: 1 passed, 0 failed, 3340 filtered out; test 0.42s.

cargo nextest run --locked -j=4 -p fresh-editor --test e2e_tests \
  -E '<the exact two #8JD8 replacements>'
PASS: 2 passed, 0 failed, 3339 skipped; wall 0.452s.

cargo nextest run --locked -j=4 -p fresh-editor --test e2e_tests \
  -E '<canonical rendered modal precedence, three split-maximize tests, \
      all three dock-panel-routing tests, and all three daily_driver tests>'
PASS: 10 passed, 0 failed, 3331 skipped; wall 1.335s.

cargo fmt --all -- --check
PASS.

The full locked all-features/all-targets gate was deliberately deferred for
#8JD8: #STGF still owns seven known current-contract failures (three quit-save
and four palette keyboard/tab witnesses). A neighboring replay also found the
deterministic model-state setup failure now tracked by #8G72. This bounded
evidence does not claim that gate is green; both follow-ups must reconcile
their witnesses before the full replay.

#8G72 rendered Quick Open modality reconciliation on base
`47266a2c066c3471abaf31b99c7e3e90a4ab16ad`:

cargo test -p fresh-editor --test e2e_tests \
  quick_open_swallows_outside_clicks_before_all_underlying_surfaces -- --nocapture
PASS: 1 passed, 0 failed, 3340 filtered out; test 0.55s.

cargo nextest run --locked -j=4 -p fresh-editor --test e2e_tests \
  -E '<#8G72 exact witness, #8JD8 goto-line witness, canonical palette \
      modal-click witness, and daily_driver modal journey>'
PASS: 4 passed, 0 failed, 3337 skipped; wall 0.645s.

cargo fmt --all -- --check
PASS.

planner check
PASS.

No product source or visual baseline changed. The full locked
all-features/all-targets gate remains deliberately deferred until #STGF, which
owns the remaining known policy-witness reconciliation before #TN80's combined
replay.

#STGF data-safety triage on base
`a29b744514c02e9d19c2acd09ac9454baef888ec`:

cargo test -p fresh-editor --test e2e_tests \
  test_quit_save_chains_save_as_for_unnamed_buffer -- --nocapture
FAIL: 0 passed, 1 failed, 3340 filtered out; test 0.31s. `Ctrl+Q`, `s`,
`Enter` consumes the visible quit confirmation, leaves the editor running and
the dirty unnamed content visible, but paints no Save As surface.

Source tracing identifies a production lifecycle defect: the quit-save chain
creates `PromptType::SaveFileAs` without the `FileOpenState` required by the
desktop Save As renderer and input route. P0 #9XG2 owns the correction and the
existing three quit-save witnesses preserve the public reproducer. #STGF
bailed and is blocked; its palette reconciliation and validation matrix were
not run, and no production source or witness was changed.

#9XG2 Save As lifecycle correction on base
`d281b8a2a8ace9bf5750a6d7e64963bb3763ab67`:

cargo nextest run --locked -p fresh-editor --test e2e_tests -j 4 \
  -E 'test(/quit_save_chain/)'
BASELINE FAIL: 0 passed, 3 failed, 3338 skipped; each public journey consumed
the quit confirmation but rendered no Save As continuation.
CORRECTED PASS: 3 passed, 0 failed, 3338 skipped; wall 0.581s. The single and
multiple unnamed-buffer journeys visibly chain Save As, write each distinct
content, and quit only after the final write; Escape keeps the editor open and
the dirty content retained.

cargo nextest run --locked -p fresh-editor --test e2e_tests -j 4 \
  -E '<ordinary unnamed Save, explicit Save As, and prompt cancel owners>'
PASS: 3 passed, 0 failed, 3338 skipped; wall 0.314s.

cargo nextest run --locked -p fresh-editor --test e2e_tests -j 4 \
  -E 'test(/^e2e::buffer_lifecycle::/)'
PASS: 25 passed, 0 failed, 3316 skipped; wall 1.443s.

cargo nextest run --locked -p fresh-editor --test e2e_tests -j 4 \
  -E 'test(/^e2e::daily_driver::/)'
PASS: 3 passed, 0 failed, 3338 skipped; wall 0.870s.

cargo fmt --all -- --check
PASS.

planner check
PASS.

The fix introduces one `start_save_as_prompt` lifecycle entry point that
creates the prompt and its required `FileOpenState` together. Ordinary Save,
explicit Save As, unnamed save-and-close, and quit-save chaining all use it;
existing cancellation remains the sole cleanup authority for browser state and
the pending quit queue. The full locked all-features/all-targets suite was
deliberately deferred: #STGF still owns four known palette interaction
failures, and its combined replay follows this unblock.

#STGF palette resume on base `09b803085`:

cargo nextest run --locked -j=4 -p fresh-editor --test e2e_tests \
  -E '<the three exact quit-save witnesses>'
PASS: 3 passed, 0 failed, 3338 skipped; wall 0.548s. The #9XG2 correction
remains green.

cargo nextest run --locked -j=4 -p fresh-editor --test e2e_tests \
  -E '<the four exact STGF command-palette witnesses>'
FAIL: 0 passed, 4 failed, 3337 skipped; wall 0.138s. The viewport witness
retains its stale fixed-ten-row assumption. The other three visibly select
enabled `Open File`, `Save File`, or `Undo`, but Tab leaves the lowercase query
unchanged.

The Tab failures are a production regression tracked by P0 #A0R2, not a no-op
contract to encode. Quick Open documents Tab acceptance and overlay as
presentation-only; the broad overlay no-op originated as a Live-Grep-specific
guard against copying opaque Finder ids. #STGF bailed without changing source
or witnesses; the viewport reconciliation and remaining/full gates await the
owning correction.

#A0R2 semantic Tab correction on base `2ea3ba650`:

cargo nextest run --locked -j=4 -p fresh-editor --test e2e_tests \
  -E '<three exact STGF Tab witnesses plus Live Grep Tab regression>'
PASS: 4 passed, 0 failed, 3338 skipped; wall 1.251s. Quick Open visibly
accepts selected enabled Open File and Save File labels, preserves the `>`
prefix, and retains keyboard input focus. A uniquely selected disabled Focus
Editor row remains unaccepted on Tab and produces a rendered not-available
rejection on Enter. Live Grep retains its visible query instead of copying
Finder's opaque selected id.

cargo nextest run --locked --no-fail-fast -j=4 -p fresh-editor \
  --test e2e_tests -E '<full command_palette and live_grep owners, #8JD8/#8G72 \
  modal witnesses, and daily_driver; excluding only STGF viewport witness>'
PASS: 73 passed, 0 failed, 3269 skipped; wall 6.415s. The unexcluded full
command-palette attempt reproduced only
`test_command_palette_keyboard_nav_inside_viewport_does_not_scroll`, the
documented STGF-owned stale fixed-row witness; A0R2 did not alter it.

cargo check --all-targets
PASS.

cargo clippy --all-features --all-targets
PASS with pre-existing warnings outside the A0R2 diff.

cargo fmt --all -- --check
PASS.

The correction replaces the presentation-only `Prompt::overlay` input branch
with one `PromptType::tab_suggestion_behavior` semantic policy. Quick Open
accepts completion values; Live Grep preserves its query because its Finder
values are opaque identity. The full 8,500-test locked gate remains STGF-owned
after its separate viewport-witness reconciliation.

#STGF painted-viewport reconciliation on base `59a441fb0`:

cargo nextest run -j=4 --locked -p fresh-editor --test e2e_tests \
  -E '<the seven exact original STGF witnesses>'
PASS: 7 passed, 0 failed, 3335 skipped; wall 0.611s.

cargo nextest run -j=4 --locked -p fresh-editor --test e2e_tests \
  -E '<full command_palette, buffer_lifecycle, nonignored live_grep, \
      #8JD8/#8G72 modality replacements, and daily_driver>'
PASS: 99 passed, 0 failed, 3243 skipped; wall 7.469s.

cargo fmt --all -- --check
PASS.

/usr/bin/time -p cargo nextest run -j=4 --no-fail-fast --locked \
  --all-features --all-targets
FAIL after completion: 8,516 tests scheduled across 64 binaries, 164 skipped;
nextest run id `4183e3f3-420d-4317-8adb-2484e787055e`; wall 3,322.84s
(user 4,094.16s, sys 263.51s). The 838,107-character captured output lost its
aggregate final status line to transport truncation, so no exact pass/fail
count is inferred. Observed residuals span gutter/live-diff/review/theme-editor
plugins, search-replace, terminal/context menus, prompt/rendering/current-line/
scroll/search/settings/theme/toggle-bars/unicode/window-switch E2E, CRLF syntax
integration, scene parity, and migrated semantic wrap/recenter/diff-scroll
tests, with many 180s timeouts. P0 #PK53 owns machine-readable classification
and restoration of this independent full-gate residual.

The viewport witness itself now derives its boundary from the painted title,
input separator, and bottom border. It proves no scroll through the last
painted selection and minimal scroll on the next Down without encoding the
currently observed 11-row card height. The full gate also generated an
unintended `Comprehensive_UI_B_01_state_b.svg` cursor/cell delta; it was
reverted rather than accepted.
```

Plugin API/types and schemas were not changed, so plugin type generation was
not applicable to this patch.

## Directly inspected committed artifacts

The following SVGs were rasterized locally only for inspection; no baseline was
regenerated or accepted. Inspection confirmed continuous sidebar/workbench
axes, selected-tab depth, subordinate panel ownership, editor-first survival,
and bounded modal hierarchy. The 80x24 high-contrast scene retains a prominent
semantic `LSP (off)` status segment but does not reinstate the rejected focused
tab slab.

- `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_dark-intended-composition-120x35-editor_01_editor_focused.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_dark-utility-hierarchy-120x35-bottom-panel_01_bottom-panel_focused.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_dark-constrained-daily-use-80x24-editor_01_editor_focused.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_dark-survival-60x16-editor_01_editor_focused.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Persistent_Workbench_#56C4_light-modality-120x35-command-palette_01_command-palette_focused.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Transient_Surfaces_#4659_dark-60x16_01_file_picker_survival.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Bottom_Panel_#8YZW_Pointer_dark-utility-hierarchy-120x35-bottom-panel_04_separator_dragged_to_minimum.svg`
- `crates/fresh-editor/docs/visual-regression/screenshots/Utility_Policy_#QPSD_Arbitration_dark-utility-hierarchy-120x35-bottom-panel_04_references_closed_mru_problems.svg`

## Open-defect ledger

| ID | Severity for cutover | Reproduction | Owner / disposition |
|---|---|---|---|
| #TN80 | Evidence blocker, bounded | Cached-geometry/OSC-safe extraction repairs removed the preview-tab and coordinate hangs. Its bounded replay excluding the two #8JD8 policy fossils passed 142 tests and left the seven fast #STGF contract mismatches. | Close after #8JD8 and #STGF reconcile their policy witnesses and the combined gate is replayed. |
| #8JD8 | Resolved evidence mismatch | The goto-line click witness expected an outside modal click to commit to the buffer, and the file-reveal witness attempted to maximize UtilityDock despite the accepted rejection policy. Both are replaced by discriminating rendered-output journeys for the accepted contracts; standalone, parallel, and neighboring policy matrices pass. | Complete this evidence reconciliation; no production behavior changed. |
| #STGF | Evidence blocker | All seven original witnesses and the 99-test owner matrix pass; the viewport boundary is derived from painted card geometry. Its required full locked gate completed but exposed #PK53. | Keep blocked until #PK53 restores the exact full gate; then replay and complete. |
| #9XG2 | Resolved production correctness blocker | The quit-save chain created `PromptType::SaveFileAs` without the `FileOpenState` required by desktop rendering/input. One lifecycle entry point now initializes both for every Save As route; the three public data-safety reproducers and owner matrices pass. | Complete and unblock #STGF; retain the public witnesses. |
| #A0R2 | P0 production interaction blocker | Desktop Quick Open inherited a broad overlay Tab no-op that was introduced specifically for Live Grep opaque result ids. Enabled selected commands remain painted but cannot be accepted with the documented Tab route. | Restore Quick Open enabled acceptance and disabled rejection/skip while preserving Live Grep query protection, then unblock #STGF. |
| #PK53 | P0 full-gate blocker | The post-STGF exact all-features/all-targets run scheduled 8,516 tests and completed in 3,322.84s, exposing broad rendered/theme/semantic failures and many 180s timeouts outside the green STGF owner matrix. | Produce machine-readable aggregate evidence, split systemic causes from stale witnesses, and restore the exact locked gate. |
| #8G72 | Resolved evidence mismatch | The stale witness inspected internal tab/split/sidebar/status state and panicked before modality. Its replacement creates all required regions through public keyboard/mouse actions, derives five targets from painted text, proves every click leaves Quick Open's rendered query in keyboard ownership, and requires Esc to restore the exact prior frame. Standalone and parallel neighboring modal gates pass. | Complete this evidence reconciliation; no production behavior changed. |

The three new composition journeys and direct artifact inspection found no
production correctness or visual-contract defect in their exercised scope.
#STGF subsequently found the distinct #9XG2 Save As lifecycle defect and #A0R2
Quick Open Tab regression. Neither statement averages away #TN80 or converts
unexercised cells to pass.

## Known limitations and remaining gate

- The source-neutral journey layer intentionally orchestrates existing public
  actions and rendered output; exhaustive semantics remain in their focused
  owner modules.
- `/bin/cat` proves live local PTY identity and presentation survival, not shell
  startup files, job control, every terminal emulator, or Windows ConPTY.
- TestBackend fixed-cell results do not substitute for a real human terminal
  session, Mosh/SSH transport, accessibility judgment, or sustained editing.
- Browser parity and browser-only failures are outside this fork's cutover
  scope.
- The legacy shell remains required until #TN80 is closed, the deterministic
  matrix is replayed, the independent audit passes, Justin ratifies and
  completes the dogfood threshold, and Justin/root explicitly issues GO.

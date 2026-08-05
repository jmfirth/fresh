# Project Status

## 2026-07-23

- Product direction ratified: this is a hard product/UX fork with an upstream-tracking editor core. The desktop shell is the destination; the old Fresh shell is temporary migration scaffolding, not a permanent parallel layout.
- Wave 1 closed: `ShellLayout` is the pure, cached outer-geometry authority;
  deterministic legacy terminal/split and rendered-coordinate witnesses protect
  migration; the pinned TTT evidence dossier and independently reviewed visual
  constitution are complete.
- The visual constitution fixes the destination silhouette: compact adaptive
  desktop tabs, a workbench-width bottom panel backed by the existing
  `UtilityDock` leaf, editor-first axis-aware auto-collapse, and explicit
  120x35/80x24/60x16 proof scenes.
- Wave 2 closed: relayout and PTY sizing, semantic web-scene export, and
  file-explorer paint/pointer routing now consume authoritative rendered
  geometry. The canonical visual-review manifest path is typed, auditable,
  harness-neutral, and covered by combined-tree gates.
- Wave 3 closed: the canonical 120x35/80x24/60x16 review fixture and
  behavior-only `BottomPanelPresentation` state are integrated. Desired/effective
  panel visibility, focus-safe survival collapse, singleton utility routing,
  persisted row preference, and symmetric terminal focus transitions are
  composition-tested together.
- Wave 4 closed: #ETV8 delivers the first coherent visible desktop workbench
  frame as the default shell. Its continuous sidebar, semantic compact tabs,
  prioritized status, centered modal Quick Open, editor-first survival, and
  non-color focus grammar share authoritative TUI/mouse/PTY/web geometry. The
  permanent 9-dark/3-light review pack passed independent source review and a
  19/20 visual critique. The retained `editor.legacy_shell` escape hatch is
  temporary P4 scaffolding tracked for deletion by #3BDF.
- Wave 5 closed: #8YZW turns the existing UtilityDock into the terminal-first
  desktop bottom panel. Its one-row semantic tab header has a stable `+` / `▾`
  action rail, nondestructive collapse, shared native/web geometry, exact PTY
  resize and mouse translation, pointer-driven evidence, and editor-first
  survival. Independent source review passed and visual review scored 19/20.
- Wave 6 closed: #QPSD gives the accepted panel one host-owned utility identity,
  reveal/select/focus, close/MRU, and persistence policy across Terminal,
  Problems, References, Quickfix, Search/Replace, and existing plugin utility
  producers. Source proof passed independent review; the regenerated 13-scene
  visual pack passed independent direct SVG review at 19/20, with every hard
  visual axis at 2/2. The panel’s terminal-first hierarchy and shell silhouette
  remain intact.
- Wave 7 closed: #4659 unifies the existing command row, centered file/project
  picker, anchored popup/context-menu semantics, and explorer transitional
  states under the desktop grammar without a second layout authority. A source
  review caught and the correction proved FileOpenState wheel ownership and
  full overlay-before-terminal modality. The final six-scene pack passed
  independent direct SVG review at 19/20, with all hard visual axes at 2/2.
- Justin's live repo-build review is a decisive persistent-shell NO-GO. The new
  palette and transient surfaces look excellent, but with overlays closed the
  editor still reads as polished Fresh rather than a TTT-class terminal desktop
  application. The prior 19/20 persistent-shell rubric proved coherence but not
  a sufficiently meaningful identity change; that score is superseded.
- #56C4 reopens the P3 persistent workbench as the current critical path. It
  requires an explicit cell-level target checkpoint before production, stronger
  sidebar/tab/split/dock/status region ownership, identical before/after proof,
  and a one-look identity gate that palette-only or subtle chrome cannot pass.
- Justin removed `web-ui` from product and cutover scope. #E070 is cancelled;
  browser parity, pixels, and browser-only failures no longer consume desktop
  shell implementation or qualification effort.
- Three Tier-C calls are ratified: preserve but exclude the Orchestrator widget
  dock from the canonical shell; accept Explorer-only with right placement
  noncanonical; and defer a core Output product. The #HSF1 dogfood threshold and
  #3BDF treatment of legacy status/prompt controls remain open human decisions.
- Work resumed. The ordered tail is #56C4 persistent-workbench correction,
  #HSF1 daily-driver qualification, then #3BDF legacy-shell deletion only after
  an explicit GO.
- Justin's direct TTT/Fresh behavior comparison rejects the entire geometry-first
  #56C4 direction as **WON'T MERGE**. Commits `e8145fc94`, `07a07baa5`,
  `cb49508e8`, and `f2cb8b5a6` proved useful geometry but mistook a rounded
  perimeter and joined rules for TTT's design philosophy. They remain archived
  evidence only and must not be cherry-picked.
- The revised #56C4 target is one quiet desktop editor: near-continuous
  sidebar/editor/panel surfaces, code-first contrast, restrained active-line/
  selection/focus hierarchy, document-owned tabs, sparse square ownership
  edges, matched `▸`/`▾` Explorer carets, and stable composition through splits,
  terminal panels, menus, modals, multicursor, diff, and theme changes. The
  supplied `ttt.png`, `ttt.mp4`, and `fresh-demo2.gif` are the primary visual
  evidence. Palette-only and border-first results are automatic REWORK.
- Sol `high` implemented the revised #56C4 as source `2ba6b04fa`, then closed
  the independent review's bounded schema/light-rail/light-modal findings in
  `ed09688fa` with proof `7ea29537c`. Independent Sol-medium correction review
  passed at handoff `658e232df`, and the branch is integrated. The final pack
  contains 21 directly inspected task SVGs covering the persistent and
  behavioral matrix. Combined-tree fmt, light-rail, 63 geometry/PTY tests, 15
  non-ignored visual tests, and the local binary build pass.
- Justin's live-build judgment is targeted #56C4 **REWORK**: the quiet
  one-surface direction is substantially better, but thin square frame borders,
  composed title areas, a more finished desktop tab silhouette, and consistent
  toolbar/header/action spacing still need a focused presentation pass. Preserve
  the accepted palette, restraint, carets, EOF quieting, semantic contrast, and
  authoritative behavior; do not revive the rejected rounded border assembly.
- Sol's focused chrome refinement is integrated as source `90fd73836`, proof
  `cc828eb87`, and corrected handoff `11e52024b`. It composes the Explorer as a
  sparse square titled rule, gives document and utility tabs surface depth with
  quiet closes and peer separators, and preserves every accepted row/column
  budget. Independent Sol-medium review passed after directly inspecting all
  25 changed SVGs and exercising left/right/narrow pointer geometry. Root gates
  pass: fmt, focused tab/overflow/Explorer tests, 63 geometry/PTY tests, 15
  non-ignored visual tests, Planner validation, and a fresh debug binary build.
  #56C4 remains active for Justin's live-build judgment; #HSF1 remains blocked.
- Justin's constrained Mosh live build accepts the Explorer-frame improvement
  but returns the tab system to targeted **REWORK**. It exposes the real default
  `high-contrast` theme's yellow focused-tab slab, pipe-separated labels,
  crowded action rails, fragmentary left overflow, and inconsistent document/
  utility grammar. The next #56C4 pass treats that screenshot state as primary
  evidence and adds default-theme constrained proof; the accepted sidebar and
  one-surface palette remain fixed.
- The current #56C4 candidate replaces the cramped one-row normal-height strip
  with one aligned two-row chrome band across Explorer, editor splits, and the
  UtilityDock: quiet air plus a selected-tab top edge above, then titles,
  actions, tab sides, and a continuous baseline below. The active side cells
  share the baseline style so the frame visibly joins instead of stopping one
  cell short. Workbenches at 17 rows or fewer retain a deterministic one-row
  survival grammar. Rendering, hit geometry, terminal projection, focused tab
  tests, all 63 layout-geometry tests, and the 15-test non-ignored visual suite
  pass; `target/debug/fresh` is rebuilt for live judgment.
- Justin accepted that live candidate. Final independent Sol-medium review
  passed the visual/provenance matrix but caught a stale fixed-row assumption in
  the shared E2E harness: a real fold-gutter test clicked the wrong line under
  the two-row band. The correction makes harness content/tab/status/prompt
  queries consume cached rendered geometry and passes the original reproducer,
  all 19 folding E2E tests, related fold/cursor scenarios, formatting, and
  Planner validation. Bounded correction re-review returned PASS, including
  60×16 survival and pixel-identical provenance. Justin accepted the live
  candidate; #56C4 closes and unblocks #HSF1 daily-driver qualification.
- Justin's #5JKR terminal-default live review ratified a final normal-height
  refinement: workbenches at 30 rows or more now use three aligned chrome rows
  across Explorer, document splits, and UtilityDock—top edge/air, padded
  identity and actions, then a true `┘ … └` active-tab opening in the shared
  baseline. The accepted two-row form remains at 18–29 rows and one-row
  survival at 17 or fewer. The same adaptive height feeds content layout,
  action hit rows, UtilityDock geometry, and PTY sizing.
- Justin superseded the intermediate density rule after direct live review:
  desktop chrome now has two honest grammars only. `Auto` selects three rows at
  30+ usable workbench rows and the best-effort one-row grammar below that;
  session-only `Compact` forces one row at every size through the unbound
  `Toggle Compact Chrome` palette action. The compact form uses spacing,
  semantic active emphasis/actions, and a quiet underline without half-height
  side glyphs or a fake framed joint. Shell layout publishes the resolved row
  height to Explorer, split paint/hit geometry, UtilityDock, and PTY projection.
- Daily-driver qualification exposed and repaired real unnamed Save As and
  Quick Open Tab regressions plus stale rendered-coordinate witnesses. The
  remaining full-gate residual is isolated under #PK53; bounded owner, modal,
  and daily-driver matrices are green while the exact all-targets gate remains
  in repair.
- #5JKR's corrected terminal-background candidate is ready for live visual
  acceptance at source `b7ad75854`. The factory desktop now uses the
  terminal-native theme;
  the existing `use_terminal_bg` switch is an explicit content-only override,
  and opaque bundled/custom themes remain authoritative by default. Fixed
  exact cell/perimeter witnesses and a directly inspected 16-SVG pack cover a
  non-black host, focused/blurred Explorer selection, editor/Explorer/
  UtilityDock PTY, dark/light/high-contrast/custom-plus-override intent,
  120x35/80x24/60x16, resize/collapse restoration, overlay dismissal, and
  theme reload.
  Bounded fmt/check/clippy/theme/config/render gates pass. Justin's live visual
  acceptance and root's post-integration exact locked gate remain required
  before #5JKR closes and #HSF1 proceeds.
- Session-only harness caveat: this orchestrator still receives a stale
  higher-priority 60-second blocking-wait cap even though Justin removed its
  project source. This is not Fresh policy and must not be copied into
  `AGENTS.md` or `ORCHESTRATOR.md`. A fresh orchestrator should use long,
  interruptible agent waits when its active instruction stack permits them.
- #PK53 closes the independent post-STGF qualification residual. Desktop-shell
  geometry/theme witnesses now consume live layout and palette state, the
  owning file-browser/group-close/review-status/live-diff defects are fixed,
  and the exact locked all-features/all-targets gate passes all 8,516 scheduled
  tests with 164 skipped and no failures or timeouts.
- Justin accepted the integrated #5JKR root build in the real iPhone/Mosh
  environment as **“Gorgeous!”** The terminal-native content plane, legible
  Explorer identity, and padded three-row document/UtilityDock tabs with true
  `┘ … └` baseline openings are now the accepted default. `Auto` falls directly
  to the honest one-row grammar below 30 rows, while the palette-only Compact
  toggle can force it. Independent source/visual review passed, the 19-SVG pack
  was directly inspected, and the exact locked gate passed 8,524 tests with 165
  skipped. #5JKR closes and unblocks final #HSF1 qualification.
- Final #HSF1 deterministic qualification is green on accepted integrated
  candidate `92c78975c`: desktop-default/legacy discrimination, Auto/Compact,
  17 canonical visual tests, 63 layout/geometry/PTY tests, eight shared scene
  tests, and the repeated 210-test edit/LSP/terminal/panel/lifecycle/
  remote-shaped matrix pass. The exact identical-source locked result remains
  8,524 passed and 165 skipped (run
  `56273503-f83b-4f89-bdbb-896b8428b436`). A real local named-daemon journey
  preserved a dirty buffer across palette Detach/reattach and cleaned up all
  isolated state. Justin's **“Gorgeous!”** iPhone/Mosh judgment is recorded as
  real Mosh presentation evidence only—not a coding-session or real SSH
  filesystem pass. #HSF1 remains active and #3BDF remains gated: the
  substantive coding-session threshold/allowed defect threshold and explicit
  Justin/root cutover GO are still Tier-C.
- Independent Sol-medium HSF1 audit passes after catching one evidence-only
  reproducibility gap: the real daemon journey had been summarized with a
  placeholder rather than its exact command transcript. The original transcript
  was recovered, published, and independently replayed with fresh isolated
  state; dirty detach/reattach, daemon liveness, kill, and cleanup all pass.
  Product/test provenance, rendered legacy discrimination, the disclosed
  intermittent witness, and the Mosh presentation-only boundary also pass
  review. The product verdict remains CONDITIONAL / NO-GO pending the Tier-C
  real-use threshold/session and Justin/root's explicit cutover decision.
- Real TypeScript/LSP Mosh dogfood accepts the terminal-native palette and
  popup/editor treatment but identifies the final main composition gap. Justin
  requires one quiet square workspace-body perimeter with menu/status aligned
  as global chrome; real Explore/Find/Changes sidebar modes; stable
  Output/Issues/Terminal utility modes; and vertical terminal-session tabs
  nested inside Terminal. This explicitly supersedes the earlier
  Explorer-only and core-Output-deferral calls without reviving the rejected
  rounded or independently boxed #56C4 direction. #7KVH → #S01H →
  #QYFD/#K16H and #VYAF → #CFCX now precede renewed #HSF1 GO; #3BDF remains
  blocked.
- #7KVH now has a source-complete continuous-frame candidate through
  `12c0ca0bb`: one square body perimeter shares the adaptive chrome's top axis,
  all body consumers use the inset `ShellLayout` rectangles, native context
  menus clamp and hit-test against that body, and Explorer/split/UtilityDock
  axes terminate into the same boundary. Fourteen permanent SVG witnesses span
  120x35, 92x40, 80x24, and 60x16 across the required focus, sidebar, panel,
  prompt, modal, theme, and status-pressure states. Focused geometry, visual,
  scene-parity, formatting, check, and clippy gates are green; the task remains
  active for independent/root review and Justin's live terminal judgment.
  Independent cell review caught and the candidate now corrects two junction
  defects from the first evidence pass: split-to-UtilityDock termination is
  `┴`, and the compact Explorer top divider is `┬`, with left/right-sidebar raw
  witnesses and regenerated/directly inspected review artifacts.
- Justin accepted the integrated #7KVH frame in the real terminal as exactly
  the intended composition. One live-found bright top-rule defect was traced
  to unstyled gap glyphs and corrected in `750e76d09`; the top axis now uses the
  same quiet structural color as the perimeter, with an exact regression
  witness. #7KVH closes. The accepted one-frame/menu/footer grammar is now the
  fixed foundation for #S01H sidebar modes and the subsequent utility modes.
- #S01H closes after independent 20/20 review and Justin's live acceptance.
  The sidebar now presents a real selected `Explore` local mode in the same
  adaptive band as document tabs, borrows the continuous frame as its leading
  edge, and keeps its close action on authoritative paint/input geometry. It
  introduces no inert Find/Changes labels; those now land as real peers under
  #QYFD and #K16H.
- #S01H has a source candidate that replaces the floating `File Explorer`
  title with the real selected `Explore` local mode inside #7KVH's accepted
  adaptive band. Normal chrome shares document tabs' top/identity/open-baseline
  grammar; compact chrome stays flat and one row; mode, optional remote/filter
  context, and the pinned real close action have named geometry in the cached
  `FileExplorerLayout`. The explorer tree engine and row behavior are unchanged,
  right placement mirrors the same relationships, and no inert Find/Changes
  cells or additional vertical row were introduced. Deterministic review proof
  and independent/live acceptance remain before the task can close.
- #VYAF has a corrected source-complete first-class utility-mode candidate at
  `57fe396eb`, with republished proof `26df2d862`. Stable `Output`, `Issues`,
  and `Terminal` selectors now project
  over the singleton UtilityDock while named output channels, diagnostics, and
  live PTYs retain their existing nested identities and QPSD lifecycle. Shared
  paint/input/scene geometry covers the adaptive frame and action rail. A
  directly inspected 23-SVG review matrix spans 120x35, Mosh-like 92x40,
  constrained 80x24, survival 60x16, opaque dark/light, and high-contrast
  themes, plus honest named-Output empty/append/replace and real populated
  diagnostics flows. Independent review's bounded MRU, append scalability,
  hover, constrained allocation, and evidence defects are corrected. #VYAF
  remains active for independent review, integration, and live acceptance;
  vertical terminal-session presentation remains #CFCX.
- Justin's first integrated #VYAF run caught the three palette entries disabled
  outside `Normal` focus despite their terminal-bypass action policy.
  `e2bcef014` makes these application-level selectors executable from Terminal,
  Explorer, and Dock contexts with an exact regression witness. The rebuilt
  binary awaits the corrected live verdict; #VYAF remains active.
- The first adoption-workflow slice closes without expanding into a second
  editor core. #AA1S adds a read-only, authority-aware Workspace Doctor that
  reports trust, environment, active-language LSPs, formatters, and executable
  availability with actionable remediation. #3852 evolves the existing Git Log
  into an all-ref Unicode DAG using Git's own topology lanes while preserving
  live cached diffs and logical commit navigation. #VBHK promotes the scoped
  command to first-class File History, follows renames, resolves from nested
  repositories, and retains an honest empty inspection view for untracked
  files. Fixed 88x24 merge/tag and rename/empty journeys, the 13 existing Git
  Log interaction regressions, the three Doctor journeys, formatting, and
  focused Rust checks pass. Tasks/test workflows (#ZTN9), DAP (#2KVA), and
  basic non-destructive branch/commit workflows (#ZTRT) remain draft follow-ups;
  no mutation surface was added in this slice.
- Justin accepted the corrected #VYAF build in the real iPhone/Mosh session.
  The captured `Issues` mode displays live JavaScript LSP diagnostics inside
  the accepted panel/frame grammar while Output and Terminal remain stable
  peers and the editor composition stays coherent. #VYAF closes and unblocks
  #CFCX; terminal sessions must now nest behind Terminal rather than returning
  to the former flat utility-buffer strip.
- #CFCX has a source-complete vertical Terminal session-rail candidate at
  `d0fcf659c`, with proof `4e22a687b`. Zero/one PTY consumes no rail; plural
  PTYs use one quiet six-cell inset whose cached geometry jointly drives paint,
  pointer, scene export, horizontal scrollbar placement, and PTY grid/mouse
  coordinates.
  Stable ordinals, MRU close fallback, nested palette navigation, truthful
  ten-session overflow, collapse/grow behavior, and existing workspace restore
  are covered by source tests. A directly inspected eight-scene pack spans
  120x35, Mosh-like 92x40, 80x24, 60x16 survival, terminal-native, opaque
  dark/light, high contrast, and overflow states. #CFCX remains active for
  independent review, integration, and Justin's live judgment.
- Independent review scored #CFCX's visuals 19/20 but held the candidate
  because dead scrollback metadata could still masquerade as a live terminal
  session. Correction `011d14ac9` centralizes process-backed live-session
  derivation across rail paint/input/scene, selection/cycling, close MRU, and
  PTY relayout. Semantic tests now cover active and inactive process exit,
  truthful 2→1 and 1→0 rail collapse, stale geometry removal, fresh PTY
  creation after dead scrollback, exact plural workspace restore, and a real
  named-daemon detach/reattach with both terminal identities intact. The
  visual matrix reproduces without pixel changes and daily-driver is 3/3;
  #CFCX remains active for corrected-candidate re-review and live acceptance.
- #K16H has a source-complete persistent Changes-sidebar candidate. Explore
  and Changes are real peers in the accepted adaptive header; repository state
  is grouped as staged, unstaged, and untracked with honest loading, clean,
  non-repository, and actionable error states. Keyboard Enter and pointer
  double-click now enter Fresh's existing Review Diff composite on the exact
  selected Git identity, including truthful deleted-file old-side content;
  closing review returns to the preserved MRU ordinary editor leaf. The only
  index mutation is literal-path, file-scoped stage/unstage through the active
  local or remote `ProcessSpawner`, with real-Git coverage for metacharacter
  paths, rename/copy identities, deletion, dual state, and unborn branches.
  Changes owns mode-aware wheel state through cached renderer geometry while
  Explore remains unchanged. All new UI strings are translated in 14 locales.
  The regenerated seven-scene task pack replaces the obsolete raw-preview
  frame with directly inspected Review Diff evidence. Commit, discard, and
  revert remain deliberately absent; integration and Justin's live judgment
  remain before #K16H closes.
- #QYFD returned to active after independent review rejected its premature
  closure. The correction candidate gives each request an explicit originating
  window/root/authority process context, real debounce and cancellable process
  ownership, separate overlay/sidebar provider state, structured rg/git/grep
  parsing with UTF-8 byte columns, disk-plus-eligible-unsaved-buffer scope, and
  grouped file/match rows. Adversarial tests now exercise simultaneous roots and
  fake authorities, query replacement and mode-close cancellation, overlay
  coexistence, Unicode/colon/space paths, non-Git fallback, no-result, and
  provider-error behavior. Corrected source `f0ab8a3f7` plus adaptive-header
  baseline repair `11c88a3c0`, and regenerated evidence `0a2398ce5` with final
  provenance `4fe9d22c4`, are directly inspected. The eight-step pack includes
  a genuinely populated grouped-results frame and a distinct completed
  no-result frame; all 20 non-ignored visual-regression tests pass.
- #QYFD closes after the hardened integrated candidate passed final independent
  review at `2665f7ae1` and root validation on `desktop-shell`. The final pass
  binds unsaved-buffer reads to the originating window/root across awaits,
  wholly replaces disk projections for modified buffers, fixes grouped-row
  paging and heading activation, preserves colon-bearing paths through ag/ack
  fallbacks, and renders the complete framed `Find` identity on both sidebar
  sides. Fourteen focused Find journeys, five state tests, API transport,
  formatting, build, and the 20-test active visual suite are green; all eight
  task SVGs passed direct review at 9/10. Justin's live judgment of the rebuilt
  integrated result was **“honestly, gd amazing.”** Explore, Find, Changes,
  Output, Issues, Terminal, and the terminal-session rail now form the accepted
  daily-driver shell. #HSF1 is fully unblocked for the explicit cutover GO/NO-GO
  gate before #3BDF removes the legacy shell.
- #8AKZ closes the first HSF1 product blocker: Markdown compose tables now
  reserve the renderer-owned final EOL-cursor cell, reflow through sidebar
  open/close and terminal resize, and retain configured width bounds. Final
  independent review passed after tightening cursor evidence to the exact
  cached content rectangle; 44 compose tests and all three daily-driver
  journeys pass. The subsequent clean locked run
  `4f26e95b-2f09-4683-91a6-b14004903db4` scheduled 8,598 tests: 8,444 passed,
  146 failed, eight timed out, and 171 were skipped. Failures cluster across
  pre-frame rendered-coordinate witnesses (Explorer, gutters/folding,
  scrollbars/wrapping, settings trees, rulers, and migrated semantic fixtures),
  not the corrected compose owners. #TNBM now owns the shared geometry/witness
  rebase and blocks #HSF1; genuine product failures found during that work must
  split into their owning follow-ups. #3BDF remains NO-GO.
- Final #HSF1 refresh preserves Justin's accepted shell judgment but returns
  the deterministic verdict to **NO-GO**. Test-only witness maintenance now
  consumes the accepted continuous-frame geometry, Explore/Find/Changes and
  Output/Issues/Terminal grammars, rendered Explorer viewport, and semantic
  sidebar visibility. Focused frame/sidebar/utility/rail/visual owners are
  green. The corrected 13-owner replay passed 11 and exposed two real Markdown
  compose width failures: tables overflow both the 120-column continuous
  editor frame and the 90-column editor narrowed by the workspace sidebar.
  #8AKZ owns the plugin/layout-cache or resize-notification diagnosis and now
  blocks #HSF1. Two interrupted exact-gate attempts are explicitly invalid and
  preserved in the qualification report; rerun the locked gate alone only
  after #8AKZ integrates. #3BDF remains blocked and no legacy-shell deletion GO
  is inferred from “honestly, gd amazing.”
- #8AKZ and #TNBM now close the final deterministic HSF1 blockers. The
  definitive exact locked run `40b30f9f-448a-464a-8aab-e67a6f55c7c8` from
  clean code/test tip `648658447` passed all 8,599 tests with 171 skipped in
  557.052 seconds. Two independent review rounds corrected scrollbar/right-edge
  observation, same-buffer split geometry, and a vacuous zero-cell
  scroll-clearing witness; the final witness observes 18 blank rows, 1,386
  cells, and cached right-edge column 77. Current integrated tip `1fa8b0ee8`
  differs from the gated tip only in Planner records, and combined-tree run
  `77668ec4-251a-4ffd-9800-d4f27cab3e20` passes that witness 1/1. The accepted
  shell is deterministically qualified, but #HSF1 remains **CONDITIONAL /
  NO-GO** solely for the unratified and unrecorded substantive dogfood contract
  plus Justin/root's explicit cutover decision. #3BDF remains blocked.
- The 2026-07-28 #HSF1 feedback refresh pins integrated candidate
  `7e804119c`. #HRHT, #K7FY, #FB2E, and #RVW1 resolve the reported Rust-LSP
  provisioning, quiet-selector/frame-joint, protocol-correct Command-key, and
  palette-latency defects. Justin's judgment **“I really like everything in
  broad strokes”** is preserved as broad product acceptance, not cutover GO.
  Exact locked run `bd9813aa-b6e3-4d36-8606-e3a00502ab81` ran 8,606 tests in
  664.535 seconds: 8,603 passed, three failed, 173 skipped, and no timeout was
  reported. The three failures are one stale double-spaced utility-selector
  literal in `dock_panel_routing.rs`; pending test-only blocker #VJZR owns the
  repair. Focused daily-driver remains 3/3. Command/Super over Mosh remains
  conditional on the client/transport delivering a Super-bearing sequence;
  no Command-to-Control remap or Mosh delivery claim is made. The 60-minute
  session is still unratified/unrecorded, so #HSF1 remains **CONDITIONAL /
  NO-GO** and #3BDF remains blocked pending #VJZR and explicit human GO.
- #VJZR clears the refreshed deterministic HSF1 blocker at test-only correction
  tip `389f52323`. Its ordered `Output` / `Issues` / `Terminal` observer avoids
  typography-spacing coupling while preserving routing, maximize-target,
  row-geometry, focus, and negative assertions; focused reproduction moved
  from 0/3 to 3/3. Exact locked run
  `3b00ccc1-443a-41b5-91de-0563d057660b` passed all 8,606 tests with 173
  skipped, two slow, zero failures/timeouts, in 893.137 seconds. No product
  source changed. #HSF1 is deterministically green again but remains
  **CONDITIONAL / NO-GO** for the unratified/unrecorded substantive session and
  Justin/root's explicit cutover decision; #3BDF remains blocked.
- #99CJ closes the final TTT comparison-driven chrome-rhythm pass. Document
  tabs now publish and paint symmetric inner padding around their label/close
  content; workspace-sidebar selection is stable bright/bold typography rather
  than a focus-colored tab; and the desktop header ends in separately owned
  `»` mode-overflow and `⋮` Explorer-menu actions, with close available from
  the menu. The full 120x35 proof retains Explore/Find/Changes, 80x24 hides only
  a complete trailing selector behind overflow, and 60x16 preserves the
  editor-first survival grammar. The 21-test active visual suite, 73-test
  Explorer suite, eight Changes journeys, focused pointer flows, layout/tab
  units, formatting, and all-target check pass; review SVGs were inspected
  directly against `ttt.png`.
- #FRJ1 is accepted after dogfood showed the first animation removal was
  necessary but insufficient. Live Firebox logs exposed the remaining owner:
  geometry-neutral tab activation entered the global relayout funnel, which
  reapplied layout and tab visibility across roughly 177 restored windows for
  about 200ms before a 9-23ms render. The corrected path now publishes the new
  active buffer and plugin state without global relayout; genuine split and
  terminal geometry transitions retain it. Justin's real Mosh retest verdict
  was **“nailed it!”**
- #S1QJ closes the analogous sidebar latency. Sidebar reveal, focus,
  mode changes, initialization, expansion, and failure completion now reflow
  only their owning workspace; terminal resize and global dock changes retain
  the all-window layout path. The 101-test Explorer slice and all-target check
  pass; Justin's real Mosh retest found it **“really so much faster now.”**
- #ZFX5 removes the same global-layout amplification from the desktop command
  palette: opening/closing its overlay and filtering suggestions now repaint
  without applying pane or PTY geometry. A deterministic counter witness proves
  zero layout applications across open plus a full query. Realistic fuzzy work
  measures below 0.4ms per character (about 7ms with 2,200 commands); the serial
  palette slice passes 78/78 with one ignored, all-target check passes, and the
  rebuilt binary received Justin's real Mosh verdict: **“absolutely NAILED
  it!!!”**
- #GKVF moves desktop-shell quit decisions out of the command row and into one
  centered editor-wide modal. Clean confirmation and modified-buffer
  save/discard/recover/cancel choices share the legacy path's underlying quit
  semantics, retain localized mnemonics, and work through keyboard navigation,
  direct keys, pointer rows, and Explorer-owned focus. The migration-only
  legacy shell retains its old prompt as a rollback witness.
- The 2026-08-03 coherence/qualification pass pins clean candidate
  `978a74a13`. It integrates accepted chrome rhythm, the desktop quit modal,
  and the tab/sidebar/palette latency work. Qualification repaired stale modal
  witnesses (#1BCG), targeted PTY resync when a hidden terminal is revealed
  (#P30C), group-to-buffer window geometry (#CJRT), and an animation-dependent
  palette SVG (#K3A9). Focused command-palette, Explorer, quit, daily-driver,
  and visual suites are green. Exact locked run
  `c416e759-94b9-41a2-bba9-c3e398669ea0` passes 8,611/8,611 with 174 skipped,
  no failures/timeouts, in 453.401 seconds; fmt, all-target check, all-feature
  clippy, and the Fresh debug build pass. Only the primary worktree remains.
  HSF1 is deterministically green but stays **CONDITIONAL / NO-GO** until
  Justin/root explicitly accepts the accumulated dogfood evidence and issues
  the legacy-shell cutover decision; #3BDF remains blocked.

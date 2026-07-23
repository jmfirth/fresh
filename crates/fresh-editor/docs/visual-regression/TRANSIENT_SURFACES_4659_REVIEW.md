# #4659 transient desktop surfaces — final visual review

Verdict: **PASS, 19/20**. All six corrected-source SVGs were opened and
inspected directly after a deterministic no-update replay of the publication
flow. No hard acceptance-rubric failure was found.

## Provenance and scope

- Before: `c5925d5f992b39a0e89fbc5d84a63c1a7018cbbf`
- Corrected source: `0f539345c3fbf5300a91d17192ca6678cfebd357`
- Source-review handoff: `be8ccdcec8ab2c96afedebe3bdb1bc7d84d55b46`
- Generator: `e2e::visual_regression::transient_surfaces_publish_review_pack`
- Inventory: 6 SVGs, 6 authoritative text snapshots, 3 manifests, and 3
  generated flow Markdown files.
- Baseline retained: the existing 12-scene #ETV8 canonical matrix (9 dark, 3
  light) and the #8YZW terminal/panel evidence are unchanged. The new pack is
  a delta, not a second shell matrix.

The manifests record the exact cell grid, source commits, snapshot settings,
constitution clauses, baseline identifiers, and source-review handoff for each
step:

- [dark 120x35](tests/Transient_Surfaces_#4659_dark-120x35.manifest.json)
- [light 80x24](tests/Transient_Surfaces_#4659_light-80x24.manifest.json)
- [dark 60x16](tests/Transient_Surfaces_#4659_dark-60x16.manifest.json)

## Direct inspection

- [Command row](screenshots/Transient_Surfaces_#4659_dark-120x35_01_command_row_goto_line.svg):
  one reserved row appears only while active, directly above the persistent
  status row; workbench, sidebar, tabs, and axes do not reflow.
- [Dark selected picker](screenshots/Transient_Surfaces_#4659_dark-120x35_02_file_picker_selected.svg):
  the bounded centered surface has a clear outer boundary, internal command
  row, navigation/header/list hierarchy, selected result, and dimmed but
  legible workbench context.
- [Anchored explorer menu](screenshots/Transient_Surfaces_#4659_dark-120x35_03_explorer_context_menu.svg):
  the popup remains attached to the selected explorer row; its bold selected
  action is identifiable without hue and its border does not invent a second
  workbench axis.
- [Explorer loading](screenshots/Transient_Surfaces_#4659_dark-120x35_04_explorer_loading.svg):
  loading text starts at the populated tree content origin under unchanged
  sidebar chrome instead of becoming a centered empty-state component.
- [Light selected picker](screenshots/Transient_Surfaces_#4659_light-80x24_01_file_picker_selected.svg):
  focus, selection, dimming, and boundary hierarchy remain readable without
  relying on the dark palette; the terminal-first panel evidence remains
  visible beneath the modal.
- [60x16 survival picker](screenshots/Transient_Surfaces_#4659_dark-60x16_01_file_picker_survival.svg):
  the picker clamps inside the grid, preserves menu/tabs/status and protected
  editor context, and does not resurrect the auto-collapsed sidebar or panel.
  Long navigation labels degrade by truncation; actionable rows and the
  selected result remain on-screen.

Quick Open composition is retained by the unchanged #ETV8 modality witness;
the delta pack adds Open File rather than replacing or republishing it.

## Transferred-TTT rubric

| Quality | Score | Inspection result |
|---|---:|---|
| Coherent workbench silhouette | 2 | Transient rows/cards layer onto one unchanged desktop frame. |
| Continuous workspace sidebar | 2 | Normal, anchored-menu, and loading captures retain one sidebar origin. |
| Shared axes and single-cell boundaries | 2 | Command/status, sidebar/workbench, and picker internals align without double borders. |
| Editor dominance | 2 | Background editor remains the stable dominant surface; utility regions stay subordinate. |
| Compact stable tabs/actions | 2 | Tabs and action placement do not move across transient states. |
| Quiet grouped status | 2 | Persistent status remains one restrained row and is dimmed under modality. |
| Restrained non-color focus grammar | 2 | Bold selected actions/rows, cursor, and boundaries supplement color. |
| Centered bounded command/palette surface | 2 | Pickers are bounded and centered at 120x35 and 80x24, safely clamped at 60x16. |
| Dark/light hierarchy parity | 2 | The light witness preserves selection, focus, boundary, and modality. |
| Constrained editor-first behavior | 1 | Safe and coherent at 60x16; low-priority navigation text truncates under pressure. |
| **Total** | **19/20** | Passing threshold met; no zero in required items 1, 2, 3, 7, or 8. |

## SHA-256 audit

### SVGs

| SHA-256 | Artifact |
|---|---|
| `e73b7a889122aeaffcc0d624a72d9a6128bc2fe0adeb28dbcb87124d99c58323` | `dark-120x35_01_command_row_goto_line.svg` |
| `f365f46ce14defa3ff842842e5f41818c0373e1e8d99251ae70fcfd3b3b26fa3` | `dark-120x35_02_file_picker_selected.svg` |
| `9ef4690fcfc696de6fc46747d33f1e0690a9c6dd63665e60d6ae7dcffd84cf2d` | `dark-120x35_03_explorer_context_menu.svg` |
| `a7570eeea2f2e830cef33168035bef373911b0bdd01f346cc2d74b1bd6c59448` | `dark-120x35_04_explorer_loading.svg` |
| `23884e98b2b64064de73b989a903fbc367ff70b186fad9096e1529427c3cac4a` | `light-80x24_01_file_picker_selected.svg` |
| `e1bdb368f4a79db1afa9fe7e2ec672af56964608ae6349770484c56956ee3fda` | `dark-60x16_01_file_picker_survival.svg` |

### Manifests

| SHA-256 | Artifact |
|---|---|
| `86b0d5338a95ed360cae8be5880a217d9cd20112dbc712828a1c40b233ad14ad` | `dark-120x35.manifest.json` |
| `438c8bdcbbae2653e01864315e3182025964647ab632906c4bfc90d108ad956c` | `light-80x24.manifest.json` |
| `37e4002e9ef235e50b1f9cba2bcc6bf31838dbd75778b9c63700ea1f08439678` | `dark-60x16.manifest.json` |

### Authoritative text snapshots

| SHA-256 | Step |
|---|---|
| `b01424eeb3ffc3daece125be589913a6e0fdf8ca4e7e083253b978250b6f056e` | `dark-120x35 command_row_goto_line` |
| `ce02f447b25cc00763efc31ecab021e325c857b372fc9994efd685d3a1f293de` | `dark-120x35 file_picker_selected` |
| `f8fb5e12f4f996d23ef411ec482a2b8fd0b94ce0166beebd34af8efd85c9b6f2` | `dark-120x35 explorer_context_menu` |
| `63c9f78691d1a8ebdeba2413c9691afa084fbd0216a89d79f498c681fa754ff5` | `dark-120x35 explorer_loading` |
| `7494bddd9ef76d12e6949983a10fa9fe5fffd7a37aab1764f257532bb6c9c252` | `light-80x24 file_picker_selected` |
| `6ccc9311bfeafcee74e49cd5c5e762e48cd7fb909801b39f6b546b920a7c7714` | `dark-60x16 file_picker_survival` |

# Terminal-aware desktop background review (#5JKR)

Proof source under review: `72966f626`

Production correction: `b7ad75854088738bfcbcd79bb9a85f93273cae88`

TTT reference: `ttt.png`, SHA-256
`16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e`

Host-background projection: `#182a3d` (non-black)

The Ratatui cell/style snapshots are authoritative. The SVG renderer resolves
`Color::Reset` onto the named host color only for human review, so inheritance
is visible instead of being mistaken for black.

## Direct inspection

All 19 SVGs in the eight manifest-backed flows were rendered and inspected:

- Terminal-native 120x35: editor, gutter, post-EOF area, and Explorer form one
  continuous host-colored content plane. Tabs remain legible; selection,
  syntax, cursor, and status accents survive.
- Focused and blurred Explorer frames show the selected row through the
  terminal theme's reversed semantic modifier. The cue remains visible even
  though both selection backgrounds intentionally resolve to the host.
- Terminal-native 80x24: both editor splits and the live UtilityDock PTY share
  the host plane without a seam at the panel or split boundaries. `Auto`
  selects the honest one-row compact grammar: spaced labels, semantic active
  emphasis/actions, and a quiet underline without partial-height side glyphs.
- Terminal-native 60x16: survival collapse leaves a continuous editor surface;
  the scrollbar, focused tab, cursor, and LSP warning remain distinct while the
  survival chrome remains one row tall.
- Terminal-native 92x40: Explorer, the single document region, and UtilityDock
  use the ratified normal-height grammar: quiet top edge, padded label between
  vertical sides, and a true baseline whose `┘ ... └` opening connects each
  active tab to its content. A second rendered frame moves Explorer to the
  right through the production action and preserves the same hierarchy.
- Overlay sequence at 120x35: the modal fade and bounded Command Palette are
  intentional transient tints. Dismissal restores the host plane with no stale
  rectangle; theme reload and resize restoration preserve the same composition.
- Opaque dark 120x35, light 80x24, and high-contrast 60x16 retain their explicit
  theme backgrounds. They do not inherit the simulated host blue.
- The paired custom-RGB frames retain explicit `#07111b` content by default,
  then show the simulated host blue only after `use_terminal_bg = true`.

The fixed source/rendered custom-theme witness uses explicit `[7, 17, 27]`
editor, gutter, post-EOF, compose, and terminal backgrounds.
`use_terminal_bg = false` preserves them; only the explicit `true` override
resolves the content plane to `Color::Reset`.

Transition tests compare every raw background cell in authoritative
split-content and Explorer-content rectangles after reload, overlay dismissal,
and resize restoration against a separately rendered fresh oracle with the
same content, geometry, and deterministic editor leaf focused. No palette value
or coordinate is exempted. Exact bottom-perimeter checks additionally reject a
one-cell seam. The fixed 92x40 E2E witness additionally clicks the published
document and UtilityDock tab rectangles, proving the label-row hit geometry
focuses the corresponding non-terminal and live-terminal leaves.

## Verdict

PASS for corrected source/proof handoff. The result fixes the black-slab defect,
keeps Explorer selection visible without a fixed color, avoids default-path
theme clones, preserves opaque theme intent, and applies the accepted
three-row normal-height plus one-row compact shell grammars consistently. The
session-only `Toggle Compact Chrome` palette action forces Compact and returns
to Auto without a default shortcut or persisted setting. Final product
acceptance remains Justin's live-build call.

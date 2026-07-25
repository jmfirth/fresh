# Terminal Background #5JKR terminal-host-blue-intended-composition-120x35

**Category**: Terminal-aware desktop background review

*Color::Reset is projected onto a non-black #182a3d host background; Ratatui cell styles remain authoritative.*

---

## Step 1: resolved_background

![resolved_background](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_01_resolved_background.svg)

*Resolved content plane with theme-owned chrome, focus, selection, status, and overlay contrast preserved.*

## Step 2: overlay_open

![overlay_open](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_02_overlay_open.svg)

*Bounded Quick Open remains legible above the simulated non-black host background.*

## Step 3: overlay_dismissed

![overlay_dismissed](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_03_overlay_dismissed.svg)

*Dismissal repaints the inherited content plane without a stale opaque rectangle.*

## Step 4: theme_reloaded

![theme_reloaded](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_04_theme_reloaded.svg)

*Theme-registry reload preserves the same resolved host-background composition.*


# Terminal Background #5JKR terminal-host-blue-intended-composition-120x35

**Category**: Terminal-aware desktop background review

*Color::Reset is projected onto a non-black #182a3d host background; Ratatui cell styles remain authoritative.*

---

## Step 1: resolved_background

![resolved_background](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_01_resolved_background.svg)

*Resolved content plane with theme-owned chrome, focus, selection, status, and overlay contrast preserved.*

## Step 2: explorer_focused

![explorer_focused](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_02_explorer_focused.svg)

*Terminal-native Explorer selection remains visible through the theme's semantic reversed modifier while the sidebar owns focus.*

## Step 3: explorer_blurred

![explorer_blurred](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_03_explorer_blurred.svg)

*The selected Explorer row retains its non-color orientation cue after focus returns to the editor.*

## Step 4: overlay_open

![overlay_open](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_04_overlay_open.svg)

*Bounded Quick Open remains legible above the simulated non-black host background.*

## Step 5: overlay_dismissed

![overlay_dismissed](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_05_overlay_dismissed.svg)

*Dismissal repaints the inherited content plane without a stale opaque rectangle.*

## Step 6: theme_reloaded

![theme_reloaded](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_06_theme_reloaded.svg)

*Theme-registry reload preserves the same resolved host-background composition.*

## Step 7: resize_restored

![resize_restored](../screenshots/Terminal_Background_#5JKR_terminal-host-blue-intended-composition-120x35_07_resize_restored.svg)

*Exact geometry restoration repaints every authoritative content perimeter without a seam or stale slab.*


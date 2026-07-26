//! Tab bar rendering for multiple buffers

use crate::app::types::CellThemeRecorder;
use crate::app::BufferMetadata;
use crate::model::event::{BufferId, LeafId};
use crate::primitives::display_width::str_width;
use crate::state::EditorState;
use crate::view::split::TabTarget;
use crate::view::ui::layout::point_in_rect;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;
use ratatui::widgets::{Block, Paragraph};
use rust_i18n::t;
use serde::Serialize;
use std::collections::HashMap;

/// The semantic treatment of a split's one existing tab row.
///
/// A bottom panel deliberately reuses the normal split tab strip rather than
/// stacking a shell toolbar above it. The presentation travels with the
/// painted [`TabLayout`] so all frontends and pointer paths consume the same
/// decision.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TabBarPresentation {
    #[default]
    Document,
    BottomPanel,
}

/// Fixed width of the bottom-panel action rail. It paints as `" × + ▾ "`:
/// one-cell actions with breathing room on both sides and between them.
pub const BOTTOM_PANEL_ACTION_RAIL_WIDTH: u16 = 7;

/// One actionable cell in the bottom-panel's fixed trailing rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomPanelAction {
    Close,
    NewTerminal,
    Collapse,
}

/// Stable top-level identities in the desktop utility region.
///
/// These are selectors over targets already owned by the singleton
/// `UtilityDock`; they are deliberately not another buffer or panel model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UtilityMode {
    Output,
    Issues,
    Terminal,
}

impl UtilityMode {
    pub const ALL: [Self; 3] = [Self::Output, Self::Issues, Self::Terminal];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Output => "Output",
            Self::Issues => "Issues",
            Self::Terminal => "Terminal",
        }
    }
}

const MIN_VISIBLE_UTILITY_MODE_WIDTH: u16 = 3;

fn utility_mode_widths(available: u16, active: UtilityMode) -> [u16; 3] {
    let desired = UtilityMode::ALL.map(|mode| str_width(mode.label()).saturating_add(2) as u16);
    if desired.iter().copied().sum::<u16>() <= available {
        return desired;
    }

    let mut widths = [0; 3];
    let active_index = UtilityMode::ALL
        .iter()
        .position(|mode| *mode == active)
        .expect("active utility mode belongs to canonical set");
    let active_width = desired[active_index].min(available);
    if active_width < MIN_VISIBLE_UTILITY_MODE_WIDTH {
        return widths;
    }
    widths[active_index] = active_width;
    let mut remaining = available.saturating_sub(active_width);

    // Peers retain canonical Output / Issues / Terminal order, but only after
    // the selected mode has enough cells to remain a meaningful target.
    for index in 0..UtilityMode::ALL.len() {
        if index == active_index || remaining < MIN_VISIBLE_UTILITY_MODE_WIDTH {
            continue;
        }
        let width = desired[index].min(remaining);
        if width >= MIN_VISIBLE_UTILITY_MODE_WIDTH {
            widths[index] = width;
            remaining = remaining.saturating_sub(width);
        }
    }
    widths
}

/// Classify a dock buffer without taking ownership of its content runtime.
pub fn utility_mode_for_metadata(metadata: Option<&BufferMetadata>) -> UtilityMode {
    match metadata.and_then(BufferMetadata::virtual_mode) {
        Some("terminal") => UtilityMode::Terminal,
        Some(mode)
            if mode.contains("diagnostic")
                || mode.contains("problem")
                || mode.contains("issue") =>
        {
            UtilityMode::Issues
        }
        _ => UtilityMode::Output,
    }
}

/// Returns true iff `t` is the editor's single preview tab. `preview_buffer`
/// is `window.preview`'s buffer id (the source of truth); groups are never
/// previews.
fn is_preview_tab(t: &TabTarget, preview_buffer: Option<BufferId>) -> bool {
    matches!(t, TabTarget::Buffer(id) if Some(*id) == preview_buffer)
}

/// Returns the preview-suffix string (leading space included) to append
/// to a preview tab's label, or an empty string if the tab is not a preview.
fn preview_suffix(t: &TabTarget, preview_buffer: Option<BufferId>) -> String {
    if is_preview_tab(t, preview_buffer) {
        format!(" {}", t!("buffer.preview_indicator"))
    } else {
        String::new()
    }
}

/// Hit area for a single tab
#[derive(Debug, Clone)]
pub struct TabHitArea {
    /// The tab target this tab represents (buffer or group)
    pub target: TabTarget,
    /// The resolved, disambiguated display label (the filename for file
    /// buffers, the group name for groups) — the *same* string the TUI draws
    /// and the tab width was computed from. Non-cell frontends (the web) render
    /// this directly so they can't diverge from the terminal on tab text.
    pub label: String,
    /// The area covering the tab name (clickable to switch to the target)
    pub tab_area: Rect,
    /// The area covering the close button
    pub close_area: Rect,
}

impl TabHitArea {
    /// Backwards-compatible access: returns the buffer id if this is a buffer tab.
    pub fn buffer_id(&self) -> Option<BufferId> {
        self.target.as_buffer()
    }
}

/// Layout information for hit testing tab interactions
///
/// Returned by `TabsRenderer::render_for_split()` to enable mouse hit testing
/// without duplicating position calculations.
#[derive(Debug, Clone, Default)]
pub struct TabLayout {
    /// Semantic presentation used for this adaptive tab/control band.
    pub presentation: TabBarPresentation,
    /// Hit areas for each visible tab
    pub tabs: Vec<TabHitArea>,
    /// The full tab bar area
    pub bar_area: Rect,
    /// Hit area for the left scroll button (if shown)
    pub left_scroll_area: Option<Rect>,
    /// Hit area for the right scroll button (if shown)
    pub right_scroll_area: Option<Rect>,
    /// Hit area for the trailing "+" new-tab button (if visible)
    pub new_tab_area: Option<Rect>,
    /// Hit area for the bottom-panel `+` action. This creates a terminal in
    /// the existing utility leaf, unlike the document-bar new-tab menu.
    pub new_terminal_area: Option<Rect>,
    /// Hit area for closing the selected nested utility target.
    pub close_utility_area: Option<Rect>,
    /// Hit area for the bottom-panel `▾` action. This collapses presentation
    /// only and never closes a tab, buffer, or PTY.
    pub collapse_area: Option<Rect>,
    /// Stable utility-mode selectors painted in a bottom-panel header.
    pub utility_modes: Vec<(UtilityMode, Rect)>,
    /// Plural PTYs nested inside the selected Terminal mode. This consumes
    /// content cells rather than adding another header row.
    pub terminal_session_rail:
        Option<crate::view::ui::terminal_session_rail::TerminalSessionRailLayout>,
}

/// Hit test result for tab interactions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabHit {
    /// Hit the tab name area (click to switch to this target)
    TabName(TabTarget),
    /// Hit the close button area
    CloseButton(TabTarget),
    /// Hit the tab bar background
    BarBackground,
    /// Hit the left scroll button
    ScrollLeft,
    /// Hit the right scroll button
    ScrollRight,
    /// Hit the trailing "+" new-tab button
    NewTabButton,
    /// Hit the bottom-panel `+` action.
    NewTerminalButton,
    /// Close the selected target while retaining any other utility targets.
    CloseActiveUtilityButton,
    /// Hit the bottom-panel presentation-collapse action.
    CollapsePanelButton,
    /// Select one of the stable desktop utility modes.
    UtilityMode(UtilityMode),
    TerminalSession(BufferId),
    TerminalSessionScroll(i8),
}

impl TabLayout {
    /// Create a new empty layout
    pub fn new(bar_area: Rect) -> Self {
        Self {
            presentation: TabBarPresentation::Document,
            tabs: Vec::new(),
            bar_area,
            left_scroll_area: None,
            right_scroll_area: None,
            new_tab_area: None,
            new_terminal_area: None,
            close_utility_area: None,
            collapse_area: None,
            utility_modes: Vec::new(),
            terminal_session_rail: None,
        }
    }

    /// Perform a hit test to determine what element is at the given position
    pub fn hit_test(&self, x: u16, y: u16) -> Option<TabHit> {
        if let Some(hit) = self
            .terminal_session_rail
            .as_ref()
            .and_then(|rail| rail.hit_test(x, y))
        {
            return Some(match hit {
                crate::view::ui::terminal_session_rail::TerminalSessionRailHit::Session(id) => {
                    TabHit::TerminalSession(id)
                }
                crate::view::ui::terminal_session_rail::TerminalSessionRailHit::Scroll(delta) => {
                    TabHit::TerminalSessionScroll(delta)
                }
            });
        }
        // The panel rail is painted on top of the trailing tab-bar cells, so
        // it owns hit-testing before overflow controls or tabs.
        if let Some(area) = self.new_terminal_area {
            if point_in_rect(area, x, y) {
                return Some(TabHit::NewTerminalButton);
            }
        }
        if let Some(area) = self.close_utility_area {
            if point_in_rect(area, x, y) {
                return Some(TabHit::CloseActiveUtilityButton);
            }
        }
        if let Some(area) = self.collapse_area {
            if point_in_rect(area, x, y) {
                return Some(TabHit::CollapsePanelButton);
            }
        }
        for (mode, area) in &self.utility_modes {
            if point_in_rect(*area, x, y) {
                return Some(TabHit::UtilityMode(*mode));
            }
        }
        // Check scroll buttons first (they're at the edges)
        if let Some(left_area) = self.left_scroll_area {
            tracing::debug!(
                "Tab hit_test: checking left_scroll_area {:?} against ({}, {})",
                left_area,
                x,
                y
            );
            if point_in_rect(left_area, x, y) {
                tracing::debug!("Tab hit_test: HIT ScrollLeft");
                return Some(TabHit::ScrollLeft);
            }
        }
        if let Some(right_area) = self.right_scroll_area {
            tracing::debug!(
                "Tab hit_test: checking right_scroll_area {:?} against ({}, {})",
                right_area,
                x,
                y
            );
            if point_in_rect(right_area, x, y) {
                tracing::debug!("Tab hit_test: HIT ScrollRight");
                return Some(TabHit::ScrollRight);
            }
        }

        for tab in &self.tabs {
            // Check close button first (it's inside the tab area)
            if point_in_rect(tab.close_area, x, y) {
                return Some(TabHit::CloseButton(tab.target));
            }
            // Check tab area
            if point_in_rect(tab.tab_area, x, y) {
                return Some(TabHit::TabName(tab.target));
            }
        }

        // Check the trailing "+" new-tab button
        if let Some(new_tab_area) = self.new_tab_area {
            if point_in_rect(new_tab_area, x, y) {
                return Some(TabHit::NewTabButton);
            }
        }

        // Check bar background
        if point_in_rect(self.bar_area, x, y) {
            return Some(TabHit::BarBackground);
        }

        None
    }
}

/// Renders the tab bar showing open buffers
pub struct TabsRenderer;

/// The trailing "+" new-tab button cell text.
const NEW_TAB_BUTTON_TEXT: &str = " + ";
/// Display width (columns) of [`NEW_TAB_BUTTON_TEXT`].
pub const NEW_TAB_BUTTON_WIDTH: usize = 3;

/// Glyph drawn at the left edge when earlier tabs are scrolled off.
const SCROLL_INDICATOR_LEFT: &str = "‹";
/// Glyph drawn at the right edge when later tabs are scrolled off.
const SCROLL_INDICATOR_RIGHT: &str = "›";
/// Column width of either scroll indicator.
const SCROLL_INDICATOR_WIDTH: usize = 1;

/// One-cell breathing room between sibling tabs. Semantic ranges, rather than
/// a hidden Unicode sentinel, distinguish this boundary from internal padding
/// so screen text, pointer columns, and terminal cells remain byte-aligned.
const TAB_SEPARATOR: &str = " ";

/// The shared bottom rule beneath sidebar headers, inactive tabs, and tab-bar
/// breathing room. An underline occupies no extra terminal row, so the active
/// tab can remove it and open directly into its content just like a desktop
/// document tab interrupting the frame baseline.
pub(crate) fn tab_strip_baseline_style(theme: &crate::view::theme::Theme) -> Style {
    Style::default()
        .fg(theme.tab_inactive_fg)
        .bg(theme.tab_separator_bg)
        .underline_color(theme.split_separator_fg)
        .add_modifier(Modifier::UNDERLINED)
}

pub(crate) fn tab_strip_label_style(
    theme: &crate::view::theme::Theme,
    separate_baseline: bool,
) -> Style {
    let style = tab_strip_baseline_style(theme);
    if separate_baseline {
        style.remove_modifier(Modifier::UNDERLINED)
    } else {
        style
    }
}

fn active_tab_edge_style(
    theme: &crate::view::theme::Theme,
    background: ratatui::style::Color,
    _chrome_height: u16,
) -> Style {
    Style::default()
        .fg(theme.split_separator_fg)
        .bg(background)
        .remove_modifier(Modifier::UNDERLINED)
}

fn active_tab_label_edge_glyph(chrome_height: u16, _leading: bool) -> &'static str {
    match chrome_height {
        3.. => "│",
        // Compact chrome is intentionally flat: padding, bold/active color,
        // actions, and the shared underline carry its semantics. Half-height
        // side glyphs implied a framed joint that a one-row band cannot own.
        _ => " ",
    }
}

/// Width available for laying out / scrolling the real tabs, given the total
/// width of all tabs (including inter-tab separators) and the full tab-bar
/// width.
///
/// When the tabs plus an inline "+" button fit, the "+" is rendered inline
/// right after the last tab and the full bar width is available. When they
/// overflow, the "+" is pinned to the right edge of the bar and its column is
/// reserved here, so the tabs scroll within the remaining width and never slip
/// underneath the pinned button.
pub fn tabs_render_width(tabs_total: usize, bar_width: usize) -> usize {
    let sep_before_plus = if tabs_total > 0 { 1 } else { 0 };
    let inline_total = tabs_total + sep_before_plus + NEW_TAB_BUTTON_WIDTH;
    if inline_total > bar_width && bar_width > NEW_TAB_BUTTON_WIDTH {
        bar_width - NEW_TAB_BUTTON_WIDTH
    } else {
        bar_width
    }
}

/// Compute the scroll offset that brings the active tab into view with the
/// **least** movement from the current offset.
///
/// This is a plain scroll-into-view: if the active tab is already fully
/// visible the offset is left untouched, so activating a tab never yanks the
/// bar around. Only when the tab sits past an edge do we scroll — just far
/// enough to reveal it against that edge (its start against the left edge, or
/// its end against the right edge), never re-centering it.
///
/// `tab_widths` includes the 1-column separators between tabs. `current_offset`
/// is the split's live `tab_scroll_offset`.
pub fn scroll_to_show_tab(
    tab_widths: &[usize],
    active_idx: usize,
    current_offset: usize,
    max_width: usize,
) -> usize {
    if tab_widths.is_empty() || max_width == 0 || active_idx >= tab_widths.len() {
        return 0;
    }

    let total_width: usize = tab_widths.iter().sum();
    let tab_start: usize = tab_widths[..active_idx].iter().sum();
    let tab_width = tab_widths[active_idx];
    let tab_end = tab_start + tab_width;

    // Everything fits — nothing to scroll, park at the origin.
    if total_width <= max_width {
        return 0;
    }

    // Furthest we can scroll: at the right end a "<" indicator eats one column,
    // so only max_width-1 content columns remain visible there.
    let max_offset = total_width.saturating_sub(max_width.saturating_sub(1));

    // Visible content window for a candidate offset, reserving columns for the
    // scroll indicators the renderer will actually draw: a "<" when offset > 0,
    // a ">" when content extends past the right edge.
    let visible = |off: usize| -> (usize, usize) {
        let show_left = off > 0;
        let show_right = total_width.saturating_sub(off) > max_width;
        let available = max_width
            .saturating_sub(show_left as usize)
            .saturating_sub(show_right as usize);
        (off, off + available)
    };

    let offset = current_offset.min(max_offset);
    let (vis_start, vis_end) = visible(offset);

    let result = if tab_width > max_width.saturating_sub(2) {
        // A tab wider than the constrained viewport cannot be made whole. Keep
        // its semantic beginning visible and let the right overflow affordance
        // explain the truncation; aligning its tail produced debris such as
        // `‹…e] 1 ×` in real phone-width split panes.
        tab_start.min(max_offset)
    } else if tab_start >= vis_start && tab_end <= vis_end {
        // Already fully on screen — don't move at all.
        offset
    } else if tab_start < vis_start {
        // Off the left edge: reveal the tab start against the left edge.
        tab_start.min(max_offset)
    } else {
        // Off the right edge: align the tab end with the right edge. Reserve
        // both indicators (worst case) so the tab can't be clipped by an
        // indicator that appears at the new offset. This sidesteps the circular
        // dependency between the offset and which indicators are shown.
        let available_worst = max_width.saturating_sub(2);
        tab_end.saturating_sub(available_worst).min(max_offset)
    };

    tracing::debug!(
        "scroll_to_show_tab: idx={}, tab={}..{}, cur={}, result={}, total={}, max_width={}, max_offset={}",
        active_idx, tab_start, tab_end, current_offset, result, total_width, max_width, max_offset
    );
    result
}

/// Resolve display names for tab targets, disambiguating duplicates by appending a number.
/// For example, if there are three unnamed buffers, they become "[No Name] 1",
/// "[No Name] 2", and "[No Name] 3".
/// Similarly, duplicate filenames get numbered: "main.rs", "main.rs 2".
///
/// `group_names` provides the display name for each group tab (`TabTarget::Group`).
fn resolve_tab_names(
    tab_targets: &[TabTarget],
    buffers: &HashMap<BufferId, EditorState>,
    buffer_metadata: &HashMap<BufferId, BufferMetadata>,
    composite_buffers: &HashMap<BufferId, crate::model::composite_buffer::CompositeBuffer>,
    group_names: &HashMap<LeafId, String>,
) -> HashMap<TabTarget, String> {
    let mut names: Vec<(TabTarget, String)> = Vec::new();

    for t in tab_targets.iter() {
        match t {
            TabTarget::Buffer(id) => {
                let is_regular_buffer = buffers.contains_key(id);
                let is_composite_buffer = composite_buffers.contains_key(id);
                if !is_regular_buffer && !is_composite_buffer {
                    continue;
                }
                if let Some(meta) = buffer_metadata.get(id) {
                    if meta.hidden_from_tabs {
                        continue;
                    }
                }

                let meta = buffer_metadata.get(id);
                let is_terminal = meta
                    .and_then(|m| m.virtual_mode())
                    .map(|mode| mode == "terminal")
                    .unwrap_or(false);

                let name = if is_composite_buffer {
                    meta.map(|m| m.display_name.as_str())
                } else if is_terminal {
                    meta.map(|m| m.display_name.as_str())
                } else {
                    buffers
                        .get(id)
                        .and_then(|state| state.buffer.file_path())
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .or_else(|| meta.map(|m| m.display_name.as_str()))
                }
                .unwrap_or("[No Name]");

                let presented = if is_terminal || is_composite_buffer {
                    name.strip_prefix('*')
                        .and_then(|name| name.strip_suffix('*'))
                        .unwrap_or(name)
                } else {
                    name
                };

                names.push((*t, presented.to_string()));
            }
            TabTarget::Group(leaf_id) => {
                if let Some(name) = group_names.get(leaf_id) {
                    names.push((*t, name.clone()));
                }
            }
        }
    }

    // Count occurrences of each name
    let mut name_counts: HashMap<&str, usize> = HashMap::new();
    for (_, name) in &names {
        *name_counts.entry(name.as_str()).or_insert(0) += 1;
    }

    // Assign disambiguated names — all duplicates get a number, including the first
    let mut result = HashMap::new();
    let mut name_indices: HashMap<String, usize> = HashMap::new();
    for (t, name) in &names {
        if name_counts.get(name.as_str()).copied().unwrap_or(0) > 1 {
            let idx = name_indices.entry(name.clone()).or_insert(0);
            *idx += 1;
            result.insert(*t, format!("{} {}", name, idx));
        } else {
            result.insert(*t, name.clone());
        }
    }

    result
}

/// Calculate tab widths for scroll offset calculations.
/// Returns (tab_widths, rendered_targets) where tab_widths includes separators.
/// This uses the same logic as render_for_split to ensure consistency.
pub fn calculate_tab_widths(
    tab_targets: &[TabTarget],
    buffers: &HashMap<BufferId, EditorState>,
    buffer_metadata: &HashMap<BufferId, BufferMetadata>,
    composite_buffers: &HashMap<BufferId, crate::model::composite_buffer::CompositeBuffer>,
    group_names: &HashMap<LeafId, String>,
    preview_buffer: Option<BufferId>,
) -> (Vec<usize>, Vec<TabTarget>) {
    let mut tab_widths: Vec<usize> = Vec::new();
    let mut rendered_targets: Vec<TabTarget> = Vec::new();
    let resolved_names = resolve_tab_names(
        tab_targets,
        buffers,
        buffer_metadata,
        composite_buffers,
        group_names,
    );

    for t in tab_targets.iter() {
        // Skip targets we couldn't resolve a name for (hidden, missing, etc.)
        let Some(name) = resolved_names.get(t) else {
            continue;
        };

        // Calculate modified indicator (groups and composite buffers don't show it)
        let modified = match t {
            TabTarget::Buffer(id) => {
                if composite_buffers.contains_key(id) {
                    ""
                } else if let Some(state) = buffers.get(id) {
                    if state.buffer.is_modified() {
                        "●"
                    } else {
                        ""
                    }
                } else {
                    ""
                }
            }
            TabTarget::Group(_) => "",
        };

        let binary_indicator = match t {
            TabTarget::Buffer(id) => {
                if buffer_metadata.get(id).map(|m| m.binary).unwrap_or(false) {
                    " [BIN]"
                } else {
                    ""
                }
            }
            TabTarget::Group(_) => "",
        };

        let preview_indicator = preview_suffix(t, preview_buffer);

        // Same total width as render_for_split: one leading edge/padding cell,
        // the label plus one inner space, close glyph, and trailing edge cell.
        let tab_name_text = format!(" {name}{modified}{preview_indicator}{binary_indicator} ");
        let close_text = "× ";
        let tab_width = str_width(&tab_name_text) + str_width(close_text);

        // Add separator if not first tab
        if !rendered_targets.is_empty() {
            tab_widths.push(1); // separator
        }

        tab_widths.push(tab_width);
        rendered_targets.push(*t);
    }

    (tab_widths, rendered_targets)
}

/// Compute the (name, close-button) styles for one tab from its state flags.
///
/// For the inactive split's active tab we keep BOLD to show which tab is
/// active inside that split, but use `tab_inactive_fg` instead of
/// `tab_active_fg`: pairing `tab_active_fg` with `tab_inactive_bg` assumes
/// `active_fg` was chosen against `active_bg`, which breaks on themes (e.g.
/// high-contrast) where `active_fg == inactive_bg` and the label disappears.
fn tab_styles(
    is_active: bool,
    is_active_split: bool,
    is_hovered_name: bool,
    is_hovered_close: bool,
    is_preview: bool,
    separate_baseline: bool,
    theme: &crate::view::theme::Theme,
) -> (Style, Style) {
    let mut base_style = if is_active {
        let fg = if is_active_split {
            theme.tab_active_fg
        } else {
            theme.tab_inactive_fg
        };
        let bg = if is_active_split {
            theme.tab_active_bg
        } else {
            theme.tab_inactive_bg
        };
        // The active tab uses the document surface itself, so it reads as the
        // open front edge of that document rather than underlined text on a
        // toolbar. Bold remains the non-color focused-document cue.
        Style::default()
            .fg(fg)
            .bg(bg)
            .remove_modifier(Modifier::UNDERLINED)
            .add_modifier(Modifier::BOLD)
    } else if is_hovered_name {
        // Non-active tab with name hovered - use hover background
        tab_strip_label_style(theme, separate_baseline)
            .fg(theme.tab_inactive_fg)
            .bg(theme.tab_hover_bg)
    } else {
        tab_strip_label_style(theme, separate_baseline)
            .fg(theme.tab_inactive_fg)
            .bg(theme.tab_inactive_bg)
    };
    if is_preview {
        base_style = base_style.add_modifier(Modifier::ITALIC);
    }

    let quiet_close = base_style
        .remove_modifier(Modifier::BOLD | Modifier::ITALIC)
        .fg(theme.line_number_fg);
    let close_style = if is_hovered_close {
        quiet_close
            .fg(theme.tab_close_hover_fg)
            .bg(theme.tab_hover_bg)
    } else {
        quiet_close
    };
    (base_style, close_style)
}

/// Output of [`build_tab_spans`]: `(spans, ranges, rendered_targets)`. See the
/// function's own docs for the per-field meaning.
type TabSpanLayout = (
    Vec<(Span<'static>, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<TabTarget>,
);

/// Build the styled `(leading edge, name, close, trailing edge)` spans for
/// every resolvable tab.
///
/// Returns `(spans, ranges, rendered_targets)` where `spans` holds two entries
/// per tab (name then close button) as `(span, display_width)`, `ranges[i]` is
/// the `(start, end, close_start)` logical columns of rendered tab `i`, and
/// `rendered_targets[i]` is its target. Targets that don't resolve (hidden
/// buffers, missing groups) are skipped, so the returned vectors index by
/// *rendered* position, not by input position.
#[allow(clippy::too_many_arguments)]
fn build_tab_spans(
    tab_targets: &[TabTarget],
    resolved_names: &HashMap<TabTarget, String>,
    buffers: &HashMap<BufferId, EditorState>,
    buffer_metadata: &HashMap<BufferId, BufferMetadata>,
    composite_buffers: &HashMap<BufferId, crate::model::composite_buffer::CompositeBuffer>,
    active_target: TabTarget,
    hovered_tab: Option<(TabTarget, bool)>,
    preview_buffer: Option<BufferId>,
    is_active_split: bool,
    chrome_height: u16,
    theme: &crate::view::theme::Theme,
) -> TabSpanLayout {
    let mut all_tab_spans: Vec<(Span<'static>, usize)> = Vec::new();
    let mut tab_ranges: Vec<(usize, usize, usize)> = Vec::new();
    let mut rendered_targets: Vec<TabTarget> = Vec::new();

    for t in tab_targets.iter() {
        // Skip targets we couldn't resolve (hidden buffers, missing groups).
        let Some(name_owned) = resolved_names.get(t).cloned() else {
            continue;
        };
        let name = name_owned.as_str();
        rendered_targets.push(*t);

        // Composite buffers and groups never show as modified.
        let modified = match t {
            TabTarget::Buffer(id) if !composite_buffers.contains_key(id) => buffers
                .get(id)
                .filter(|state| state.buffer.is_modified())
                .map(|_| "●")
                .unwrap_or(""),
            _ => "",
        };
        let binary_indicator = match t {
            TabTarget::Buffer(id) if buffer_metadata.get(id).map(|m| m.binary).unwrap_or(false) => {
                " [BIN]"
            }
            _ => "",
        };

        // Preview (ephemeral) tabs render in italic and carry a translated
        // suffix (e.g. " (preview)") so the user knows the tab will be
        // replaced by the next single-click open.
        let is_preview = is_preview_tab(t, preview_buffer);
        let preview_indicator = preview_suffix(t, preview_buffer);
        let is_active = *t == active_target;
        let (is_hovered_name, is_hovered_close) = match hovered_tab {
            Some((hover_target, is_close)) if hover_target == *t => (!is_close, is_close),
            _ => (false, false),
        };

        let (base_style, close_style) = tab_styles(
            is_active,
            is_active_split,
            is_hovered_name,
            is_hovered_close,
            is_preview,
            chrome_height >= 3,
            theme,
        );

        // Every tab reserves the same two edge cells, so switching tabs never
        // shifts its neighbors. Only the selected document paints them: a
        // restrained open-tab silhouette inspired by TTT's vertical ownership
        // edges, while inactive peers keep those cells as breathing room. The
        // first tab borrows the pane's existing left frame instead of painting
        // a second adjacent rule.
        let edge_bg = if is_active && is_active_split {
            theme.tab_active_bg
        } else {
            theme.tab_inactive_bg
        };
        let edge_style = if is_active {
            // Expanded tabs terminate their side walls with outward-facing
            // joints. Keep active edge cells out of the underline baseline:
            // some real terminals extend an underlined `│` into a detached tee
            // or carry the rule through the selected tab. The joints make the
            // interruption explicit while preserving the same cells. Compact
            // tabs likewise keep their half-height ownership edges unruled.
            active_tab_edge_style(theme, edge_bg, chrome_height)
        } else {
            tab_strip_label_style(theme, chrome_height >= 3).bg(edge_bg)
        };
        let leading_edge = if is_active && chrome_height >= 3 {
            active_tab_label_edge_glyph(chrome_height, true)
        } else {
            " "
        };
        let trailing_edge = if is_active {
            active_tab_label_edge_glyph(chrome_height, false)
        } else {
            " "
        };
        let tab_name_text = format!("{name}{modified}{preview_indicator}{binary_indicator} ");
        let tab_name_width = str_width(&tab_name_text);
        let close_text = "×";
        let close_width = str_width(close_text);

        let start_pos: usize = all_tab_spans.iter().map(|(_, w)| w).sum();
        let close_start_pos = start_pos + 1 + tab_name_width;
        let end_pos = start_pos + 1 + tab_name_width + close_width + 1;
        tab_ranges.push((start_pos, end_pos, close_start_pos));

        all_tab_spans.push((Span::styled(leading_edge, edge_style), 1));
        all_tab_spans.push((Span::styled(tab_name_text, base_style), tab_name_width));
        all_tab_spans.push((
            Span::styled(close_text.to_string(), close_style),
            close_width,
        ));
        all_tab_spans.push((Span::styled(trailing_edge, edge_style), 1));
    }

    (all_tab_spans, tab_ranges, rendered_targets)
}

/// Clip the full tab-span list to the horizontally-scrolled viewport.
///
/// Produces the spans actually painted on the bar — left indicator, the
/// visible slice of tabs (truncating the boundary tab), right indicator and a
/// trailing fill out to `max_width` — plus the screen-x where the right scroll
/// indicator was drawn (if any), which the caller needs for its hit area.
fn build_visible_line(
    all_tab_spans: Vec<(Span<'static>, usize)>,
    area: Rect,
    offset: usize,
    max_width: usize,
    show_left: bool,
    show_right: bool,
    separate_baseline: bool,
    theme: &crate::view::theme::Theme,
) -> (Vec<Span<'static>>, Option<u16>) {
    use unicode_segmentation::UnicodeSegmentation;

    fn visible_slice(
        text: &str,
        skip_cols: usize,
        max_cols: usize,
        elide_clipped_head: bool,
    ) -> (String, usize) {
        let mut skipped = 0usize;
        let mut used = 0usize;
        let mut output = String::new();
        let mut head_pending = elide_clipped_head;
        for grapheme in text.graphemes(true) {
            let width = str_width(grapheme);
            if skipped < skip_cols {
                skipped = skipped.saturating_add(width);
                continue;
            }
            if used.saturating_add(width) > max_cols {
                break;
            }
            if head_pending {
                output.push('…');
                output.push_str(&" ".repeat(width.saturating_sub(1)));
                head_pending = false;
            } else {
                output.push_str(grapheme);
            }
            used += width;
        }
        (output, used)
    }

    let mut current_spans: Vec<Span<'static>> = Vec::new();
    let mut rendered_width = 0;
    let mut skip_chars_count = offset;

    if show_left {
        current_spans.push(Span::styled(
            SCROLL_INDICATOR_LEFT,
            tab_strip_label_style(theme, separate_baseline),
        ));
        rendered_width += SCROLL_INDICATOR_WIDTH;
    }

    let right_reserve = if show_right {
        SCROLL_INDICATOR_WIDTH
    } else {
        0
    };
    for (mut span, width) in all_tab_spans.into_iter() {
        if skip_chars_count >= width {
            skip_chars_count -= width;
            continue;
        }

        let visible_chars_in_span = width - skip_chars_count;
        if rendered_width + visible_chars_in_span > max_width.saturating_sub(right_reserve) {
            let remaining_width = max_width
                .saturating_sub(rendered_width)
                .saturating_sub(right_reserve);
            let elide_head = skip_chars_count > 0 && span.content.as_ref() != "×";
            let (truncated_content, truncated_width) =
                visible_slice(&span.content, skip_chars_count, remaining_width, elide_head);
            span.content = std::borrow::Cow::Owned(truncated_content);
            current_spans.push(span);
            rendered_width += truncated_width;
            break;
        }

        let elide_head = skip_chars_count > 0 && span.content.as_ref() != "×";
        let (visible_content, visible_width) = visible_slice(
            &span.content,
            skip_chars_count,
            visible_chars_in_span,
            elide_head,
        );
        span.content = std::borrow::Cow::Owned(visible_content);
        current_spans.push(span);
        rendered_width += visible_width;
        skip_chars_count = 0;
    }

    // Position of the right indicator (recorded before it's pushed) for hit
    // testing.
    let right_indicator_x = if show_right && rendered_width < max_width {
        Some(area.x + rendered_width as u16)
    } else {
        None
    };
    if show_right && rendered_width < max_width {
        current_spans.push(Span::styled(
            SCROLL_INDICATOR_RIGHT,
            tab_strip_label_style(theme, separate_baseline),
        ));
        rendered_width += SCROLL_INDICATOR_WIDTH;
    }
    if rendered_width < max_width {
        current_spans.push(Span::styled(
            " ".repeat(max_width.saturating_sub(rendered_width)),
            tab_strip_label_style(theme, separate_baseline),
        ));
    }

    (current_spans, right_indicator_x)
}

/// Snap a logical scroll column to a semantic tab boundary.
///
/// Desktop tab strips scroll documents, not arbitrary character columns. A
/// left edge that lands inside a label exposes fragments and orphaned actions;
/// advance to the next peer instead. For the final (possibly over-wide) tab,
/// return its start so the label head remains legible. Paint and hit geometry
/// consume this one normalized offset.
fn normalize_scroll_offset(tab_ranges: &[(usize, usize, usize)], requested: usize) -> usize {
    for (index, (start, _end, _close_start)) in tab_ranges.iter().copied().enumerate() {
        if requested == start {
            return start;
        }
        let next_start = tab_ranges.get(index + 1).map(|range| range.0);
        if let Some(next_start) = next_start {
            if requested > start && requested < next_start {
                return next_start;
            }
        } else if requested > start {
            // The final tab has no peer to advance to. Align its semantic head
            // rather than exposing a clipped tail or orphaned close action.
            return start;
        }
    }
    requested
}

/// Map each rendered tab's logical column range to its on-screen hit areas
/// (tab body + close button), pushing them into `layout` and recording the
/// active/inactive theme cells. Tabs scrolled fully out of view are skipped.
#[allow(clippy::too_many_arguments)]
fn map_tab_hit_areas(
    layout: &mut TabLayout,
    rendered_targets: &[TabTarget],
    resolved_names: &HashMap<TabTarget, String>,
    tab_ranges: &[(usize, usize, usize)],
    area: Rect,
    offset: usize,
    available: usize,
    left_indicator_offset: usize,
    active_target: TabTarget,
    is_active_split: bool,
    mut rec: Option<&mut CellThemeRecorder>,
) {
    let visible_start = offset;
    let visible_end = offset + available;
    let base_x = area.x + left_indicator_offset as u16;

    for (idx, target) in rendered_targets.iter().enumerate() {
        let (logical_start, logical_end, logical_close_start) = tab_ranges[idx];

        // Skip tabs completely scrolled out of view.
        if logical_end <= visible_start || logical_start >= visible_end {
            continue;
        }

        let screen_start = if logical_start >= visible_start {
            base_x + (logical_start - visible_start) as u16
        } else {
            base_x
        };
        let screen_end = if logical_end <= visible_end {
            base_x + (logical_end - visible_start) as u16
        } else {
            base_x + available as u16
        };
        let screen_close_start =
            if logical_close_start >= visible_start && logical_close_start < visible_end {
                base_x + (logical_close_start - visible_start) as u16
            } else if logical_close_start < visible_start {
                // Close button scrolled off the left - clamp to the tab start.
                screen_start
            } else {
                // Close button scrolled off the right.
                screen_end
            };

        let name_width = screen_close_start.saturating_sub(screen_start);
        let close_width = screen_end.saturating_sub(screen_close_start);

        // Record this tab's visible cells with its actual keys: the active tab
        // of the active split wears the active palette, every other tab the
        // inactive one. The close action is deliberately quieter than either
        // label (hover remains transient and is not recorded).
        if let Some(r) = rec.as_deref_mut() {
            let (fg, bg) = if *target == active_target && is_active_split {
                ("ui.tab_active_fg", "ui.tab_active_bg")
            } else {
                ("ui.tab_inactive_fg", "ui.tab_inactive_bg")
            };
            if name_width > 0 {
                r.run(
                    screen_start,
                    area.y,
                    name_width,
                    Some(fg),
                    Some(bg),
                    "Tab Bar",
                );
            }
            if close_width > 0 {
                r.run(
                    screen_close_start,
                    area.y,
                    close_width,
                    Some("editor.line_number_fg"),
                    Some(bg),
                    "Tab Bar",
                );
            }
        }

        layout.tabs.push(TabHitArea {
            target: *target,
            label: resolved_names.get(target).cloned().unwrap_or_default(),
            // Name and close are sibling targets, not nested targets. This
            // keeps pointer ownership independent of hit-test ordering.
            tab_area: Rect::new(screen_start, area.y, name_width, 1),
            close_area: Rect::new(screen_close_start, area.y, close_width, 1),
        });
    }
}

impl TabsRenderer {
    /// Paint the stable Output / Issues / Terminal selector for the singleton
    /// utility leaf. The leaf's ordinary targets remain intact underneath;
    /// this is only the desktop shell's semantic projection of them.
    pub fn render_utility_modes(
        buf: &mut ratatui::buffer::Buffer,
        area: Rect,
        active: UtilityMode,
        theme: &crate::view::theme::Theme,
        is_active_split: bool,
        hovered: Option<UtilityMode>,
        mut rec: Option<&mut CellThemeRecorder>,
        draw: bool,
    ) -> TabLayout {
        let mut layout = TabLayout::new(area);
        layout.presentation = TabBarPresentation::BottomPanel;
        let label_y = crate::view::ui::layout::desktop_chrome_label_y(area);
        if draw {
            Block::default()
                .style(Style::default().bg(theme.tab_separator_bg))
                .render(area, buf);
        }
        if let Some(r) = rec.as_deref_mut() {
            for row in area.y..area.bottom() {
                r.run(
                    area.x,
                    row,
                    area.width,
                    None,
                    Some("ui.tab_separator_bg"),
                    "Utility Modes",
                );
            }
        }

        let widths = utility_mode_widths(area.width, active);
        let mut x = area.x;
        for (mode, width) in UtilityMode::ALL.into_iter().zip(widths) {
            if width < MIN_VISIBLE_UTILITY_MODE_WIDTH {
                continue;
            }
            let rect = Rect::new(x, label_y, width, 1);
            layout.utility_modes.push((mode, rect));
            let selected = mode == active;
            let mut style = if selected {
                Style::default()
                    .fg(if is_active_split {
                        theme.tab_active_fg
                    } else {
                        theme.tab_inactive_fg
                    })
                    .bg(if is_active_split {
                        theme.tab_active_bg
                    } else {
                        theme.tab_inactive_bg
                    })
                    .add_modifier(Modifier::BOLD)
            } else {
                tab_strip_label_style(theme, area.height >= 3)
                    .fg(theme.tab_inactive_fg)
                    .bg(theme.tab_inactive_bg)
            };
            if hovered == Some(mode) {
                style = style.bg(theme.tab_hover_bg);
            }
            if draw {
                let label = format!(" {} ", mode.label());
                Paragraph::new(label).style(style).render(rect, buf);
            }
            if let Some(r) = rec.as_deref_mut() {
                r.run(
                    rect.x,
                    rect.y,
                    rect.width,
                    Some(if selected {
                        if is_active_split {
                            "ui.tab_active_fg"
                        } else {
                            "ui.tab_inactive_fg"
                        }
                    } else {
                        "ui.tab_inactive_fg"
                    }),
                    Some(if hovered == Some(mode) {
                        "ui.tab_hover_bg"
                    } else if selected {
                        if is_active_split {
                            "ui.tab_active_bg"
                        } else {
                            "ui.tab_inactive_bg"
                        }
                    } else {
                        "ui.tab_inactive_bg"
                    }),
                    "Utility Modes",
                );
            }
            x = x.saturating_add(width);
        }

        if area.height > 1 {
            if let Some((_, selected)) = layout
                .utility_modes
                .iter()
                .find(|(mode, _)| *mode == active)
            {
                let width = selected.width;
                if width > 0 && draw {
                    let top = match width {
                        1 => "─".to_string(),
                        2 => "┌┐".to_string(),
                        _ => format!("┌{}┐", "─".repeat(width.saturating_sub(2) as usize)),
                    };
                    Paragraph::new(top)
                        .style(Style::default().fg(theme.split_separator_fg).bg(
                            if is_active_split {
                                theme.tab_active_bg
                            } else {
                                theme.tab_inactive_bg
                            },
                        ))
                        .render(Rect::new(selected.x, area.y, width, 1), buf);
                    if width >= 2 {
                        buf[(selected.x, label_y)].set_symbol("│");
                        buf[(selected.right().saturating_sub(1), label_y)].set_symbol("│");
                    }
                }
            }
        }

        if area.height >= 3 && draw {
            let baseline_y = crate::view::ui::layout::desktop_chrome_baseline_y(area);
            let baseline_style = Style::default()
                .fg(theme.split_separator_fg)
                .bg(theme.tab_separator_bg);
            Paragraph::new("─".repeat(area.width as usize))
                .style(baseline_style)
                .render(Rect::new(area.x, baseline_y, area.width, 1), buf);
            if let Some((_, selected)) = layout
                .utility_modes
                .iter()
                .find(|(mode, _)| *mode == active)
            {
                if selected.width >= 2 {
                    let opening = format!(
                        "┘{}└",
                        " ".repeat(selected.width.saturating_sub(2) as usize)
                    );
                    Paragraph::new(opening)
                        .style(Style::default().fg(theme.split_separator_fg).bg(
                            if is_active_split {
                                theme.tab_active_bg
                            } else {
                                theme.tab_inactive_bg
                            },
                        ))
                        .render(Rect::new(selected.x, baseline_y, selected.width, 1), buf);
                }
            }
        }

        layout
    }

    /// Paint and publish the fixed bottom-panel action rail.
    ///
    /// This is deliberately adjacent to tab layout rather than a shell
    /// toolbar: the utility leaf has one adaptive header band. The rects are
    /// retained in `TabLayout`, which is the last-painted geometry used by
    /// native mouse routing and projected to the web scene.
    pub fn render_bottom_panel_action_rail(
        buf: &mut ratatui::buffer::Buffer,
        rail: Rect,
        theme: &crate::view::theme::Theme,
        hovered: Option<BottomPanelAction>,
        layout: &mut TabLayout,
        mut rec: Option<&mut CellThemeRecorder>,
        draw: bool,
    ) {
        layout.presentation = TabBarPresentation::BottomPanel;
        let label_y = crate::view::ui::layout::desktop_chrome_label_y(rail);
        let label_area = Rect::new(rail.x, label_y, rail.width, u16::from(rail.height > 0));
        let close = (rail.width >= 2).then_some(Rect::new(rail.x + 1, label_y, 1, 1));
        let new_terminal = (rail.width >= 4).then_some(Rect::new(rail.x + 3, label_y, 1, 1));
        let collapse = (rail.width >= 6).then_some(Rect::new(rail.x + 5, label_y, 1, 1));
        layout.close_utility_area = close;
        layout.new_terminal_area = new_terminal;
        layout.collapse_area = collapse;

        let base = tab_strip_label_style(theme, rail.height >= 3);
        if draw {
            Block::default()
                .style(Style::default().bg(theme.tab_separator_bg))
                .render(rail, buf);
            Paragraph::new(" × + ▾ ")
                .style(base)
                .render(label_area, buf);
            if rail.height >= 3 {
                let baseline_y = crate::view::ui::layout::desktop_chrome_baseline_y(rail);
                Paragraph::new("─".repeat(rail.width as usize))
                    .style(
                        Style::default()
                            .fg(theme.split_separator_fg)
                            .bg(theme.tab_separator_bg),
                    )
                    .render(Rect::new(rail.x, baseline_y, rail.width, 1), buf);
            }
            if let Some(area) = close {
                let style = if hovered == Some(BottomPanelAction::Close) {
                    Style::default()
                        .fg(theme.tab_close_hover_fg)
                        .bg(theme.tab_inactive_bg)
                } else {
                    base.fg(theme.line_number_fg)
                };
                Paragraph::new("×").style(style).render(area, buf);
            }
            if let Some(area) = new_terminal {
                let style = if hovered == Some(BottomPanelAction::NewTerminal) {
                    Style::default()
                        .fg(theme.tab_close_hover_fg)
                        .bg(theme.tab_inactive_bg)
                } else {
                    base
                };
                Paragraph::new("+").style(style).render(area, buf);
            }
            if let Some(area) = collapse {
                let style = if hovered == Some(BottomPanelAction::Collapse) {
                    Style::default()
                        .fg(theme.tab_close_hover_fg)
                        .bg(theme.tab_inactive_bg)
                } else {
                    base
                };
                Paragraph::new("▾").style(style).render(area, buf);
            }
        }
        if let Some(r) = rec.as_deref_mut() {
            r.run(
                rail.x,
                rail.y,
                rail.width,
                Some("ui.tab_inactive_fg"),
                Some("ui.tab_separator_bg"),
                "Bottom Panel Actions",
            );
        }
    }

    /// Render the tab bar for a specific split showing only its open buffers
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `area` - The rectangular area to render the tabs in
    /// * `split_buffers` - List of buffer IDs open in this split (in order)
    /// * `buffers` - All open buffers (for accessing state/metadata)
    /// * `buffer_metadata` - Metadata for buffers (contains display names for virtual buffers)
    /// * `active_buffer` - The currently active buffer ID for this split
    /// * `theme` - The active theme for colors
    /// * `is_active_split` - Whether this split is the active one
    /// * `hovered_tab` - Optional (buffer_id, is_close_button) if a tab is being hovered
    ///
    /// # Returns
    /// `TabLayout` containing hit areas for mouse interaction.
    #[allow(clippy::too_many_arguments)]
    pub fn render_for_split(
        buf: &mut ratatui::buffer::Buffer,
        area: Rect,
        tab_targets: &[TabTarget],
        buffers: &HashMap<BufferId, EditorState>,
        buffer_metadata: &HashMap<BufferId, BufferMetadata>,
        composite_buffers: &HashMap<BufferId, crate::model::composite_buffer::CompositeBuffer>,
        active_target: TabTarget,
        theme: &crate::view::theme::Theme,
        is_active_split: bool,
        tab_scroll_offset: usize,
        hovered_tab: Option<(TabTarget, bool)>, // (target, is_close_button)
        group_names: &HashMap<LeafId, String>,
        preview_buffer: Option<BufferId>,
        mut rec: Option<&mut CellThemeRecorder>,
        // Document bars expose the generic new-tab affordance; the bottom
        // panel replaces it with its fixed terminal action rail.
        show_new_tab_action: bool,
        // When false, compute + return the TabLayout (tab rects) but paint no
        // cells — the web renders the tab bar natively from `tab_bar_view`. The
        // TUI always passes `true`.
        draw: bool,
    ) -> TabLayout {
        let mut layout = TabLayout::new(area);
        let label_y = crate::view::ui::layout::desktop_chrome_label_y(area);
        let label_area = Rect::new(area.x, label_y, area.width, u16::from(area.height > 0));
        // Seed the whole bar with the separator surface (the block bg); each
        // visible tab / "+" overwrites its own cells below.
        if let Some(r) = rec.as_deref_mut() {
            for row in area.y..area.bottom() {
                r.run(
                    area.x,
                    row,
                    area.width,
                    None,
                    Some("ui.tab_separator_bg"),
                    "Tab Bar",
                );
            }
        }
        let resolved_names = resolve_tab_names(
            tab_targets,
            buffers,
            buffer_metadata,
            composite_buffers,
            group_names,
        );

        // Phase 1: build each tab's styled name + close spans and logical
        // column ranges (unresolvable targets are skipped, so the vectors
        // index by rendered position).
        let (all_tab_spans, mut tab_ranges, rendered_targets) = build_tab_spans(
            tab_targets,
            &resolved_names,
            buffers,
            buffer_metadata,
            composite_buffers,
            active_target,
            hovered_tab,
            preview_buffer,
            is_active_split,
            area.height,
            theme,
        );

        // Phase 2: add separators between tabs (we do this after the loop to handle hidden buffers correctly)
        // We'll rebuild all_tab_spans with separators inserted, and fix up tab_ranges
        // to account for the separator widths
        let mut final_spans: Vec<(Span<'static>, usize)> = Vec::new();
        let mut separator_offset = 0usize;
        let spans_per_tab = 4; // leading edge + name + close + trailing edge
        for (tab_idx, chunk) in all_tab_spans.chunks(spans_per_tab).enumerate() {
            // Adjust tab_ranges for this tab to account for separators before it
            if separator_offset > 0 {
                let (start, end, close_start) = tab_ranges[tab_idx];
                tab_ranges[tab_idx] = (
                    start + separator_offset,
                    end + separator_offset,
                    close_start + separator_offset,
                );
            }

            for span in chunk {
                final_spans.push(span.clone());
            }
            // Add separator if not the last tab
            if tab_idx < rendered_targets.len().saturating_sub(1) {
                final_spans.push((
                    Span::styled(
                        TAB_SEPARATOR,
                        tab_strip_label_style(theme, area.height >= 3).fg(theme.tab_separator_bg),
                    ),
                    1,
                ));
                separator_offset += 1;
            }
        }
        // Decide where the trailing "+" new-tab button goes. When the tabs
        // plus an inline "+" fit, the "+" is appended into the scroll flow and
        // sits right after the last tab. When they overflow, the "+" is pinned
        // to the right edge of the bar (`tabs_render_width` reserves its
        // column) and drawn on top after the main paragraph render below.
        let tabs_total: usize = final_spans.iter().map(|(_, w)| w).sum();
        let max_width = if show_new_tab_action {
            tabs_render_width(tabs_total, area.width as usize)
        } else {
            area.width as usize
        };
        let pin_plus = show_new_tab_action && max_width < area.width as usize;

        let mut inline_plus_range: Option<(usize, usize)> = None;
        if show_new_tab_action && !pin_plus {
            let plus_start = if !rendered_targets.is_empty() {
                // Separator between the last real tab and the "+" button
                final_spans.push((
                    Span::styled(" ", tab_strip_label_style(theme, area.height >= 3)),
                    1,
                ));
                tabs_total + 1
            } else {
                tabs_total
            };
            final_spans.push((
                Span::styled(
                    NEW_TAB_BUTTON_TEXT.to_string(),
                    tab_strip_label_style(theme, area.height >= 3)
                        .fg(theme.tab_inactive_fg)
                        .bg(theme.tab_inactive_bg),
                ),
                NEW_TAB_BUTTON_WIDTH,
            ));
            inline_plus_range = Some((plus_start, plus_start + NEW_TAB_BUTTON_WIDTH));
        }

        // Phase 3: horizontal scroll geometry. Use the scroll offset directly
        // (ensure_active_tab_visible drives it); only clamp to avoid extremes.
        let total_width: usize = final_spans.iter().map(|(_, w)| w).sum();
        let max_offset = total_width.saturating_sub(max_width);
        let offset = normalize_scroll_offset(&tab_ranges, tab_scroll_offset.min(total_width));
        tracing::trace!(
            "render_for_split: tab_scroll_offset={}, max_offset={}, offset={}, total={}, max_width={}",
            tab_scroll_offset, max_offset, offset, total_width, max_width
        );
        // Indicators reserve space based on scroll position.
        let show_left = offset > 0;
        let show_right = total_width.saturating_sub(offset) > max_width;
        let available = max_width
            .saturating_sub((show_left as usize + show_right as usize) * SCROLL_INDICATOR_WIDTH);

        // Phase 4: clip the spans to the viewport and paint the bar.
        let (current_spans, right_indicator_x) = build_visible_line(
            final_spans,
            label_area,
            offset,
            max_width,
            show_left,
            show_right,
            area.height >= 3,
            theme,
        );

        let line = Line::from(current_spans);
        let paragraph = Paragraph::new(line)
            .block(Block::default().style(tab_strip_label_style(theme, area.height >= 3)));
        if draw {
            Block::default()
                .style(Style::default().bg(theme.tab_separator_bg))
                .render(area, buf);
            paragraph.render(label_area, buf);
        }

        // Pinned "+" button: when the tabs overflow, draw the button on top of
        // the bar at the right edge. The main paragraph above filled the
        // reserved columns with the separator background; overwrite them with
        // the button cell here so it stays visible regardless of scroll.
        if pin_plus {
            let plus_w = NEW_TAB_BUTTON_WIDTH as u16;
            let plus_x = area.x + area.width.saturating_sub(plus_w);
            let plus_rect = Rect::new(plus_x, label_y, plus_w, 1);
            let plus_para = Paragraph::new(Line::from(vec![Span::styled(
                NEW_TAB_BUTTON_TEXT.to_string(),
                tab_strip_label_style(theme, area.height >= 3)
                    .fg(theme.tab_inactive_fg)
                    .bg(theme.tab_inactive_bg),
            )]));
            if draw {
                plus_para.render(plus_rect, buf);
            }
            layout.new_tab_area = Some(plus_rect);
        }

        // Compute and return hit areas for mouse interaction
        // We need to map the logical tab positions to screen positions accounting for:
        // 1. The scroll offset
        // 2. The left scroll indicator (if shown)
        // 3. The base area.x position
        let left_indicator_offset = if show_left { SCROLL_INDICATOR_WIDTH } else { 0 };

        // Set scroll button areas if shown
        if show_left {
            layout.left_scroll_area =
                Some(Rect::new(area.x, label_y, SCROLL_INDICATOR_WIDTH as u16, 1));
        }
        if let Some(right_x) = right_indicator_x {
            // Right scroll button is at the position where it was actually rendered
            layout.right_scroll_area = Some(Rect::new(
                right_x,
                label_y,
                SCROLL_INDICATOR_WIDTH as u16,
                1,
            ));
        }

        // Phase 5: per-tab hit areas (and recorded theme cells).
        map_tab_hit_areas(
            &mut layout,
            &rendered_targets,
            &resolved_names,
            &tab_ranges,
            label_area,
            offset,
            available,
            left_indicator_offset,
            active_target,
            is_active_split,
            rec.as_deref_mut(),
        );

        // Map the inline "+" button's logical range to a screen rect using the
        // same visibility/clamping logic as the per-tab mapping above. (The
        // pinned variant set `new_tab_area` directly after the render.)
        if let Some((plus_logical_start, plus_logical_end)) = inline_plus_range {
            let visible_start = offset;
            let visible_end = offset + available;
            if plus_logical_end > visible_start && plus_logical_start < visible_end {
                let screen_start = if plus_logical_start >= visible_start {
                    area.x
                        + left_indicator_offset as u16
                        + (plus_logical_start - visible_start) as u16
                } else {
                    area.x + left_indicator_offset as u16
                };
                let screen_end = if plus_logical_end <= visible_end {
                    area.x
                        + left_indicator_offset as u16
                        + (plus_logical_end - visible_start) as u16
                } else {
                    area.x + left_indicator_offset as u16 + available as u16
                };
                let width = screen_end.saturating_sub(screen_start);
                if width > 0 {
                    layout.new_tab_area = Some(Rect::new(screen_start, label_y, width, 1));
                    if let Some(r) = rec.as_deref_mut() {
                        r.run(
                            screen_start,
                            label_y,
                            width,
                            Some("ui.tab_inactive_fg"),
                            Some("ui.tab_inactive_bg"),
                            "Tab Bar",
                        );
                    }
                }
            }
        }

        // Expanded desktop tabs spend the first row on the selected tab's
        // top edge. The label row supplies its two vertical sides. Normal
        // three-row chrome then owns a true baseline below: `┘` / `└` join
        // the side walls to the continuing rule while spaces beneath the
        // selected tab open directly into the document.
        if area.height > 1 {
            if let Some(active) = layout.tabs.iter().find(|tab| tab.target == active_target) {
                let start = active.tab_area.x;
                let end = active.close_area.right();
                let width = end.saturating_sub(start);
                if width > 0 && draw {
                    let top = match width {
                        1 => "─".to_string(),
                        2 => "┌┐".to_string(),
                        _ => format!("┌{}┐", "─".repeat(width.saturating_sub(2) as usize)),
                    };
                    let bg = if is_active_split {
                        theme.tab_active_bg
                    } else {
                        theme.tab_inactive_bg
                    };
                    Paragraph::new(top)
                        .style(
                            Style::default()
                                .fg(theme.split_separator_fg)
                                .bg(bg)
                                .remove_modifier(Modifier::UNDERLINED),
                        )
                        .render(Rect::new(start, area.y, width, 1), buf);
                }
            }
        }

        if area.height >= 3 && draw {
            let baseline_y = crate::view::ui::layout::desktop_chrome_baseline_y(area);
            let baseline_style = Style::default()
                .fg(theme.split_separator_fg)
                .bg(theme.tab_separator_bg);
            Paragraph::new("─".repeat(area.width as usize))
                .style(baseline_style)
                .render(Rect::new(area.x, baseline_y, area.width, 1), buf);

            if let Some(active) = layout.tabs.iter().find(|tab| tab.target == active_target) {
                let start = active.tab_area.x;
                let end = active.close_area.right();
                let width = end.saturating_sub(start);
                let label_has_both_sides = width >= 2
                    && buf[(start, label_y)].symbol() == "│"
                    && buf[(end.saturating_sub(1), label_y)].symbol() == "│";
                if label_has_both_sides {
                    let opening = match width {
                        2 => "┘└".to_string(),
                        _ => format!("┘{}└", " ".repeat(width.saturating_sub(2) as usize)),
                    };
                    let bg = if is_active_split {
                        theme.tab_active_bg
                    } else {
                        theme.tab_inactive_bg
                    };
                    Paragraph::new(opening)
                        .style(
                            Style::default()
                                .fg(theme.split_separator_fg)
                                .bg(bg)
                                .remove_modifier(Modifier::UNDERLINED),
                        )
                        .render(Rect::new(start, baseline_y, width, 1), buf);
                }
            }
        }

        // Pinned "+" cells (drawn on top at the right edge when tabs overflow).
        if let (Some(plus_rect), Some(r)) = (layout.new_tab_area.filter(|_| pin_plus), rec) {
            r.run(
                plus_rect.x,
                label_y,
                plus_rect.width,
                Some("ui.tab_inactive_fg"),
                Some("ui.tab_inactive_bg"),
                "Tab Bar",
            );
        }

        layout
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::event::BufferId;

    #[test]
    fn active_tab_uses_document_depth_and_subordinates_its_close_action() {
        let theme = crate::view::theme::Theme::load_builtin(crate::view::theme::THEME_DARK)
            .expect("dark theme");
        let (focused, focused_close) = tab_styles(true, true, false, false, false, true, &theme);
        let (inactive_split, _) = tab_styles(true, false, false, false, false, true, &theme);
        let (preview, preview_close) = tab_styles(true, true, false, false, true, true, &theme);

        assert!(focused.add_modifier.contains(Modifier::BOLD));
        assert!(!focused.add_modifier.contains(Modifier::UNDERLINED));
        assert!(focused.sub_modifier.contains(Modifier::UNDERLINED));
        assert!(inactive_split.add_modifier.contains(Modifier::BOLD));
        assert!(!inactive_split.add_modifier.contains(Modifier::UNDERLINED));
        assert!(inactive_split.sub_modifier.contains(Modifier::UNDERLINED));
        assert_eq!(focused.bg, Some(theme.editor_bg));
        assert_eq!(focused_close.fg, Some(theme.line_number_fg));
        assert!(!focused_close.add_modifier.contains(Modifier::BOLD));
        assert!(preview.add_modifier.contains(Modifier::ITALIC));
        assert!(!preview_close.add_modifier.contains(Modifier::ITALIC));
    }

    #[test]
    fn inactive_strip_paints_the_shared_sidebar_and_tab_baseline() {
        let theme = crate::view::theme::Theme::load_builtin(crate::view::theme::THEME_DARK)
            .expect("dark theme");
        let baseline = tab_strip_baseline_style(&theme);
        let (inactive, inactive_close) =
            tab_styles(false, true, false, false, false, false, &theme);

        assert!(baseline.add_modifier.contains(Modifier::UNDERLINED));
        assert_eq!(baseline.underline_color, Some(theme.split_separator_fg));
        assert!(inactive.add_modifier.contains(Modifier::UNDERLINED));
        assert!(inactive_close.add_modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn normal_and_compact_active_tabs_keep_their_distinct_grammars() {
        let theme = crate::view::theme::Theme::load_builtin(crate::view::theme::THEME_TERMINAL)
            .expect("terminal theme");
        let normal = active_tab_edge_style(&theme, theme.tab_active_bg, 3);
        let compact = active_tab_edge_style(&theme, theme.tab_active_bg, 1);

        assert_eq!(active_tab_label_edge_glyph(3, true), "│");
        assert_eq!(active_tab_label_edge_glyph(3, false), "│");
        assert_eq!(active_tab_label_edge_glyph(1, true), " ");
        assert_eq!(active_tab_label_edge_glyph(1, false), " ");
        assert!(!normal.add_modifier.contains(Modifier::UNDERLINED));
        assert!(normal.sub_modifier.contains(Modifier::UNDERLINED));
        assert!(!compact.add_modifier.contains(Modifier::UNDERLINED));
        assert!(compact.sub_modifier.contains(Modifier::UNDERLINED));
        assert_eq!(normal.fg, Some(theme.split_separator_fg));
        assert_eq!(normal.bg, Some(theme.tab_active_bg));
    }

    #[test]
    fn tabs_render_width_inline_when_fits() {
        // Tabs + inline "+" fit: full width available, no reservation.
        assert_eq!(tabs_render_width(10, 40), 40);
        // Exactly fits inline: tabs(33) + sep(1) + plus(3) = 37 <= 40.
        assert_eq!(tabs_render_width(33, 40), 40);
        // No tabs: just the "+" — still inline.
        assert_eq!(tabs_render_width(0, 40), 40);
    }

    #[test]
    fn tabs_render_width_pins_when_overflow() {
        // tabs(37) + sep(1) + plus(3) = 41 > 40 → reserve 3.
        assert_eq!(tabs_render_width(37, 40), 37);
        // Heavy overflow still just reserves the button column.
        assert_eq!(tabs_render_width(200, 40), 37);
        // Degenerate: bar narrower than the button — fall back to full width.
        assert_eq!(tabs_render_width(100, 2), 2);
    }

    #[test]
    fn visible_tab_clipping_respects_wide_and_combining_graphemes() {
        let theme = crate::view::theme::Theme::from_json(
            r#"{"name":"t","editor":{},"ui":{},"search":{},"diagnostic":{},"syntax":{}}"#,
        )
        .unwrap();
        let text = "A界e\u{0301}Z";
        let spans = vec![(Span::raw(text.to_string()), str_width(text))];

        let (visible, _) = build_visible_line(
            spans,
            Rect::new(0, 0, 2, 1),
            2, // lands inside the two-cell `界` glyph
            2,
            false,
            false,
            false,
            &theme,
        );
        let rendered = visible
            .iter()
            .map(|span| span.content.as_ref())
            .collect::<String>();

        assert_eq!(rendered, "…Z");
        assert_eq!(str_width(&rendered), 2);
    }

    #[test]
    fn wide_grapheme_scroll_uses_one_normalized_offset_for_paint_and_hits() {
        let theme = crate::view::theme::Theme::from_json(
            r#"{"name":"t","editor":{},"ui":{},"search":{},"diagnostic":{},"syntax":{}}"#,
        )
        .unwrap();
        let spans = vec![
            (Span::raw(" ".to_string()), 1),
            (Span::raw("A界 ".to_string()), 4),
            (Span::raw("×".to_string()), 1),
            (Span::raw(" ".to_string()), 1),
            (Span::raw(TAB_SEPARATOR.to_string()), 1),
            (Span::raw(" ".to_string()), 1),
            (Span::raw("B ".to_string()), 2),
            (Span::raw("×".to_string()), 1),
            (Span::raw(" ".to_string()), 1),
        ];
        for requested in [2, 3, 4, 5, 6, 7] {
            let ranges = [(0, 7, 5), (8, 13, 11)];
            let offset = normalize_scroll_offset(&ranges, requested);
            assert_eq!(
                offset, 8,
                "any clipped label, close, edge, or boundary must snap to the next semantic tab"
            );

            let (visible, _) = build_visible_line(
                spans.clone(),
                Rect::new(0, 0, 5, 1),
                offset,
                5,
                false,
                false,
                false,
                &theme,
            );
            let painted = visible
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>();
            assert_eq!(painted, " B × ");

            let first = TabTarget::Buffer(BufferId(7));
            let second = TabTarget::Buffer(BufferId(8));
            let mut layout = TabLayout::new(Rect::new(0, 0, 5, 1));
            let names = HashMap::from([(first, "A界".to_string()), (second, "B".to_string())]);
            map_tab_hit_areas(
                &mut layout,
                &[first, second],
                &names,
                &[(0, 7, 5), (8, 13, 11)],
                Rect::new(0, 0, 5, 1),
                offset,
                5,
                0,
                second,
                true,
                None,
            );
            assert_eq!(layout.tabs.len(), 1);
            assert_eq!(layout.tabs[0].tab_area, Rect::new(0, 0, 3, 1));
            assert_eq!(layout.tabs[0].close_area, Rect::new(3, 0, 2, 1));
            assert_eq!(layout.hit_test(3, 0), Some(TabHit::CloseButton(second)));
            assert!(
                layout.tabs.iter().all(|tab| tab.target != first),
                "no cell of a clipped close action may publish an invisible hit target"
            );
        }
    }

    #[test]
    fn scroll_to_show_active_first_tab() {
        // Active is first tab, should scroll left to show it
        let widths = vec![5, 5, 5];
        let offset = scroll_to_show_tab(&widths, 0, 10, 20);
        // First tab starts at 0, should scroll to show it
        assert_eq!(offset, 0);
    }

    #[test]
    fn scroll_to_show_tab_already_visible() {
        // Tab is already visible, offset should stay the same
        let widths = vec![5, 5, 5];
        let offset = scroll_to_show_tab(&widths, 1, 0, 20);
        // Tab 1 starts at 5, ends at 10, visible in 0..20
        assert_eq!(offset, 0);
    }

    #[test]
    fn scroll_to_show_tab_on_right() {
        // Tab is to the right, need to scroll right
        let widths = vec![10, 10, 10];
        let offset = scroll_to_show_tab(&widths, 2, 0, 15);
        // Tab 2 starts at 20, ends at 30; need to scroll to show it
        assert!(offset > 0);
    }

    #[test]
    fn overwide_active_tab_aligns_its_semantic_head() {
        // The active tab cannot fit in six content cells after both overflow
        // indicators. Align it to its start instead of showing a tail fragment.
        let widths = vec![10, 1, 20];
        assert_eq!(scroll_to_show_tab(&widths, 2, 0, 8), 11);
    }

    /// Helper: given a scroll offset, compute the visible content range
    /// accounting for scroll indicators (1 char each).
    fn visible_range(offset: usize, total_width: usize, max_width: usize) -> (usize, usize) {
        let show_left = offset > 0;
        let show_right = total_width.saturating_sub(offset) > max_width;
        let available = max_width
            .saturating_sub(if show_left { 1 } else { 0 })
            .saturating_sub(if show_right { 1 } else { 0 });
        (offset, offset + available)
    }

    /// Property: scroll_to_show_tab must produce an offset where the active tab
    /// is fully contained within the visible content range (after accounting for
    /// scroll indicator columns).
    #[test]
    fn scroll_to_show_tab_active_always_visible() {
        // Simulate the e2e scenario: 15 tabs with long names in a 40-char-wide bar.
        // tab_widths includes separators: [tab0, 1, tab1, 1, tab2, ...]
        // Active index for tab N is N*2 (matching ensure_active_tab_visible logic).
        let tab_content_width = 33; // " long_file_name_number_XX.txt × "
        let num_tabs = 15;
        let max_width = 40;

        let mut tab_widths = Vec::new();
        for i in 0..num_tabs {
            if i > 0 {
                tab_widths.push(1); // separator
            }
            tab_widths.push(tab_content_width);
        }
        let total_width: usize = tab_widths.iter().sum();

        for tab_idx in 0..num_tabs {
            let active_width_idx = if tab_idx == 0 { 0 } else { tab_idx * 2 };
            let tab_start: usize = tab_widths[..active_width_idx].iter().sum();
            let tab_end = tab_start + tab_widths[active_width_idx];

            let offset = scroll_to_show_tab(&tab_widths, active_width_idx, 0, max_width);
            let (vis_start, vis_end) = visible_range(offset, total_width, max_width);

            assert!(
                tab_start >= vis_start && tab_end <= vis_end,
                "Tab {} (width_idx={}, {}..{}) not fully visible in range {}..{} (offset={})",
                tab_idx,
                active_width_idx,
                tab_start,
                tab_end,
                vis_start,
                vis_end,
                offset
            );
        }
    }

    /// Property: same as above but with varying tab widths and screen sizes
    #[test]
    fn scroll_to_show_tab_property_varied_sizes() {
        let test_cases: Vec<(Vec<usize>, usize)> = vec![
            (vec![10, 15, 20, 10, 25], 30),
            (vec![5; 20], 20),
            (vec![40], 40),       // single tab exactly fills
            (vec![50], 40),       // single tab wider than screen
            (vec![3, 3, 3], 100), // all fit easily
        ];

        for (tab_widths, max_width) in test_cases {
            let total_width: usize = tab_widths.iter().sum();
            for active_idx in 0..tab_widths.len() {
                let tab_start: usize = tab_widths[..active_idx].iter().sum();
                let tab_end = tab_start + tab_widths[active_idx];
                let tab_w = tab_widths[active_idx];

                let offset = scroll_to_show_tab(&tab_widths, active_idx, 0, max_width);
                let (vis_start, vis_end) = visible_range(offset, total_width, max_width);

                // Only check if the tab can physically fit in the viewport
                if tab_w <= max_width.saturating_sub(2) || (active_idx == 0 && tab_w <= max_width) {
                    assert!(
                        tab_start >= vis_start && tab_end <= vis_end,
                        "Tab {} ({}..{}, w={}) not visible in {}..{} (offset={}, max_width={}, widths={:?})",
                        active_idx, tab_start, tab_end, tab_w, vis_start, vis_end, offset, max_width, tab_widths
                    );
                }
            }
        }
    }

    #[test]
    fn test_tab_layout_hit_test() {
        let bar_area = Rect::new(0, 0, 80, 1);
        let mut layout = TabLayout::new(bar_area);

        let buf1 = BufferId(1);
        let target1 = TabTarget::Buffer(buf1);

        layout.tabs.push(TabHitArea {
            target: target1,
            label: "buf1".to_string(),
            tab_area: Rect::new(0, 0, 16, 1),
            close_area: Rect::new(12, 0, 4, 1),
        });

        // Hit tab name
        assert_eq!(layout.hit_test(5, 0), Some(TabHit::TabName(target1)));

        // Hit close button
        assert_eq!(layout.hit_test(13, 0), Some(TabHit::CloseButton(target1)));

        // Hit bar background
        assert_eq!(layout.hit_test(50, 0), Some(TabHit::BarBackground));

        // Outside everything
        assert_eq!(layout.hit_test(50, 5), None);
    }

    #[test]
    fn utility_modes_are_stable_and_share_adaptive_geometry_with_hits() {
        let theme = crate::view::theme::Theme::from_json(
            r#"{"name":"t","editor":{},"ui":{},"search":{},"diagnostic":{},"syntax":{}}"#,
        )
        .unwrap();
        for area in [Rect::new(2, 3, 32, 3), Rect::new(2, 3, 32, 1)] {
            let mut cells = ratatui::buffer::Buffer::empty(area);
            let layout = TabsRenderer::render_utility_modes(
                &mut cells,
                area,
                UtilityMode::Issues,
                &theme,
                true,
                None,
                None,
                true,
            );
            assert_eq!(
                layout
                    .utility_modes
                    .iter()
                    .map(|(mode, _)| *mode)
                    .collect::<Vec<_>>(),
                UtilityMode::ALL
            );
            for (mode, rect) in &layout.utility_modes {
                assert_eq!(
                    layout.hit_test(rect.x + 1, rect.y),
                    Some(TabHit::UtilityMode(*mode))
                );
            }
            assert!(
                layout.tabs.is_empty(),
                "buffer tabs are nested content identity, not peer modes"
            );
            if area.height == 3 {
                let issues = layout
                    .utility_modes
                    .iter()
                    .find(|(mode, _)| *mode == UtilityMode::Issues)
                    .unwrap()
                    .1;
                assert_eq!(cells[(issues.x, area.y)].symbol(), "┌");
                assert_eq!(cells[(issues.x, area.bottom() - 1)].symbol(), "┘");
                assert_eq!(cells[(issues.right() - 1, area.bottom() - 1)].symbol(), "└");
            }
        }
    }

    #[test]
    fn constrained_utility_modes_reserve_active_label_before_canonical_peers() {
        let theme = crate::view::theme::Theme::from_json(
            r#"{"name":"t","editor":{},"ui":{},"search":{},"diagnostic":{},"syntax":{}}"#,
        )
        .unwrap();
        let cases = [
            (
                UtilityMode::Terminal,
                vec![(UtilityMode::Output, 8), (UtilityMode::Terminal, 10)],
            ),
            (
                UtilityMode::Issues,
                vec![(UtilityMode::Output, 8), (UtilityMode::Issues, 8)],
            ),
            (
                UtilityMode::Output,
                vec![(UtilityMode::Output, 8), (UtilityMode::Issues, 8)],
            ),
        ];
        for height in [1, 3] {
            for (active, expected) in &cases {
                let area = Rect::new(4, 6, 18, height);
                let mut cells = ratatui::buffer::Buffer::empty(area);
                let layout = TabsRenderer::render_utility_modes(
                    &mut cells, area, *active, &theme, true, None, None, true,
                );
                assert_eq!(
                    layout
                        .utility_modes
                        .iter()
                        .map(|(mode, rect)| (*mode, rect.width))
                        .collect::<Vec<_>>(),
                    *expected
                );
                let active_rect = layout
                    .utility_modes
                    .iter()
                    .find(|(mode, _)| mode == active)
                    .expect("active mode remains visible")
                    .1;
                assert_eq!(active_rect.width, str_width(active.label()) as u16 + 2);
                assert!(layout
                    .utility_modes
                    .iter()
                    .all(|(_, rect)| rect.width >= MIN_VISIBLE_UTILITY_MODE_WIDTH));
            }
        }

        let tiny = Rect::new(0, 0, 2, 1);
        let mut cells = ratatui::buffer::Buffer::empty(tiny);
        let layout = TabsRenderer::render_utility_modes(
            &mut cells,
            tiny,
            UtilityMode::Terminal,
            &theme,
            true,
            None,
            None,
            true,
        );
        assert!(layout.utility_modes.is_empty());
        assert_eq!(layout.hit_test(0, 0), Some(TabHit::BarBackground));
    }

    #[test]
    fn utility_mode_hover_uses_existing_restrained_tab_hover_background() {
        let theme = crate::view::theme::Theme::from_json(
            r#"{"name":"t","editor":{},"ui":{"tab_active_bg":[1,2,3],"tab_inactive_bg":[4,5,6],"tab_hover_bg":[7,8,9]},"search":{},"diagnostic":{},"syntax":{}}"#,
        )
        .unwrap();
        for hovered in [UtilityMode::Output, UtilityMode::Issues] {
            let area = Rect::new(0, 0, 32, 3);
            let mut cells = ratatui::buffer::Buffer::empty(area);
            let layout = TabsRenderer::render_utility_modes(
                &mut cells,
                area,
                UtilityMode::Issues,
                &theme,
                true,
                Some(hovered),
                None,
                true,
            );
            let rect = layout
                .utility_modes
                .iter()
                .find(|(mode, _)| *mode == hovered)
                .unwrap()
                .1;
            assert_eq!(cells[(rect.x + 1, rect.y)].bg, theme.tab_hover_bg);
        }
    }

    #[test]
    fn utility_mode_classification_keeps_existing_runtimes() {
        let terminal = BufferMetadata::virtual_buffer("t".into(), "terminal".into(), false);
        let diagnostics =
            BufferMetadata::virtual_buffer("d".into(), "diagnostics-list".into(), true);
        let references = BufferMetadata::virtual_buffer("r".into(), "references-list".into(), true);
        assert_eq!(
            utility_mode_for_metadata(Some(&terminal)),
            UtilityMode::Terminal
        );
        assert_eq!(
            utility_mode_for_metadata(Some(&diagnostics)),
            UtilityMode::Issues
        );
        assert_eq!(
            utility_mode_for_metadata(Some(&references)),
            UtilityMode::Output
        );
        assert_eq!(utility_mode_for_metadata(None), UtilityMode::Output);
    }
}

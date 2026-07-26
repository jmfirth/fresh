use crate::app::types::CellThemeRecorder;
use crate::input::fuzzy::FuzzyMatch;
use crate::primitives::display_width::str_width;
use crate::view::file_tree::{
    ExplorerSlotContext, ExplorerSlotResolution, ExplorerSlotResolver, FileExplorerDecorationCache,
    FileExplorerSlotOverrideCache, FileTreeView, NodeId,
};
use crate::view::theme::Theme;
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};

use std::collections::HashSet;
use std::path::PathBuf;

/// The plugin-driven decoration inputs for the file explorer: the slot
/// resolver plus the decoration and slot-override caches. These three always
/// travel together through the render pipeline, so they're bundled rather
/// than threaded as three parallel parameters. `Copy` (the resolver is two
/// `&dyn` pointers, the caches are shared refs), so it passes by value into
/// the per-row closure without cloning.
#[derive(Clone, Copy)]
pub struct ExplorerDecorations<'a> {
    pub slot_resolver: ExplorerSlotResolver<'a>,
    pub decorations: &'a FileExplorerDecorationCache,
    pub slot_overrides: &'a FileExplorerSlotOverrideCache,
}

pub struct FileExplorerRenderer;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ActiveModeLeadingEdge {
    // The tab starts on the sidebar perimeter and paints that shared edge.
    OwnPerimeter,
    // The tab starts one cell inside a perimeter already painted by the shell.
    BorrowAdjacentPerimeter,
    // The tab is a peer inside the header and paints both of its own edges.
    Internal,
}

/// Inputs to [`FileExplorerRenderer::trailing_slot_screen_bounds`], grouped
/// so the call takes one argument instead of eight.
pub(crate) struct TrailingSlotBoundsCtx<'a> {
    pub view: &'a FileTreeView,
    pub node_id: NodeId,
    pub indent: usize,
    pub content_width: usize,
    pub slot_resolution: &'a ExplorerSlotResolution,
    pub tree_indicator_collapsed: &'a str,
    pub tree_indicator_expanded: &'a str,
    /// The same component geometry that painted this row.
    pub layout: crate::view::ui::FileExplorerLayout,
}

impl FileExplorerRenderer {
    fn active_mode_frame(
        label: &str,
        width: u16,
        leading_edge: ActiveModeLeadingEdge,
    ) -> (String, String, String) {
        let width = width as usize;
        if width == 0 {
            return (String::new(), String::new(), String::new());
        }
        if width == 1 {
            return match leading_edge {
                ActiveModeLeadingEdge::OwnPerimeter => {
                    ("┌".to_string(), "│".to_string(), "│".to_string())
                }
                ActiveModeLeadingEdge::BorrowAdjacentPerimeter => {
                    ("┐".to_string(), "│".to_string(), "└".to_string())
                }
                ActiveModeLeadingEdge::Internal => {
                    ("┌".to_string(), "│".to_string(), "┘".to_string())
                }
            };
        }

        let borrows_perimeter = leading_edge == ActiveModeLeadingEdge::BorrowAdjacentPerimeter;
        let inner_width = width - if borrows_perimeter { 1 } else { 2 };
        let mut clipped = String::new();
        let mut used = 0usize;
        for grapheme in unicode_segmentation::UnicodeSegmentation::graphemes(label, true) {
            let next = used.saturating_add(str_width(grapheme));
            if next > inner_width {
                break;
            }
            clipped.push_str(grapheme);
            used = next;
        }
        let remaining = inner_width.saturating_sub(used);
        let left = remaining.div_ceil(2);
        let right = remaining.saturating_sub(left);
        let label_row = format!(
            "{}{}{clipped}{}│",
            if borrows_perimeter { "" } else { "│" },
            " ".repeat(left),
            " ".repeat(right)
        );
        let top = format!(
            "{}{}┐",
            if borrows_perimeter { "" } else { "┌" },
            "─".repeat(inner_width)
        );
        let bottom = format!(
            "{}{}└",
            match leading_edge {
                ActiveModeLeadingEdge::OwnPerimeter => "│",
                ActiveModeLeadingEdge::BorrowAdjacentPerimeter => "",
                ActiveModeLeadingEdge::Internal => "┘",
            },
            " ".repeat(inner_width)
        );
        (top, label_row, bottom)
    }

    fn is_desktop(layout: crate::view::ui::FileExplorerLayout) -> bool {
        layout.presentation == crate::view::ui::ShellPresentation::Desktop
    }

    /// Paint the desktop sidebar's selected local mode and its one shared
    /// workbench-facing divider. Explore owns the same adaptive band as the
    /// active document tab; the same component layout is cached for input.
    fn render_desktop_chrome(
        frame: &mut Frame,
        layout: crate::view::ui::FileExplorerLayout,
        active_mode: crate::app::workspace_changes::WorkspaceSidebarMode,
        mode_context: String,
        mode_style: Style,
        border_style: Style,
        theme: &Theme,
    ) {
        if layout.outer.width == 0 || layout.outer.height == 0 {
            return;
        }
        frame.render_widget(
            Block::default().style(Style::default().bg(theme.editor_bg)),
            layout.outer,
        );
        // Expanded desktop chrome spends its first row on breathing room; the
        // sibling active tab paints its top edge there. The Explorer identity
        // lives on the shared lower label/baseline row.
        frame.render_widget(
            Block::default().style(Style::default().bg(theme.tab_separator_bg)),
            layout.header,
        );
        let separate_baseline = layout.header.height >= 3;
        let header_style = if separate_baseline {
            Style::default()
                .fg(theme.split_separator_fg)
                .bg(theme.tab_separator_bg)
        } else {
            crate::view::ui::tabs::tab_strip_baseline_style(theme).fg(theme.split_separator_fg)
        };
        let label_row = crate::view::ui::layout::desktop_chrome_label_y(layout.header);
        let baseline_row = crate::view::ui::layout::desktop_chrome_baseline_y(layout.header);
        let baseline = ratatui::layout::Rect::new(
            layout.header.x,
            baseline_row,
            layout.header.width,
            u16::from(layout.header.height > 0),
        );
        frame.render_widget(
            Paragraph::new(if separate_baseline {
                "─".repeat(baseline.width as usize)
            } else {
                " ".repeat(baseline.width as usize)
            })
            .style(header_style),
            baseline,
        );

        // Paint only real local modes. The active mode opens into the shared
        // body baseline; its peer remains a quiet clickable tab in the same
        // band. Both rectangles come from the cached component layout.
        for (mode, rect) in [
            (
                crate::app::workspace_changes::WorkspaceSidebarMode::Explore,
                layout.mode_tab,
            ),
            (
                crate::app::workspace_changes::WorkspaceSidebarMode::Find,
                layout.find_mode_tab,
            ),
            (
                crate::app::workspace_changes::WorkspaceSidebarMode::Changes,
                layout.changes_mode_tab,
            ),
        ] {
            if rect.width == 0 {
                continue;
            }
            let active = mode == active_mode;
            let mode_bg = if active {
                mode_style.bg.unwrap_or(theme.tab_active_bg)
            } else {
                theme.tab_separator_bg
            };
            let active_frame = active.then(|| {
                let leading_edge = if rect.x == layout.outer.x {
                    ActiveModeLeadingEdge::OwnPerimeter
                } else if rect.x == layout.outer.x.saturating_add(1) {
                    ActiveModeLeadingEdge::BorrowAdjacentPerimeter
                } else {
                    ActiveModeLeadingEdge::Internal
                };
                Self::active_mode_frame(mode.label().as_ref(), rect.width, leading_edge)
            });
            if separate_baseline && active {
                let (top, _, opening) = active_frame.as_ref().expect("active frame");
                frame.render_widget(
                    Paragraph::new(top.as_str())
                        .style(Style::default().fg(theme.split_separator_fg).bg(mode_bg)),
                    ratatui::layout::Rect::new(rect.x, layout.header.y, rect.width, 1),
                );
                frame.render_widget(
                    Paragraph::new(opening.as_str())
                        .style(Style::default().fg(theme.split_separator_fg).bg(mode_bg)),
                    ratatui::layout::Rect::new(rect.x, baseline_row, rect.width, 1),
                );
            }

            let label = mode.label();
            let mode_text = if separate_baseline && active {
                active_frame.expect("active frame").1
            } else {
                let width = rect.width as usize;
                let clipped = label.chars().take(width).collect::<String>();
                let label_width = str_width(&clipped);
                let left = width.saturating_sub(label_width) / 2;
                let right = width.saturating_sub(label_width).saturating_sub(left);
                format!("{}{clipped}{}", " ".repeat(left), " ".repeat(right))
            };
            let style = if active {
                mode_style
            } else {
                crate::view::ui::tabs::tab_strip_label_style(theme, separate_baseline)
                    .fg(theme.tab_inactive_fg)
            };
            frame.render_widget(
                Paragraph::new(mode_text)
                    .style(style.bg(mode_bg).remove_modifier(Modifier::UNDERLINED)),
                rect,
            );
        }

        // Remote/filter context is subordinate to the selected mode and clips
        // without moving the stable trailing action rail.
        let chosen = if mode_context.is_empty() {
            String::new()
        } else {
            format!(" {mode_context} ")
        };
        let mut used = 0usize;
        let clipped = unicode_segmentation::UnicodeSegmentation::graphemes(chosen.as_str(), true)
            .take_while(|grapheme| {
                let next = used.saturating_add(str_width(grapheme));
                let fits = next <= layout.mode_context.width as usize;
                if fits {
                    used = next;
                }
                fits
            })
            .collect::<String>();
        let clipped_width = str_width(&clipped).min(layout.mode_context.width as usize) as u16;
        frame.render_widget(
            Paragraph::new(clipped).style(
                crate::view::ui::tabs::tab_strip_label_style(theme, separate_baseline)
                    .fg(theme.tab_inactive_fg)
                    .bg(theme.tab_separator_bg),
            ),
            ratatui::layout::Rect::new(layout.mode_context.x, label_row, clipped_width, 1),
        );

        // Paint the complete three-cell action group before the glyph-specific
        // hover pass. Its middle cell is the close target; the outer cells are
        // deliberate one-cell padding rather than accidental empty toolbar.
        if layout.actions.width > 0 {
            frame.render_widget(
                Paragraph::new(" ".repeat(layout.actions.width as usize)).style(
                    crate::view::ui::tabs::tab_strip_label_style(theme, separate_baseline),
                ),
                layout.actions,
            );
        }

        let divider = layout.resize_boundary;
        let divider_lines = (0..divider.height)
            .map(|_| Line::from(Span::styled("│", border_style)))
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(divider_lines), divider);
    }
    /// The explorer panel's title in its non-search state: `" File Explorer (kb) "`
    /// locally, `" [host] (kb) "` on a remote connection. Shared by the
    /// materialised panel and the loading placeholder
    /// ([`Self::render_placeholder`]) so the chrome can't drift between the two
    /// build phases — the tree landing must change nothing but the list body.
    fn panel_title(remote_connection: Option<&str>, keybinding_suffix: &str) -> String {
        if let Some(host) = remote_connection {
            // Extract just the hostname from "user@host" or "user@host:port"
            let hostname = host
                .split('@')
                .next_back()
                .unwrap_or(host)
                .split(':')
                .next()
                .unwrap_or(host);
            format!(" [{}]{} ", hostname, keybinding_suffix)
        } else {
            format!(" File Explorer{} ", keybinding_suffix)
        }
    }

    /// Context shown after the persistent Explore mode. Remote identity stays
    /// visible without replacing the mode itself.
    fn desktop_mode_context(remote_connection: Option<&str>) -> String {
        if let Some(host) = remote_connection {
            let hostname = host
                .split('@')
                .next_back()
                .unwrap_or(host)
                .split(':')
                .next()
                .unwrap_or(host);
            format!("[{hostname}]")
        } else {
            String::new()
        }
    }

    /// Title + border styles for the panel chrome: warning colors when the
    /// remote is disconnected and a typographic identity cue when focused.
    /// Shared with [`Self::render_placeholder`] for the same no-drift reason as
    /// [`Self::panel_title`].
    fn panel_chrome_styles(
        remote_connection: Option<&str>,
        is_focused: bool,
        theme: &Theme,
    ) -> (Style, Style) {
        let remote_disconnected = remote_connection
            .map(|c| c.contains("(Disconnected)"))
            .unwrap_or(false);
        if remote_disconnected {
            (
                Style::default()
                    .fg(theme.status_error_indicator_fg)
                    .bg(theme.status_error_indicator_bg)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(theme.status_error_indicator_bg),
            )
        } else if is_focused {
            (
                Style::default()
                    .fg(theme.tab_active_fg)
                    .bg(theme.tab_active_bg)
                    .add_modifier(Modifier::BOLD),
                // Focus is carried by the composed identity and selected-row
                // cursor. The shared ownership edge stays quiet.
                Style::default().fg(theme.split_separator_fg),
            )
        } else {
            (
                // Keep the local panel identity legible even when the editor
                // owns focus. It shares the inactive-tab hierarchy rather than
                // fading to gutter text or acquiring an opaque header slab.
                Style::default()
                    .fg(theme.tab_inactive_fg)
                    .bg(theme.tab_inactive_bg),
                Style::default().fg(theme.split_separator_fg),
            )
        }
    }

    /// Render the close button "×" at the right side of the title bar.
    /// Shared by the materialised panel and the loading placeholder.
    fn render_close_button(
        frame: &mut Frame,
        layout: crate::view::ui::FileExplorerLayout,
        theme: &Theme,
        close_button_hovered: bool,
    ) {
        let close_fg = if close_button_hovered {
            theme.tab_close_hover_fg
        } else {
            theme.line_number_fg
        };
        let close_bg = if close_button_hovered {
            theme.tab_hover_bg
        } else {
            theme.tab_separator_bg
        };
        let close_button = ratatui::widgets::Paragraph::new("×").style(
            crate::view::ui::tabs::tab_strip_label_style(theme, layout.header.height >= 3)
                .fg(close_fg)
                .bg(close_bg),
        );
        frame.render_widget(close_button, layout.close_button);
    }

    /// Render the loading placeholder shown while the tree is still being
    /// built (initial async build or expand-to-path sync): the panel's FINAL
    /// chrome — same title, borders, styles, and close button as the
    /// materialised panel — with a dimmed "Loading…" body in place of the
    /// list. The tree landing therefore swaps only the body content; the
    /// page layout and the panel chrome are pixel-identical before and after
    /// the load, so a slow (e.g. remote) build never causes a two-stage
    /// paint of the surrounding window.
    #[allow(clippy::too_many_arguments)]
    pub fn render_placeholder(
        frame: &mut Frame,
        layout: crate::view::ui::FileExplorerLayout,
        active_mode: crate::app::workspace_changes::WorkspaceSidebarMode,
        is_focused: bool,
        keybinding_resolver: &crate::input::keybindings::KeybindingResolver,
        current_context: crate::input::keybindings::KeyContext,
        theme: &Theme,
        close_button_hovered: bool,
        remote_connection: Option<&str>,
        init_error: Option<&str>,
    ) {
        use ratatui::layout::Alignment;
        use ratatui::widgets::Paragraph;

        let area = layout.outer;
        let keybinding_suffix = keybinding_resolver
            .get_keybinding_for_action(
                &crate::input::keybindings::Action::FocusFileExplorer,
                current_context,
            )
            .map(|kb| format!(" ({})", kb))
            .unwrap_or_default();
        let title = if Self::is_desktop(layout) {
            Self::desktop_mode_context(remote_connection)
        } else {
            Self::panel_title(remote_connection, &keybinding_suffix)
        };
        let (title_style, border_style) =
            Self::panel_chrome_styles(remote_connection, is_focused, theme);

        if Self::is_desktop(layout) {
            Self::render_desktop_chrome(
                frame,
                layout,
                active_mode,
                title,
                title_style,
                border_style,
                theme,
            );
            let placeholder_text = init_error
                .map(|error| format!("Explorer unavailable\n{error}"))
                .unwrap_or_else(|| rust_i18n::t!("explorer.loading").to_string());
            // Transitional states begin at the same content origin as the
            // populated tree. Centering them made the sidebar visibly jump to
            // a different component grammar while a remote tree materialized.
            let placeholder = Paragraph::new(format!("  {placeholder_text}"))
                .style(
                    Style::default()
                        .fg(theme.line_number_fg)
                        .bg(theme.editor_bg),
                )
                .alignment(Alignment::Left);
            frame.render_widget(placeholder, layout.content);
        } else {
            let block = Block::default()
                .borders(Borders::ALL)
                .title(title)
                .title_style(title_style)
                .border_style(border_style)
                .style(Style::default().bg(theme.editor_bg));
            let placeholder_text = init_error
                .map(|error| format!("Explorer unavailable\n{error}"))
                .unwrap_or_else(|| rust_i18n::t!("explorer.loading").to_string());
            let placeholder = Paragraph::new(placeholder_text)
                .style(Style::default().fg(theme.line_number_fg))
                .alignment(Alignment::Center)
                .block(block);
            frame.render_widget(placeholder, area);
        }

        Self::render_close_button(frame, layout, theme, close_button_hovered);
    }

    /// Check if a directory contains any modified files
    fn folder_has_modified_files(
        folder_path: &PathBuf,
        files_with_unsaved_changes: &HashSet<PathBuf>,
    ) -> bool {
        for modified_file in files_with_unsaved_changes {
            if modified_file.starts_with(folder_path) {
                return true;
            }
        }
        false
    }

    /// Render the file explorer in the given frame area
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        view: &mut FileTreeView,
        frame: &mut Frame,
        layout: crate::view::ui::FileExplorerLayout,
        active_mode: crate::app::workspace_changes::WorkspaceSidebarMode,
        deco: ExplorerDecorations<'_>,
        is_focused: bool,
        files_with_unsaved_changes: &HashSet<PathBuf>,
        keybinding_resolver: &crate::input::keybindings::KeybindingResolver,
        current_context: crate::input::keybindings::KeyContext,
        theme: &Theme,
        close_button_hovered: bool,
        remote_connection: Option<&str>,
        cut_paths: &[PathBuf],
        config: &crate::config::FileExplorerConfig,
        // The explorer is only ever painted by the TUI path, which always
        // records theme-key provenance — so this isn't `Option` like the other
        // chrome renderers (tabs/menu/status_bar), whose legacy/offscreen
        // callers pass `None`.
        rec: &mut CellThemeRecorder,
        // When false, compute layout (viewport height for scrolling) but draw no
        // cells — the frontend renders the sidebar natively from
        // `Editor::file_explorer_view`. The TUI always passes `true`.
        draw: bool,
    ) {
        let area = layout.outer;
        // Viewport height drives scrolling math AND the web projection's visible
        // window, so it must be set on every render regardless of `draw`.
        let viewport_height_pre = layout.content.height as usize;
        view.set_viewport_height(viewport_height_pre);
        if !draw {
            return;
        }
        let search_active = view.is_search_active();
        // The tree-indicator glyphs are the only config the inner renderers
        // need; pull them out here and forward as `&str` so the helpers don't
        // depend on the whole config struct.
        let tree_indicator_collapsed = config.tree_indicator_collapsed.as_str();
        let tree_indicator_expanded = config.tree_indicator_expanded.as_str();

        // Seed the whole explorer rect with its surface keys so border/content
        // rows resolve to the explorer; the selected row is refined below.
        for row in layout.outer.y..layout.outer.bottom() {
            rec.run(
                layout.outer.x,
                row,
                layout.outer.width,
                Some("editor.fg"),
                Some("editor.bg"),
                "File Explorer",
            );
        }

        // Viewport height already applied above (before the `draw` early-out).
        let viewport_height = viewport_height_pre;

        let display_nodes = view.get_display_nodes();
        let scroll_offset = view.get_scroll_offset();
        let selected_index = view.get_selected_index();

        // Clamp scroll_offset to valid range to prevent panic after tree mutations
        // (e.g., when deleting a folder with many children while scrolled down)
        // Issue #562: scroll_offset can become larger than display_nodes.len()
        let scroll_offset = scroll_offset.min(display_nodes.len());

        // Only render the visible subset of items (for manual scroll control)
        // This prevents ratatui's List widget from auto-scrolling
        let visible_end = (scroll_offset + viewport_height).min(display_nodes.len());
        let visible_items = &display_nodes[scroll_offset..visible_end];

        // Available width for content (subtract borders and cursor indicator)
        let content_width = layout.content_width();

        let multi_selection = view.multi_selection();

        // Create list items for visible nodes only
        let items: Vec<ListItem> = visible_items
            .iter()
            .enumerate()
            .map(|(viewport_idx, &(node_id, indent))| {
                let actual_idx = scroll_offset + viewport_idx;
                let is_selected = selected_index == Some(actual_idx);
                let is_multi_selected = multi_selection.contains(&node_id);
                let fuzzy_match = if search_active {
                    view.get_match_for_node(node_id)
                } else {
                    None
                };
                Self::render_node(
                    view,
                    deco,
                    node_id,
                    indent,
                    is_selected,
                    is_multi_selected,
                    is_focused,
                    files_with_unsaved_changes,
                    theme,
                    content_width,
                    fuzzy_match.as_ref(),
                    cut_paths,
                    tree_indicator_collapsed,
                    tree_indicator_expanded,
                )
            })
            .collect();

        // Build the title with keybinding and optional remote host
        let keybinding_suffix = keybinding_resolver
            .get_keybinding_for_action(
                &crate::input::keybindings::Action::FocusFileExplorer,
                current_context,
            )
            .map(|kb| format!(" ({})", kb))
            .unwrap_or_default();

        // An active tree filter is context within Explore, not a replacement
        // for the local mode identity.
        let title = if search_active {
            if Self::is_desktop(layout) {
                format!("/{}", view.search_query())
            } else {
                format!(" /{} ", view.search_query())
            }
        } else if Self::is_desktop(layout) {
            Self::desktop_mode_context(remote_connection)
        } else {
            Self::panel_title(remote_connection, &keybinding_suffix)
        };

        let (title_style, border_style) =
            Self::panel_chrome_styles(remote_connection, is_focused, theme);

        // Create the list widget
        let mut list =
            List::new(items).highlight_style(Self::selected_row_style(theme, is_focused));
        if Self::is_desktop(layout) {
            Self::render_desktop_chrome(
                frame,
                layout,
                active_mode,
                title,
                title_style,
                border_style,
                theme,
            );
        } else {
            list = list.block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(title)
                    .title_style(title_style)
                    .border_style(border_style)
                    .style(Style::default().bg(theme.editor_bg)),
            );
        }

        // Create list state for scrolling
        // Since we're only passing visible items, the selection is relative to viewport
        let mut list_state = ListState::default();
        if let Some(selected) = selected_index {
            if selected >= scroll_offset && selected < scroll_offset + viewport_height {
                // Selected item is in the visible range
                list_state.select(Some(selected - scroll_offset));
            }
        }

        let list_area = if Self::is_desktop(layout) {
            layout.content
        } else {
            area
        };
        frame.render_stateful_widget(list, list_area, &mut list_state);

        // Refine the selected row with its highlight keys (focused → selection
        // background, blurred → current-line background).
        if let Some(selected) = selected_index {
            if selected >= scroll_offset && selected < scroll_offset + viewport_height {
                let bg_key = if is_focused {
                    "editor.selection_bg"
                } else {
                    "editor.current_line_bg"
                };
                if let Some(selected_row) = layout.content_row(selected - scroll_offset) {
                    rec.run(
                        selected_row.x,
                        selected_row.y,
                        selected_row.width,
                        Some("editor.fg"),
                        Some(bg_key),
                        "File Explorer",
                    );
                }
            }
        }

        // Render close button "×" at the right side of the title bar
        Self::render_close_button(frame, layout, theme, close_button_hovered);

        // When focused, show a blinking cursor indicator at the selected row
        // We render a cursor indicator character and position the hardware cursor there
        // The hardware cursor provides efficient terminal-native blinking
        if is_focused {
            if let Some(selected) = selected_index {
                if selected >= scroll_offset && selected < scroll_offset + viewport_height {
                    // Render a cursor indicator character that the hardware cursor will blink over
                    let cursor_indicator = ratatui::widgets::Paragraph::new("▌")
                        .style(Style::default().fg(theme.cursor));
                    if let Some(cursor_area) = layout.cursor_at(selected - scroll_offset) {
                        frame.render_widget(cursor_indicator, cursor_area);

                        // Position hardware cursor here for blinking effect
                        frame.set_cursor_position((cursor_area.x, cursor_area.y));
                    }
                }
            }
        }
    }

    /// Render repository state inside the same persistent workspace-sidebar
    /// shell as Explore. Section headings are structural rows; only file rows
    /// participate in keyboard/pointer selection.
    #[allow(clippy::too_many_arguments)]
    pub fn render_changes(
        state: &mut crate::app::workspace_changes::WorkspaceChangesState,
        frame: &mut Frame,
        layout: crate::view::ui::FileExplorerLayout,
        is_focused: bool,
        theme: &Theme,
        close_button_hovered: bool,
        remote_connection: Option<&str>,
        rec: &mut CellThemeRecorder,
        draw: bool,
    ) {
        if !draw {
            return;
        }
        for row in layout.outer.y..layout.outer.bottom() {
            rec.run(
                layout.outer.x,
                row,
                layout.outer.width,
                Some("editor.fg"),
                Some("editor.bg"),
                "Workspace Changes",
            );
        }
        let (mode_style, border_style) =
            Self::panel_chrome_styles(remote_connection, is_focused, theme);
        Self::render_desktop_chrome(
            frame,
            layout,
            crate::app::workspace_changes::WorkspaceSidebarMode::Changes,
            Self::desktop_mode_context(remote_connection),
            mode_style,
            border_style,
            theme,
        );

        use crate::app::workspace_changes::{ChangeCategory, ChangesContent};
        if !matches!(state.content, ChangesContent::Ready) {
            let text = match &state.content {
                ChangesContent::Loading => {
                    format!("  {}", rust_i18n::t!("workspace_changes.refreshing"))
                }
                ChangesContent::Clean => {
                    format!("  {}", rust_i18n::t!("workspace_changes.clean"))
                }
                ChangesContent::NotRepository => {
                    format!("  {}", rust_i18n::t!("workspace_changes.not_repository"))
                }
                ChangesContent::Error(error) => format!(
                    "  {}\n  {error}",
                    rust_i18n::t!("workspace_changes.unavailable")
                ),
                ChangesContent::Ready => String::new(),
            };
            frame.render_widget(
                Paragraph::new(text).style(
                    Style::default()
                        .fg(theme.line_number_fg)
                        .bg(theme.editor_bg),
                ),
                layout.content,
            );
            Self::render_close_button(frame, layout, theme, close_button_hovered);
            return;
        }

        let selected_display_row = state.display_row_for_entry(state.selected);
        let start = state.scroll_offset;
        let end = start.saturating_add(layout.content.height as usize);
        let content_width = layout.content.width.saturating_sub(1) as usize;
        let mut absolute_row = 0usize;
        let mut items = Vec::new();
        for category in ChangeCategory::ALL {
            let category_entries = state
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.category == category)
                .collect::<Vec<_>>();
            if category_entries.is_empty() {
                continue;
            }
            if (start..end).contains(&absolute_row) {
                items.push(ListItem::new(Line::from(Span::styled(
                    format!("  {} ({})", category.label(), category_entries.len()),
                    Style::default()
                        .fg(theme.line_number_fg)
                        .bg(theme.editor_bg)
                        .add_modifier(Modifier::BOLD),
                ))));
            }
            absolute_row += 1;
            for (_, entry) in category_entries {
                if (start..end).contains(&absolute_row) {
                    let marker_fg = match (entry.category, entry.status) {
                        (ChangeCategory::Untracked, _) | (_, 'A') => theme.syntax_string,
                        (_, 'D') => theme.diagnostic_error_fg,
                        (_, 'R' | 'C') => theme.syntax_type,
                        _ => theme.diagnostic_warning_fg,
                    };
                    let marker = match entry.category {
                        ChangeCategory::Staged => format!("{}+", entry.status),
                        ChangeCategory::Untracked => "??".to_string(),
                        ChangeCategory::Unstaged => format!("{} ", entry.status),
                    };
                    let prefix_width = 5usize;
                    let available = content_width.saturating_sub(prefix_width);
                    let path = entry.path.to_string_lossy();
                    let mut used = 0usize;
                    let clipped =
                        unicode_segmentation::UnicodeSegmentation::graphemes(path.as_ref(), true)
                            .take_while(|grapheme| {
                                let next = used.saturating_add(str_width(grapheme));
                                let fits = next <= available;
                                if fits {
                                    used = next;
                                }
                                fits
                            })
                            .collect::<String>();
                    items.push(ListItem::new(Line::from(vec![
                        Span::raw("  "),
                        Span::styled(marker, Style::default().fg(marker_fg)),
                        Span::raw(" "),
                        Span::styled(clipped, Style::default().fg(theme.editor_fg)),
                    ])));
                }
                absolute_row += 1;
            }
        }

        let mut list_state = ListState::default();
        if let Some(row) = selected_display_row {
            if (start..end).contains(&row) {
                list_state.select(Some(row - start));
            }
        }
        let list = List::new(items).highlight_style(Self::selected_row_style(theme, is_focused));
        frame.render_stateful_widget(list, layout.content, &mut list_state);

        if is_focused {
            if let Some(row) = selected_display_row.filter(|row| (start..end).contains(row)) {
                if let Some(cursor_area) = layout.cursor_at(row - start) {
                    frame.render_widget(
                        Paragraph::new("▌").style(Style::default().fg(theme.cursor)),
                        cursor_area,
                    );
                    frame.set_cursor_position((cursor_area.x, cursor_area.y));
                }
            }
        }
        Self::render_close_button(frame, layout, theme, close_button_hovered);
    }

    /// Render the persistent Live Grep projection. The query and result
    /// selection are window-owned; search execution remains plugin-owned.
    #[allow(clippy::too_many_arguments)]
    pub fn render_find(
        state: &mut crate::app::workspace_find::WorkspaceFindState,
        frame: &mut Frame,
        layout: crate::view::ui::FileExplorerLayout,
        is_focused: bool,
        theme: &Theme,
        close_button_hovered: bool,
        remote_connection: Option<&str>,
        rec: &mut CellThemeRecorder,
        draw: bool,
    ) {
        if !draw {
            return;
        }
        for row in layout.outer.y..layout.outer.bottom() {
            rec.run(
                layout.outer.x,
                row,
                layout.outer.width,
                Some("editor.fg"),
                Some("editor.bg"),
                "Workspace Find",
            );
        }
        let (mode_style, border_style) =
            Self::panel_chrome_styles(remote_connection, is_focused, theme);
        Self::render_desktop_chrome(
            frame,
            layout,
            crate::app::workspace_changes::WorkspaceSidebarMode::Find,
            Self::desktop_mode_context(remote_connection),
            mode_style,
            border_style,
            theme,
        );

        let query_width = layout.find_query.width.saturating_sub(2) as usize;
        let graphemes =
            unicode_segmentation::UnicodeSegmentation::graphemes(state.query.as_str(), true)
                .collect::<Vec<_>>();
        let mut used = 0usize;
        let mut visible = Vec::new();
        for grapheme in graphemes.into_iter().rev() {
            let width = str_width(grapheme);
            if used.saturating_add(width) > query_width {
                break;
            }
            used += width;
            visible.push(grapheme);
        }
        visible.reverse();
        let query = format!("› {}", visible.concat());
        frame.render_widget(
            Paragraph::new(query).style(Style::default().fg(theme.editor_fg).bg(if is_focused {
                theme.current_line_bg
            } else {
                theme.editor_bg
            })),
            layout.find_query,
        );

        use crate::app::workspace_find::WorkspaceFindContent;
        if !matches!(state.content, WorkspaceFindContent::Ready) {
            let text = match &state.content {
                WorkspaceFindContent::Empty => rust_i18n::t!("workspace_find.empty"),
                WorkspaceFindContent::Searching => rust_i18n::t!("workspace_find.searching"),
                WorkspaceFindContent::NoResults => rust_i18n::t!("workspace_find.no_results"),
                WorkspaceFindContent::Error(_) => rust_i18n::t!("workspace_find.unavailable"),
                WorkspaceFindContent::Ready => unreachable!(),
            };
            let detail = match &state.content {
                WorkspaceFindContent::Error(error) => format!("  {text}\n  {error}"),
                _ => format!("  {text}"),
            };
            frame.render_widget(
                Paragraph::new(detail).style(
                    Style::default()
                        .fg(theme.line_number_fg)
                        .bg(theme.editor_bg),
                ),
                layout.find_results,
            );
        } else {
            let display_rows = state.display_rows();
            let height = layout.find_results.height as usize;
            let end = state
                .scroll_offset
                .saturating_add(height)
                .min(display_rows.len());
            let items = display_rows[state.scroll_offset..end]
                .iter()
                .map(|display_row| {
                    let (row, style) = match display_row {
                        crate::app::workspace_find::WorkspaceFindDisplayRow::File {
                            path,
                            matches,
                        } => (
                            format!("┬ {path}  {matches}"),
                            Style::default()
                                .fg(theme.line_number_fg)
                                .bg(theme.editor_bg)
                                .add_modifier(Modifier::BOLD),
                        ),
                        crate::app::workspace_find::WorkspaceFindDisplayRow::Match {
                            result_index,
                        } => {
                            let result = &state.results[*result_index];
                            let dirty = matches!(
                                result.source,
                                fresh_core::api::WorkspaceFindSource::UnsavedBuffer
                            )
                            .then_some("● ")
                            .unwrap_or("");
                            (
                                format!(
                                    "  {dirty}{}:{}  {}",
                                    result.line,
                                    result.column,
                                    result.content.trim()
                                ),
                                Style::default().fg(theme.editor_fg).bg(theme.editor_bg),
                            )
                        }
                    };
                    let mut used = 0usize;
                    let clipped =
                        unicode_segmentation::UnicodeSegmentation::graphemes(row.as_str(), true)
                            .take_while(|grapheme| {
                                let next = used.saturating_add(str_width(grapheme));
                                let fits = next <= layout.find_results.width as usize;
                                if fits {
                                    used = next;
                                }
                                fits
                            })
                            .collect::<String>();
                    ListItem::new(clipped).style(style)
                })
                .collect::<Vec<_>>();
            let mut list_state = ListState::default();
            if let Some(selected_row) = display_rows.iter().position(|row| {
                matches!(
                    row,
                    crate::app::workspace_find::WorkspaceFindDisplayRow::Match { result_index }
                        if *result_index == state.selected
                )
            }) {
                if selected_row >= state.scroll_offset && selected_row < end {
                    list_state.select(Some(selected_row - state.scroll_offset));
                }
            }
            let list = List::new(items)
                .style(Style::default().fg(theme.editor_fg).bg(theme.editor_bg))
                .highlight_style(Self::selected_row_style(theme, is_focused));
            frame.render_stateful_widget(list, layout.find_results, &mut list_state);
        }

        Self::render_close_button(frame, layout, theme, close_button_hovered);
        if is_focused && layout.find_query.width > 1 {
            let cursor_x = layout
                .find_query
                .x
                .saturating_add(2)
                .saturating_add(used.min(query_width) as u16)
                .min(layout.find_query.right().saturating_sub(1));
            frame.set_cursor_position((cursor_x, layout.find_query.y));
        }
    }

    /// Render a single tree node as a ListItem
    #[allow(clippy::too_many_arguments)]
    fn render_node(
        view: &FileTreeView,
        deco: ExplorerDecorations<'_>,
        node_id: NodeId,
        indent: usize,
        is_selected: bool,
        is_multi_selected: bool,
        is_focused: bool,
        files_with_unsaved_changes: &HashSet<PathBuf>,
        theme: &Theme,
        content_width: usize,
        fuzzy_match: Option<&FuzzyMatch>,
        cut_paths: &[PathBuf],
        tree_indicator_collapsed: &str,
        tree_indicator_expanded: &str,
    ) -> ListItem<'static> {
        let line = Self::build_node_line(
            view,
            deco,
            node_id,
            indent,
            is_selected,
            is_multi_selected,
            is_focused,
            files_with_unsaved_changes,
            theme,
            content_width,
            fuzzy_match,
            cut_paths,
            tree_indicator_collapsed,
            tree_indicator_expanded,
        );
        let row_style = if is_selected || is_multi_selected {
            Self::selected_row_style(theme, is_focused)
        } else {
            Style::default().bg(theme.editor_bg)
        };
        ListItem::new(line).style(row_style)
    }

    /// Preserve Explorer selection as a semantic state even when the theme's
    /// selection/current-line backgrounds intentionally inherit the terminal.
    /// Opaque themes keep their existing appearance because their modifier is
    /// empty; native-palette themes can use `Reversed` without inventing a
    /// fixed color that may disappear against the host palette.
    fn selected_row_style(theme: &Theme, is_focused: bool) -> Style {
        let style = if is_focused {
            Style::default().bg(theme.selection_bg).fg(theme.editor_fg)
        } else {
            Style::default().bg(theme.current_line_bg)
        };
        style.add_modifier(theme.selection_modifier)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_node_line(
        view: &FileTreeView,
        deco: ExplorerDecorations<'_>,
        node_id: NodeId,
        indent: usize,
        is_selected: bool,
        is_multi_selected: bool,
        is_focused: bool,
        files_with_unsaved_changes: &HashSet<PathBuf>,
        theme: &Theme,
        content_width: usize,
        fuzzy_match: Option<&FuzzyMatch>,
        cut_paths: &[PathBuf],
        tree_indicator_collapsed: &str,
        tree_indicator_expanded: &str,
    ) -> Line<'static> {
        let node = view.tree().get_node(node_id).expect("Node should exist");

        let mut spans = Vec::new();
        // Names of any ancestor directories that compact-mode folded into
        // this row. Outermost-first; each gets prefixed before the anchor
        // name and joined by `/`.
        let chain_prefix_names: Vec<String> = view
            .compact_chain_for_anchor(node_id)
            .into_iter()
            .filter_map(|id| view.tree().get_node(id).map(|n| n.entry.name.clone()))
            .collect();

        // Width reserved for the tree-indicator column. We size it from the
        // configured collapsed/expanded glyphs (plus a trailing space) so file
        // and directory names stay aligned even when the user picks wider
        // custom indicators.
        let collapsed_w = str_width(tree_indicator_collapsed);
        let expanded_w = str_width(tree_indicator_expanded);
        let indicator_width = collapsed_w.max(expanded_w).max(1) + 1;

        let has_unsaved = if node.is_dir() {
            Self::folder_has_modified_files(&node.entry.path, files_with_unsaved_changes)
        } else {
            files_with_unsaved_changes.contains(&node.entry.path)
        };

        let is_pending_cut = cut_paths.iter().any(|cp| cp == &node.entry.path);
        let neutral_fg = if node
            .entry
            .metadata
            .as_ref()
            .map(|m| m.is_hidden)
            .unwrap_or(false)
        {
            theme.line_number_fg
        } else if node.entry.is_symlink() {
            theme.syntax_type
        } else if node.is_dir() {
            theme.syntax_keyword
        } else {
            theme.editor_fg
        };
        let slot_context = ExplorerSlotContext {
            path: &node.entry.path,
            is_dir: node.is_dir(),
            has_unsaved,
            is_symlink: node.entry.is_symlink(),
            is_hidden: node
                .entry
                .metadata
                .as_ref()
                .map(|m| m.is_hidden)
                .unwrap_or(false),
            decorations: deco.decorations,
            slot_overrides: deco.slot_overrides,
            theme,
            neutral_fg,
        };
        let slot_resolution = deco.slot_resolver.resolve(&slot_context);
        let leading_slot_width = slot_resolution
            .leading
            .as_ref()
            .map(|slot| slot.width() + 1)
            .unwrap_or(0);

        let base_fg = if is_pending_cut {
            theme.line_number_fg
        } else if let Some(name_color_hint) = slot_resolution.name_color_hint {
            name_color_hint
        } else if (is_selected || is_multi_selected) && is_focused {
            theme.editor_fg
        } else {
            neutral_fg
        };

        let chain_prefix_width: usize = chain_prefix_names.iter().map(|s| str_width(s) + 1).sum();
        let name_width = str_width(&node.entry.name);

        let indent_width = indent * 2;
        let left_side_width =
            indent_width + indicator_width + leading_slot_width + chain_prefix_width + name_width;
        let trailing_slot_width = slot_resolution
            .trailing
            .as_ref()
            .map(|slot| slot.width())
            .unwrap_or(0);
        let error_text = if node.is_error() { " [Error]" } else { "" };
        let error_width = str_width(error_text);
        let total_right_width = trailing_slot_width + error_width;

        if indent > 0 {
            spans.push(Span::raw("  ".repeat(indent)));
        }

        if node.is_dir() {
            let (indicator, glyph_width) = if node.is_expanded() {
                (format!("{} ", tree_indicator_expanded), expanded_w + 1)
            } else if node.is_collapsed() {
                (format!("{} ", tree_indicator_collapsed), collapsed_w + 1)
            } else if node.is_loading() {
                ("⟳ ".to_string(), 2)
            } else {
                ("! ".to_string(), 2)
            };
            spans.push(Span::styled(
                indicator,
                Style::default().fg(theme.diagnostic_warning_fg),
            ));
            let pad = indicator_width.saturating_sub(glyph_width);
            if pad > 0 {
                spans.push(Span::raw(" ".repeat(pad)));
            }
        } else {
            spans.push(Span::raw(" ".repeat(indicator_width)));
        }

        if let Some(slot) = slot_resolution.leading {
            let slot_width = slot.width();
            let slot_text_width = str_width(&slot.text);
            spans.push(Span::styled(slot.text, Style::default().fg(slot.fg)));
            let slot_padding = slot_width.saturating_sub(slot_text_width) + 1;
            spans.push(Span::raw(" ".repeat(slot_padding)));
        }

        let chain_segment_style = Style::default().fg(theme.syntax_keyword);
        let chain_separator_style = Style::default().fg(theme.line_number_fg);
        for name in &chain_prefix_names {
            spans.push(Span::styled(name.clone(), chain_segment_style));
            spans.push(Span::styled("/", chain_separator_style));
        }

        if let Some(fm) = fuzzy_match {
            Self::render_name_with_highlights(
                &node.entry.name,
                &fm.match_positions,
                base_fg,
                theme,
                &mut spans,
            );
        } else {
            spans.push(Span::styled(
                node.entry.name.clone(),
                Style::default().fg(base_fg),
            ));
        }

        let min_gap = 1;
        let padding = if left_side_width + min_gap + total_right_width < content_width {
            content_width - left_side_width - total_right_width
        } else {
            min_gap
        };
        spans.push(Span::raw(" ".repeat(padding)));

        if let Some(slot) = slot_resolution.trailing {
            spans.push(Span::styled(slot.text, Style::default().fg(slot.fg)));
        }

        if node.is_error() {
            spans.push(Span::styled(
                error_text,
                Style::default().fg(theme.diagnostic_error_fg),
            ));
        }

        Line::from(spans)
    }

    pub(crate) fn trailing_slot_screen_bounds(ctx: TrailingSlotBoundsCtx) -> Option<(u16, u16)> {
        let TrailingSlotBoundsCtx {
            view,
            node_id,
            indent,
            content_width,
            slot_resolution,
            tree_indicator_collapsed,
            tree_indicator_expanded,
            layout,
        } = ctx;
        let trailing_slot = slot_resolution.trailing.as_ref()?;
        let node = view.tree().get_node(node_id).expect("Node should exist");

        let chain_prefix_names: Vec<String> = view
            .compact_chain_for_anchor(node_id)
            .into_iter()
            .filter_map(|id| view.tree().get_node(id).map(|n| n.entry.name.clone()))
            .collect();
        let collapsed_w = str_width(tree_indicator_collapsed);
        let expanded_w = str_width(tree_indicator_expanded);
        let indicator_width = collapsed_w.max(expanded_w).max(1) + 1;
        let leading_slot_width = slot_resolution
            .leading
            .as_ref()
            .map(|slot| slot.width() + 1)
            .unwrap_or(0);
        let chain_prefix_width: usize = chain_prefix_names.iter().map(|s| str_width(s) + 1).sum();
        let name_width = str_width(&node.entry.name);
        let left_side_width =
            indent * 2 + indicator_width + leading_slot_width + chain_prefix_width + name_width;
        let trailing_slot_width = trailing_slot.width();
        let error_width = if node.is_error() {
            str_width(" [Error]")
        } else {
            0
        };
        let total_right_width = trailing_slot_width + error_width;
        let min_gap = 1;
        let padding = if left_side_width + min_gap + total_right_width < content_width {
            content_width - left_side_width - total_right_width
        } else {
            min_gap
        };
        let content_start_x = layout.content_origin.0;
        let slot_start = content_start_x + (left_side_width + padding) as u16;
        let slot_end = slot_start + trailing_slot_width as u16;
        Some((slot_start, slot_end))
    }

    /// Render a file/directory name with matched characters highlighted
    fn render_name_with_highlights(
        name: &str,
        match_positions: &[usize],
        base_fg: Color,
        theme: &Theme,
        spans: &mut Vec<Span<'static>>,
    ) {
        if match_positions.is_empty() {
            spans.push(Span::styled(name.to_string(), Style::default().fg(base_fg)));
            return;
        }

        let chars: Vec<char> = name.chars().collect();
        let match_set: std::collections::HashSet<usize> = match_positions.iter().copied().collect();

        let base_style = Style::default().fg(base_fg);
        let highlight_style = Style::default()
            .fg(theme.search_match_fg)
            .bg(theme.search_match_bg);

        let mut current_span = String::new();
        let mut current_is_match = false;

        for (i, &c) in chars.iter().enumerate() {
            let is_match = match_set.contains(&i);

            if i == 0 {
                current_is_match = is_match;
                current_span.push(c);
            } else if is_match == current_is_match {
                current_span.push(c);
            } else {
                // Style changed, push current span and start new one
                let style = if current_is_match {
                    highlight_style
                } else {
                    base_style
                };
                spans.push(Span::styled(current_span.clone(), style));
                current_span.clear();
                current_span.push(c);
                current_is_match = is_match;
            }
        }

        // Push final span
        if !current_span.is_empty() {
            let style = if current_is_match {
                highlight_style
            } else {
                base_style
            };
            spans.push(Span::styled(current_span, style));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::filesystem::StdFileSystem;
    use crate::services::fs::FsManager;
    use std::collections::{HashMap, HashSet};
    use std::fs as std_fs;
    use std::sync::Arc;
    use tempfile::TempDir;

    #[test]
    fn explore_active_frame_joins_perimeter_at_normal_and_constrained_widths() {
        let normal = FileExplorerRenderer::active_mode_frame(
            "Explore",
            10,
            ActiveModeLeadingEdge::OwnPerimeter,
        );
        assert_eq!(normal.0, "┌────────┐");
        assert_eq!(normal.1, "│ Explore│");
        assert_eq!(normal.2, "│        └");

        let constrained = FileExplorerRenderer::active_mode_frame(
            "Explore",
            6,
            ActiveModeLeadingEdge::OwnPerimeter,
        );
        assert_eq!(constrained.0, "┌────┐");
        assert_eq!(constrained.1, "│Expl│");
        assert_eq!(constrained.2, "│    └");
        for row in [normal.0, normal.1, normal.2] {
            assert_eq!(str_width(&row), 10);
        }
        for row in [constrained.0, constrained.1, constrained.2] {
            assert_eq!(str_width(&row), 6);
        }
    }

    #[test]
    fn changes_active_frame_has_balanced_leading_and_trailing_joints() {
        let normal =
            FileExplorerRenderer::active_mode_frame("Changes", 10, ActiveModeLeadingEdge::Internal);
        assert_eq!(normal.0, "┌────────┐");
        assert_eq!(normal.1, "│ Changes│");
        assert_eq!(normal.2, "┘        └");

        let constrained =
            FileExplorerRenderer::active_mode_frame("Changes", 6, ActiveModeLeadingEdge::Internal);
        assert_eq!(constrained.0, "┌────┐");
        assert_eq!(constrained.1, "│Chan│");
        assert_eq!(constrained.2, "┘    └");
        for row in [normal.0, normal.1, normal.2] {
            assert_eq!(str_width(&row), 10);
        }
        for row in [constrained.0, constrained.1, constrained.2] {
            assert_eq!(str_width(&row), 6);
        }
    }

    #[test]
    fn right_explore_frame_borrows_adjacent_perimeter_at_all_widths() {
        let normal = FileExplorerRenderer::active_mode_frame(
            "Explore",
            10,
            ActiveModeLeadingEdge::BorrowAdjacentPerimeter,
        );
        assert_eq!(normal.0, "─────────┐");
        assert_eq!(normal.1, " Explore │");
        assert_eq!(normal.2, "         └");

        let constrained = FileExplorerRenderer::active_mode_frame(
            "Explore",
            6,
            ActiveModeLeadingEdge::BorrowAdjacentPerimeter,
        );
        assert_eq!(constrained.0, "─────┐");
        assert_eq!(constrained.1, "Explo│");
        assert_eq!(constrained.2, "     └");
        for row in [normal.0, normal.1, normal.2] {
            assert_eq!(str_width(&row), 10);
        }
        for row in [constrained.0, constrained.1, constrained.2] {
            assert_eq!(str_width(&row), 6);
        }
    }

    #[test]
    fn unfocused_terminal_header_keeps_inactive_tab_identity() {
        let theme =
            Theme::load_builtin(crate::view::theme::THEME_TERMINAL).expect("terminal theme");
        let (title, border) = FileExplorerRenderer::panel_chrome_styles(None, false, &theme);

        assert_eq!(title.fg, Some(theme.tab_inactive_fg));
        assert_eq!(title.bg, Some(theme.tab_inactive_bg));
        assert!(!title.add_modifier.contains(Modifier::BOLD));
        assert_eq!(border.fg, Some(theme.split_separator_fg));
    }

    async fn create_renderer_view() -> (TempDir, FileTreeView) {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        std_fs::create_dir(root.join("src")).unwrap();
        std_fs::write(root.join("README.md"), "hello").unwrap();
        std_fs::write(root.join("src/schema.ts"), "export const value = 1;\n").unwrap();

        let manager = Arc::new(FsManager::new(Arc::new(StdFileSystem)));
        let mut tree = crate::view::file_tree::FileTree::new(root.to_path_buf(), manager)
            .await
            .unwrap();
        let root_id = tree.root_id();
        tree.expand_node(root_id).await.unwrap();
        let src_id = tree
            .get_node(root_id)
            .unwrap()
            .children
            .iter()
            .copied()
            .find(|id| tree.get_node(*id).unwrap().entry.name == "src")
            .unwrap();
        tree.expand_node(src_id).await.unwrap();

        (temp_dir, FileTreeView::new(tree))
    }

    fn build_line(
        view: &FileTreeView,
        node_id: NodeId,
        indent: usize,
        decorations: &FileExplorerDecorationCache,
        slot_overrides: &FileExplorerSlotOverrideCache,
        theme: &Theme,
    ) -> Line<'static> {
        let deco = ExplorerDecorations {
            slot_resolver: crate::view::file_tree::default_slot_providers().resolver(),
            decorations,
            slot_overrides,
        };
        FileExplorerRenderer::build_node_line(
            view,
            deco,
            node_id,
            indent,
            false,
            false,
            false,
            &HashSet::new(),
            theme,
            80,
            None,
            &[],
            ">",
            "▼",
        )
    }

    #[test]
    fn terminal_palette_explorer_selection_keeps_non_color_cue_when_blurred() {
        let terminal = Theme::load_builtin("terminal").unwrap();
        for focused in [true, false] {
            let style = FileExplorerRenderer::selected_row_style(&terminal, focused);
            assert!(style.add_modifier.contains(Modifier::REVERSED));
            assert_eq!(style.bg, Some(Color::Reset));
        }

        let dark = Theme::load_builtin("dark").unwrap();
        assert!(dark.selection_modifier.is_empty());
        assert!(
            FileExplorerRenderer::selected_row_style(&dark, true)
                .add_modifier
                .is_empty(),
            "opaque themes keep their existing background-only selection"
        );
    }

    #[tokio::test]
    async fn renderer_line_shows_plugin_decoration_badge() {
        let (_temp_dir, view) = create_renderer_view().await;
        let theme = Theme::load_builtin("dark").unwrap();
        let schema_path = view.tree().root_path().join("src/schema.ts");
        let schema_id = view.tree().get_node_by_path(&schema_path).unwrap().id;
        let decorations = FileExplorerDecorationCache::rebuild(
            vec![crate::view::file_tree::FileExplorerDecoration {
                path: schema_path,
                symbol: "M".to_string(),
                color: fresh_core::api::OverlayColorSpec::ThemeKey(
                    "ui.file_status_modified_fg".into(),
                ),
                priority: 50,
            }],
            view.tree().root_path(),
            &HashMap::new(),
        );

        let line = build_line(
            &view,
            schema_id,
            2,
            &decorations,
            &FileExplorerSlotOverrideCache::default(),
            &theme,
        );

        assert!(line.spans.iter().any(|span| {
            span.content.as_ref() == "M" && span.style.fg == Some(theme.file_status_modified_fg)
        }));
    }

    #[tokio::test]
    async fn directories_render_bubbled_plugin_status() {
        let (_temp_dir, view) = create_renderer_view().await;
        let theme = Theme::load_builtin("dark").unwrap();
        let src_path = view.tree().root_path().join("src");
        let schema_path = src_path.join("schema.ts");
        let src_id = view.tree().get_node_by_path(&src_path).unwrap().id;
        let decorations = FileExplorerDecorationCache::rebuild(
            vec![crate::view::file_tree::FileExplorerDecoration {
                path: schema_path,
                symbol: "R".to_string(),
                color: fresh_core::api::OverlayColorSpec::ThemeKey(
                    "ui.file_status_renamed_fg".into(),
                ),
                priority: 40,
            }],
            view.tree().root_path(),
            &HashMap::new(),
        );

        let line = build_line(
            &view,
            src_id,
            1,
            &decorations,
            &FileExplorerSlotOverrideCache::default(),
            &theme,
        );

        assert!(line.spans.iter().any(|span| {
            span.content.as_ref() == "●" && span.style.fg == Some(theme.file_status_renamed_fg)
        }));
    }

    #[tokio::test]
    async fn default_slot_providers_allow_explicit_slot_and_name_color_overrides() {
        let (_temp_dir, view) = create_renderer_view().await;
        let theme = Theme::load_builtin("dark").unwrap();
        let schema_path = view.tree().root_path().join("src/schema.ts");
        let schema_id = view.tree().get_node_by_path(&schema_path).unwrap().id;
        let slot_overrides = FileExplorerSlotOverrideCache::rebuild(
            vec![fresh_core::file_explorer::FileExplorerSlotEntry {
                path: schema_path.clone(),
                leading: Some(fresh_core::file_explorer::FileExplorerLeadingSlot {
                    text: "PL".to_string(),
                    color: fresh_core::api::OverlayColorSpec::ThemeKey("syntax.string".into()),
                    min_width: 2,
                }),
                trailing: Some(fresh_core::file_explorer::FileExplorerTrailingSlot {
                    text: "X".to_string(),
                    color: fresh_core::api::OverlayColorSpec::ThemeKey("syntax.type".into()),
                    tooltip: Some(fresh_core::file_explorer::FileExplorerTooltip {
                        title: "Plugin".to_string(),
                        lines: vec!["Overridden".to_string()],
                    }),
                }),
                name_color: Some(fresh_core::api::OverlayColorSpec::ThemeKey(
                    "ui.file_status_added_fg".into(),
                )),
                priority: 50,
                suppress_leading: false,
                suppress_trailing: false,
                suppress_name_color: false,
            }],
            view.tree().root_path(),
            &HashMap::new(),
        );

        let line = build_line(
            &view,
            schema_id,
            2,
            &FileExplorerDecorationCache::default(),
            &slot_overrides,
            &theme,
        );

        assert!(line.spans.iter().any(|span| span.content.as_ref() == "PL"));
        assert!(line.spans.iter().any(|span| span.content.as_ref() == "X"));
        assert!(line.spans.iter().any(|span| {
            span.content.as_ref() == "schema.ts"
                && span.style.fg == Some(theme.file_status_added_fg)
        }));
    }

    #[tokio::test]
    async fn default_slot_providers_fall_back_when_only_name_color_is_overridden() {
        let (_temp_dir, view) = create_renderer_view().await;
        let theme = Theme::load_builtin("dark").unwrap();
        let schema_path = view.tree().root_path().join("src/schema.ts");
        let schema_id = view.tree().get_node_by_path(&schema_path).unwrap().id;
        let decorations = FileExplorerDecorationCache::rebuild(
            vec![crate::view::file_tree::FileExplorerDecoration {
                path: schema_path.clone(),
                symbol: "M".to_string(),
                color: fresh_core::api::OverlayColorSpec::ThemeKey(
                    "ui.file_status_modified_fg".into(),
                ),
                priority: 50,
            }],
            view.tree().root_path(),
            &HashMap::new(),
        );
        let slot_overrides = FileExplorerSlotOverrideCache::rebuild(
            vec![fresh_core::file_explorer::FileExplorerSlotEntry {
                path: schema_path,
                leading: None,
                trailing: None,
                name_color: Some(fresh_core::api::OverlayColorSpec::ThemeKey(
                    "syntax.string".into(),
                )),
                priority: 50,
                suppress_leading: false,
                suppress_trailing: false,
                suppress_name_color: false,
            }],
            view.tree().root_path(),
            &HashMap::new(),
        );

        let line = build_line(&view, schema_id, 2, &decorations, &slot_overrides, &theme);

        assert!(line.spans.iter().any(|span| {
            span.content.as_ref() == "schema.ts" && span.style.fg == Some(theme.syntax_string)
        }));
        assert!(line.spans.iter().any(|span| {
            span.content.as_ref() == "M" && span.style.fg == Some(theme.file_status_modified_fg)
        }));
    }

    #[tokio::test]
    async fn trailing_slot_bounds_track_rendered_right_edge_geometry() {
        let (_temp_dir, view) = create_renderer_view().await;
        let theme = Theme::load_builtin("dark").unwrap();
        let schema_path = view.tree().root_path().join("src/schema.ts");
        let schema_id = view.tree().get_node_by_path(&schema_path).unwrap().id;
        let decorations = FileExplorerDecorationCache::rebuild(
            vec![crate::view::file_tree::FileExplorerDecoration {
                path: schema_path.clone(),
                symbol: "M".to_string(),
                color: fresh_core::api::OverlayColorSpec::ThemeKey(
                    "ui.file_status_modified_fg".into(),
                ),
                priority: 50,
            }],
            view.tree().root_path(),
            &HashMap::new(),
        );
        let slot_context = ExplorerSlotContext {
            path: &schema_path,
            is_dir: false,
            has_unsaved: false,
            is_symlink: false,
            is_hidden: false,
            decorations: &decorations,
            slot_overrides: &FileExplorerSlotOverrideCache::default(),
            theme: &theme,
            neutral_fg: theme.editor_fg,
        };
        let slot_resolution = crate::view::file_tree::default_slot_providers()
            .resolver()
            .resolve(&slot_context);
        let area = ratatui::layout::Rect::new(0, 0, 40, 10);
        let layout =
            crate::view::ui::FileExplorerLayout::new(area, crate::config::FileExplorerSide::Left);
        let content_width = layout.content_width();

        let bounds = FileExplorerRenderer::trailing_slot_screen_bounds(TrailingSlotBoundsCtx {
            view: &view,
            node_id: schema_id,
            indent: 2,
            content_width,
            slot_resolution: &slot_resolution,
            tree_indicator_collapsed: ">",
            tree_indicator_expanded: "▼",
            layout,
        })
        .expect("modified file should render a trailing slot");

        assert_eq!(bounds.1, area.x + area.width.saturating_sub(1));
        assert_eq!(bounds.1 - bounds.0, 1);
    }
}

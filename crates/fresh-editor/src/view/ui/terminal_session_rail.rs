//! Nested terminal-session presentation for the desktop UtilityDock.
//!
//! The rail is deliberately a subdivision of Terminal content, not another
//! top-level mode or pane. Its returned geometry is used by painting, pointer
//! routing, scene export, and the split-content inset authority.

use crate::app::types::CellThemeRecorder;
use crate::model::event::BufferId;
use crate::primitives::display_width::str_width;
use crate::view::theme::Theme;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Paragraph, Widget};

pub const TERMINAL_SESSION_RAIL_WIDTH: u16 = 6;
const MIN_TERMINAL_CONTENT_WIDTH: u16 = 20;
const MIN_RAIL_HEIGHT: u16 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSessionRailItem {
    pub buffer_id: BufferId,
    pub label: String,
    pub ordinal: usize,
    pub rect: Rect,
    pub active: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TerminalSessionRailLayout {
    pub area: Rect,
    pub items: Vec<TerminalSessionRailItem>,
    pub scroll_up: Option<Rect>,
    pub scroll_down: Option<Rect>,
}

impl TerminalSessionRailLayout {
    pub fn hit_test(&self, x: u16, y: u16) -> Option<TerminalSessionRailHit> {
        if self.scroll_up.is_some_and(|rect| point_in(rect, x, y)) {
            return Some(TerminalSessionRailHit::Scroll(-1));
        }
        if self.scroll_down.is_some_and(|rect| point_in(rect, x, y)) {
            return Some(TerminalSessionRailHit::Scroll(1));
        }
        self.items
            .iter()
            .find(|item| point_in(item.rect, x, y))
            .map(|item| TerminalSessionRailHit::Session(item.buffer_id))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalSessionRailHit {
    Session(BufferId),
    Scroll(i8),
}

fn point_in(rect: Rect, x: u16, y: u16) -> bool {
    x >= rect.x && x < rect.right() && y >= rect.y && y < rect.bottom()
}

/// Resolve whether plural sessions can consume cells without making the PTY
/// unusable. Zero/one session and survival-sized content intentionally spend
/// no rail cells.
pub fn width_for(content_width: u16, content_height: u16, session_count: usize) -> u16 {
    if session_count >= 2
        && content_height >= MIN_RAIL_HEIGHT
        && content_width >= MIN_TERMINAL_CONTENT_WIDTH + TERMINAL_SESSION_RAIL_WIDTH
    {
        TERMINAL_SESSION_RAIL_WIDTH
    } else {
        0
    }
}

pub fn layout(
    area: Rect,
    sessions: &[(BufferId, String)],
    active: BufferId,
) -> TerminalSessionRailLayout {
    if area.width == 0 || area.height == 0 || sessions.len() < 2 {
        return TerminalSessionRailLayout::default();
    }

    let active_index = sessions
        .iter()
        .position(|(buffer_id, _)| *buffer_id == active)
        .unwrap_or(0);
    let height = area.height as usize;
    let mut capacity = height.max(1);
    let (start, end, has_up, has_down) = loop {
        let max_start = sessions.len().saturating_sub(capacity);
        let start = active_index.saturating_sub(capacity / 2).min(max_start);
        let end = (start + capacity).min(sessions.len());
        let has_up = start > 0;
        let has_down = end < sessions.len();
        let resolved = height
            .saturating_sub(usize::from(has_up) + usize::from(has_down))
            .max(1);
        if resolved == capacity {
            break (start, end, has_up, has_down);
        }
        capacity = resolved;
    };
    let label_width = area.width.saturating_sub(1);
    let mut row = area.y;
    let scroll_up = has_up.then_some(Rect::new(area.x, row, label_width, 1));
    if has_up {
        row = row.saturating_add(1);
    }
    let items = sessions[start..end]
        .iter()
        .enumerate()
        .map(|(visible_index, (buffer_id, label))| {
            let rect = Rect::new(area.x, row + visible_index as u16, label_width, 1);
            TerminalSessionRailItem {
                buffer_id: *buffer_id,
                label: label.clone(),
                ordinal: start + visible_index + 1,
                rect,
                active: *buffer_id == active,
            }
        })
        .collect::<Vec<_>>();
    let scroll_down = has_down.then_some(Rect::new(
        area.x,
        area.bottom().saturating_sub(1),
        label_width,
        1,
    ));

    TerminalSessionRailLayout {
        area,
        items,
        scroll_up,
        scroll_down,
    }
}

pub fn render(
    buf: &mut ratatui::buffer::Buffer,
    layout: &TerminalSessionRailLayout,
    theme: &Theme,
    hovered: Option<TerminalSessionRailHit>,
    mut rec: Option<&mut CellThemeRecorder>,
) {
    if layout.area.width == 0 || layout.area.height == 0 {
        return;
    }
    Block::default()
        .style(Style::default().bg(theme.editor_bg))
        .render(layout.area, buf);
    if let Some(rec) = rec.as_deref_mut() {
        for row in layout.area.y..layout.area.bottom() {
            rec.run(
                layout.area.x,
                row,
                layout.area.width,
                None,
                Some("editor.bg"),
                "Terminal Session Rail",
            );
        }
    }
    let separator_x = layout.area.right().saturating_sub(1);
    Paragraph::new("│\n".repeat(layout.area.height as usize))
        .style(
            Style::default()
                .fg(theme.split_separator_fg)
                .bg(theme.editor_bg),
        )
        .render(
            Rect::new(separator_x, layout.area.y, 1, layout.area.height),
            buf,
        );
    if let Some(rec) = rec.as_deref_mut() {
        for row in layout.area.y..layout.area.bottom() {
            rec.run(
                separator_x,
                row,
                1,
                Some("ui.split_separator_fg"),
                Some("editor.bg"),
                "Terminal Session Rail",
            );
        }
    }

    for item in &layout.items {
        let ordinal = item.ordinal;
        let marker = if item.active { '▸' } else { ' ' };
        let raw = format!("{marker}{ordinal}");
        let padding = item.rect.width.saturating_sub(str_width(&raw) as u16) as usize;
        let mut style = Style::default()
            .fg(if item.active {
                theme.tab_active_fg
            } else {
                theme.tab_inactive_fg
            })
            .bg(theme.editor_bg);
        if item.active {
            style = style.add_modifier(Modifier::BOLD);
        }
        if hovered == Some(TerminalSessionRailHit::Session(item.buffer_id)) {
            style = style.bg(theme.tab_hover_bg);
        }
        Paragraph::new(format!("{raw}{}", " ".repeat(padding)))
            .style(style)
            .render(item.rect, buf);
        if let Some(rec) = rec.as_deref_mut() {
            rec.run(
                item.rect.x,
                item.rect.y,
                item.rect.width,
                Some(if item.active {
                    "ui.tab_active_fg"
                } else {
                    "ui.tab_inactive_fg"
                }),
                Some(
                    if hovered == Some(TerminalSessionRailHit::Session(item.buffer_id)) {
                        "ui.tab_hover_bg"
                    } else {
                        "editor.bg"
                    },
                ),
                "Terminal Session Rail",
            );
        }
    }

    for (rect, glyph, hit) in [
        (layout.scroll_up, "↑", TerminalSessionRailHit::Scroll(-1)),
        (layout.scroll_down, "↓", TerminalSessionRailHit::Scroll(1)),
    ] {
        if let Some(rect) = rect {
            let style = Style::default()
                .fg(theme.tab_inactive_fg)
                .bg(if hovered == Some(hit) {
                    theme.tab_hover_bg
                } else {
                    theme.editor_bg
                });
            Paragraph::new(format!(" {glyph} "))
                .style(style)
                .render(rect, buf);
            if let Some(rec) = rec.as_deref_mut() {
                rec.run(
                    rect.x,
                    rect.y,
                    rect.width,
                    Some("ui.tab_inactive_fg"),
                    Some(if hovered == Some(hit) {
                        "ui.tab_hover_bg"
                    } else {
                        "editor.bg"
                    }),
                    "Terminal Session Rail",
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rail_spends_cells_only_for_meaningful_plural_sessions() {
        assert_eq!(width_for(80, 8, 0), 0);
        assert_eq!(width_for(80, 8, 1), 0);
        assert_eq!(width_for(25, 8, 2), 0);
        assert_eq!(width_for(80, 3, 2), 0);
        assert_eq!(width_for(80, 8, 2), TERMINAL_SESSION_RAIL_WIDTH);
    }

    #[test]
    fn overflow_keeps_active_session_visible_and_publishes_scroll_hits() {
        let sessions = (0..8)
            .map(|index| (BufferId(index), format!("Terminal {}", index + 1)))
            .collect::<Vec<_>>();
        let rail = layout(Rect::new(3, 5, 6, 5), &sessions, BufferId(7));
        assert!(rail.items.iter().any(|item| item.buffer_id == BufferId(7)));
        assert_eq!(
            rail.hit_test(3, 5),
            Some(TerminalSessionRailHit::Scroll(-1))
        );
        assert_eq!(rail.scroll_down, None);

        let middle = layout(Rect::new(3, 5, 6, 5), &sessions, BufferId(4));
        assert!(middle.scroll_up.is_some());
        assert!(middle.scroll_down.is_some());
    }
}

//! Layout utilities for hit testing.
//!
//! This module provides shared utilities for UI layout and hit testing,
//! extracted from settings/layout.rs to be reusable across components.

use crate::config::FileExplorerSide;
use ratatui::layout::Rect;

/// The complete geometry painted by a file-explorer sidebar in one frame.
///
/// This is deliberately a component layout rather than a collection of
/// call-site offsets. The renderer receives this value and the window cache
/// retains that same value for mouse/hover input, so a pointer can only target
/// cells the sidebar actually painted. `content` is the bordered list's inner
/// plane; its rightmost cell is the reserved scrollbar column and its first
/// cell is where the focused-row cursor is painted over the list text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileExplorerLayout {
    pub(crate) presentation: crate::view::ui::ShellPresentation,
    /// Placement is part of the snapshot because it determines which painted
    /// border is the resize handle.
    pub side: FileExplorerSide,
    /// Full bordered panel passed to Ratatui's list widget.
    pub outer: Rect,
    /// The complete local-mode header band.
    pub header: Rect,
    /// Fixed-position Explore text selector on the header's label row.
    pub explore_selector: Rect,
    /// Fixed-position Find text selector. It never shifts when another mode
    /// becomes active; widths clip only at the trailing edge under pressure.
    pub find_selector: Rect,
    /// Fixed-position Changes text selector. All three rectangles are painted
    /// and hit tested from this one cached component layout.
    pub changes_selector: Rect,
    /// Secondary mode context (remote host or active tree filter) between the
    /// selected mode and trailing actions. It may safely collapse to zero.
    pub mode_context: Rect,
    /// Header action rail. Desktop paints `»  ⋮`; legacy retains ` × `.
    pub actions: Rect,
    /// Desktop `»` affordance for cycling workspace modes when labels do not
    /// all fit. It remains useful at full width as a compact mode cycler.
    pub overflow_button: Rect,
    /// Desktop `⋮` affordance which opens the Explorer menu.
    pub menu_button: Rect,
    /// The single cell in which the × glyph is painted.
    /// Legacy presentation only; desktop moves close into the Explorer menu.
    pub close_button: Rect,
    /// List body inside the panel border, including its dedicated scrollbar
    /// column. Rows in this rect map one-to-one to explorer display rows.
    pub content: Rect,
    /// Editable Find query row within `content`.
    pub find_query: Rect,
    /// Find result viewport below `find_query`.
    pub find_results: Rect,
    /// One-cell-wide cursor lane at the start of each content row.
    pub cursor_column: Rect,
    /// Screen coordinate at which trailing row slots begin their content
    /// arithmetic. The first inner column is reserved for the focus cursor.
    pub content_origin: (u16, u16),
    /// Reserved vertical scrollbar column. The current visual design leaves
    /// it unpainted, but its geometry is explicit so a future scrollbar cannot
    /// reintroduce component-local coordinate math.
    pub scrollbar: Rect,
    /// Painted border column which may begin a sidebar resize drag.
    pub resize_boundary: Rect,
}

impl FileExplorerLayout {
    /// Derive the panel's local geometry from the outer-shell rectangle that
    /// will be painted this frame. All arithmetic is saturating so a narrow
    /// terminal still produces a valid, safely non-hittable snapshot.
    pub fn new(outer: Rect, side: FileExplorerSide) -> Self {
        Self::for_presentation(outer, side, crate::view::ui::ShellPresentation::Legacy, 1)
    }

    /// Desktop workspace-sidebar geometry: one adaptive header band, one shared
    /// workbench-facing divider, and content filling every remaining cell.
    #[doc(hidden)]
    pub fn desktop(outer: Rect, side: FileExplorerSide, chrome_height: u16) -> Self {
        Self::for_presentation(
            outer,
            side,
            crate::view::ui::ShellPresentation::Desktop,
            chrome_height,
        )
    }

    fn for_presentation(
        outer: Rect,
        side: FileExplorerSide,
        presentation: crate::view::ui::ShellPresentation,
        desktop_chrome_height: u16,
    ) -> Self {
        let desktop = presentation == crate::view::ui::ShellPresentation::Desktop;
        let header_height = if desktop {
            desktop_chrome_height.min(outer.height)
        } else {
            u16::from(outer.height > 0)
        };
        let header = Rect::new(outer.x, outer.y, outer.width, header_height);
        let content = if desktop {
            let divider = u16::from(outer.width > 0);
            let x = outer.x.saturating_add(u16::from(
                outer.width > 0 && side == FileExplorerSide::Right,
            ));
            Rect::new(
                x,
                outer.y.saturating_add(header_height),
                outer.width.saturating_sub(divider),
                outer.height.saturating_sub(header_height),
            )
        } else {
            Rect::new(
                outer.x.saturating_add(u16::from(outer.width > 0)),
                outer.y.saturating_add(u16::from(outer.height > 0)),
                outer.width.saturating_sub(2),
                outer.height.saturating_sub(2),
            )
        };
        let cursor_column = Rect::new(
            content.x,
            content.y,
            u16::from(content.width > 0),
            content.height,
        );
        let content_origin = (
            content.x.saturating_add(u16::from(content.width > 0)),
            content.y,
        );
        let scrollbar = Rect::new(
            content.x.saturating_add(content.width.saturating_sub(1)),
            content.y,
            u16::from(content.width > 0),
            content.height,
        );
        let find_query = Rect::new(
            content.x,
            content.y,
            content.width,
            u16::from(content.height > 0),
        );
        let find_results = Rect::new(
            content.x,
            content.y.saturating_add(find_query.height),
            content.width,
            content.height.saturating_sub(find_query.height),
        );

        // Desktop follows TTT's quiet trailing `»  ⋮` rail. Legacy retains
        // its historical balanced ` × ` close group. Geometry publishes each
        // painted glyph independently so cycling/menu/close clicks cannot
        // alias one another.
        let action_width = if desktop { 5 } else { 3 };
        let actions = if outer.width >= action_width && outer.height > 0 {
            Rect::new(
                outer
                    .x
                    .saturating_add(outer.width.saturating_sub(action_width)),
                desktop_chrome_label_y(header),
                action_width,
                1,
            )
        } else {
            Rect::new(outer.x, outer.y, 0, 0)
        };
        let overflow_button = if desktop && actions.width == 5 {
            Rect::new(actions.x, actions.y, 1, 1)
        } else {
            Rect::new(outer.x, outer.y, 0, 0)
        };
        let menu_button = if desktop && actions.width == 5 {
            Rect::new(actions.x.saturating_add(3), actions.y, 1, 1)
        } else {
            Rect::new(outer.x, outer.y, 0, 0)
        };
        let close_button = if !desktop && actions.width == 3 {
            Rect::new(actions.x.saturating_add(1), actions.y, 1, 1)
        } else {
            Rect::new(outer.x, outer.y, 0, 0)
        };
        // Text selectors begin one cell inside either outer edge. This keeps
        // the continuous frame/divider structural and makes left/right
        // placement share identical local positions.
        let mode_x = outer
            .x
            .saturating_add(u16::from(desktop && outer.width > 0));
        let mode_available = if desktop {
            actions.x.saturating_sub(mode_x)
        } else {
            0
        };
        // Fixed text selectors use stable canonical widths: "Explore ",
        // "Find ", and "Changes". They never reorder or resize based on the
        // active mode. A selector is published only when its complete label
        // fits, so a clipped fragment never becomes a pointer target.
        let mode_height = u16::from(header.height > 0 && mode_available > 0);
        let mut remaining = mode_available;
        let mut complete_width = |desired: u16| {
            let width = if desktop && remaining >= desired {
                desired
            } else {
                0
            };
            remaining = remaining.saturating_sub(width);
            width
        };
        let explore_width = complete_width(8);
        let find_width = complete_width(5);
        let changes_width = complete_width(7);
        let explore_selector = Rect::new(
            mode_x,
            desktop_chrome_label_y(header),
            explore_width,
            u16::from(explore_width > 0).min(mode_height),
        );
        let find_selector = Rect::new(
            explore_selector.right(),
            desktop_chrome_label_y(header),
            find_width,
            u16::from(find_width > 0).min(mode_height),
        );
        let changes_selector = Rect::new(
            find_selector.right(),
            desktop_chrome_label_y(header),
            changes_width,
            u16::from(changes_width > 0).min(mode_height),
        );
        let context_x = changes_selector.right();
        let mode_context = Rect::new(
            context_x,
            desktop_chrome_label_y(header),
            if desktop {
                actions.x.saturating_sub(context_x)
            } else {
                0
            },
            u16::from(desktop && header.height > 0 && actions.x > context_x),
        );

        // Header actions exclusively own the top row. Starting the resize
        // boundary below it keeps even a three-column right sidebar's close
        // action and resize handle disjoint.
        let resize_boundary = if outer.width == 0 || outer.height <= header_height {
            Rect::new(outer.x, outer.y, 0, 0)
        } else {
            let x = match side {
                FileExplorerSide::Left => outer.x.saturating_add(outer.width.saturating_sub(1)),
                FileExplorerSide::Right => outer.x,
            };
            Rect::new(
                x,
                outer.y.saturating_add(header_height),
                1,
                outer.height.saturating_sub(header_height),
            )
        };

        Self {
            presentation,
            side,
            outer,
            header,
            explore_selector,
            find_selector,
            changes_selector,
            mode_context,
            actions,
            overflow_button,
            menu_button,
            close_button,
            content,
            find_query,
            find_results,
            cursor_column,
            content_origin,
            scrollbar,
            resize_boundary,
        }
    }

    /// Number of list-text cells available after the cursor and scrollbar
    /// columns. This matches the width used while painting rows.
    pub fn content_width(self) -> usize {
        self.content.width.saturating_sub(1) as usize
    }

    /// Rectangle occupied by a visible content row.
    pub fn content_row(self, visible_row: usize) -> Option<Rect> {
        let offset = u16::try_from(visible_row).ok()?;
        if offset >= self.content.height {
            return None;
        }

        Some(Rect::new(
            self.content.x,
            self.content.y.saturating_add(offset),
            self.content.width,
            1,
        ))
    }

    /// Cursor cell for a visible content row.
    pub fn cursor_at(self, visible_row: usize) -> Option<Rect> {
        let row = self.content_row(visible_row)?;
        if self.cursor_column.width == 0 {
            return None;
        }

        Some(Rect::new(self.cursor_column.x, row.y, 1, 1))
    }

    /// Convert an on-screen content row to a display-row offset.
    pub fn display_row_at(self, row: u16) -> Option<usize> {
        point_in_rect(self.content, self.content.x, row)
            .then_some(row.saturating_sub(self.content.y) as usize)
    }

    /// Signed width delta for a drag from `start_col` to `current_col`.
    /// Right-side panels grow when their left divider moves left.
    pub fn resize_delta(self, start_col: u16, current_col: u16) -> i32 {
        match self.side {
            FileExplorerSide::Left => current_col as i32 - start_col as i32,
            FileExplorerSide::Right => start_col as i32 - current_col as i32,
        }
    }
}

pub(crate) fn desktop_chrome_label_y(area: Rect) -> u16 {
    if area.height >= 3 {
        area.bottom().saturating_sub(2)
    } else {
        area.bottom().saturating_sub(1)
    }
}

pub(crate) fn desktop_chrome_baseline_y(area: Rect) -> u16 {
    area.bottom().saturating_sub(1)
}

/// Check if a point is within a rectangle
///
/// This is the fundamental hit testing primitive used by all UI components.
#[inline]
pub fn point_in_rect(rect: Rect, x: u16, y: u16) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_in_rect_inside() {
        let rect = Rect::new(10, 20, 30, 40);
        assert!(point_in_rect(rect, 10, 20)); // top-left corner
        assert!(point_in_rect(rect, 25, 40)); // middle
        assert!(point_in_rect(rect, 39, 59)); // just inside bottom-right
    }

    #[test]
    fn test_point_in_rect_outside() {
        let rect = Rect::new(10, 20, 30, 40);
        assert!(!point_in_rect(rect, 9, 20)); // left of rect
        assert!(!point_in_rect(rect, 10, 19)); // above rect
        assert!(!point_in_rect(rect, 40, 20)); // right edge (exclusive)
        assert!(!point_in_rect(rect, 10, 60)); // bottom edge (exclusive)
    }

    #[test]
    fn test_point_in_rect_zero_size() {
        let rect = Rect::new(10, 20, 0, 0);
        assert!(!point_in_rect(rect, 10, 20));
    }

    #[test]
    fn file_explorer_layout_names_every_painted_left_sidebar_region() {
        let layout = FileExplorerLayout::new(Rect::new(10, 4, 30, 12), FileExplorerSide::Left);

        assert_eq!(layout.outer, Rect::new(10, 4, 30, 12));
        assert_eq!(layout.header, Rect::new(10, 4, 30, 1));
        assert_eq!(layout.explore_selector, Rect::new(10, 4, 0, 0));
        assert_eq!(layout.mode_context, Rect::new(10, 4, 0, 0));
        assert_eq!(layout.actions, Rect::new(37, 4, 3, 1));
        assert_eq!(layout.close_button, Rect::new(38, 4, 1, 1));
        assert_eq!(layout.content, Rect::new(11, 5, 28, 10));
        assert_eq!(layout.cursor_column, Rect::new(11, 5, 1, 10));
        assert_eq!(layout.content_origin, (12, 5));
        assert_eq!(layout.scrollbar, Rect::new(38, 5, 1, 10));
        assert_eq!(layout.resize_boundary, Rect::new(39, 5, 1, 11));
        assert_eq!(layout.content_width(), 27);
        assert_eq!(layout.content_row(0), Some(Rect::new(11, 5, 28, 1)));
        assert_eq!(layout.content_row(9), Some(Rect::new(11, 14, 28, 1)));
        assert_eq!(layout.content_row(10), None);
        assert_eq!(layout.cursor_at(9), Some(Rect::new(11, 14, 1, 1)));
        assert_eq!(layout.display_row_at(5), Some(0));
        assert_eq!(layout.display_row_at(14), Some(9));
        assert_eq!(layout.display_row_at(4), None);
        assert_eq!(layout.resize_delta(39, 45), 6);
    }

    #[test]
    fn file_explorer_layout_mirrors_only_the_resize_boundary_on_the_right() {
        let layout = FileExplorerLayout::new(Rect::new(90, 4, 30, 12), FileExplorerSide::Right);

        assert_eq!(layout.header, Rect::new(90, 4, 30, 1));
        assert_eq!(layout.explore_selector, Rect::new(90, 4, 0, 0));
        assert_eq!(layout.mode_context, Rect::new(90, 4, 0, 0));
        assert_eq!(layout.actions, Rect::new(117, 4, 3, 1));
        assert_eq!(layout.close_button, Rect::new(118, 4, 1, 1));
        assert_eq!(layout.content, Rect::new(91, 5, 28, 10));
        assert_eq!(layout.cursor_column, Rect::new(91, 5, 1, 10));
        assert_eq!(layout.content_origin, (92, 5));
        assert_eq!(layout.scrollbar, Rect::new(118, 5, 1, 10));
        assert_eq!(layout.resize_boundary, Rect::new(90, 5, 1, 11));
        assert_eq!(layout.resize_delta(90, 84), 6);
    }

    #[test]
    fn desktop_sidebar_publishes_fixed_text_selector_rects() {
        let left = FileExplorerLayout::desktop(Rect::new(0, 1, 28, 33), FileExplorerSide::Left, 3);
        assert_eq!(left.header, Rect::new(0, 1, 28, 3));
        assert_eq!(left.explore_selector, Rect::new(1, 2, 8, 1));
        assert_eq!(left.find_selector, Rect::new(9, 2, 5, 1));
        assert_eq!(left.changes_selector, Rect::new(14, 2, 7, 1));
        assert_eq!(left.mode_context, Rect::new(21, 2, 2, 1));
        assert_eq!(left.actions, Rect::new(23, 2, 5, 1));
        assert_eq!(left.overflow_button, Rect::new(23, 2, 1, 1));
        assert_eq!(left.menu_button, Rect::new(26, 2, 1, 1));
        assert_eq!(left.close_button, Rect::new(0, 1, 0, 0));
        assert_eq!(left.content, Rect::new(0, 4, 27, 30));
        assert_eq!(left.resize_boundary, Rect::new(27, 4, 1, 30));
        assert_eq!(left.content_origin, (1, 4));
        assert_eq!(left.scrollbar, Rect::new(26, 4, 1, 30));

        let right =
            FileExplorerLayout::desktop(Rect::new(52, 1, 28, 22), FileExplorerSide::Right, 1);
        assert_eq!(right.explore_selector, Rect::new(53, 1, 8, 1));
        assert_eq!(right.find_selector, Rect::new(61, 1, 5, 1));
        assert_eq!(right.changes_selector, Rect::new(66, 1, 7, 1));
        assert_eq!(right.mode_context, Rect::new(73, 1, 2, 1));
        assert_eq!(right.actions, Rect::new(75, 1, 5, 1));
        assert_eq!(right.content, Rect::new(53, 2, 27, 21));
        assert_eq!(right.resize_boundary, Rect::new(52, 2, 1, 21));
        assert_eq!(right.content_origin, (54, 2));
    }

    #[test]
    fn constrained_sidebar_keeps_selector_positions_independent_of_active_mode() {
        let widths = |side| {
            let layout = FileExplorerLayout::desktop(Rect::new(20, 1, 14, 20), side, 1);
            (
                layout.explore_selector.width,
                layout.find_selector.width,
                layout.changes_selector.width,
            )
        };
        assert_eq!(widths(FileExplorerSide::Left), (8, 0, 0));
        assert_eq!(widths(FileExplorerSide::Right), (8, 0, 0));
    }

    #[test]
    fn constrained_desktop_sidebar_reserves_distinct_overflow_and_menu_cells() {
        let layout =
            FileExplorerLayout::desktop(Rect::new(20, 1, 14, 20), FileExplorerSide::Left, 3);
        assert_eq!(layout.explore_selector, Rect::new(21, 2, 8, 1));
        assert_eq!(layout.find_selector.width, 0);
        assert_eq!(layout.changes_selector.width, 0);
        assert_eq!(layout.actions, Rect::new(29, 2, 5, 1));
        assert_eq!(layout.overflow_button, Rect::new(29, 2, 1, 1));
        assert_eq!(layout.menu_button, Rect::new(32, 2, 1, 1));
        assert!(!point_in_rect(layout.overflow_button, 32, 2));
        assert!(!point_in_rect(layout.menu_button, 29, 2));
    }

    #[test]
    fn desktop_header_rows_have_stable_label_and_baseline_coordinates() {
        assert_eq!(desktop_chrome_label_y(Rect::new(4, 8, 20, 3)), 9);
        assert_eq!(desktop_chrome_baseline_y(Rect::new(4, 8, 20, 3)), 10);
        assert_eq!(desktop_chrome_label_y(Rect::new(4, 8, 20, 1)), 8);
        assert_eq!(desktop_chrome_baseline_y(Rect::new(4, 8, 20, 1)), 8);
    }

    #[test]
    fn three_column_right_sidebar_keeps_header_action_and_resize_disjoint() {
        let layout = FileExplorerLayout::new(Rect::new(90, 4, 3, 4), FileExplorerSide::Right);

        assert_eq!(layout.actions, Rect::new(90, 4, 3, 1));
        assert_eq!(layout.close_button, Rect::new(91, 4, 1, 1));
        assert_eq!(layout.resize_boundary, Rect::new(90, 5, 1, 3));
        assert!(point_in_rect(layout.actions, 90, 4));
        assert!(!point_in_rect(layout.resize_boundary, 90, 4));
        assert!(!point_in_rect(layout.actions, 90, 5));
        assert!(point_in_rect(layout.resize_boundary, 90, 5));
    }

    #[test]
    fn file_explorer_layout_fails_safe_when_the_shell_is_constrained() {
        for outer in [
            Rect::new(0, 0, 0, 0),
            Rect::new(0, 0, 1, 1),
            Rect::new(0, 0, 2, 2),
            Rect::new(u16::MAX, u16::MAX, 0, 0),
        ] {
            for side in [FileExplorerSide::Left, FileExplorerSide::Right] {
                let layout = FileExplorerLayout::new(outer, side);
                assert!(layout.content.width <= outer.width);
                assert!(layout.content.height <= outer.height);
                assert!(layout.scrollbar.width <= 1);
                assert!(layout.close_button.width <= 1);
                assert!(layout.actions.width <= 3);
                assert!(layout.resize_boundary.width <= 1);
                assert_eq!(layout.display_row_at(outer.y), None);
            }
        }
    }
}

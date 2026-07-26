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
    /// The selected local mode on the header's label row. This is a named
    /// peer-sized region rather than title text painted into spare cells, so
    /// later real sidebar modes can use the same geometry without changing
    /// the explorer content engine.
    pub mode_tab: Rect,
    /// Persistent Find peer. At constrained widths its allocation is reserved
    /// before the less-essential peer labels so an active Find stays named.
    pub find_mode_tab: Rect,
    /// Real Changes peer beside Explore. Both rectangles are painted and hit
    /// tested from this one cached component layout.
    pub changes_mode_tab: Rect,
    /// Secondary mode context (remote host or active tree filter) between the
    /// selected mode and trailing actions. It may safely collapse to zero.
    pub mode_context: Rect,
    /// Header action rail. It intentionally covers the historical three-cell
    /// close affordance: the × glyph, its padding, and the border corner.
    pub actions: Rect,
    /// The single cell in which the × glyph is painted.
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
        Self::for_presentation(
            outer,
            side,
            crate::view::ui::ShellPresentation::Legacy,
            1,
            crate::app::workspace_changes::WorkspaceSidebarMode::Explore,
        )
    }

    /// Desktop workspace-sidebar geometry: one adaptive header band, one shared
    /// workbench-facing divider, and content filling every remaining cell.
    #[doc(hidden)]
    pub fn desktop(outer: Rect, side: FileExplorerSide, chrome_height: u16) -> Self {
        Self::desktop_with_mode(
            outer,
            side,
            chrome_height,
            crate::app::workspace_changes::WorkspaceSidebarMode::Explore,
        )
    }

    pub(crate) fn desktop_with_mode(
        outer: Rect,
        side: FileExplorerSide,
        chrome_height: u16,
        active_mode: crate::app::workspace_changes::WorkspaceSidebarMode,
    ) -> Self {
        Self::for_presentation(
            outer,
            side,
            crate::view::ui::ShellPresentation::Desktop,
            chrome_height,
            active_mode,
        )
    }

    fn for_presentation(
        outer: Rect,
        side: FileExplorerSide,
        presentation: crate::view::ui::ShellPresentation,
        desktop_chrome_height: u16,
        active_mode: crate::app::workspace_changes::WorkspaceSidebarMode,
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

        // The header action is a three-cell group (" × ") at the trailing
        // edge. Keep the actionable rail authoritative, and derive the painted
        // glyph from its middle cell so the control has balanced breathing
        // room instead of floating two cells away from the edge.
        let actions = if outer.width >= 3 && outer.height > 0 {
            Rect::new(
                outer.x.saturating_add(outer.width.saturating_sub(3)),
                desktop_chrome_label_y(header),
                3,
                1,
            )
        } else {
            Rect::new(outer.x, outer.y, 0, 0)
        };
        let close_button = if actions.width == 3 {
            Rect::new(actions.x.saturating_add(1), actions.y, 1, 1)
        } else {
            actions
        };
        let mode_x = outer.x.saturating_add(u16::from(
            desktop && outer.width > 0 && side == FileExplorerSide::Right,
        ));
        let mode_available = if desktop {
            actions.x.saturating_sub(mode_x)
        } else {
            0
        };
        // The existing frame/divider is the selected mode's leading edge;
        // these cells hold " Explore " plus its trailing edge. The tab
        // clips inside its own rect at extreme widths; the action rail never
        // moves or yields cells to it.
        let mode_height = u16::from(header.height > 0 && mode_available > 0);
        let (explore_width, find_width, changes_width) = if desktop {
            if mode_available >= 26 {
                (9, 7, 10)
            } else {
                let active = match active_mode {
                    crate::app::workspace_changes::WorkspaceSidebarMode::Explore => 0,
                    crate::app::workspace_changes::WorkspaceSidebarMode::Find => 1,
                    crate::app::workspace_changes::WorkspaceSidebarMode::Changes => 2,
                };
                let desired = [9u16, 7, 10];
                // Selected modes spend two cells on their frame joints. Find
                // therefore needs six cells to render all four letters; five
                // produced the visibly broken `Fin` tab at the baseline join.
                let intelligible = [8u16, 6, 7];
                let mut widths = [0u16; 3];
                widths[active] = mode_available.min(intelligible[active]);
                let mut remaining = mode_available.saturating_sub(widths[active]);
                for offset in 1..=2 {
                    let index = (active + offset) % 3;
                    let allocation = remaining.min(2);
                    widths[index] = allocation;
                    remaining = remaining.saturating_sub(allocation);
                }
                for offset in 1..=2 {
                    let index = (active + offset) % 3;
                    let allocation =
                        remaining.min(intelligible[index].saturating_sub(widths[index]));
                    widths[index] += allocation;
                    remaining = remaining.saturating_sub(allocation);
                }
                while remaining > 0 {
                    let mut grew = false;
                    for offset in 0..3 {
                        let index = (active + offset) % 3;
                        if widths[index] < desired[index] {
                            widths[index] += 1;
                            remaining -= 1;
                            grew = true;
                            if remaining == 0 {
                                break;
                            }
                        }
                    }
                    if !grew {
                        break;
                    }
                }
                (widths[0], widths[1], widths[2])
            }
        } else {
            (0, 0, 0)
        };
        let mode_tab = Rect::new(
            mode_x,
            desktop_chrome_label_y(header),
            explore_width,
            mode_height,
        );
        let changes_mode_tab = Rect::new(
            mode_tab.right().saturating_add(find_width),
            desktop_chrome_label_y(header),
            changes_width,
            mode_height,
        );
        let find_mode_tab = Rect::new(
            mode_tab.right(),
            desktop_chrome_label_y(header),
            find_width,
            mode_height,
        );
        let context_x = changes_mode_tab.right();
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
            mode_tab,
            find_mode_tab,
            changes_mode_tab,
            mode_context,
            actions,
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
        assert_eq!(layout.mode_tab, Rect::new(10, 4, 0, 0));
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
        assert_eq!(layout.mode_tab, Rect::new(90, 4, 0, 0));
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
    fn desktop_sidebar_aligns_its_adaptive_header_with_expanded_tabs() {
        let left = FileExplorerLayout::desktop(Rect::new(0, 1, 24, 33), FileExplorerSide::Left, 3);
        assert_eq!(left.header, Rect::new(0, 1, 24, 3));
        assert_eq!(left.mode_tab, Rect::new(0, 2, 8, 1));
        assert_eq!(left.find_mode_tab, Rect::new(8, 2, 6, 1));
        assert_eq!(left.changes_mode_tab, Rect::new(14, 2, 7, 1));
        assert_eq!(left.mode_context, Rect::new(21, 2, 0, 0));
        assert_eq!(left.actions, Rect::new(21, 2, 3, 1));
        assert_eq!(left.content, Rect::new(0, 4, 23, 30));
        assert_eq!(left.resize_boundary, Rect::new(23, 4, 1, 30));
        assert_eq!(left.content_origin, (1, 4));
        assert_eq!(left.scrollbar, Rect::new(22, 4, 1, 30));

        let right =
            FileExplorerLayout::desktop(Rect::new(56, 1, 24, 22), FileExplorerSide::Right, 1);
        assert_eq!(right.mode_tab, Rect::new(57, 1, 8, 1));
        assert_eq!(right.find_mode_tab, Rect::new(65, 1, 6, 1));
        assert_eq!(right.changes_mode_tab, Rect::new(71, 1, 6, 1));
        assert_eq!(right.mode_context, Rect::new(77, 1, 0, 0));
        assert_eq!(right.content, Rect::new(57, 2, 23, 21));
        assert_eq!(right.resize_boundary, Rect::new(56, 2, 1, 21));
        assert_eq!(right.content_origin, (58, 2));
    }

    #[test]
    fn constrained_sidebar_preserves_each_active_mode_identity_on_both_sides() {
        use crate::app::workspace_changes::WorkspaceSidebarMode::{Changes, Explore, Find};
        let widths = |side, mode| {
            let layout =
                FileExplorerLayout::desktop_with_mode(Rect::new(20, 1, 14, 20), side, 1, mode);
            (
                layout.mode_tab.width,
                layout.find_mode_tab.width,
                layout.changes_mode_tab.width,
            )
        };
        assert_eq!(widths(FileExplorerSide::Left, Explore), (8, 2, 1));
        assert_eq!(widths(FileExplorerSide::Left, Find), (2, 6, 3));
        assert_eq!(widths(FileExplorerSide::Left, Changes), (2, 2, 7));
        assert_eq!(widths(FileExplorerSide::Right, Explore), (8, 2, 0));
        assert_eq!(widths(FileExplorerSide::Right, Find), (2, 6, 2));
        assert_eq!(widths(FileExplorerSide::Right, Changes), (2, 1, 7));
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

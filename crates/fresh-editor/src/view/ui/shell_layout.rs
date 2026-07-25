//! Pure geometry for the editor's outer shell.
//!
//! This module owns composition outside the split tree: the optional plugin
//! dock, menu/status/prompt rows, file explorer, and the workbench rectangle
//! handed to `SplitRenderer`. Painting and input handling consume these named
//! rectangles; neither belongs in this computation.

use crate::config::{ExplorerWidth, FileExplorerSide};
use ratatui::layout::{Constraint, Direction, Layout, Rect};

const EDITOR_MIN_COLS_WITH_DOCK: u16 = 20;
const DOCK_MIN_COLS: u16 = 24;
/// Ratified minimum width of the desktop workbench after sidebar collapse.
pub(crate) const DESKTOP_EDITOR_MIN_COLS: u16 = 40;

/// Temporary composition selection while the old shell remains available as
/// rollback scaffolding. Desktop is the product/default; Legacy is deleted at
/// the daily-driver cutover together with `editor.legacy_shell` (#3BDF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ShellPresentation {
    #[default]
    Desktop,
    Legacy,
}

/// Runtime density policy for the desktop workbench chrome.
///
/// This is intentionally session state rather than configuration. `Auto`
/// preserves editor content at constrained heights; `Compact` is an explicit
/// user request for the one-row grammar regardless of available space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DesktopChromeDensity {
    #[default]
    Auto,
    Compact,
}

impl DesktopChromeDensity {
    /// Resolve policy into the exact header height shared by Explorer, tabs,
    /// hit testing, and terminal viewport sizing for this workbench.
    pub(crate) fn height_for(self, usable_height: u16) -> u16 {
        match (self, usable_height) {
            (_, 0) => 0,
            (Self::Compact, _) => 1,
            (Self::Auto, 1..=29) => 1,
            (Self::Auto, _) => 3,
        }
    }
}

/// Effective file-explorer presentation for one shell computation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FileExplorerLayoutInput {
    pub side: FileExplorerSide,
    pub width: ExplorerWidth,
}

/// All state which influences outer-shell geometry.
///
/// Visibility booleans are effective presentation state. For example, the
/// caller resolves whether a suggestions popup temporarily suppresses the
/// configured status bar before constructing these inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ShellLayoutInputs {
    pub frame: Rect,
    pub left_dock_width: Option<u16>,
    pub menu_bar_visible: bool,
    pub status_bar_visible: bool,
    pub search_options_visible: bool,
    pub prompt_line_visible: bool,
    pub file_explorer: Option<FileExplorerLayoutInput>,
    pub presentation: ShellPresentation,
    pub chrome_density: DesktopChromeDensity,
}

/// Named rectangles composing one rendered outer shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ShellLayout {
    pub frame: Rect,
    pub dock: Option<Rect>,
    /// The full-height region remaining after the optional left dock.
    pub shell: Rect,
    pub menu_bar: Option<Rect>,
    pub main: Rect,
    pub file_explorer: Option<Rect>,
    /// Arbitrary rectangle handed unchanged to `SplitRenderer`.
    pub workbench: Rect,
    pub status_bar: Option<Rect>,
    pub search_options: Option<Rect>,
    pub prompt_line: Option<Rect>,
    pub presentation: ShellPresentation,
    /// Authoritative height of every persistent workbench header this frame.
    pub desktop_chrome_height: u16,
}

/// Compute all outer-shell rectangles without reading or mutating editor state.
///
/// Ratatui's layout solver preserves the legacy row-allocation behavior when a
/// terminal is shorter than the requested chrome. Width arithmetic outside the
/// solver is saturating, so zero-sized and narrow frames remain valid inputs.
pub(crate) fn compute_shell_layout(inputs: ShellLayoutInputs) -> ShellLayout {
    let (dock, shell) = split_left_dock(inputs.frame, inputs.left_dock_width);

    let (menu_bar, main, status_bar, search_options, prompt_line) = match inputs.presentation {
        ShellPresentation::Legacy => {
            let rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(u16::from(inputs.menu_bar_visible)),
                    Constraint::Min(0),
                    Constraint::Length(u16::from(inputs.status_bar_visible)),
                    Constraint::Length(u16::from(inputs.search_options_visible)),
                    Constraint::Length(u16::from(inputs.prompt_line_visible)),
                ])
                .split(shell);
            (
                inputs.menu_bar_visible.then_some(rows[0]),
                rows[1],
                inputs.status_bar_visible.then_some(rows[2]),
                inputs.search_options_visible.then_some(rows[3]),
                inputs.prompt_line_visible.then_some(rows[4]),
            )
        }
        ShellPresentation::Desktop => {
            // Persistent status owns the bottom row. Prompt and search controls
            // share one transient command row immediately above it and reserve
            // no height while closed.
            let command_visible = inputs.prompt_line_visible || inputs.search_options_visible;
            let rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(u16::from(inputs.menu_bar_visible)),
                    Constraint::Min(0),
                    Constraint::Length(u16::from(command_visible)),
                    Constraint::Length(1),
                ])
                .split(shell);
            let command = rows[2];
            let options_width = if inputs.search_options_visible {
                command.width.min(48).min(command.width / 2)
            } else {
                0
            };
            let prompt_width = command.width.saturating_sub(options_width);
            (
                inputs.menu_bar_visible.then_some(rows[0]),
                rows[1],
                Some(rows[3]),
                inputs.search_options_visible.then_some(Rect::new(
                    command.x.saturating_add(prompt_width),
                    command.y,
                    options_width,
                    command.height,
                )),
                inputs.prompt_line_visible.then_some(Rect::new(
                    command.x,
                    command.y,
                    prompt_width,
                    command.height,
                )),
            )
        }
    };

    let explorer = match (inputs.presentation, inputs.file_explorer) {
        (ShellPresentation::Desktop, Some(explorer)) => {
            let requested = explorer.width.to_cols(main.width);
            (main.width.saturating_sub(requested) >= DESKTOP_EDITOR_MIN_COLS).then_some(explorer)
        }
        (_, explorer) => explorer,
    };
    let (file_explorer, workbench) = split_file_explorer(main, explorer);
    let desktop_chrome_height = inputs.chrome_density.height_for(workbench.height);

    ShellLayout {
        frame: inputs.frame,
        dock,
        shell,
        menu_bar,
        main,
        file_explorer,
        workbench,
        status_bar,
        search_options,
        prompt_line,
        presentation: inputs.presentation,
        desktop_chrome_height,
    }
}

/// Split just the optional plugin dock from the shell frame.
///
/// Kept as a small public-to-the-crate primitive because existing non-render
/// consumers still ask only for dock geometry. The follow-up migration can
/// move those consumers to complete `ShellLayout` values without duplicating
/// the dock's constrained-terminal policy in the meantime.
pub(crate) fn split_left_dock(frame: Rect, requested_width: Option<u16>) -> (Option<Rect>, Rect) {
    let Some(requested_width) = requested_width else {
        return (None, frame);
    };

    let max_dock = frame.width.saturating_sub(EDITOR_MIN_COLS_WITH_DOCK);
    if max_dock < DOCK_MIN_COLS {
        return (None, frame);
    }

    let width = requested_width.min(max_dock).max(1);
    let dock = Rect {
        x: frame.x,
        y: frame.y,
        width,
        height: frame.height,
    };
    let shell = Rect {
        x: frame.x.saturating_add(width),
        y: frame.y,
        width: frame.width.saturating_sub(width),
        height: frame.height,
    };
    (Some(dock), shell)
}

fn split_file_explorer(
    main: Rect,
    explorer: Option<FileExplorerLayoutInput>,
) -> (Option<Rect>, Rect) {
    let Some(explorer) = explorer else {
        return (None, main);
    };

    let width = explorer.width.to_cols(main.width);
    let columns = match explorer.side {
        FileExplorerSide::Left => Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(width), Constraint::Min(0)])
            .split(main),
        FileExplorerSide::Right => Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(width)])
            .split(main),
    };

    match explorer.side {
        FileExplorerSide::Left => (Some(columns[0]), columns[1]),
        FileExplorerSide::Right => (Some(columns[1]), columns[0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(frame: Rect) -> ShellLayoutInputs {
        ShellLayoutInputs {
            frame,
            left_dock_width: None,
            menu_bar_visible: false,
            status_bar_visible: false,
            search_options_visible: false,
            prompt_line_visible: false,
            file_explorer: None,
            presentation: ShellPresentation::Desktop,
            chrome_density: DesktopChromeDensity::Auto,
        }
    }

    #[test]
    fn names_normal_shell_geometry_with_left_dock_and_explorer() {
        let layout = compute_shell_layout(ShellLayoutInputs {
            frame: Rect::new(0, 0, 120, 35),
            left_dock_width: Some(30),
            menu_bar_visible: true,
            status_bar_visible: true,
            search_options_visible: true,
            prompt_line_visible: true,
            file_explorer: Some(FileExplorerLayoutInput {
                side: FileExplorerSide::Left,
                width: ExplorerWidth::Columns(24),
            }),
            presentation: ShellPresentation::Legacy,
            chrome_density: DesktopChromeDensity::Auto,
        });

        assert_eq!(layout.dock, Some(Rect::new(0, 0, 30, 35)));
        assert_eq!(layout.shell, Rect::new(30, 0, 90, 35));
        assert_eq!(layout.menu_bar, Some(Rect::new(30, 0, 90, 1)));
        assert_eq!(layout.main, Rect::new(30, 1, 90, 31));
        assert_eq!(layout.file_explorer, Some(Rect::new(30, 1, 24, 31)));
        assert_eq!(layout.workbench, Rect::new(54, 1, 66, 31));
        assert_eq!(layout.status_bar, Some(Rect::new(30, 32, 90, 1)));
        assert_eq!(layout.search_options, Some(Rect::new(30, 33, 90, 1)));
        assert_eq!(layout.prompt_line, Some(Rect::new(30, 34, 90, 1)));
    }

    #[test]
    fn hidden_chrome_preserves_full_height_with_right_explorer() {
        let layout = compute_shell_layout(ShellLayoutInputs {
            file_explorer: Some(FileExplorerLayoutInput {
                side: FileExplorerSide::Right,
                width: ExplorerWidth::Columns(24),
            }),
            presentation: ShellPresentation::Legacy,
            ..inputs(Rect::new(4, 3, 120, 35))
        });

        assert_eq!(layout.dock, None);
        assert_eq!(layout.shell, Rect::new(4, 3, 120, 35));
        assert_eq!(layout.menu_bar, None);
        assert_eq!(layout.main, Rect::new(4, 3, 120, 35));
        assert_eq!(layout.workbench, Rect::new(4, 3, 96, 35));
        assert_eq!(layout.file_explorer, Some(Rect::new(100, 3, 24, 35)));
        assert_eq!(layout.status_bar, None);
        assert_eq!(layout.search_options, None);
        assert_eq!(layout.prompt_line, None);
    }

    #[test]
    fn constrained_frame_hides_dock_and_saturates_explorer() {
        let layout = compute_shell_layout(ShellLayoutInputs {
            left_dock_width: Some(40),
            menu_bar_visible: true,
            status_bar_visible: true,
            search_options_visible: true,
            prompt_line_visible: true,
            file_explorer: Some(FileExplorerLayoutInput {
                side: FileExplorerSide::Left,
                width: ExplorerWidth::Columns(24),
            }),
            presentation: ShellPresentation::Legacy,
            ..inputs(Rect::new(0, 0, 3, 2))
        });

        assert_eq!(layout.dock, None);
        assert_eq!(layout.shell, Rect::new(0, 0, 3, 2));
        assert_eq!(layout.file_explorer.unwrap().width, 3);
        assert_eq!(layout.workbench.width, 0);
        assert!(layout.main.height <= layout.frame.height);
        for rect in [
            layout.menu_bar,
            layout.status_bar,
            layout.search_options,
            layout.prompt_line,
        ]
        .into_iter()
        .flatten()
        {
            assert!(rect.y >= layout.frame.y);
            assert!(rect.y.saturating_add(rect.height) <= layout.frame.bottom());
        }
    }

    #[test]
    fn zero_sized_frame_is_valid() {
        let layout = compute_shell_layout(ShellLayoutInputs {
            left_dock_width: Some(u16::MAX),
            menu_bar_visible: true,
            status_bar_visible: true,
            search_options_visible: true,
            prompt_line_visible: true,
            file_explorer: Some(FileExplorerLayoutInput {
                side: FileExplorerSide::Right,
                width: ExplorerWidth::Columns(u16::MAX),
            }),
            presentation: ShellPresentation::Legacy,
            ..inputs(Rect::new(u16::MAX, u16::MAX, 0, 0))
        });

        assert_eq!(layout.shell, layout.frame);
        assert_eq!(layout.workbench, layout.frame);
        assert_eq!(layout.file_explorer, Some(layout.frame));
    }

    #[test]
    fn desktop_keeps_status_bottom_and_shares_one_transient_command_row() {
        let layout = compute_shell_layout(ShellLayoutInputs {
            frame: Rect::new(0, 0, 120, 35),
            menu_bar_visible: true,
            status_bar_visible: false,
            search_options_visible: true,
            prompt_line_visible: true,
            ..inputs(Rect::new(0, 0, 120, 35))
        });

        assert_eq!(layout.menu_bar, Some(Rect::new(0, 0, 120, 1)));
        assert_eq!(layout.main, Rect::new(0, 1, 120, 32));
        assert_eq!(layout.prompt_line, Some(Rect::new(0, 33, 72, 1)));
        assert_eq!(layout.search_options, Some(Rect::new(72, 33, 48, 1)));
        assert_eq!(layout.status_bar, Some(Rect::new(0, 34, 120, 1)));
    }

    #[test]
    fn desktop_sidebar_auto_collapse_preserves_desired_workbench_width() {
        let explorer = Some(FileExplorerLayoutInput {
            side: FileExplorerSide::Left,
            width: ExplorerWidth::Columns(24),
        });
        let roomy = compute_shell_layout(ShellLayoutInputs {
            frame: Rect::new(0, 0, 80, 24),
            file_explorer: explorer,
            ..inputs(Rect::new(0, 0, 80, 24))
        });
        assert_eq!(roomy.file_explorer, Some(Rect::new(0, 0, 24, 23)));
        assert_eq!(roomy.workbench.width, 56);

        let survival = compute_shell_layout(ShellLayoutInputs {
            frame: Rect::new(0, 0, 60, 16),
            file_explorer: explorer,
            ..inputs(Rect::new(0, 0, 60, 16))
        });
        assert_eq!(survival.file_explorer, None);
        assert_eq!(survival.workbench, Rect::new(0, 0, 60, 15));
    }

    #[test]
    fn desktop_density_resolves_to_exact_normal_or_compact_geometry() {
        let normal = compute_shell_layout(inputs(Rect::new(0, 0, 80, 31)));
        assert_eq!(normal.workbench.height, 30);
        assert_eq!(normal.desktop_chrome_height, 3);

        let constrained = compute_shell_layout(inputs(Rect::new(0, 0, 80, 24)));
        assert_eq!(constrained.desktop_chrome_height, 1);

        let forced = compute_shell_layout(ShellLayoutInputs {
            chrome_density: DesktopChromeDensity::Compact,
            ..inputs(Rect::new(0, 0, 80, 40))
        });
        assert_eq!(forced.desktop_chrome_height, 1);
    }
}

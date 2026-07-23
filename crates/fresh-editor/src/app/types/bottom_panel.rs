//! Bottom-panel presentation policy.
//!
//! A bottom panel is a presentation around the existing
//! [`SplitRole::UtilityDock`](crate::view::split::SplitRole::UtilityDock)
//! leaf.  It deliberately owns neither a split, buffer, nor terminal: those
//! remain ordinary Fresh state and therefore survive a user collapse or a
//! constrained-terminal survival collapse unchanged.

use ratatui::layout::Rect;

/// The utility leaf already has one tab row. This is the smallest useful
/// panel: its existing tab row plus four rows of utility content.
pub const MIN_BOTTOM_PANEL_ROWS: u16 = 5;

/// The constitution's protected minimum for editor *content*, after the tab
/// strip and split separator have been accounted for.
pub const MIN_EDITOR_CONTENT_ROWS: u16 = 8;

/// The conservative first-use height.  The current UtilityDock creation path
/// uses a 0.7 root ratio, which yields about ten rows for the dock in the
/// normal 120x35 frame once the existing shell rows are removed.  Keeping
/// that proven allocation avoids an accidental row-budget decision before the
/// desktop panel is painted.
pub const DEFAULT_BOTTOM_PANEL_PREFERRED_HEIGHT: u16 = 10;

/// Inputs the presentation policy needs from the already-computed shell and
/// split layout.  `utility_dock_rect` is intentionally a fact from the split
/// tree rather than a second panel-sizing calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BottomPanelGeometry {
    /// The workbench rectangle supplied by [`ShellLayout`](crate::view::ui::ShellLayout).
    pub workbench: Rect,
    /// The existing UtilityDock leaf's rectangle, if the workspace has one.
    pub utility_dock_rect: Option<Rect>,
    /// The smallest actual editor content height among the non-utility leaves
    /// after the candidate utility height has been applied through the split
    /// layout. This includes nested horizontal editor splits and chrome such
    /// as tab rows, so the policy does not duplicate split arithmetic.
    pub min_editor_content_rows: Option<u16>,
}

/// The policy result a renderer/input layer consumes for one frame.
///
/// `desired_open` is persistent user intent. `effectively_visible` is derived
/// for the frame and is never persisted, so a survival collapse automatically
/// reverses when the workbench regains rows without changing focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BottomPanelLayout {
    pub desired_open: bool,
    pub effectively_visible: bool,
    /// Total rows for the existing utility leaf, including its tab row.
    pub panel_rows: Option<u16>,
}

/// Per-workspace, runtime presentation state for the existing utility leaf.
///
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BottomPanelPresentation {
    desired_open: bool,
    preferred_height_rows: u16,
}

impl Default for BottomPanelPresentation {
    fn default() -> Self {
        Self {
            // The documented product first-use default is revealable: existing
            // dock-aware commands have always opened/focused their utility,
            // and legacy workspaces contain no separate collapse preference.
            desired_open: true,
            preferred_height_rows: DEFAULT_BOTTOM_PANEL_PREFERRED_HEIGHT,
        }
    }
}

impl BottomPanelPresentation {
    /// Reconstruct persisted user intent.  A zero height from an early or
    /// hand-edited workspace is treated as absent and receives the first-use
    /// default rather than creating an unusable zero-row preference.
    pub fn from_persisted(desired_open: bool, preferred_height_rows: u16) -> Self {
        Self {
            desired_open,
            preferred_height_rows: normalize_preferred_height(preferred_height_rows),
        }
    }

    pub fn desired_open(&self) -> bool {
        self.desired_open
    }

    pub fn preferred_height_rows(&self) -> u16 {
        self.preferred_height_rows
    }

    /// A reveal records only user intent. It does not allocate or select a
    /// utility; tab selection remains the existing `SplitViewState` concern.
    pub fn reveal(&mut self) {
        self.desired_open = true;
    }

    /// A user collapse changes only intent.  The dock leaf, its tabs/buffers,
    /// PTY, preferred height, and selected utility remain intact.
    pub fn collapse(&mut self) {
        self.desired_open = false;
    }

    pub fn set_preferred_height_rows(&mut self, preferred_height_rows: u16) {
        self.preferred_height_rows = normalize_preferred_height(preferred_height_rows);
    }

    /// Derive the current presentation from the authoritative shell/split
    /// geometry.  This is deliberately side-effect free: an auto-collapse
    /// cannot discard intent or steal focus, and reappearance is automatic.
    pub fn layout(&self, geometry: BottomPanelGeometry) -> BottomPanelLayout {
        let panel_rows = geometry.utility_dock_rect.map(|rect| rect.height);
        let effectively_visible = self.desired_open
            && panel_rows.is_some_and(|rows| rows >= MIN_BOTTOM_PANEL_ROWS)
            && geometry
                .min_editor_content_rows
                .is_some_and(|rows| rows >= MIN_EDITOR_CONTENT_ROWS);

        BottomPanelLayout {
            desired_open: self.desired_open,
            effectively_visible,
            panel_rows: effectively_visible.then_some(panel_rows.unwrap_or_default()),
        }
    }
}

fn normalize_preferred_height(preferred_height_rows: u16) -> u16 {
    if preferred_height_rows == 0 {
        DEFAULT_BOTTOM_PANEL_PREFERRED_HEIGHT
    } else {
        preferred_height_rows.max(MIN_BOTTOM_PANEL_ROWS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock_geometry(
        width: u16,
        height: u16,
        panel_rows: u16,
        editor_rows: u16,
    ) -> BottomPanelGeometry {
        BottomPanelGeometry {
            workbench: Rect::new(0, 0, width, height),
            utility_dock_rect: Some(Rect::new(0, 0, width, panel_rows)),
            min_editor_content_rows: Some(editor_rows),
        }
    }

    #[test]
    fn presentation_matrix_preserves_intent_at_canonical_sizes() {
        let mut presentation = BottomPanelPresentation::default();
        presentation.reveal();

        let desktop = presentation.layout(dock_geometry(120, 33, 10, 21));
        assert!(desktop.effectively_visible);
        assert_eq!(
            desktop.panel_rows,
            Some(DEFAULT_BOTTOM_PANEL_PREFERRED_HEIGHT)
        );

        let constrained = presentation.layout(dock_geometry(80, 22, 10, 10));
        assert!(constrained.effectively_visible);
        assert_eq!(
            constrained.panel_rows,
            Some(DEFAULT_BOTTOM_PANEL_PREFERRED_HEIGHT)
        );

        // 60x16 with the normal menu/status rows leaves a 14-row workbench.
        // Its desired-open panel survival-collapses rather than reducing the
        // editor below eight content rows or rendering a useless tiny panel.
        let survival = presentation.layout(dock_geometry(60, 14, 4, 8));
        assert!(survival.desired_open);
        assert!(!survival.effectively_visible);
        assert_eq!(survival.panel_rows, None);
    }

    #[test]
    fn survival_threshold_restores_without_mutating_desired_open() {
        let mut presentation = BottomPanelPresentation::default();
        presentation.reveal();

        let just_too_short = presentation.layout(dock_geometry(80, 19, 4, 8));
        assert!(!just_too_short.effectively_visible);
        assert!(just_too_short.desired_open);

        let threshold = presentation.layout(dock_geometry(80, 20, 5, 8));
        assert!(threshold.effectively_visible);
        assert_eq!(threshold.panel_rows, Some(MIN_BOTTOM_PANEL_ROWS));
        assert!(presentation.desired_open());
    }

    #[test]
    fn collapse_retains_preferred_height() {
        let mut presentation = BottomPanelPresentation::default();
        presentation.set_preferred_height_rows(12);
        presentation.reveal();
        presentation.collapse();

        assert!(!presentation.desired_open());
        assert_eq!(presentation.preferred_height_rows(), 12);
        assert!(
            !presentation
                .layout(dock_geometry(120, 33, 12, 19))
                .effectively_visible
        );

        presentation.reveal();
        assert!(
            presentation
                .layout(dock_geometry(120, 33, 12, 19))
                .effectively_visible
        );
    }

    #[test]
    fn missing_utility_leaf_is_never_effectively_visible() {
        let mut presentation = BottomPanelPresentation::default();
        presentation.reveal();
        let layout = presentation.layout(BottomPanelGeometry {
            workbench: Rect::new(0, 0, 120, 33),
            utility_dock_rect: None,
            min_editor_content_rows: Some(32),
        });
        assert!(layout.desired_open);
        assert!(!layout.effectively_visible);
    }
}

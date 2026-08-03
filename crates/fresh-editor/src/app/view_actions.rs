//! View mode action handlers.
//!
//! This module contains handlers for view-related actions like compose mode
//! toggling. All bodies live on `impl Window` — none of the helpers reach
//! editor-global state (plugin manager, mode registry, etc.); they manipulate
//! per-window split-view-state.

use crate::app::window::Window;
use crate::state::ViewMode;
use rust_i18n::t;

impl Window {
    /// Toggle between Compose and Source view modes for the active split.
    pub fn handle_toggle_page_view(&mut self) {
        let (mgr, _) = self
            .buffers
            .splits()
            .expect("active window must have a populated split layout");
        let active_split = mgr.active_split();
        let active_buffer = mgr
            .get_buffer_id(active_split.into())
            .unwrap_or(crate::model::event::BufferId(0));
        let default_wrap = self.resolve_line_wrap_for_buffer(active_buffer);
        let default_line_numbers = self.config().editor.line_numbers;
        let page_width = self
            .buffers
            .get(&active_buffer)
            .and_then(|s| self.config().languages.get(&s.language))
            .and_then(|lc| lc.page_width)
            .or(self.config().editor.page_width);

        let view_mode = {
            let (_, vs_map) = self
                .buffers
                .splits()
                .expect("active window must have a populated split layout");
            let current = vs_map
                .get(&active_split)
                .map(|vs| vs.view_mode.clone())
                .unwrap_or(ViewMode::Source);
            match current {
                ViewMode::PageView => ViewMode::Source,
                _ => ViewMode::PageView,
            }
        };

        // Update split view state (source of truth for view mode and line numbers)
        if let Some(vs) = self
            .split_view_states_mut()
            .expect("active window must have a populated split layout")
            .get_mut(&active_split)
        {
            vs.view_mode = view_mode.clone();
            // In Compose mode, disable builtin line wrap - the plugin handles
            // wrapping by inserting Break tokens in the view transform pipeline.
            // In Source mode, respect the user's default_wrap preference.
            vs.viewport.line_wrap_enabled = match view_mode {
                ViewMode::PageView => false,
                // A per-buffer override wins over the global/language default
                // when returning to Source mode.
                ViewMode::Source => vs.line_wrap_override.unwrap_or(default_wrap),
            };
            match view_mode {
                ViewMode::PageView => {
                    vs.show_line_numbers = false;
                    // Apply page_width from language config if available
                    if let Some(width) = page_width {
                        vs.compose_width = Some(width as u16);
                    }
                }
                ViewMode::Source => {
                    // Clear compose width to remove margins
                    vs.compose_width = None;
                    vs.view_transform = None;
                    // A per-buffer override wins over the global default.
                    vs.show_line_numbers = vs.line_numbers_override.unwrap_or(default_line_numbers);
                }
            }
        }

        let mode_label = match view_mode {
            ViewMode::PageView => t!("view.page_view").to_string(),
            ViewMode::Source => "Source".to_string(),
        };
        self.set_status_message(t!("view.mode", mode = mode_label).to_string());
    }
}

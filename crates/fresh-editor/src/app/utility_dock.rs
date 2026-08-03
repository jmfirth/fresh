//! Host-owned selection and reveal policy for the singleton utility dock.
//!
//! The dock is an ordinary split leaf.  Its tabs and MRU are therefore the
//! existing [`SplitViewState`] state, rather than a second shell-level model.
//! This module only decides how an existing tab target is presented.

use crate::model::event::{BufferId, LeafId};
use crate::view::split::{SplitRole, TabTarget};
use crate::view::ui::tabs::{utility_mode_for_metadata, UtilityMode};

use super::Editor;

/// The interaction requested by a utility producer after it has created or
/// updated its content.  Named variants deliberately avoid the ambiguous
/// reveal/select/focus boolean combinations that previously lived at each
/// producer call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Reserved for explicit reveal-without-input-focus callers.
pub(crate) enum UtilityTargetActivation {
    /// Content changed in the background. Keep both selection and input focus.
    UpdateOnly,
    /// Make the dock visible and select the target, but preserve input focus.
    RevealSelect,
    /// Make the dock visible, select the target, and focus it when it can
    /// actually be shown. A survival-collapsed panel never steals focus.
    RevealSelectFocus,
}

impl Editor {
    pub(crate) fn active_terminal_utility_mode(&self) -> bool {
        self.active_window()
            .buffers
            .splits()
            .and_then(|(manager, states)| {
                let active = manager.active_split();
                (manager.leaf_role(active) == Some(SplitRole::UtilityDock))
                    .then(|| states.get(&active))
                    .flatten()
            })
            .is_some_and(|state| {
                state.active_target().as_buffer().is_some_and(|buffer_id| {
                    self.active_window().is_live_terminal_buffer(buffer_id)
                })
            })
    }

    fn utility_target_mode(&self, target: TabTarget) -> UtilityMode {
        match target {
            TabTarget::Buffer(buffer_id) => {
                utility_mode_for_metadata(self.active_window().buffer_metadata.get(&buffer_id))
            }
            TabTarget::Group(_) => UtilityMode::Output,
        }
    }

    /// Select the MRU live target belonging to a stable utility mode.
    /// Returns false when the mode has no target yet, leaving creation to the
    /// mode's owning producer (diagnostics, output channel, or PTY).
    pub(crate) fn select_utility_mode(&mut self, mode: UtilityMode) -> bool {
        let Some((dock, target)) =
            self.active_window()
                .buffers
                .splits()
                .and_then(|(manager, states)| {
                    let dock = manager.find_leaf_by_role(SplitRole::UtilityDock)?;
                    let state = states.get(&dock)?;
                    let active = state.active_target();
                    let live_terminals = (mode == UtilityMode::Terminal)
                        .then(|| self.active_window().live_terminal_sessions_for_leaf(dock));
                    let target = std::iter::once(active)
                        .chain(state.focus_history.iter().rev().copied())
                        .chain(state.open_buffers.iter().rev().copied())
                        .filter(|target| state.open_buffers.contains(target))
                        .find(|target| {
                            self.utility_target_mode(*target) == mode
                                && live_terminals.as_ref().is_none_or(|live| {
                                    target.as_buffer().is_some_and(|id| live.contains(&id))
                                })
                        })?;
                    Some((dock, target))
                })
        else {
            return false;
        };
        self.activate_utility_dock_target(dock, target, UtilityTargetActivation::RevealSelectFocus);
        true
    }

    /// Cycle the live PTYs nested behind Terminal in stable creation order.
    /// The existing dock target and focus history remain authoritative; this
    /// command is only a keyboard/palette presentation path over them.
    pub(crate) fn cycle_terminal_session(&mut self, delta: i8) -> anyhow::Result<()> {
        let Some((dock, target)) =
            self.active_window()
                .buffers
                .splits()
                .and_then(|(manager, states)| {
                    let dock = manager.find_leaf_by_role(SplitRole::UtilityDock)?;
                    let state = states.get(&dock)?;
                    let terminals = self.active_window().live_terminal_sessions_for_leaf(dock);
                    if terminals.is_empty() {
                        return None;
                    }
                    let current = state
                        .active_target()
                        .as_buffer()
                        .and_then(|active| terminals.iter().position(|id| *id == active))
                        .unwrap_or_else(|| terminals.len().saturating_sub(1));
                    let next = if delta < 0 {
                        current.checked_sub(1).unwrap_or(terminals.len() - 1)
                    } else {
                        (current + 1) % terminals.len()
                    };
                    Some((dock, TabTarget::Buffer(terminals[next])))
                })
        else {
            return Ok(());
        };
        self.activate_utility_dock_target(dock, target, UtilityTargetActivation::RevealSelectFocus);
        Ok(())
    }

    /// Append text to a stable, host-owned named Output channel.
    /// Background producers use `reveal = false`; explicit user selection
    /// uses `show_output_channel`, preserving QPSD's no-focus-steal rule.
    pub(crate) fn append_output_channel(&mut self, channel: &str, text: &str, reveal: bool) {
        let buffer_id = self.ensure_output_channel(channel, reveal);
        if !text.is_empty() {
            let was_empty = self
                .active_window_mut()
                .output_channels_showing_empty
                .remove(&buffer_id);
            if was_empty {
                self.set_output_channel_content(buffer_id, channel, text);
            } else if let Err(error) = self.append_virtual_buffer_text(buffer_id, text) {
                tracing::error!(
                    buffer_id = buffer_id.0,
                    channel,
                    %error,
                    "failed to append Output channel text"
                );
            }
        }
        if reveal {
            if let Some((dock, target)) = self.utility_dock_target_for_buffer(buffer_id) {
                self.activate_utility_dock_target(
                    dock,
                    target,
                    UtilityTargetActivation::RevealSelectFocus,
                );
            }
        }
    }

    pub(crate) fn show_output_channel(&mut self, channel: &str) {
        self.append_output_channel(channel, "", true);
    }

    /// Replace a named Output channel atomically while preserving its stable
    /// identity. Empty replacement restores the honest empty-state marker.
    pub(crate) fn replace_output_channel(&mut self, channel: &str, text: &str, reveal: bool) {
        let buffer_id = self.ensure_output_channel(channel, reveal);
        self.set_output_channel_content(buffer_id, channel, text);
        if reveal {
            if let Some((dock, target)) = self.utility_dock_target_for_buffer(buffer_id) {
                self.activate_utility_dock_target(
                    dock,
                    target,
                    UtilityTargetActivation::RevealSelectFocus,
                );
            }
        }
    }

    fn set_output_channel_content(&mut self, buffer_id: BufferId, channel: &str, text: &str) {
        let empty = text.is_empty();
        let body = if empty {
            format!("Channel: {channel}\n\nNo output yet.\n")
        } else {
            format!("Channel: {channel}\n\n{text}")
        };
        if let Err(error) = self.set_virtual_buffer_content(
            buffer_id,
            vec![fresh_core::text_property::TextPropertyEntry::text(body)],
        ) {
            tracing::error!(
                buffer_id = buffer_id.0,
                channel,
                %error,
                "failed to replace Output channel content"
            );
            return;
        }
        if empty {
            self.active_window_mut()
                .output_channels_showing_empty
                .insert(buffer_id);
        } else {
            self.active_window_mut()
                .output_channels_showing_empty
                .remove(&buffer_id);
        }
    }

    fn ensure_output_channel(&mut self, channel: &str, attach: bool) -> BufferId {
        let panel_id = format!("fresh.output.{channel}");
        if let Some(buffer_id) = self.panel_ids().get(&panel_id).copied() {
            if self.active_window().buffers.contains_key(&buffer_id) {
                if attach && self.utility_dock_target_for_buffer(buffer_id).is_none() {
                    self.attach_output_channel_to_dock(buffer_id);
                }
                return buffer_id;
            }
            self.panel_ids_mut().remove(&panel_id);
        }

        let buffer_id = self.active_window_mut().create_virtual_buffer_detached(
            format!("*Output: {channel}*"),
            "output-channel".to_string(),
            true,
        );
        self.panel_ids_mut().insert(panel_id, buffer_id);
        self.set_output_channel_content(buffer_id, channel, "");
        if attach {
            self.attach_output_channel_to_dock(buffer_id);
        }
        buffer_id
    }

    fn attach_output_channel_to_dock(&mut self, buffer_id: BufferId) {
        let existing = self
            .active_window()
            .buffers
            .splits()
            .and_then(|(manager, _)| manager.find_leaf_by_role(SplitRole::UtilityDock));
        let dock = if let Some(dock) = existing {
            if let Some(state) = self
                .active_window_mut()
                .split_view_states_mut()
                .and_then(|states| states.get_mut(&dock))
            {
                state.add_buffer(buffer_id);
                state.ensure_buffer_state(buffer_id);
            }
            dock
        } else {
            let dock = self
                .split_manager_mut()
                .split_root_positioned(
                    crate::model::event::SplitDirection::Horizontal,
                    buffer_id,
                    0.7,
                    false,
                )
                .expect("root editor split can host the utility dock");
            let mut state = crate::view::split::SplitViewState::with_buffer(
                self.terminal_width,
                self.terminal_height,
                buffer_id,
            );
            state.apply_config_defaults(crate::view::split::ViewConfigDefaults {
                line_numbers: false,
                highlight_current_line: false,
                line_wrap: false,
                wrap_indent: self.config.editor.wrap_indent,
                wrap_column: self
                    .active_window()
                    .resolve_wrap_column_for_buffer(buffer_id),
                rulers: Vec::new(),
                scroll_offset: 0,
            });
            self.active_window_mut()
                .split_view_states_mut()
                .expect("active window has split state")
                .insert(dock, state);
            self.split_manager_mut()
                .set_leaf_role(dock, Some(SplitRole::UtilityDock));
            dock
        };
        self.select_utility_dock_target_without_focus(dock, TabTarget::Buffer(buffer_id));
        self.relayout();
    }

    /// Return the dock leaf and tab target that owns `buffer_id`.
    ///
    /// A grouped utility remains one atomic tab. Its inner buffer is never
    /// copied into the dock as a synthetic regular buffer tab.
    pub(crate) fn utility_dock_target_for_buffer(
        &self,
        buffer_id: BufferId,
    ) -> Option<(LeafId, TabTarget)> {
        let window = self.active_window();
        let (manager, view_states) = window.buffers.splits()?;
        let dock = manager.find_leaf_by_role(SplitRole::UtilityDock)?;
        let view_state = view_states.get(&dock)?;

        if view_state.has_buffer(buffer_id) {
            return Some((dock, TabTarget::Buffer(buffer_id)));
        }

        let group = window.buffer_to_group.get(&buffer_id)?;
        let group_leaf = window.buffer_groups.get(group)?.representative_split?;
        view_state
            .has_group(group_leaf)
            .then_some((dock, TabTarget::Group(group_leaf)))
    }

    /// Apply the single utility-target selection policy.
    ///
    /// `SplitViewState.active_target` and its focus history remain the source
    /// of truth. Presentation only owns desired/effective visibility.
    pub(crate) fn activate_utility_dock_target(
        &mut self,
        dock: LeafId,
        target: TabTarget,
        activation: UtilityTargetActivation,
    ) {
        if activation == UtilityTargetActivation::UpdateOnly {
            return;
        }

        self.active_window_mut().bottom_panel.reveal();
        self.relayout();

        let focus = activation == UtilityTargetActivation::RevealSelectFocus
            && self
                .active_window()
                .bottom_panel_layout()
                .effectively_visible;

        match (target, focus) {
            (TabTarget::Buffer(buffer_id), true) => {
                // Clear a previously active group before the generic focus
                // path observes this leaf. Otherwise Window::focus_split
                // updates the tree buffer while `active_group_tab` still
                // wins `active_target()` and renders the wrong dock target.
                self.select_utility_dock_target_without_focus(dock, target);
                self.focus_split(dock, buffer_id);

                // `Window::focus_split` intentionally swallows focus for a
                // non-scrollable, non-widget panel. An explicit utility
                // show still owns the dock selection and active leaf; settle
                // that fallback without weakening the pointer-focus rule.
                let settled = self
                    .active_window()
                    .buffers
                    .splits()
                    .is_some_and(|(manager, _)| {
                        manager.active_split() == dock
                            && manager.buffer_for_split(dock) == Some(buffer_id)
                    });
                if !settled {
                    self.split_manager_mut().set_active_split(dock);
                    self.sync_terminal_mode_to_active_buffer();
                    self.relayout();
                }
            }
            (TabTarget::Buffer(_), false) => {
                self.select_utility_dock_target_without_focus(dock, target);
                // `set_pane_buffer` does not itself run relayout. The target
                // may have a different terminal/grid content geometry.
                self.relayout();
            }
            (TabTarget::Group(group_leaf), true) => self.activate_group_tab(dock, group_leaf),
            (TabTarget::Group(_), false) => {
                self.select_utility_dock_target_without_focus(dock, target);
                self.relayout();
            }
        }
    }

    /// Select a utility target without changing the manager's active leaf.
    /// This is used for background-safe reveal at constrained sizes and for
    /// `ShowBuffer` routed from an editor-owned focus target.
    pub(crate) fn select_utility_dock_target_without_focus(
        &mut self,
        dock: LeafId,
        target: TabTarget,
    ) {
        let previous = self
            .active_window()
            .buffers
            .splits()
            .and_then(|(_, states)| states.get(&dock))
            .map(|state| state.active_target());

        match target {
            TabTarget::Buffer(buffer_id) => {
                self.active_window_mut().set_pane_buffer(dock, buffer_id);
                // A dock buffer and a buffer group are mutually exclusive
                // presentation targets. `set_pane_buffer` keeps the tree and
                // ordinary buffer state in sync, but deliberately does not
                // infer that a group tab was dismissed. Do that explicitly
                // here so ShowBuffer/group → buffer selection cannot render
                // the old group while input and terminal context point at the
                // newly selected utility buffer.
                if let Some(state) = self
                    .active_window_mut()
                    .split_view_states_mut()
                    .and_then(|states| states.get_mut(&dock))
                {
                    state.set_active_buffer_tab(buffer_id);
                }
            }
            TabTarget::Group(group_leaf) => {
                if let Some(state) = self
                    .active_window_mut()
                    .split_view_states_mut()
                    .and_then(|states| states.get_mut(&dock))
                {
                    state.set_active_group_tab(group_leaf);
                }
            }
        }

        if previous.is_some_and(|previous| previous != target) {
            if let Some(state) = self
                .active_window_mut()
                .split_view_states_mut()
                .and_then(|states| states.get_mut(&dock))
            {
                state.push_focus(previous.expect("checked above"));
            }
        }
    }

    /// Route an explicit `ShowBuffer` request for a dock-owned target back to
    /// the dock instead of turning the current editor leaf into a utility tab.
    pub(crate) fn show_utility_dock_buffer(&mut self, buffer_id: BufferId) -> bool {
        let Some((dock, target)) = self.utility_dock_target_for_buffer(buffer_id) else {
            return false;
        };
        self.activate_utility_dock_target(dock, target, UtilityTargetActivation::RevealSelectFocus);
        true
    }

    /// Return whether `split_id` is the singleton utility leaf.
    pub(crate) fn is_utility_dock_leaf(&self, split_id: LeafId) -> bool {
        self.active_window()
            .buffers
            .splits()
            .is_some_and(|(manager, _)| manager.leaf_role(split_id) == Some(SplitRole::UtilityDock))
    }
}

//! Host-owned selection and reveal policy for the singleton utility dock.
//!
//! The dock is an ordinary split leaf.  Its tabs and MRU are therefore the
//! existing [`SplitViewState`] state, rather than a second shell-level model.
//! This module only decides how an existing tab target is presented.

use crate::model::event::{BufferId, LeafId};
use crate::view::split::{SplitRole, TabTarget};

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

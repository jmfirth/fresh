//! Persistent Find state for the workspace sidebar.
//!
//! Search execution stays in the bundled Live Grep plugin. This module owns
//! only the shell projection, request identity, and navigation state.

use fresh_core::api::WorkspaceFindResult;
use fresh_core::WindowId;
use std::path::PathBuf;

use super::Editor;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceFindContent {
    Empty,
    Searching,
    Ready,
    NoResults,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct WorkspaceFindState {
    pub query: String,
    pub content: WorkspaceFindContent,
    pub results: Vec<WorkspaceFindResult>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub request_id: u64,
    pub request_root: Option<String>,
}

impl Default for WorkspaceFindState {
    fn default() -> Self {
        Self {
            query: String::new(),
            content: WorkspaceFindContent::Empty,
            results: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            request_id: 0,
            request_root: None,
        }
    }
}

impl WorkspaceFindState {
    pub fn invalidate_authority(&mut self) {
        self.request_id = self.request_id.wrapping_add(1);
        self.request_root = None;
        self.query.clear();
        self.results.clear();
        self.selected = 0;
        self.scroll_offset = 0;
        self.content = WorkspaceFindContent::Empty;
    }

    fn begin(&mut self, root: &std::path::Path) -> u64 {
        self.request_id = self.request_id.wrapping_add(1);
        self.request_root = Some(root.to_string_lossy().into_owned());
        self.selected = 0;
        self.scroll_offset = 0;
        if self.query.trim().is_empty() {
            self.content = WorkspaceFindContent::Empty;
            self.results.clear();
        } else {
            self.content = WorkspaceFindContent::Searching;
            self.results.clear();
        }
        self.request_id
    }

    fn install(
        &mut self,
        request_id: u64,
        root: &str,
        results: Vec<WorkspaceFindResult>,
        error: Option<String>,
    ) -> bool {
        if self.request_id != request_id || self.request_root.as_deref() != Some(root) {
            return false;
        }
        self.results = results;
        self.selected = self.selected.min(self.results.len().saturating_sub(1));
        self.scroll_offset = self.scroll_offset.min(self.selected);
        self.content = if let Some(error) = error {
            WorkspaceFindContent::Error(error)
        } else if self.query.trim().is_empty() {
            WorkspaceFindContent::Empty
        } else if self.results.is_empty() {
            WorkspaceFindContent::NoResults
        } else {
            WorkspaceFindContent::Ready
        };
        true
    }

    pub fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn select_next(&mut self) {
        if !self.results.is_empty() {
            self.selected = (self.selected + 1).min(self.results.len() - 1);
        }
    }

    pub fn ensure_selected_visible(&mut self, height: usize) {
        if height == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset.saturating_add(height) {
            self.scroll_offset = self.selected.saturating_add(1).saturating_sub(height);
        }
    }

    pub fn scroll_by(&mut self, delta: i32, height: usize) {
        let max = self.results.len().saturating_sub(height.max(1));
        self.scroll_offset = if delta < 0 {
            self.scroll_offset
                .saturating_sub(delta.unsigned_abs() as usize)
        } else {
            self.scroll_offset.saturating_add(delta as usize).min(max)
        };
    }
}

impl Editor {
    pub(crate) fn refresh_workspace_find(&mut self) {
        let window = self.active_window_id();
        let root = self.active_window().root.clone();
        let query = self.active_window().workspace_find.query.clone();
        let request_id = self.active_window_mut().workspace_find.begin(&root);
        self.plugin_manager.read().unwrap().run_hook(
            "workspace_find_query_changed",
            crate::services::plugins::hooks::HookArgs::WorkspaceFindQueryChanged {
                window_id: window.0,
                request_id,
                root: root.to_string_lossy().into_owned(),
                query,
            },
        );
    }

    pub(crate) fn workspace_find_push_char(&mut self, value: char) {
        self.active_window_mut().workspace_find.query.push(value);
        self.refresh_workspace_find();
    }

    pub(crate) fn workspace_find_pop_char(&mut self) {
        self.active_window_mut().workspace_find.query.pop();
        self.refresh_workspace_find();
    }

    pub(crate) fn workspace_find_clear(&mut self) {
        self.active_window_mut().workspace_find.query.clear();
        self.refresh_workspace_find();
    }

    pub(crate) fn install_workspace_find_results(
        &mut self,
        window: WindowId,
        request_id: u64,
        root: String,
        results: Vec<WorkspaceFindResult>,
        error: Option<String>,
    ) {
        let Some(target) = self.windows.get_mut(&window) else {
            return;
        };
        if target.root.to_string_lossy() != root {
            return;
        }
        target
            .workspace_find
            .install(request_id, &root, results, error);
    }

    pub(crate) fn workspace_find_select_previous(&mut self) {
        self.active_window_mut().workspace_find.select_previous();
        self.ensure_workspace_find_selection_visible();
    }

    pub(crate) fn workspace_find_select_next(&mut self) {
        self.active_window_mut().workspace_find.select_next();
        self.ensure_workspace_find_selection_visible();
    }

    pub(crate) fn workspace_find_page(&mut self, direction: i8) {
        let height = self
            .active_layout()
            .file_explorer
            .map(|layout| layout.find_results.height as usize)
            .unwrap_or(1)
            .max(1);
        let state = &mut self.active_window_mut().workspace_find;
        if !state.results.is_empty() {
            state.selected = if direction < 0 {
                state.selected.saturating_sub(height)
            } else {
                (state.selected + height).min(state.results.len() - 1)
            };
        }
        self.ensure_workspace_find_selection_visible();
    }

    fn ensure_workspace_find_selection_visible(&mut self) {
        let height = self
            .active_layout()
            .file_explorer
            .map(|layout| layout.find_results.height as usize)
            .unwrap_or(1);
        self.active_window_mut()
            .workspace_find
            .ensure_selected_visible(height);
    }

    pub(crate) fn select_workspace_find_at_row(&mut self, row: usize) {
        let offset = self.active_window().workspace_find.scroll_offset;
        let index = offset.saturating_add(row);
        if index < self.active_window().workspace_find.results.len() {
            self.active_window_mut().workspace_find.selected = index;
        }
    }

    pub(crate) fn scroll_workspace_find(&mut self, delta: i32, height: usize) {
        self.active_window_mut()
            .workspace_find
            .scroll_by(delta, height);
    }

    pub(crate) fn open_selected_workspace_find(&mut self) -> anyhow::Result<()> {
        let Some(result) = self
            .active_window()
            .workspace_find
            .results
            .get(self.active_window().workspace_find.selected)
            .cloned()
        else {
            return Ok(());
        };
        let path = PathBuf::from(&result.file);
        let path = if path.is_absolute() {
            path
        } else {
            self.active_window().root.join(path)
        };
        self.active_window_mut().focus_editor();
        self.handle_open_file_at_location(path, Some(result.line), Some(result.column))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(file: &str) -> WorkspaceFindResult {
        WorkspaceFindResult {
            file: file.to_string(),
            line: 2,
            column: 3,
            content: "needle".to_string(),
        }
    }

    #[test]
    fn stale_request_and_wrong_root_cannot_replace_results() {
        let mut state = WorkspaceFindState::default();
        state.query = "needle".to_string();
        let first = state.begin(std::path::Path::new("/one"));
        let current = state.begin(std::path::Path::new("/two"));
        assert!(!state.install(first, "/one", vec![hit("old")], None));
        assert!(!state.install(current, "/one", vec![hit("wrong")], None));
        assert!(state.install(current, "/two", vec![hit("new")], None));
        assert_eq!(state.results[0].file, "new");
    }

    #[test]
    fn query_lifecycle_and_unicode_are_character_safe() {
        let mut state = WorkspaceFindState::default();
        state.query.push_str("café🔎");
        state.query.pop();
        assert_eq!(state.query, "café");
        let request = state.begin(std::path::Path::new("/root"));
        assert_eq!(state.content, WorkspaceFindContent::Searching);
        assert!(state.install(request, "/root", Vec::new(), None));
        assert_eq!(state.content, WorkspaceFindContent::NoResults);
    }
}

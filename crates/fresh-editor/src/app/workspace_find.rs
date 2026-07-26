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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceFindDisplayRow {
    File { path: String, matches: usize },
    Match { result_index: usize },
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
    fn cancel_request(&mut self) -> u64 {
        self.request_id = self.request_id.wrapping_add(1);
        self.request_root = None;
        self.request_id
    }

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
        let selected_row = self
            .display_rows()
            .iter()
            .position(|row| matches!(row, WorkspaceFindDisplayRow::Match { result_index } if *result_index == self.selected))
            .unwrap_or(0);
        if selected_row < self.scroll_offset {
            self.scroll_offset = selected_row;
        } else if selected_row >= self.scroll_offset.saturating_add(height) {
            self.scroll_offset = selected_row.saturating_add(1).saturating_sub(height);
        }
    }

    pub fn scroll_by(&mut self, delta: i32, height: usize) {
        let max = self.display_rows().len().saturating_sub(height.max(1));
        self.scroll_offset = if delta < 0 {
            self.scroll_offset
                .saturating_sub(delta.unsigned_abs() as usize)
        } else {
            self.scroll_offset.saturating_add(delta as usize).min(max)
        };
    }

    pub fn page(&mut self, direction: i8, height: usize) {
        if self.results.is_empty() {
            return;
        }
        let rows = self.display_rows();
        let current = rows
            .iter()
            .position(|row| matches!(row, WorkspaceFindDisplayRow::Match { result_index } if *result_index == self.selected))
            .unwrap_or(0);
        let distance = height.max(1);
        let target = if direction < 0 {
            current.saturating_sub(distance)
        } else {
            current.saturating_add(distance).min(rows.len() - 1)
        };
        let candidate = if direction < 0 {
            rows[..=target]
                .iter()
                .rev()
                .find_map(|row| match row {
                    WorkspaceFindDisplayRow::Match { result_index } => Some(*result_index),
                    WorkspaceFindDisplayRow::File { .. } => None,
                })
                .or_else(|| {
                    rows[target..].iter().find_map(|row| match row {
                        WorkspaceFindDisplayRow::Match { result_index } => Some(*result_index),
                        WorkspaceFindDisplayRow::File { .. } => None,
                    })
                })
        } else {
            rows[target..]
                .iter()
                .find_map(|row| match row {
                    WorkspaceFindDisplayRow::Match { result_index } => Some(*result_index),
                    WorkspaceFindDisplayRow::File { .. } => None,
                })
                .or_else(|| {
                    rows[..=target].iter().rev().find_map(|row| match row {
                        WorkspaceFindDisplayRow::Match { result_index } => Some(*result_index),
                        WorkspaceFindDisplayRow::File { .. } => None,
                    })
                })
        };
        if let Some(result_index) = candidate {
            self.selected = result_index;
        }
    }

    pub fn display_rows(&self) -> Vec<WorkspaceFindDisplayRow> {
        let mut rows = Vec::new();
        let mut start = 0;
        while start < self.results.len() {
            let path = self.results[start].file.clone();
            let mut end = start + 1;
            while end < self.results.len() && self.results[end].file == path {
                end += 1;
            }
            rows.push(WorkspaceFindDisplayRow::File {
                path,
                matches: end - start,
            });
            rows.extend(
                (start..end).map(|result_index| WorkspaceFindDisplayRow::Match { result_index }),
            );
            start = end;
        }
        rows
    }
}

fn normalize_result_path(root: &std::path::Path, file: &str) -> Option<String> {
    let path = std::path::Path::new(file);
    let relative = if path.is_absolute() {
        path.strip_prefix(root).ok()?
    } else {
        path
    };
    if relative.as_os_str().is_empty()
        || relative.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
    {
        return None;
    }
    Some(relative.to_string_lossy().replace('\\', "/"))
}

impl Editor {
    pub(crate) fn cancel_workspace_find(&mut self) {
        let window_id = self.active_window_id();
        let request_id = self.active_window_mut().workspace_find.cancel_request();
        self.plugin_manager.read().unwrap().run_hook(
            "workspace_find_cancelled",
            crate::services::plugins::hooks::HookArgs::WorkspaceFindCancelled {
                window_id: window_id.0,
                request_id,
            },
        );
    }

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
        let mut results: Vec<_> = results
            .into_iter()
            .filter_map(|mut result| {
                result.file = normalize_result_path(&target.root, &result.file)?;
                (result.line > 0 && result.column > 0).then_some(result)
            })
            .collect();
        results.sort_by(|left, right| {
            (&left.file, left.line, left.column).cmp(&(&right.file, right.line, right.column))
        });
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
        self.active_window_mut()
            .workspace_find
            .page(direction, height);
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

    pub(crate) fn select_workspace_find_at_row(&mut self, row: usize) -> bool {
        let offset = self.active_window().workspace_find.scroll_offset;
        let display = self.active_window().workspace_find.display_rows();
        if let Some(WorkspaceFindDisplayRow::Match { result_index }) =
            display.get(offset.saturating_add(row))
        {
            self.active_window_mut().workspace_find.selected = *result_index;
            true
        } else {
            false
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
            source: fresh_core::api::WorkspaceFindSource::Disk,
        }
    }

    #[test]
    fn stale_request_and_wrong_root_cannot_replace_results() {
        let mut state = WorkspaceFindState {
            query: "needle".to_string(),
            ..WorkspaceFindState::default()
        };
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

    #[test]
    fn results_are_grouped_by_file_without_making_headings_selectable() {
        let state = WorkspaceFindState {
            results: vec![hit("a file:α.rs"), hit("a file:α.rs"), hit("z.rs")],
            ..WorkspaceFindState::default()
        };
        assert_eq!(
            state.display_rows(),
            vec![
                WorkspaceFindDisplayRow::File {
                    path: "a file:α.rs".into(),
                    matches: 2,
                },
                WorkspaceFindDisplayRow::Match { result_index: 0 },
                WorkspaceFindDisplayRow::Match { result_index: 1 },
                WorkspaceFindDisplayRow::File {
                    path: "z.rs".into(),
                    matches: 1,
                },
                WorkspaceFindDisplayRow::Match { result_index: 2 },
            ]
        );
    }

    #[test]
    fn paging_counts_file_headings_as_display_rows() {
        let mut state = WorkspaceFindState {
            results: vec![hit("a.rs"), hit("a.rs"), hit("b.rs"), hit("c.rs")],
            ..WorkspaceFindState::default()
        };
        // Display rows are: heading a, hits 0/1, heading b, hit 2,
        // heading c, hit 3. Three display rows from hit 0 lands on hit 2;
        // paging by three result indices would incorrectly land on hit 3.
        state.page(1, 3);
        assert_eq!(state.selected, 2);
        state.page(-1, 3);
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn result_paths_preserve_unicode_spaces_and_colons_but_reject_escape() {
        let root = std::path::Path::new("/workspace");
        assert_eq!(
            normalize_result_path(root, "/workspace/docs/a file:α.rs"),
            Some("docs/a file:α.rs".into())
        );
        assert_eq!(
            normalize_result_path(root, "docs/a file:α.rs"),
            Some("docs/a file:α.rs".into())
        );
        assert_eq!(normalize_result_path(root, "/other/a.rs"), None);
        assert_eq!(normalize_result_path(root, "../other/a.rs"), None);
        assert_eq!(normalize_result_path(root, ""), None);
    }
}

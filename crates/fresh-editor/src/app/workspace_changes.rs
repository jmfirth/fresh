//! Repository-aware state and actions for the persistent Changes sidebar.
//!
//! This is a projection over Git and Fresh's existing editor buffers, not a
//! second source-control engine. Every process flows through the active
//! authority's `ProcessSpawner`, so local and remote workspaces agree.

use crate::services::remote::ProcessSpawner;
use fresh_core::WindowId;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

use super::Editor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceSidebarMode {
    #[default]
    Explore,
    Changes,
}

impl WorkspaceSidebarMode {
    pub const ALL: [Self; 2] = [Self::Explore, Self::Changes];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Explore => "Explore",
            Self::Changes => "Changes",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeCategory {
    Staged,
    Unstaged,
    Untracked,
}

impl ChangeCategory {
    pub const ALL: [Self; 3] = [Self::Staged, Self::Unstaged, Self::Untracked];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Staged => "Staged",
            Self::Unstaged => "Changes",
            Self::Untracked => "Untracked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeEntry {
    /// Repository-relative path as emitted by Git.
    pub path: PathBuf,
    pub status: char,
    pub category: ChangeCategory,
    pub original_path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangesContent {
    Loading,
    Ready,
    Clean,
    NotRepository,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceChangesSnapshot {
    pub repo_root: PathBuf,
    pub entries: Vec<ChangeEntry>,
}

#[derive(Debug, Clone)]
pub struct WorkspaceChangesState {
    pub content: ChangesContent,
    pub repo_root: Option<PathBuf>,
    pub entries: Vec<ChangeEntry>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub request_id: u64,
    pub refresh_pending: bool,
    pub refresh_again: bool,
    pub mutation_pending: bool,
}

impl Default for WorkspaceChangesState {
    fn default() -> Self {
        Self {
            content: ChangesContent::Loading,
            repo_root: None,
            entries: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            request_id: 0,
            refresh_pending: false,
            refresh_again: false,
            mutation_pending: false,
        }
    }
}

impl WorkspaceChangesState {
    pub fn selected_entry(&self) -> Option<&ChangeEntry> {
        self.entries.get(self.selected)
    }

    pub fn select_previous(&mut self) {
        if !self.entries.is_empty() {
            self.selected = self.selected.saturating_sub(1);
        }
    }

    pub fn select_next(&mut self) {
        if !self.entries.is_empty() {
            self.selected = (self.selected + 1).min(self.entries.len() - 1);
        }
    }

    pub fn visible_row_count(&self) -> usize {
        ChangeCategory::ALL
            .iter()
            .map(|category| {
                let count = self
                    .entries
                    .iter()
                    .filter(|entry| entry.category == *category)
                    .count();
                count + usize::from(count > 0)
            })
            .sum()
    }

    pub fn display_row_for_entry(&self, entry_index: usize) -> Option<usize> {
        let mut row = 0;
        for category in ChangeCategory::ALL {
            let indices = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.category == category)
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            if indices.is_empty() {
                continue;
            }
            row += 1;
            for index in indices {
                if index == entry_index {
                    return Some(row);
                }
                row += 1;
            }
        }
        None
    }

    pub fn entry_at_display_row(&self, display_row: usize) -> Option<usize> {
        let mut row = 0;
        for category in ChangeCategory::ALL {
            let indices = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.category == category)
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            if indices.is_empty() {
                continue;
            }
            if row == display_row {
                return None;
            }
            row += 1;
            for index in indices {
                if row == display_row {
                    return Some(index);
                }
                row += 1;
            }
        }
        None
    }

    pub fn ensure_selected_visible(&mut self, height: usize) {
        let Some(row) = self.display_row_for_entry(self.selected) else {
            self.scroll_offset = 0;
            return;
        };
        if row < self.scroll_offset {
            self.scroll_offset = row;
        } else if height > 0 && row >= self.scroll_offset + height {
            self.scroll_offset = row + 1 - height;
        }
        self.scroll_offset = self
            .scroll_offset
            .min(self.visible_row_count().saturating_sub(height));
    }

    fn install(&mut self, result: Result<WorkspaceChangesSnapshot, ChangesContent>) {
        self.refresh_pending = false;
        match result {
            Ok(snapshot) => {
                let selected_identity = self
                    .selected_entry()
                    .map(|entry| (entry.category, entry.path.clone(), entry.status));
                self.repo_root = Some(snapshot.repo_root);
                self.entries = snapshot.entries;
                self.content = if self.entries.is_empty() {
                    ChangesContent::Clean
                } else {
                    ChangesContent::Ready
                };
                self.selected = selected_identity
                    .and_then(|identity| {
                        self.entries
                            .iter()
                            .position(|entry| {
                                (entry.category, entry.path.clone(), entry.status) == identity
                            })
                            // Staging or unstaging moves the same path between
                            // groups. Keep that file selected so a second toggle
                            // reverses the operation instead of acting on a
                            // numerically adjacent row.
                            .or_else(|| {
                                self.entries
                                    .iter()
                                    .position(|entry| entry.path == identity.1)
                            })
                    })
                    .unwrap_or_else(|| self.selected.min(self.entries.len().saturating_sub(1)));
            }
            Err(content) => {
                self.content = content;
                self.repo_root = None;
                self.entries.clear();
                self.selected = 0;
                self.scroll_offset = 0;
            }
        }
    }
}

/// Parse `git status --porcelain=v1 -z --untracked-files=all`. A path may
/// correctly appear twice when it has both index and worktree changes.
pub(crate) fn parse_porcelain_status(raw: &str) -> Vec<ChangeEntry> {
    let parts = raw.split('\0').collect::<Vec<_>>();
    let mut entries = Vec::new();
    let mut index = 0;
    while index < parts.len() {
        let record = parts[index];
        let bytes = record.as_bytes();
        if bytes.len() < 3 || bytes[2] != b' ' {
            index += 1;
            continue;
        }
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        // The status prefix is ASCII, so byte three is always a UTF-8 boundary.
        let path = PathBuf::from(&record[3..]);
        if path.as_os_str().is_empty() {
            index += 1;
            continue;
        }
        let renamed = matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C');
        let original_path = renamed
            .then(|| parts.get(index + 1).copied())
            .flatten()
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);

        if x == '?' && y == '?' {
            entries.push(ChangeEntry {
                path,
                status: '?',
                category: ChangeCategory::Untracked,
                original_path: None,
            });
        } else if !(x == '!' && y == '!') {
            if !matches!(x, ' ' | '?' | '!') {
                entries.push(ChangeEntry {
                    path: path.clone(),
                    status: x,
                    category: ChangeCategory::Staged,
                    original_path: original_path.clone(),
                });
            }
            if !matches!(y, ' ' | '?' | '!') {
                entries.push(ChangeEntry {
                    path,
                    status: y,
                    category: ChangeCategory::Unstaged,
                    original_path,
                });
            }
        }
        index += 1 + usize::from(renamed);
    }
    entries.sort_by(|left, right| {
        let order = |category| match category {
            ChangeCategory::Staged => 0,
            ChangeCategory::Unstaged => 1,
            ChangeCategory::Untracked => 2,
        };
        order(left.category)
            .cmp(&order(right.category))
            .then_with(|| left.path.cmp(&right.path))
    });
    entries
}

async fn load_changes(
    spawner: Arc<dyn ProcessSpawner>,
    workspace_root: PathBuf,
) -> Result<WorkspaceChangesSnapshot, ChangesContent> {
    let root = spawner
        .spawn(
            "git".to_string(),
            vec!["rev-parse".to_string(), "--show-toplevel".to_string()],
            Some(workspace_root.to_string_lossy().into_owned()),
        )
        .await
        .map_err(|error| ChangesContent::Error(error.to_string()))?;
    if root.exit_code != 0 {
        return Err(ChangesContent::NotRepository);
    }
    let repo_root = PathBuf::from(root.stdout.trim());
    let status = spawner
        .spawn(
            "git".to_string(),
            vec![
                "status".to_string(),
                "--porcelain=v1".to_string(),
                "-z".to_string(),
                "--untracked-files=all".to_string(),
            ],
            Some(repo_root.to_string_lossy().into_owned()),
        )
        .await
        .map_err(|error| ChangesContent::Error(error.to_string()))?;
    if status.exit_code != 0 {
        let message = status.stderr.trim();
        return Err(ChangesContent::Error(if message.is_empty() {
            format!("git status exited with {}", status.exit_code)
        } else {
            message.to_string()
        }));
    }
    Ok(WorkspaceChangesSnapshot {
        repo_root,
        entries: parse_porcelain_status(&status.stdout),
    })
}

impl Editor {
    pub(crate) fn refresh_workspace_changes_if_visible(&mut self) {
        if self.active_window().file_explorer_visible
            && self.active_window().workspace_sidebar_mode == WorkspaceSidebarMode::Changes
        {
            self.refresh_workspace_changes();
        }
    }

    pub(crate) fn show_workspace_sidebar_mode(&mut self, mode: WorkspaceSidebarMode) {
        self.active_window_mut().file_explorer_visible = true;
        self.active_window_mut().workspace_sidebar_mode = mode;
        self.take_focus_for_file_explorer();
        if mode == WorkspaceSidebarMode::Explore && self.file_explorer().is_none() {
            self.init_file_explorer();
        } else if mode == WorkspaceSidebarMode::Changes {
            self.refresh_workspace_changes();
        }
        self.relayout();
    }

    pub(crate) fn refresh_workspace_changes(&mut self) {
        let window = self.active_window_id();
        if self.active_window().workspace_changes.refresh_pending {
            self.active_window_mut().workspace_changes.refresh_again = true;
            return;
        }
        let Some(runtime) = self.active_window().resources.tokio_runtime.clone() else {
            self.active_window_mut().workspace_changes.content =
                ChangesContent::Error("async runtime unavailable".to_string());
            return;
        };
        let request_id = self
            .active_window()
            .workspace_changes
            .request_id
            .wrapping_add(1);
        {
            let state = &mut self.active_window_mut().workspace_changes;
            state.request_id = request_id;
            state.refresh_pending = true;
            state.content = ChangesContent::Loading;
        }
        let spawner = self.authority().process_spawner.clone();
        let root = self.active_window().root.clone();
        let sender = self.active_window().bridge.sender();
        runtime.spawn(async move {
            let result = load_changes(spawner, root).await;
            #[allow(clippy::let_underscore_must_use)]
            let _ = sender.send(
                crate::services::async_bridge::AsyncMessage::WorkspaceChangesLoaded {
                    window,
                    request_id,
                    result,
                },
            );
        });
    }

    pub(crate) fn install_workspace_changes(
        &mut self,
        window: WindowId,
        request_id: u64,
        result: Result<WorkspaceChangesSnapshot, ChangesContent>,
    ) {
        let Some(target) = self.windows.get_mut(&window) else {
            return;
        };
        if target.workspace_changes.request_id != request_id {
            return;
        }
        let refresh_again = std::mem::take(&mut target.workspace_changes.refresh_again);
        target.workspace_changes.install(result);
        if refresh_again && window == self.active_window_id() {
            self.refresh_workspace_changes();
        }
    }

    fn selected_change_path(&self) -> Option<PathBuf> {
        let state = &self.active_window().workspace_changes;
        Some(
            state
                .repo_root
                .as_ref()?
                .join(&state.selected_entry()?.path),
        )
    }

    pub(crate) fn workspace_changes_select_previous(&mut self) {
        self.active_window_mut().workspace_changes.select_previous();
        self.preview_selected_workspace_change();
    }

    pub(crate) fn workspace_changes_select_next(&mut self) {
        self.active_window_mut().workspace_changes.select_next();
        self.preview_selected_workspace_change();
    }

    pub(crate) fn workspace_changes_page(&mut self, direction: i8) {
        let amount = self
            .active_layout()
            .file_explorer
            .map(|layout| layout.content.height.saturating_sub(1) as usize)
            .unwrap_or(1)
            .max(1);
        let state = &mut self.active_window_mut().workspace_changes;
        if !state.entries.is_empty() {
            state.selected = if direction < 0 {
                state.selected.saturating_sub(amount)
            } else {
                (state.selected + amount).min(state.entries.len() - 1)
            };
        }
        self.preview_selected_workspace_change();
    }

    fn preview_selected_workspace_change(&mut self) {
        let Some(path) = self.selected_change_path() else {
            return;
        };
        if let Err(error) = self.open_file_preview(&path) {
            self.set_status_message(
                rust_i18n::t!("file.error_opening", error = error.to_string()).to_string(),
            );
        }
        self.take_focus_for_file_explorer();
    }

    pub(crate) fn open_selected_workspace_change(&mut self) -> anyhow::Result<()> {
        let Some(path) = self.selected_change_path() else {
            return Ok(());
        };
        self.open_file(&path)?;
        self.active_window_mut().focus_editor();
        Ok(())
    }

    pub(crate) fn select_workspace_change_at_display_row(&mut self, row: usize, preview: bool) {
        let entry = self
            .active_window()
            .workspace_changes
            .entry_at_display_row(row);
        if let Some(entry) = entry {
            self.active_window_mut().workspace_changes.selected = entry;
            if preview {
                self.preview_selected_workspace_change();
            }
        }
    }

    pub(crate) fn toggle_selected_workspace_change_stage(&mut self) {
        let (repo_root, entry) = {
            let state = &self.active_window().workspace_changes;
            let Some(root) = state.repo_root.clone() else {
                return;
            };
            let Some(entry) = state.selected_entry().cloned() else {
                return;
            };
            (root, entry)
        };
        if self.active_window().workspace_changes.mutation_pending {
            return;
        }
        let Some(runtime) = self.active_window().resources.tokio_runtime.clone() else {
            return;
        };
        self.active_window_mut().workspace_changes.mutation_pending = true;
        let window = self.active_window_id();
        let spawner = self.authority().process_spawner.clone();
        let sender = self.active_window().bridge.sender();
        let path = entry.path.to_string_lossy().into_owned();
        let (verb, args) = match entry.category {
            ChangeCategory::Staged => (
                "unstage",
                vec![
                    "reset".to_string(),
                    "-q".to_string(),
                    "HEAD".to_string(),
                    "--".to_string(),
                    path,
                ],
            ),
            ChangeCategory::Unstaged | ChangeCategory::Untracked => {
                ("stage", vec!["add".to_string(), "--".to_string(), path])
            }
        };
        runtime.spawn(async move {
            let result = spawner
                .spawn(
                    "git".to_string(),
                    args,
                    Some(repo_root.to_string_lossy().into_owned()),
                )
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| {
                    if result.exit_code == 0 {
                        Ok(verb.to_string())
                    } else {
                        Err(if result.stderr.trim().is_empty() {
                            format!("git exited with {}", result.exit_code)
                        } else {
                            result.stderr.trim().to_string()
                        })
                    }
                });
            #[allow(clippy::let_underscore_must_use)]
            let _ = sender.send(
                crate::services::async_bridge::AsyncMessage::WorkspaceChangeMutationFinished {
                    window,
                    result,
                },
            );
        });
    }

    pub(crate) fn finish_workspace_change_mutation(
        &mut self,
        window: WindowId,
        result: Result<String, String>,
    ) {
        let Some(target) = self.windows.get_mut(&window) else {
            return;
        };
        target.workspace_changes.mutation_pending = false;
        if window != self.active_window_id() {
            return;
        }
        match result {
            Ok(verb) => {
                self.set_status_message(format!("Change {verb}d"));
                self.refresh_workspace_changes();
            }
            Err(error) => self.set_status_message(format!("Could not update index: {error}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_parser_preserves_groups_dual_state_rename_and_unicode() {
        let entries = parse_porcelain_status(
            "M  staged.rs\0 M both.rs\0MM dual.rs\0R  renamed.rs\0old.rs\0?? 新規.rs\0!! ignored\0",
        );
        assert_eq!(entries.len(), 6);
        assert_eq!(entries[0].category, ChangeCategory::Staged);
        assert_eq!(entries[0].path, PathBuf::from("dual.rs"));
        assert_eq!(entries[1].path, PathBuf::from("renamed.rs"));
        assert_eq!(entries[1].original_path, Some(PathBuf::from("old.rs")));
        assert_eq!(entries[2].path, PathBuf::from("staged.rs"));
        assert_eq!(entries[3].category, ChangeCategory::Unstaged);
        assert_eq!(entries[3].path, PathBuf::from("both.rs"));
        assert_eq!(entries[4].path, PathBuf::from("dual.rs"));
        assert_eq!(entries[5].category, ChangeCategory::Untracked);
        assert_eq!(entries[5].path, PathBuf::from("新規.rs"));
    }

    #[test]
    fn display_rows_skip_empty_groups_and_never_select_headings() {
        let state = WorkspaceChangesState {
            entries: vec![
                ChangeEntry {
                    path: "a.rs".into(),
                    status: 'M',
                    category: ChangeCategory::Staged,
                    original_path: None,
                },
                ChangeEntry {
                    path: "b.rs".into(),
                    status: '?',
                    category: ChangeCategory::Untracked,
                    original_path: None,
                },
            ],
            ..WorkspaceChangesState::default()
        };
        assert_eq!(state.visible_row_count(), 4);
        assert_eq!(state.display_row_for_entry(0), Some(1));
        assert_eq!(state.display_row_for_entry(1), Some(3));
        assert_eq!(state.entry_at_display_row(0), None);
        assert_eq!(state.entry_at_display_row(1), Some(0));
        assert_eq!(state.entry_at_display_row(2), None);
        assert_eq!(state.entry_at_display_row(3), Some(1));
    }

    #[test]
    fn install_follows_a_path_when_index_mutation_moves_it_between_groups() {
        let mut state = WorkspaceChangesState {
            entries: vec![ChangeEntry {
                path: "new.rs".into(),
                status: '?',
                category: ChangeCategory::Untracked,
                original_path: None,
            }],
            ..WorkspaceChangesState::default()
        };
        state.install(Ok(WorkspaceChangesSnapshot {
            repo_root: "/repo".into(),
            entries: vec![ChangeEntry {
                path: "new.rs".into(),
                status: 'A',
                category: ChangeCategory::Staged,
                original_path: None,
            }],
        }));

        let selected = state.selected_entry().unwrap();
        assert_eq!(selected.path, PathBuf::from("new.rs"));
        assert_eq!(selected.category, ChangeCategory::Staged);
    }
}

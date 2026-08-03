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
    Find,
    Changes,
}

impl WorkspaceSidebarMode {
    pub const ALL: [Self; 3] = [Self::Explore, Self::Find, Self::Changes];

    pub fn label(self) -> std::borrow::Cow<'static, str> {
        match self {
            Self::Explore => rust_i18n::t!("workspace_sidebar.explore"),
            Self::Find => rust_i18n::t!("workspace_sidebar.find"),
            Self::Changes => rust_i18n::t!("workspace_sidebar.changes"),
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

    pub fn label(self) -> std::borrow::Cow<'static, str> {
        match self {
            Self::Staged => rust_i18n::t!("workspace_changes.staged"),
            Self::Unstaged => rust_i18n::t!("workspace_changes.unstaged"),
            Self::Untracked => rust_i18n::t!("workspace_changes.untracked"),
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
    fn begin_refresh(&mut self) -> Option<u64> {
        if self.refresh_pending {
            self.refresh_again = true;
            return None;
        }
        self.request_id = self.request_id.wrapping_add(1);
        self.refresh_pending = true;
        self.content = ChangesContent::Loading;
        Some(self.request_id)
    }

    fn finish_refresh(
        &mut self,
        request_id: u64,
        result: Result<WorkspaceChangesSnapshot, ChangesContent>,
    ) -> Option<bool> {
        if self.request_id != request_id {
            return None;
        }
        let refresh_again = std::mem::take(&mut self.refresh_again);
        self.install(result);
        Some(refresh_again)
    }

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

    pub fn scroll_by(&mut self, delta: i32, height: usize) {
        let max_offset = self.visible_row_count().saturating_sub(height);
        self.scroll_offset = if delta < 0 {
            self.scroll_offset
                .saturating_sub(delta.unsigned_abs() as usize)
        } else {
            self.scroll_offset
                .saturating_add(delta as usize)
                .min(max_offset)
        };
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
        let message = root.stderr.trim();
        let diagnostic = message.to_ascii_lowercase();
        if diagnostic.contains("not a git repository") || diagnostic.contains("not a git work tree")
        {
            return Err(ChangesContent::NotRepository);
        }
        return Err(ChangesContent::Error(if message.is_empty() {
            format!("git rev-parse exited with {}", root.exit_code)
        } else {
            message.to_string()
        }));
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
        let previous = self.active_window().workspace_sidebar_mode;
        if previous == WorkspaceSidebarMode::Find && mode != WorkspaceSidebarMode::Find {
            self.cancel_workspace_find();
        }
        self.active_window_mut().file_explorer_visible = true;
        self.active_window_mut().workspace_sidebar_mode = mode;
        self.take_focus_for_file_explorer();
        if mode == WorkspaceSidebarMode::Explore && self.file_explorer().is_none() {
            self.init_file_explorer();
        } else if mode == WorkspaceSidebarMode::Find {
            if !self.active_window().workspace_find.query.is_empty()
                && matches!(
                    self.active_window().workspace_find.content,
                    crate::app::workspace_find::WorkspaceFindContent::Searching
                )
            {
                self.refresh_workspace_find();
            }
        } else if mode == WorkspaceSidebarMode::Changes {
            self.refresh_workspace_changes();
        }
        self.relayout_active_window();
    }

    pub(crate) fn refresh_workspace_changes(&mut self) {
        let window = self.active_window_id();
        let Some(runtime) = self.active_window().resources.tokio_runtime.clone() else {
            self.active_window_mut().workspace_changes.content =
                ChangesContent::Error("async runtime unavailable".to_string());
            return;
        };
        let Some(request_id) = self.active_window_mut().workspace_changes.begin_refresh() else {
            return;
        };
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
        let Some(refresh_again) = target.workspace_changes.finish_refresh(request_id, result)
        else {
            return;
        };
        if refresh_again && window == self.active_window_id() {
            self.refresh_workspace_changes();
        }
    }

    pub(crate) fn workspace_changes_select_previous(&mut self) {
        self.active_window_mut().workspace_changes.select_previous();
        self.ensure_workspace_change_selection_visible();
    }

    pub(crate) fn workspace_changes_select_next(&mut self) {
        self.active_window_mut().workspace_changes.select_next();
        self.ensure_workspace_change_selection_visible();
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
        self.ensure_workspace_change_selection_visible();
    }

    fn ensure_workspace_change_selection_visible(&mut self) {
        let height = self
            .active_layout()
            .file_explorer
            .map(|layout| layout.content.height as usize)
            .unwrap_or(1);
        self.active_window_mut()
            .workspace_changes
            .ensure_selected_visible(height);
    }

    pub(crate) fn open_selected_workspace_change(&mut self) -> anyhow::Result<()> {
        let Some(entry) = self
            .active_window()
            .workspace_changes
            .selected_entry()
            .cloned()
        else {
            return Ok(());
        };
        // The sidebar is an entry point into Fresh's existing review
        // journey, not a second source-control viewer. Seed a transient,
        // per-window target for audit_mode, refresh the plugin snapshot, then
        // launch the ordinary Review Diff action. Closing the review group
        // consequently returns to the MRU editor leaf that was active before
        // the sidebar took keyboard focus.
        let target = serde_json::json!({
            "path": entry.path.to_string_lossy(),
            "category": match entry.category {
                ChangeCategory::Staged => "staged",
                ChangeCategory::Unstaged => "unstaged",
                ChangeCategory::Untracked => "untracked",
            },
        });
        self.active_window_mut()
            .plugin_state
            .entry("audit_mode".to_string())
            .or_default()
            .insert("workspace_changes_target".to_string(), target);
        self.active_window_mut().focus_editor();
        self.update_plugin_state_snapshot();
        self.handle_action(crate::input::keybindings::Action::PluginAction(
            "start_review_diff".to_string(),
        ))
    }

    pub(crate) fn select_workspace_change_at_display_row(&mut self, row: usize) {
        let entry = self
            .active_window()
            .workspace_changes
            .entry_at_display_row(row);
        if let Some(entry) = entry {
            self.active_window_mut().workspace_changes.selected = entry;
        }
    }

    pub(crate) fn scroll_workspace_changes(&mut self, delta: i32, height: usize) {
        self.active_window_mut()
            .workspace_changes
            .scroll_by(delta, height);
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
        let (verb, args) = mutation_command(&entry);
        runtime.spawn(async move {
            let result = execute_mutation(spawner, repo_root, args, verb).await;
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
                let message = if verb == "stage" {
                    rust_i18n::t!("workspace_changes.staged_success")
                } else {
                    rust_i18n::t!("workspace_changes.unstaged_success")
                };
                self.set_status_message(message.to_string());
                self.refresh_workspace_changes();
            }
            Err(error) => self.set_status_message(
                rust_i18n::t!("workspace_changes.mutation_failed", error = error).to_string(),
            ),
        }
    }
}

async fn execute_mutation(
    spawner: Arc<dyn ProcessSpawner>,
    repo_root: PathBuf,
    args: Vec<String>,
    verb: &'static str,
) -> Result<String, String> {
    spawner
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
        })
}

fn mutation_command(entry: &ChangeEntry) -> (&'static str, Vec<String>) {
    let mut paths = vec![entry.path.to_string_lossy().into_owned()];
    if let Some(original) = &entry.original_path {
        let original = original.to_string_lossy().into_owned();
        if !paths.contains(&original) {
            paths.push(original);
        }
    }

    let mut args = vec!["--literal-pathspecs".to_string()];
    match entry.category {
        // An unborn branch has no HEAD for `reset HEAD`. A staged addition
        // can be safely removed from the index while preserving its worktree
        // bytes. `-f` also covers the legitimate staged+modified dual state.
        ChangeCategory::Staged if entry.status == 'A' => {
            args.extend(["rm".to_string(), "--cached".to_string(), "-f".to_string()]);
            args.push("--".to_string());
            args.push(paths.remove(0));
        }
        ChangeCategory::Staged => {
            args.extend([
                "reset".to_string(),
                "-q".to_string(),
                "HEAD".to_string(),
                "--".to_string(),
            ]);
            args.extend(paths);
        }
        ChangeCategory::Unstaged | ChangeCategory::Untracked => {
            args.extend(["add".to_string(), "--".to_string()]);
            args.extend(paths);
        }
    }
    let verb = if entry.category == ChangeCategory::Staged {
        "unstage"
    } else {
        "stage"
    };
    (verb, args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::remote::{SpawnError, SpawnResult};
    use std::collections::VecDeque;
    use std::sync::Mutex;

    fn real_git(repo: &std::path::Path, args: &[&str]) -> String {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .expect("git must be installed for workspace Changes regression tests");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn run_mutation(repo: &std::path::Path, entry: &ChangeEntry) {
        let (_, args) = mutation_command(entry);
        let output = std::process::Command::new("git")
            .args(&args)
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn real_status(repo: &std::path::Path) -> Vec<ChangeEntry> {
        let output = std::process::Command::new("git")
            .args(["status", "--porcelain=v1", "-z", "--untracked-files=all"])
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(output.status.success());
        parse_porcelain_status(&String::from_utf8_lossy(&output.stdout))
    }

    #[derive(Default)]
    struct FakeSpawner {
        results: Mutex<VecDeque<Result<SpawnResult, SpawnError>>>,
        calls: Mutex<Vec<(String, Vec<String>, Option<String>)>>,
    }

    impl FakeSpawner {
        fn with(results: impl IntoIterator<Item = Result<SpawnResult, SpawnError>>) -> Self {
            Self {
                results: Mutex::new(results.into_iter().collect()),
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    #[async_trait::async_trait]
    impl ProcessSpawner for FakeSpawner {
        async fn spawn(
            &self,
            command: String,
            args: Vec<String>,
            cwd: Option<String>,
        ) -> Result<SpawnResult, SpawnError> {
            self.calls.lock().unwrap().push((command, args, cwd));
            self.results
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected fake process spawn")
        }
    }

    fn spawned(stdout: &str, stderr: &str, exit_code: i32) -> Result<SpawnResult, SpawnError> {
        Ok(SpawnResult {
            stdout: stdout.to_string(),
            stderr: stderr.to_string(),
            exit_code,
        })
    }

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

    #[test]
    fn mutation_commands_are_literal_and_include_both_rename_identities() {
        let renamed = ChangeEntry {
            path: ":(glob)new[1].rs".into(),
            status: 'R',
            category: ChangeCategory::Staged,
            original_path: Some("old*.rs".into()),
        };
        assert_eq!(
            mutation_command(&renamed).1,
            [
                "--literal-pathspecs",
                "reset",
                "-q",
                "HEAD",
                "--",
                ":(glob)new[1].rs",
                "old*.rs",
            ]
        );

        let unborn_add = ChangeEntry {
            path: "[draft].rs".into(),
            status: 'A',
            category: ChangeCategory::Staged,
            original_path: None,
        };
        assert_eq!(
            mutation_command(&unborn_add).1,
            [
                "--literal-pathspecs",
                "rm",
                "--cached",
                "-f",
                "--",
                "[draft].rs",
            ]
        );
    }

    #[test]
    fn wheel_scroll_is_clamped_without_changing_selection() {
        let mut state = WorkspaceChangesState {
            entries: (0..8)
                .map(|n| ChangeEntry {
                    path: format!("{n}.rs").into(),
                    status: 'M',
                    category: ChangeCategory::Unstaged,
                    original_path: None,
                })
                .collect(),
            selected: 2,
            ..WorkspaceChangesState::default()
        };
        state.scroll_by(3, 4);
        assert_eq!(state.scroll_offset, 3);
        assert_eq!(state.selected, 2);
        state.scroll_by(99, 4);
        assert_eq!(state.scroll_offset, 5);
        state.scroll_by(-99, 4);
        assert_eq!(state.scroll_offset, 0);
    }

    #[test]
    fn refresh_requests_coalesce_and_stale_results_cannot_overwrite_state() {
        let mut state = WorkspaceChangesState::default();
        assert_eq!(state.begin_refresh(), Some(1));
        assert_eq!(state.begin_refresh(), None);
        assert!(state.refresh_again);
        assert_eq!(
            state.finish_refresh(999, Err(ChangesContent::Error("stale".into()))),
            None
        );
        assert!(matches!(state.content, ChangesContent::Loading));

        let rerun = state
            .finish_refresh(
                1,
                Ok(WorkspaceChangesSnapshot {
                    repo_root: "/repo".into(),
                    entries: vec![],
                }),
            )
            .unwrap();
        assert!(rerun);
        assert!(matches!(state.content, ChangesContent::Clean));
        assert_eq!(state.begin_refresh(), Some(2));
    }

    #[tokio::test]
    async fn loader_uses_authority_spawner_and_resolved_repo_cwd() {
        let fake = Arc::new(FakeSpawner::with([
            spawned("/remote/repo\n", "", 0),
            spawned(" M src/lib.rs\0", "", 0),
        ]));
        let snapshot = load_changes(fake.clone(), "/remote/repo/subdir".into())
            .await
            .unwrap();
        assert_eq!(snapshot.repo_root, PathBuf::from("/remote/repo"));
        assert_eq!(snapshot.entries[0].path, PathBuf::from("src/lib.rs"));
        let calls = fake.calls.lock().unwrap();
        assert_eq!(calls[0].2.as_deref(), Some("/remote/repo/subdir"));
        assert_eq!(calls[1].2.as_deref(), Some("/remote/repo"));
    }

    #[tokio::test]
    async fn only_actual_outside_repo_diagnostic_maps_to_not_repository() {
        let outside = Arc::new(FakeSpawner::with([spawned(
            "",
            "fatal: not a git repository (or any parent up to mount point)",
            128,
        )]));
        assert_eq!(
            load_changes(outside, "/tmp/outside".into()).await,
            Err(ChangesContent::NotRepository)
        );

        for diagnostic in [
            "fatal: detected dubious ownership in repository at '/repo'",
            "fatal: .git/index: index file smaller than expected",
            "error: insufficient permission for adding an object",
        ] {
            let fake = Arc::new(FakeSpawner::with([spawned("", diagnostic, 128)]));
            assert_eq!(
                load_changes(fake, "/repo".into()).await,
                Err(ChangesContent::Error(diagnostic.to_string()))
            );
        }
    }

    #[tokio::test]
    async fn spawn_failures_remain_actionable_errors() {
        let fake = Arc::new(FakeSpawner::with([Err(SpawnError::Process(
            "git missing on authority".to_string(),
        ))]));
        let error = load_changes(fake, "/remote/repo".into()).await;
        assert!(
            matches!(error, Err(ChangesContent::Error(message)) if message.contains("git missing on authority"))
        );
    }

    #[tokio::test]
    async fn mutation_failure_uses_authority_spawner_and_preserves_diagnostic() {
        let fake = Arc::new(FakeSpawner::with([spawned(
            "",
            "fatal: index.lock: permission denied",
            128,
        )]));
        let entry = ChangeEntry {
            path: ":(glob)locked[1].rs".into(),
            status: '?',
            category: ChangeCategory::Untracked,
            original_path: None,
        };
        let (verb, args) = mutation_command(&entry);
        let result = execute_mutation(fake.clone(), "/remote/repo".into(), args, verb).await;
        assert_eq!(
            result,
            Err("fatal: index.lock: permission denied".to_string())
        );
        let calls = fake.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, "git");
        assert_eq!(calls[0].1[0], "--literal-pathspecs");
        assert_eq!(calls[0].2.as_deref(), Some("/remote/repo"));
    }

    #[test]
    fn real_git_mutations_preserve_literal_magic_deletion_and_dual_state() {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path();
        real_git(repo, &["init", "-q"]);
        real_git(repo, &["config", "user.email", "fresh@example.test"]);
        real_git(repo, &["config", "user.name", "Fresh Test"]);
        std::fs::write(repo.join("dual.txt"), "base\n").unwrap();
        std::fs::write(repo.join("deleted.txt"), "remove me\n").unwrap();
        real_git(repo, &["add", "--", "dual.txt", "deleted.txt"]);
        real_git(repo, &["commit", "-qm", "base"]);

        let magic = ":(glob)magic[1].txt";
        std::fs::write(repo.join(magic), "literal\n").unwrap();
        run_mutation(
            repo,
            &ChangeEntry {
                path: magic.into(),
                status: '?',
                category: ChangeCategory::Untracked,
                original_path: None,
            },
        );
        assert!(real_status(repo).iter().any(|entry| {
            entry.path == PathBuf::from(magic) && entry.category == ChangeCategory::Staged
        }));

        std::fs::remove_file(repo.join("deleted.txt")).unwrap();
        let deletion = real_status(repo)
            .into_iter()
            .find(|entry| entry.path == PathBuf::from("deleted.txt"))
            .unwrap();
        assert_eq!(deletion.status, 'D');
        run_mutation(repo, &deletion);
        assert!(real_status(repo).iter().any(|entry| {
            entry.path == PathBuf::from("deleted.txt")
                && entry.category == ChangeCategory::Staged
                && entry.status == 'D'
        }));

        std::fs::write(repo.join("dual.txt"), "index\n").unwrap();
        real_git(repo, &["add", "--", "dual.txt"]);
        std::fs::write(repo.join("dual.txt"), "worktree\n").unwrap();
        let dual = real_status(repo);
        assert_eq!(
            dual.iter()
                .filter(|entry| entry.path == PathBuf::from("dual.txt"))
                .count(),
            2
        );
        let worktree = dual
            .iter()
            .find(|entry| {
                entry.path == PathBuf::from("dual.txt")
                    && entry.category == ChangeCategory::Unstaged
            })
            .unwrap();
        run_mutation(repo, worktree);
        let staged = real_status(repo)
            .into_iter()
            .find(|entry| entry.path == PathBuf::from("dual.txt"))
            .unwrap();
        assert_eq!(staged.category, ChangeCategory::Staged);
        run_mutation(repo, &staged);
        let unstaged = real_status(repo)
            .into_iter()
            .find(|entry| entry.path == PathBuf::from("dual.txt"))
            .unwrap();
        assert_eq!(unstaged.category, ChangeCategory::Unstaged);
    }

    #[test]
    fn real_git_rename_and_copy_mutations_account_for_both_identities() {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path();
        real_git(repo, &["init", "-q"]);
        real_git(repo, &["config", "user.email", "fresh@example.test"]);
        real_git(repo, &["config", "user.name", "Fresh Test"]);
        std::fs::write(repo.join("old*.txt"), "same\n").unwrap();
        real_git(repo, &["add", "--", "old*.txt"]);
        real_git(repo, &["commit", "-qm", "base"]);

        real_git(repo, &["mv", "--", "old*.txt", ":(glob)new[1].txt"]);
        let rename = real_status(repo)
            .into_iter()
            .find(|entry| entry.status == 'R')
            .expect("Git should report the staged rename");
        assert_eq!(rename.original_path, Some(PathBuf::from("old*.txt")));
        run_mutation(repo, &rename);
        let after = real_status(repo);
        assert!(after
            .iter()
            .any(|entry| entry.path == PathBuf::from("old*.txt")));
        assert!(after
            .iter()
            .any(|entry| entry.path == PathBuf::from(":(glob)new[1].txt")));

        real_git(
            repo,
            &[
                "--literal-pathspecs",
                "add",
                "--",
                "old*.txt",
                ":(glob)new[1].txt",
            ],
        );
        run_mutation(
            repo,
            &ChangeEntry {
                path: ":(glob)new[1].txt".into(),
                status: 'C',
                category: ChangeCategory::Staged,
                original_path: Some("old*.txt".into()),
            },
        );
        let after_copy = real_status(repo);
        assert!(after_copy.iter().any(|entry| {
            entry.path == PathBuf::from(":(glob)new[1].txt")
                && entry.category == ChangeCategory::Untracked
        }));
    }

    #[test]
    fn real_git_unborn_branch_can_stage_and_unstage() {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path();
        real_git(repo, &["init", "-q"]);
        std::fs::write(repo.join("[draft].rs"), "new\n").unwrap();
        let untracked = real_status(repo).remove(0);
        run_mutation(repo, &untracked);
        let staged = real_status(repo).remove(0);
        assert_eq!(staged.category, ChangeCategory::Staged);
        run_mutation(repo, &staged);
        let restored = real_status(repo).remove(0);
        assert_eq!(restored.category, ChangeCategory::Untracked);
        assert!(repo.join("[draft].rs").exists());
    }
}

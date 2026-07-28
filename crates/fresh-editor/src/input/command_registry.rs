//! Dynamic command registry for plugins and extensions
//!
//! This module allows plugins to register custom commands dynamically
//! while maintaining the built-in command set.

use crate::input::commands::{get_all_commands, Command, CommandSource, Suggestion};
use crate::input::fuzzy::FuzzyMatcher;
use crate::input::keybindings::Action;
use crate::input::keybindings::KeyContext;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

/// Immutable command search metadata prepared when the registry or locale changes.
///
/// Command palette filtering happens on every input event. Keeping the
/// localized search targets beside the command means that hot path neither
/// clones the complete registry nor re-enters plugin localization. Locale
/// Runtime locale/plugin-string changes advance the central i18n generation;
/// the next registry read rebuilds these entries once. Plugin registration or
/// hot reload still replaces only the affected entry.
#[derive(Debug, Clone)]
struct PreparedCommand {
    command: Command,
    localized_name: String,
    localized_description: String,
}

/// Keybinding labels prepared once when a command-palette session opens.
/// Stable command identity prevents a stale snapshot from mislabeling a
/// concurrently mutated registry. The revision still prompts eager refresh;
/// a fresh empty-query open makes keybinding configuration reloads visible.
pub(crate) struct CommandKeybindingSnapshot {
    revision: u64,
    context: KeyContext,
    labels: HashMap<String, Vec<PreparedKeybindingLabel>>,
}

struct PreparedKeybindingLabel {
    source: CommandSource,
    action: Action,
    label: Option<String>,
}

impl PreparedCommand {
    fn new(command: Command) -> Self {
        #[cfg(test)]
        filter_work::record_metadata_preparation();
        let localized_name = command.get_localized_name();
        let localized_description = command.get_localized_description();
        Self {
            command,
            localized_name,
            localized_description,
        }
    }
}

#[cfg(test)]
mod filter_work {
    use std::cell::RefCell;

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(super) struct Snapshot {
        pub metadata_preparations: usize,
        pub keybinding_snapshot_builds: usize,
        pub matcher_builds: usize,
        pub target_matches: usize,
    }

    thread_local! {
        static WORK: RefCell<Snapshot> = RefCell::new(Snapshot::default());
    }

    pub(super) fn reset() {
        WORK.with(|work| *work.borrow_mut() = Snapshot::default());
    }

    pub(super) fn snapshot() -> Snapshot {
        WORK.with(|work| *work.borrow())
    }

    pub(super) fn record_metadata_preparation() {
        WORK.with(|work| work.borrow_mut().metadata_preparations += 1);
    }

    pub(super) fn record_matcher_build() {
        WORK.with(|work| work.borrow_mut().matcher_builds += 1);
    }

    pub(super) fn record_keybinding_snapshot_build() {
        WORK.with(|work| work.borrow_mut().keybinding_snapshot_builds += 1);
    }

    pub(super) fn record_target_match() {
        WORK.with(|work| work.borrow_mut().target_matches += 1);
    }
}

/// Registry for managing editor commands
///
/// Supports both built-in commands and dynamically registered plugin commands.
/// Thread-safe for use across multiple threads (e.g., from async tasks).
pub struct CommandRegistry {
    /// Built-in commands (loaded once at startup)
    builtin_commands: RwLock<Vec<PreparedCommand>>,

    /// Plugin-registered commands (dynamically added/removed)
    plugin_commands: Arc<RwLock<Vec<PreparedCommand>>>,

    /// Command usage history (most recent first)
    /// Used to sort command palette suggestions by recency
    command_history: Vec<String>,

    /// Constant-time mirror of `command_history`, rebuilt only after a command
    /// executes. The list remains the ordering source and persistence shape.
    command_history_positions: HashMap<String, usize>,

    /// Changes whenever command identity/order or localized metadata changes.
    revision: AtomicU64,

    /// Central i18n generation represented by the prepared metadata.
    locale_generation: AtomicU64,
}

impl CommandRegistry {
    /// Maximum number of commands to keep in history
    const MAX_HISTORY_SIZE: usize = 50;

    /// Create a new command registry with built-in commands
    pub fn new() -> Self {
        Self {
            builtin_commands: RwLock::new(
                get_all_commands()
                    .into_iter()
                    .map(PreparedCommand::new)
                    .collect(),
            ),
            plugin_commands: Arc::new(RwLock::new(Vec::new())),
            command_history: Vec::new(),
            command_history_positions: HashMap::new(),
            revision: AtomicU64::new(0),
            locale_generation: AtomicU64::new(crate::i18n::locale_generation()),
        }
    }

    /// Refresh built-in commands (e.g. after locale change)
    pub fn refresh_builtin_commands(&mut self) {
        *self.builtin_commands.write().unwrap() = get_all_commands()
            .into_iter()
            .map(PreparedCommand::new)
            .collect();
        // Plugin strings are locale-dependent too. Refresh their prepared
        // labels without disturbing registration order or ownership.
        let mut plugins = self.plugin_commands.write().unwrap();
        for prepared in plugins.iter_mut() {
            let command = prepared.command.clone();
            *prepared = PreparedCommand::new(command);
        }
        self.locale_generation
            .store(crate::i18n::locale_generation(), Ordering::Release);
        self.revision.fetch_add(1, Ordering::Relaxed);
    }

    /// Refresh locale-dependent metadata lazily after any public runtime i18n
    /// mutation. The generation is checked again while both command stores are
    /// exclusively held so a concurrent locale/string change cannot publish a
    /// stale cache as current.
    fn ensure_localizations_current(&self) {
        loop {
            let wanted = crate::i18n::locale_generation();
            if self.locale_generation.load(Ordering::Acquire) == wanted {
                return;
            }

            let mut builtins = self.builtin_commands.write().unwrap();
            let mut plugins = self.plugin_commands.write().unwrap();
            let rebuilding = crate::i18n::locale_generation();
            *builtins = get_all_commands()
                .into_iter()
                .map(PreparedCommand::new)
                .collect();
            for prepared in plugins.iter_mut() {
                let command = prepared.command.clone();
                *prepared = PreparedCommand::new(command);
            }
            if crate::i18n::locale_generation() == rebuilding {
                self.locale_generation.store(rebuilding, Ordering::Release);
                self.revision.fetch_add(1, Ordering::Release);
                return;
            }
        }
    }

    /// `true` iff `action` matches a registered command that was
    /// declared with `terminalBypass: true` (plugins) or already
    /// bypasses via the built-in `is_terminal_ui_action` allowlist.
    ///
    /// Built-in actions (CommandPalette, QuickOpen, …) are intentionally
    /// not flagged here — they bypass through
    /// [`KeybindingResolver::is_terminal_ui_action`] which the
    /// terminal input handler checks separately. This method is the
    /// plugin-driven extension: any plugin command can opt in to the
    /// same bypass-while-terminal-is-focused behaviour via the
    /// `registerCommand({ terminalBypass: true })` option.
    pub fn is_terminal_bypass_action(&self, action: &crate::input::keybindings::Action) -> bool {
        use crate::input::keybindings::Action;
        let Action::PluginAction(target) = action else {
            return false;
        };
        let plugins = self.plugin_commands.read().unwrap();
        plugins.iter().any(|prepared| {
            let cmd = &prepared.command;
            cmd.terminal_bypass
                && matches!(&cmd.action, Action::PluginAction(name) if name == target)
        })
    }

    /// Record that a command was used (for history/sorting)
    ///
    /// This moves the command to the front of the history list.
    /// Recently used commands appear first in suggestions.
    pub fn record_usage(&mut self, command_name: &str) {
        // Remove existing entry if present
        self.command_history.retain(|name| name != command_name);

        // Add to front (most recent)
        self.command_history.insert(0, command_name.to_string());

        // Trim to max size
        if self.command_history.len() > Self::MAX_HISTORY_SIZE {
            self.command_history.truncate(Self::MAX_HISTORY_SIZE);
        }
        self.command_history_positions.clear();
        self.command_history_positions.extend(
            self.command_history
                .iter()
                .enumerate()
                .map(|(position, name)| (name.clone(), position)),
        );
    }

    /// Get the position of a command in history (0 = most recent)
    /// Returns None if command is not in history
    fn history_position(&self, command_name: &str) -> Option<usize> {
        self.command_history_positions.get(command_name).copied()
    }

    /// Register a new command (typically from a plugin)
    ///
    /// If a command with the same name already exists, it will be replaced.
    /// This allows plugins to override built-in commands.
    /// Note: For plugin commands, prefer `try_register` which enforces
    /// first-writer-wins semantics. This method is kept for internal use
    /// and hot-reload scenarios.
    pub fn register(&self, command: Command) {
        tracing::debug!(
            "CommandRegistry::register: name='{}', action={:?}",
            command.name,
            command.action
        );
        let mut commands = self.plugin_commands.write().unwrap();

        // Remove existing command with same name
        commands.retain(|prepared| prepared.command.name != command.name);

        // Add new command
        commands.push(PreparedCommand::new(command));
        self.revision.fetch_add(1, Ordering::Relaxed);
        tracing::debug!(
            "CommandRegistry::register: plugin_commands now has {} items",
            commands.len()
        );
    }

    /// Try to register a command, failing if a command with the same name
    /// is already registered by a different plugin (first-writer-wins).
    ///
    /// Returns `Ok(())` on success, or `Err` with the name of the existing
    /// plugin that owns the command.
    pub fn try_register(&self, command: Command) -> Result<(), (String, CommandSource)> {
        let mut commands = self.plugin_commands.write().unwrap();

        if let Some(existing) = commands
            .iter()
            .find(|prepared| prepared.command.name == command.name)
            .map(|prepared| &prepared.command)
        {
            // Allow same plugin to re-register (hot-reload)
            if existing.source == command.source {
                commands.retain(|prepared| prepared.command.name != command.name);
                commands.push(PreparedCommand::new(command));
                self.revision.fetch_add(1, Ordering::Relaxed);
                return Ok(());
            }
            return Err((existing.name.clone(), existing.source.clone()));
        }

        commands.push(PreparedCommand::new(command));
        self.revision.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Unregister a command by name
    pub fn unregister(&self, name: &str) {
        let mut commands = self.plugin_commands.write().unwrap();
        let old_len = commands.len();
        commands.retain(|prepared| prepared.command.name != name);
        if commands.len() != old_len {
            self.revision.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Unregister all commands whose name starts with a prefix
    pub fn unregister_by_prefix(&self, prefix: &str) {
        let mut commands = self.plugin_commands.write().unwrap();
        let old_len = commands.len();
        commands.retain(|prepared| !prepared.command.name.starts_with(prefix));
        if commands.len() != old_len {
            self.revision.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Unregister all commands registered by a specific plugin
    pub fn unregister_by_plugin(&self, plugin_name: &str) {
        let mut commands = self.plugin_commands.write().unwrap();
        let before = commands.len();
        commands.retain(|prepared| {
            if let super::commands::CommandSource::Plugin(ref name) = prepared.command.source {
                name != plugin_name
            } else {
                true
            }
        });
        let removed = before - commands.len();
        if removed > 0 {
            self.revision.fetch_add(1, Ordering::Relaxed);
            tracing::debug!(
                "Unregistered {} commands from plugin '{}'",
                removed,
                plugin_name
            );
        }
    }

    /// Get all commands (built-in + plugin)
    pub fn get_all(&self) -> Vec<Command> {
        self.ensure_localizations_current();
        let builtin_commands = self.builtin_commands.read().unwrap();
        let mut all_commands: Vec<_> = builtin_commands
            .iter()
            .map(|prepared| prepared.command.clone())
            .collect();

        let plugin_commands = self.plugin_commands.read().unwrap();
        let plugin_count = plugin_commands.len();

        // Debug: check if vi_mode_toggle is in plugin commands
        let target_action =
            crate::input::keybindings::Action::PluginAction("vi_mode_toggle".to_string());
        let has_target = plugin_commands
            .iter()
            .any(|prepared| prepared.command.action == target_action);
        if has_target {
            tracing::debug!("get_all: vi_mode_toggle found via comparison!");
        } else if plugin_count > 0 {
            tracing::debug!(
                "get_all: {} plugin commands but vi_mode_toggle NOT found",
                plugin_count
            );
        }

        all_commands.extend(
            plugin_commands
                .iter()
                .map(|prepared| prepared.command.clone()),
        );

        tracing::trace!(
            "CommandRegistry::get_all: {} builtin + {} plugin = {} total",
            builtin_commands.len(),
            plugin_count,
            all_commands.len()
        );
        all_commands
    }

    /// Filter commands by fuzzy matching query with context awareness
    ///
    /// When query is empty, commands are sorted by recency (most recently used first).
    /// When query is not empty, commands are sorted by match quality (fzf-style scoring)
    /// with recency as tiebreaker for equal scores.
    /// Disabled commands always appear after enabled ones.
    ///
    /// `has_lsp_config` indicates whether the active buffer's language has an LSP server
    /// configured. When false, LSP start/restart/toggle commands are disabled.
    #[allow(clippy::too_many_arguments)]
    pub fn filter(
        &self,
        query: &str,
        current_context: KeyContext,
        keybinding_resolver: &crate::input::keybindings::KeybindingResolver,
        selection_active: bool,
        active_custom_contexts: &std::collections::HashSet<String>,
        active_buffer_mode: Option<&str>,
        has_lsp_config: bool,
    ) -> Vec<Suggestion> {
        let snapshot = self.prepare_keybindings(current_context.clone(), keybinding_resolver);
        self.filter_with_keybindings(
            query,
            current_context,
            keybinding_resolver,
            selection_active,
            active_custom_contexts,
            active_buffer_mode,
            has_lsp_config,
            &snapshot,
        )
    }

    pub(crate) fn prepare_keybindings(
        &self,
        context: KeyContext,
        keybinding_resolver: &crate::input::keybindings::KeybindingResolver,
    ) -> CommandKeybindingSnapshot {
        self.ensure_localizations_current();
        #[cfg(test)]
        filter_work::record_keybinding_snapshot_build();
        let builtin_commands = self.builtin_commands.read().unwrap();
        let plugin_commands = self.plugin_commands.read().unwrap();
        let mut labels: HashMap<String, Vec<PreparedKeybindingLabel>> = HashMap::new();
        for prepared in builtin_commands.iter().chain(plugin_commands.iter()) {
            labels
                .entry(prepared.command.name.clone())
                .or_default()
                .push(PreparedKeybindingLabel {
                    source: prepared.command.source.clone(),
                    action: prepared.command.action.clone(),
                    label: keybinding_resolver
                        .get_keybinding_for_action(&prepared.command.action, context.clone()),
                });
        }
        CommandKeybindingSnapshot {
            revision: self.revision.load(Ordering::Relaxed),
            context,
            labels,
        }
    }

    pub(crate) fn keybindings_are_current(
        &self,
        snapshot: &CommandKeybindingSnapshot,
        context: &KeyContext,
    ) -> bool {
        snapshot.revision == self.revision.load(Ordering::Relaxed) && snapshot.context == *context
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn filter_with_keybindings(
        &self,
        query: &str,
        current_context: KeyContext,
        keybinding_resolver: &crate::input::keybindings::KeybindingResolver,
        selection_active: bool,
        active_custom_contexts: &std::collections::HashSet<String>,
        active_buffer_mode: Option<&str>,
        has_lsp_config: bool,
        keybindings: &CommandKeybindingSnapshot,
    ) -> Vec<Suggestion> {
        self.ensure_localizations_current();
        let builtin_commands = self.builtin_commands.read().unwrap();
        let plugin_commands = self.plugin_commands.read().unwrap();
        let commands = builtin_commands.iter().chain(plugin_commands.iter());
        // Prepare the query and fuzzy scratch storage once per input event.
        let mut matcher = FuzzyMatcher::new(query);
        #[cfg(test)]
        filter_work::record_matcher_build();

        // Helper function to check if command should be visible (custom context check)
        // Commands with unmet custom contexts are completely hidden, not just disabled
        // A custom context is satisfied if:
        // 1. It's in the global active_custom_contexts set, OR
        // 2. It matches the focused buffer's mode (for buffer-scoped commands)
        let is_visible = |cmd: &Command| -> bool {
            cmd.custom_contexts.is_empty()
                || cmd.custom_contexts.iter().all(|ctx| {
                    active_custom_contexts.contains(ctx)
                        || active_buffer_mode.is_some_and(|mode| mode == ctx)
                })
        };

        // Helper function to check if command is available in current context
        let is_available = |cmd: &Command| -> bool {
            // Global commands are always available
            if cmd.contexts.contains(&KeyContext::Global) {
                return true;
            }

            // Check built-in contexts
            cmd.contexts.is_empty() || cmd.contexts.contains(&current_context)
        };

        // Helper to create a suggestion from a command
        let current_context_ref = &current_context;
        let make_suggestion =
            |cmd: &Command, score: i32, localized_name: String, localized_desc: String| {
                let mut available = is_available(cmd);
                if cmd.action == Action::FindInSelection && !selection_active {
                    available = false;
                }
                // Disable LSP start/restart/toggle commands when no LSP is configured
                if !has_lsp_config
                    && matches!(cmd.action, Action::LspRestart | Action::LspToggleForBuffer)
                {
                    available = false;
                }
                // Associate cached labels with stable command identity rather than
                // collection position. If a plugin mutates between snapshot
                // preparation and filtering, a stale entry cannot attach another
                // command's label; the new identity falls back to live resolution.
                let keybinding = keybindings
                    .labels
                    .get(&cmd.name)
                    .and_then(|entries| {
                        entries
                            .iter()
                            .find(|entry| entry.source == cmd.source && entry.action == cmd.action)
                    })
                    .map(|entry| entry.label.clone())
                    .unwrap_or_else(|| {
                        keybinding_resolver
                            .get_keybinding_for_action(&cmd.action, current_context_ref.clone())
                    });
                let history_pos = self.history_position(&cmd.name);

                let suggestion = Suggestion::new(localized_name)
                    .with_description(localized_desc)
                    .set_disabled(!available)
                    .with_keybinding(keybinding)
                    .with_source(Some(cmd.source.clone()));
                (suggestion, history_pos, score)
            };

        // Match by name or description
        // Commands with unmet custom contexts are completely hidden
        // match_kind: 0 = name match, 1 = description match
        let mut suggestions: Vec<(Suggestion, Option<usize>, i32, u8)> = commands
            .filter(|prepared| is_visible(&prepared.command))
            .filter_map(|prepared| {
                let cmd = &prepared.command;
                #[cfg(test)]
                filter_work::record_target_match();
                let name_result = matcher.match_score(&prepared.localized_name);
                if name_result.matched {
                    let (suggestion, hist, score) = make_suggestion(
                        cmd,
                        name_result.score,
                        prepared.localized_name.clone(),
                        prepared.localized_description.clone(),
                    );
                    Some((suggestion, hist, score, 0))
                } else if !query.is_empty() {
                    #[cfg(test)]
                    filter_work::record_target_match();
                    let desc_result = matcher.match_score(&prepared.localized_description);
                    if desc_result.matched {
                        let (suggestion, hist, score) = make_suggestion(
                            cmd,
                            desc_result.score,
                            prepared.localized_name.clone(),
                            prepared.localized_description.clone(),
                        );
                        Some((suggestion, hist, score, 1))
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect();

        // Sort by:
        // 1. Disabled status (enabled first)
        // 2. Match kind (name matches before description matches) - only when query is not empty
        // 3. Fuzzy match score (higher is better) - only when query is not empty
        // 4. History position (recent first, then never-used alphabetically)
        let has_query = !query.is_empty();
        suggestions.sort_by(
            |(a, a_hist, a_score, a_kind), (b, b_hist, b_score, b_kind)| {
                // First sort by disabled status
                match a.disabled.cmp(&b.disabled) {
                    std::cmp::Ordering::Equal => {}
                    other => return other,
                }

                if has_query {
                    // Name matches before description matches
                    match a_kind.cmp(b_kind) {
                        std::cmp::Ordering::Equal => {}
                        other => return other,
                    }

                    // Within the same kind, sort by fuzzy score (higher is better)
                    match b_score.cmp(a_score) {
                        std::cmp::Ordering::Equal => {}
                        other => return other,
                    }
                }

                // Then sort by history position (lower = more recent = better)
                match (a_hist, b_hist) {
                    (Some(a_pos), Some(b_pos)) => a_pos.cmp(b_pos),
                    (Some(_), None) => std::cmp::Ordering::Less, // In history beats not in history
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => a.text.cmp(&b.text), // Alphabetical for never-used commands
                }
            },
        );

        // Extract just the suggestions
        suggestions.into_iter().map(|(s, _, _, _)| s).collect()
    }

    /// Get count of registered plugin commands
    pub fn plugin_command_count(&self) -> usize {
        self.plugin_commands.read().unwrap().len()
    }

    /// Get count of total commands (built-in + plugin)
    pub fn total_command_count(&self) -> usize {
        self.builtin_commands.read().unwrap().len() + self.plugin_command_count()
    }

    /// Find a command by exact name match
    pub fn find_by_name(&self, name: &str) -> Option<Command> {
        self.ensure_localizations_current();
        // Check plugin commands first (they can override built-in)
        {
            let plugin_commands = self.plugin_commands.read().unwrap();
            if let Some(prepared) = plugin_commands
                .iter()
                .find(|prepared| prepared.command.name == name)
            {
                return Some(prepared.command.clone());
            }
        }

        // Then check built-in commands
        self.builtin_commands
            .read()
            .unwrap()
            .iter()
            .find(|prepared| prepared.command.name == name)
            .map(|prepared| prepared.command.clone())
    }

    /// Resolve the selected display label in the same built-in-first order as
    /// the historical palette path, without cloning and relocalizing the full
    /// registry.
    pub fn find_by_localized_name(&self, localized_name: &str) -> Option<Command> {
        self.ensure_localizations_current();
        let builtin_commands = self.builtin_commands.read().unwrap();
        let plugin_commands = self.plugin_commands.read().unwrap();
        builtin_commands
            .iter()
            .chain(plugin_commands.iter())
            .find(|prepared| prepared.localized_name == localized_name)
            .map(|prepared| prepared.command.clone())
    }
}

impl Default for CommandRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::commands::CommandSource;
    use crate::input::keybindings::Action;

    #[test]
    fn test_command_registry_creation() {
        let registry = CommandRegistry::new();
        assert!(registry.total_command_count() > 0); // Has built-in commands
        assert_eq!(registry.plugin_command_count(), 0); // No plugin commands yet
    }

    #[test]
    fn test_register_command() {
        let registry = CommandRegistry::new();

        let custom_command = Command {
            name: "Test Command".to_string(),
            description: "A test command".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        };

        registry.register(custom_command.clone());
        assert_eq!(registry.plugin_command_count(), 1);

        let found = registry.find_by_name("Test Command");
        assert!(found.is_some());
        assert_eq!(found.unwrap().description, "A test command");
    }

    #[test]
    fn test_unregister_command() {
        let registry = CommandRegistry::new();

        let custom_command = Command {
            name: "Test Command".to_string(),
            description: "A test command".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        };

        registry.register(custom_command);
        assert_eq!(registry.plugin_command_count(), 1);

        registry.unregister("Test Command");
        assert_eq!(registry.plugin_command_count(), 0);
    }

    #[test]
    fn test_register_replaces_existing() {
        let registry = CommandRegistry::new();

        let command1 = Command {
            name: "Test Command".to_string(),
            description: "First version".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        };

        let command2 = Command {
            name: "Test Command".to_string(),
            description: "Second version".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        };

        registry.register(command1);
        assert_eq!(registry.plugin_command_count(), 1);

        registry.register(command2);
        assert_eq!(registry.plugin_command_count(), 1); // Still just one

        let found = registry.find_by_name("Test Command").unwrap();
        assert_eq!(found.description, "Second version");
    }

    #[test]
    fn test_unregister_by_prefix() {
        let registry = CommandRegistry::new();

        registry.register(Command {
            name: "Plugin A: Command 1".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        registry.register(Command {
            name: "Plugin A: Command 2".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        registry.register(Command {
            name: "Plugin B: Command".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        assert_eq!(registry.plugin_command_count(), 3);

        registry.unregister_by_prefix("Plugin A:");
        assert_eq!(registry.plugin_command_count(), 1);

        let remaining = registry.find_by_name("Plugin B: Command");
        assert!(remaining.is_some());
    }

    #[test]
    fn test_filter_commands() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let registry = CommandRegistry::new();
        let config = Config::default();
        let keybindings = KeybindingResolver::new(&config);

        registry.register(Command {
            name: "Test Save".to_string(),
            description: "Test save command".to_string(),
            action: Action::None,
            contexts: vec![KeyContext::Normal],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        let empty_contexts = std::collections::HashSet::new();
        let results = registry.filter(
            "save",
            KeyContext::Normal,
            &keybindings,
            false,
            &empty_contexts,
            None,
            true,
        );
        assert!(results.len() >= 2); // At least "Save File" + "Test Save"

        // Check that both built-in and custom commands appear
        let names: Vec<String> = results.iter().map(|s| s.text.clone()).collect();
        assert!(names.iter().any(|n| n.contains("Save")));
    }

    #[test]
    fn test_context_filtering() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let registry = CommandRegistry::new();
        let config = Config::default();
        let keybindings = KeybindingResolver::new(&config);

        registry.register(Command {
            name: "Normal Only".to_string(),
            description: "Available only in normal context".to_string(),
            action: Action::None,
            contexts: vec![KeyContext::Normal],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        registry.register(Command {
            name: "Popup Only".to_string(),
            description: "Available only in popup context".to_string(),
            action: Action::None,
            contexts: vec![KeyContext::Popup],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        // In normal context, "Popup Only" should be disabled
        let empty_contexts = std::collections::HashSet::new();
        let results = registry.filter(
            "",
            KeyContext::Normal,
            &keybindings,
            false,
            &empty_contexts,
            None,
            true,
        );
        let popup_only = results.iter().find(|s| s.text == "Popup Only");
        assert!(popup_only.is_some());
        assert!(popup_only.unwrap().disabled);

        // In popup context, "Normal Only" should be disabled
        let results = registry.filter(
            "",
            KeyContext::Popup,
            &keybindings,
            false,
            &empty_contexts,
            None,
            true,
        );
        let normal_only = results.iter().find(|s| s.text == "Normal Only");
        assert!(normal_only.is_some());
        assert!(normal_only.unwrap().disabled);
    }

    #[test]
    fn utility_mode_commands_remain_executable_from_non_editor_focus() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let registry = CommandRegistry::new();
        let config = Config::default();
        let keybindings = KeybindingResolver::new(&config);
        let empty_contexts = std::collections::HashSet::new();
        let commands = registry.get_all();
        let utility_names = [
            Action::OpenTerminalInDock,
            Action::ShowUtilityOutput,
            Action::ShowUtilityIssues,
            Action::ShowUtilityTerminal,
        ]
        .map(|action| {
            commands
                .iter()
                .find(|command| command.action == action)
                .expect("registered utility-mode command")
                .get_localized_name()
        });

        for context in [
            KeyContext::Terminal,
            KeyContext::FileExplorer,
            KeyContext::Dock,
        ] {
            let results = registry.filter(
                "",
                context.clone(),
                &keybindings,
                false,
                &empty_contexts,
                None,
                true,
            );
            for name in &utility_names {
                let suggestion = results
                    .iter()
                    .find(|suggestion| suggestion.text == *name)
                    .unwrap_or_else(|| panic!("missing {name:?} in {context:?}"));
                assert!(
                    !suggestion.disabled,
                    "{name:?} must execute from {context:?}"
                );
            }
        }
    }

    #[test]
    fn test_get_all_merges_commands() {
        let registry = CommandRegistry::new();
        let initial_count = registry.total_command_count();

        registry.register(Command {
            name: "Custom 1".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        registry.register(Command {
            name: "Custom 2".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        let all = registry.get_all();
        assert_eq!(all.len(), initial_count + 2);
    }

    #[test]
    fn test_plugin_command_overrides_builtin() {
        let registry = CommandRegistry::new();

        // Check a built-in command exists
        let builtin = registry.find_by_name("Save File");
        assert!(builtin.is_some());
        let original_desc = builtin.unwrap().description;

        // Override it with a plugin command
        registry.register(Command {
            name: "Save File".to_string(),
            description: "Custom save implementation".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        // Should now find the custom version
        let custom = registry.find_by_name("Save File").unwrap();
        assert_eq!(custom.description, "Custom save implementation");
        assert_ne!(custom.description, original_desc);
    }

    #[test]
    fn test_record_usage() {
        let mut registry = CommandRegistry::new();

        registry.record_usage("Save File");
        assert_eq!(registry.history_position("Save File"), Some(0));

        registry.record_usage("Open File");
        assert_eq!(registry.history_position("Open File"), Some(0));
        assert_eq!(registry.history_position("Save File"), Some(1));

        // Using Save File again should move it to front
        registry.record_usage("Save File");
        assert_eq!(registry.history_position("Save File"), Some(0));
        assert_eq!(registry.history_position("Open File"), Some(1));
    }

    #[test]
    fn test_history_sorting() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let mut registry = CommandRegistry::new();
        let config = Config::default();
        let keybindings = KeybindingResolver::new(&config);

        // Record some commands
        registry.record_usage("Quit");
        registry.record_usage("Save File");
        registry.record_usage("Open File");

        // Filter with empty query should return history-sorted results
        let empty_contexts = std::collections::HashSet::new();
        let results = registry.filter(
            "",
            KeyContext::Normal,
            &keybindings,
            false,
            &empty_contexts,
            None,
            true,
        );

        // Find positions of our test commands in results
        let open_pos = results.iter().position(|s| s.text == "Open File").unwrap();
        let save_pos = results.iter().position(|s| s.text == "Save File").unwrap();
        let quit_pos = results.iter().position(|s| s.text == "Quit").unwrap();

        // Most recently used should be first
        assert!(
            open_pos < save_pos,
            "Open File should come before Save File"
        );
        assert!(save_pos < quit_pos, "Save File should come before Quit");
    }

    #[test]
    fn test_history_max_size() {
        let mut registry = CommandRegistry::new();

        // Add more than MAX_HISTORY_SIZE commands
        for i in 0..60 {
            registry.record_usage(&format!("Command {}", i));
        }

        // Should be trimmed to MAX_HISTORY_SIZE
        assert_eq!(
            registry.command_history.len(),
            CommandRegistry::MAX_HISTORY_SIZE
        );

        // Most recent should still be at front
        assert_eq!(registry.history_position("Command 59"), Some(0));

        // Oldest should be trimmed
        assert_eq!(registry.history_position("Command 0"), None);
    }

    #[test]
    fn test_unused_commands_alphabetical() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let mut registry = CommandRegistry::new();
        let config = Config::default();
        let keybindings = KeybindingResolver::new(&config);

        // Register some custom commands (never used)
        registry.register(Command {
            name: "Zebra Command".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        registry.register(Command {
            name: "Alpha Command".to_string(),
            description: "".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Builtin,
            terminal_bypass: false,
        });

        // Use one built-in command
        registry.record_usage("Save File");

        let empty_contexts = std::collections::HashSet::new();
        let results = registry.filter(
            "",
            KeyContext::Normal,
            &keybindings,
            false,
            &empty_contexts,
            None,
            true,
        );

        let save_pos = results.iter().position(|s| s.text == "Save File").unwrap();
        let alpha_pos = results
            .iter()
            .position(|s| s.text == "Alpha Command")
            .unwrap();
        let zebra_pos = results
            .iter()
            .position(|s| s.text == "Zebra Command")
            .unwrap();

        // Used command should be first
        assert!(
            save_pos < alpha_pos,
            "Save File should come before Alpha Command"
        );
        // Unused commands should be alphabetical
        assert!(
            alpha_pos < zebra_pos,
            "Alpha Command should come before Zebra Command"
        );
    }

    #[test]
    fn test_required_commands_exist() {
        // This test ensures that all required command palette entries exist.
        // If this test fails, it means a command was removed or renamed.
        crate::i18n::set_locale("en");
        let registry = CommandRegistry::new();

        let required_commands = [
            // LSP commands
            ("Show Completions", Action::LspCompletion),
            ("Go to Definition", Action::LspGotoDefinition),
            ("Show Hover Info", Action::LspHover),
            ("Find References", Action::LspReferences),
            ("Go to Implementation", Action::LspImplementation),
            // Help commands
            ("Show Manual", Action::ShowHelp),
            ("Show Keyboard Shortcuts", Action::ShowKeyboardShortcuts),
            // Scroll commands
            ("Scroll Up", Action::ScrollUp),
            ("Scroll Down", Action::ScrollDown),
            ("Scroll Tabs Left", Action::ScrollTabsLeft),
            ("Scroll Tabs Right", Action::ScrollTabsRight),
            // Navigation commands
            ("Smart Home", Action::SmartHome),
            // Delete commands
            ("Delete Word Backward", Action::DeleteWordBackward),
            ("Delete Word Forward", Action::DeleteWordForward),
            ("Delete to End of Line", Action::DeleteToLineEnd),
        ];

        for (name, expected_action) in required_commands {
            let cmd = registry.find_by_name(name);
            assert!(
                cmd.is_some(),
                "Command '{}' should exist in command palette",
                name
            );
            assert_eq!(
                cmd.unwrap().action,
                expected_action,
                "Command '{}' should have action {:?}",
                name,
                expected_action
            );
        }
    }

    #[test]
    fn test_try_register_first_writer_wins() {
        let registry = CommandRegistry::new();

        let cmd_a = Command {
            name: "My Command".to_string(),
            description: "From plugin A".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Plugin("plugin-a".to_string()),
            terminal_bypass: false,
        };

        let cmd_b = Command {
            name: "My Command".to_string(),
            description: "From plugin B".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Plugin("plugin-b".to_string()),
            terminal_bypass: false,
        };

        // First registration succeeds
        assert!(registry.try_register(cmd_a).is_ok());
        assert_eq!(registry.plugin_command_count(), 1);

        // Second registration by different plugin fails
        let result = registry.try_register(cmd_b);
        assert!(result.is_err());
        assert_eq!(registry.plugin_command_count(), 1);

        // Original plugin's command is still there
        let found = registry.find_by_name("My Command").unwrap();
        assert_eq!(found.description, "From plugin A");
    }

    #[test]
    fn test_try_register_same_plugin_allowed() {
        let registry = CommandRegistry::new();

        let cmd1 = Command {
            name: "My Command".to_string(),
            description: "Version 1".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Plugin("plugin-a".to_string()),
            terminal_bypass: false,
        };

        let cmd2 = Command {
            name: "My Command".to_string(),
            description: "Version 2".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Plugin("plugin-a".to_string()),
            terminal_bypass: false,
        };

        assert!(registry.try_register(cmd1).is_ok());
        // Same plugin re-registering is allowed (hot-reload)
        assert!(registry.try_register(cmd2).is_ok());
        assert_eq!(registry.plugin_command_count(), 1);

        let found = registry.find_by_name("My Command").unwrap();
        assert_eq!(found.description, "Version 2");
    }

    #[test]
    fn test_try_register_after_unregister() {
        let registry = CommandRegistry::new();

        let cmd_a = Command {
            name: "My Command".to_string(),
            description: "From plugin A".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Plugin("plugin-a".to_string()),
            terminal_bypass: false,
        };

        let cmd_b = Command {
            name: "My Command".to_string(),
            description: "From plugin B".to_string(),
            action: Action::None,
            contexts: vec![],
            custom_contexts: vec![],
            source: CommandSource::Plugin("plugin-b".to_string()),
            terminal_bypass: false,
        };

        // Plugin A registers
        assert!(registry.try_register(cmd_a).is_ok());

        // Unregister clears the slot
        registry.unregister("My Command");
        assert_eq!(registry.plugin_command_count(), 0);

        // Now plugin B can register
        assert!(registry.try_register(cmd_b).is_ok());
        let found = registry.find_by_name("My Command").unwrap();
        assert_eq!(found.description, "From plugin B");
    }

    #[test]
    fn filtering_reuses_prepared_metadata_and_one_matcher_per_input() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let registry = CommandRegistry::new();
        for index in 0..2_000 {
            registry.register(Command {
                name: format!("Plugin Command {index:04}"),
                description: format!("Amplified plugin command number {index:04}"),
                action: Action::PluginAction(format!("rvw1_{index:04}")),
                contexts: vec![KeyContext::Global],
                custom_contexts: vec![],
                source: CommandSource::Plugin("rvw1-work".to_string()),
                terminal_bypass: false,
            });
        }
        let total = registry.total_command_count();
        let keybindings = KeybindingResolver::new(&Config::default());
        let contexts = std::collections::HashSet::new();

        filter_work::reset();
        let snapshot = registry.prepare_keybindings(KeyContext::Normal, &keybindings);
        let open_work = filter_work::snapshot();
        assert_eq!(
            open_work.keybinding_snapshot_builds, 1,
            "one palette session resolves keybinding labels only at open"
        );
        // Locale generation catch-up is permitted at the open boundary; the
        // typed-query evidence starts after that coherent refresh.
        filter_work::reset();
        for query in ["", "p", "pl", "plu", "plugin"] {
            std::hint::black_box(registry.filter_with_keybindings(
                query,
                KeyContext::Normal,
                &keybindings,
                false,
                &contexts,
                None,
                true,
                &snapshot,
            ));
        }
        let work = filter_work::snapshot();
        assert_eq!(
            work.metadata_preparations, 0,
            "typing must not relocalize or rebuild command search metadata"
        );
        assert_eq!(
            work.matcher_builds, 5,
            "each input event builds exactly one reusable matcher"
        );
        assert_eq!(work.keybinding_snapshot_builds, 0);
        assert!(
            work.target_matches >= total * 5 && work.target_matches <= total * 10,
            "each visible command scores its name once and description at most once: {work:?}"
        );

        filter_work::reset();
        registry.register(Command {
            name: "Plugin Command 0000".to_string(),
            description: "Hot reload replacement".to_string(),
            action: Action::PluginAction("rvw1_reloaded".to_string()),
            contexts: vec![KeyContext::Global],
            custom_contexts: vec![],
            source: CommandSource::Plugin("rvw1-work".to_string()),
            terminal_bypass: true,
        });
        assert_eq!(
            filter_work::snapshot().metadata_preparations,
            1,
            "hot reload prepares only the replaced command"
        );
        let reloaded = registry.find_by_name("Plugin Command 0000").unwrap();
        assert_eq!(
            reloaded.action,
            Action::PluginAction("rvw1_reloaded".to_string())
        );
        assert!(reloaded.terminal_bypass);
    }

    #[test]
    fn localized_selection_lookup_preserves_palette_order_and_hot_reload() {
        let registry = CommandRegistry::new();
        registry.register(Command {
            name: "RVW1 Selection".to_string(),
            description: "First action".to_string(),
            action: Action::PluginAction("rvw1_first".to_string()),
            contexts: vec![KeyContext::Global],
            custom_contexts: vec![],
            source: CommandSource::Plugin("rvw1-selection".to_string()),
            terminal_bypass: false,
        });
        assert_eq!(
            registry
                .find_by_localized_name("RVW1 Selection")
                .unwrap()
                .action,
            Action::PluginAction("rvw1_first".to_string())
        );

        registry.register(Command {
            name: "RVW1 Selection".to_string(),
            description: "Reloaded action".to_string(),
            action: Action::PluginAction("rvw1_second".to_string()),
            contexts: vec![KeyContext::Global],
            custom_contexts: vec![],
            source: CommandSource::Plugin("rvw1-selection".to_string()),
            terminal_bypass: true,
        });
        let reloaded = registry.find_by_localized_name("RVW1 Selection").unwrap();
        assert_eq!(
            reloaded.action,
            Action::PluginAction("rvw1_second".to_string())
        );
        assert!(reloaded.terminal_bypass);
    }

    #[test]
    fn stale_keybinding_snapshot_cannot_mislabel_hot_reloaded_command() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;

        let registry = CommandRegistry::new();
        registry.register(Command {
            name: "RVW1 Concurrent Reload".to_string(),
            description: "Before reload".to_string(),
            action: Action::Save,
            contexts: vec![KeyContext::Global],
            custom_contexts: vec![],
            source: CommandSource::Plugin("rvw1-race".to_string()),
            terminal_bypass: false,
        });
        let resolver = KeybindingResolver::new(&Config::default());
        let stale = registry.prepare_keybindings(KeyContext::Normal, &resolver);

        // Interior plugin mutation can occur after the provider's revision
        // check but before filtering acquires the command-store locks.
        registry.register(Command {
            name: "RVW1 Concurrent Reload".to_string(),
            description: "After reload".to_string(),
            action: Action::Copy,
            contexts: vec![KeyContext::Global],
            custom_contexts: vec![],
            source: CommandSource::Plugin("rvw1-race".to_string()),
            terminal_bypass: true,
        });

        let results = registry.filter_with_keybindings(
            "RVW1 Concurrent Reload",
            KeyContext::Normal,
            &resolver,
            false,
            &std::collections::HashSet::new(),
            None,
            true,
            &stale,
        );
        let result = results
            .iter()
            .find(|suggestion| suggestion.text == "RVW1 Concurrent Reload")
            .unwrap();
        assert_eq!(
            result.keybinding,
            resolver.get_keybinding_for_action(&Action::Copy, KeyContext::Normal)
        );
        assert_ne!(
            result.keybinding,
            resolver.get_keybinding_for_action(&Action::Save, KeyContext::Normal)
        );
    }

    /// Manual measurement harness for #RVW1. Timings are diagnostic only;
    /// acceptance uses deterministic work-count assertions below.
    #[test]
    #[ignore]
    fn measure_command_palette_filter_work() {
        use crate::config::Config;
        use crate::input::keybindings::KeybindingResolver;
        use std::hint::black_box;
        use std::time::Instant;

        fn measure(registry: &CommandRegistry, keybindings: &KeybindingResolver, label: &str) {
            let contexts = std::collections::HashSet::new();
            let start = Instant::now();
            for _ in 0..25 {
                black_box(registry.filter(
                    "",
                    KeyContext::Normal,
                    keybindings,
                    false,
                    &contexts,
                    None,
                    true,
                ));
            }
            let open = start.elapsed();

            // CommandProvider prepares these once at the empty-query open
            // boundary and reuses them for every keystroke in that session.
            let snapshot = registry.prepare_keybindings(KeyContext::Normal, keybindings);
            let start = Instant::now();
            for _ in 0..25 {
                for query in ["p", "pl", "plu", "plug", "plugin"] {
                    black_box(registry.filter_with_keybindings(
                        query,
                        KeyContext::Normal,
                        keybindings,
                        false,
                        &contexts,
                        None,
                        true,
                        &snapshot,
                    ));
                }
            }
            let filtering = start.elapsed();
            eprintln!(
                "{label}: commands={} open_25={open:?} filter_125={filtering:?}",
                registry.total_command_count()
            );
        }

        let config = Config::default();
        let keybindings = KeybindingResolver::new(&config);
        let realistic = CommandRegistry::new();
        measure(&realistic, &keybindings, "realistic");

        let amplified = CommandRegistry::new();
        for index in 0..2_000 {
            amplified.register(Command {
                name: format!("Plugin Command {index:04}"),
                description: format!("Amplified plugin command number {index:04}"),
                action: Action::PluginAction(format!("rvw1_{index:04}")),
                contexts: vec![KeyContext::Global],
                custom_contexts: vec![],
                source: CommandSource::Plugin("rvw1-measure".to_string()),
                terminal_bypass: false,
            });
        }
        measure(&amplified, &keybindings, "amplified");
    }
}

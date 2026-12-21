//! Unified Command Palette (`Ctrl+K` / `⌘K`) and Quick File Open (`Ctrl+P` / `⌘P`).
//!
//! Reuses `chat::mention`'s background workspace indexer so opening any file,
//! switching sessions, or running app/session commands takes two keystrokes.

use std::path::PathBuf;

use gpui::{Entity, EntityId, ScrollHandle, Subscription, Task};

use crate::chat::mention::MentionEntry;
use crate::dock::PanelKind;
use crate::text_input::TextInput;
use crate::ui::IconName;

pub const PALETTE_CONTEXT: &str = "CommandPalette";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteMode {
    Commands,
    Files,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteAction {
    NewSession,
    OpenSettings,
    ToggleMissionControl,
    SearchSessions,
    QuickOpenFiles,
    ToggleLeftDock,
    ToggleRightDock,
    ShowPanel(PanelKind),
    ToggleDetails,
    ToggleTree,
    Compact,
    CloneSession,
    ExportHtml,
    CopyLastAnswer,
    ToggleShellMode,
    AddWorkspace,
    NewWorktreeSession,
    ReloadSessions,
    CheckUpdates,
    OpenFile(PathBuf),
    OpenSession {
        workspace: PathBuf,
        file: Option<PathBuf>,
        open_chat_id: Option<EntityId>,
    },
    StartSessionInWorkspace(PathBuf),
}

#[derive(Clone, Debug)]
pub struct PaletteEntry {
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: IconName,
    pub shortcut: Option<&'static str>,
    pub action: PaletteAction,
    pub category_rank: u8,
}

pub struct CommandPalette {
    pub mode: PaletteMode,
    pub input: Entity<TextInput>,
    pub selected: usize,
    pub scroll: ScrollHandle,
    pub scroll_to_selected: bool,
    pub workspace: Option<PathBuf>,
    /// `None` while the background workspace index is still loading.
    pub files: Option<Vec<MentionEntry>>,
    pub _files_task: Task<()>,
    pub _input_subscription: Subscription,
}

/// Interprets leading `>` (commands) or `@` (files) mode prefixes.
pub fn effective_mode_and_query(mode: PaletteMode, raw: &str) -> (PaletteMode, &str) {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix('>') {
        return (PaletteMode::Commands, rest.trim());
    }
    if let Some(rest) = trimmed.strip_prefix('@') {
        return (PaletteMode::Files, rest.trim());
    }
    (mode, trimmed)
}

/// Ranks palette entries against a whitespace-separated fuzzy/substring query.
pub fn rank_entries(entries: &[PaletteEntry], query: &str, max_results: usize) -> Vec<usize> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return (0..entries.len().min(max_results)).collect();
    }
    let tokens: Vec<String> = trimmed.split_whitespace().map(str::to_lowercase).collect();
    let mut ranked: Vec<(u8, usize, u8, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let score = score_entry(entry, &tokens)?;
            Some((score.0, score.1, entry.category_rank, index))
        })
        .collect();
    ranked.sort_unstable();
    ranked.truncate(max_results);
    ranked.into_iter().map(|row| row.3).collect()
}

fn score_entry(entry: &PaletteEntry, tokens: &[String]) -> Option<(u8, usize)> {
    let title = entry.title.to_lowercase();
    let subtitle = entry
        .subtitle
        .as_deref()
        .map(str::to_lowercase)
        .unwrap_or_default();
    let mut worst_tier = 0u8;
    let mut total_penalty = 0usize;
    for token in tokens {
        let (tier, penalty) = if title.starts_with(token) {
            (0, 0)
        } else if title.contains(token) {
            (1, title.find(token).unwrap_or(0))
        } else if !subtitle.is_empty() && subtitle.contains(token) {
            (2, subtitle.find(token).unwrap_or(0))
        } else if let Some(fuzzy) = fuzzy_subsequence(&title, token) {
            (3, fuzzy)
        } else if !subtitle.is_empty()
            && let Some(fuzzy) = fuzzy_subsequence(&subtitle, token)
        {
            (4, fuzzy)
        } else {
            return None;
        };
        worst_tier = worst_tier.max(tier);
        total_penalty += penalty;
    }
    Some((worst_tier, total_penalty))
}

fn fuzzy_subsequence(haystack: &str, needle: &str) -> Option<usize> {
    let mut chars = needle.chars();
    let mut target = chars.next()?;
    let mut prev: Option<usize> = None;
    let mut penalty = 0usize;
    for (pos, ch) in haystack.chars().enumerate() {
        if ch == target {
            if let Some(last) = prev {
                penalty += pos.saturating_sub(last + 1);
            } else {
                penalty += pos;
            }
            prev = Some(pos);
            match chars.next() {
                Some(next) => target = next,
                None => return Some(penalty),
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entry(title: &str, subtitle: Option<&str>, rank: u8) -> PaletteEntry {
        PaletteEntry {
            title: title.to_string(),
            subtitle: subtitle.map(str::to_string),
            icon: IconName::Sparkle,
            shortcut: None,
            action: PaletteAction::NewSession,
            category_rank: rank,
        }
    }

    #[test]
    fn mode_prefixes_switch_between_commands_and_files() {
        assert_eq!(
            effective_mode_and_query(PaletteMode::Files, "> compact"),
            (PaletteMode::Commands, "compact")
        );
        assert_eq!(
            effective_mode_and_query(PaletteMode::Commands, "@src/hub.rs"),
            (PaletteMode::Files, "src/hub.rs")
        );
        assert_eq!(
            effective_mode_and_query(PaletteMode::Files, "diff.rs"),
            (PaletteMode::Files, "diff.rs")
        );
    }

    #[test]
    fn ranks_title_prefix_before_substring_and_fuzzy() {
        let entries = vec![
            sample_entry("Export HTML", Some("Session"), 0),
            sample_entry("Compact context", Some("Session"), 0),
            sample_entry("Open Settings", Some("App"), 0),
            sample_entry("Toggle Shell mode", Some("Composer"), 0),
        ];
        let matched = rank_entries(&entries, "comp", 10);
        assert_eq!(matched, vec![1, 3]);

        let fuzzy = rank_entries(&entries, "oset", 10);
        assert_eq!(fuzzy, vec![2]);

        let multi = rank_entries(&entries, "shell comp", 10);
        assert_eq!(multi, vec![3]);
    }
}

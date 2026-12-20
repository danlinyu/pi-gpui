//! `@` file and folder mentions in the message field, like pi's terminal UI.
//!
//! Typing `@` at the start of a message or after whitespace opens a list of
//! paths in the active session's project. Picking a file inserts `@path ` (or
//! `@"path with spaces" `) so the model reads it with its tools; picking a
//! folder inserts `@dir/` so you can keep narrowing down inside it.
//!
//! Paths are indexed on a background thread with `git ls-files` inside a git
//! work tree, or a bounded directory walk outside one.

use std::collections::HashSet;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use gpui::SharedString;

/// Keeps indexing and memory bounded on very large monorepos.
const MAX_INDEXED_ENTRIES: usize = 20_000;
/// Maximum rows shown in the popup at once.
const MAX_RESULTS: usize = 50;
/// Bounds the fallback directory walk outside git repositories.
const MAX_WALK_DEPTH: usize = 12;
/// How long an index stays fresh before reopening `@` refreshes it in the background.
pub(super) const INDEX_TTL: Duration = Duration::from_secs(10);
/// Folder and metadata names skipped by the non-git directory walk.
const SKIPPED_NAMES: [&str; 11] = [
    ".git",
    ".DS_Store",
    "node_modules",
    "target",
    ".venv",
    "venv",
    "__pycache__",
    "dist",
    "build",
    ".next",
    ".cache",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MentionEntry {
    /// Relative path using `/` separators; directories end with `/`.
    pub path: SharedString,
    /// Last segment of the path (directories keep the trailing `/`).
    pub name: SharedString,
    /// Parent directory without a trailing `/`, empty for top-level entries.
    pub parent: SharedString,
    /// Cached lowercase forms so filtering on each keystroke avoids allocations.
    lower_path: String,
    lower_name: String,
    depth: usize,
    pub is_dir: bool,
}

impl MentionEntry {
    pub(super) fn new(relative: String, is_dir: bool) -> Self {
        let normalized = relative.replace('\\', "/");
        let trimmed = normalized.trim_end_matches('/');
        let path = if is_dir {
            format!("{trimmed}/")
        } else {
            trimmed.to_string()
        };
        let (parent, name_part) = match trimmed.rsplit_once('/') {
            Some((dir, file)) => (dir.to_string(), file),
            None => (String::new(), trimmed),
        };
        let name = if is_dir {
            format!("{name_part}/")
        } else {
            name_part.to_string()
        };
        let depth = trimmed.bytes().filter(|&byte| byte == b'/').count();
        let lower_path = path.to_lowercase();
        let lower_name = name.to_lowercase();
        Self {
            path: path.into(),
            name: name.into(),
            parent: parent.into(),
            lower_path,
            lower_name,
            depth,
            is_dir,
        }
    }
}

pub(super) enum IndexState {
    Unloaded,
    Loading,
    Loaded {
        entries: Vec<MentionEntry>,
        loaded_at: Instant,
        refreshing: bool,
    },
}

/// The `@query` (or `@"query`) being typed at `cursor`. Returns the byte
/// offset of `@` and the text after `@` (or after `@"`).
pub(super) fn typed_token(text: &str, cursor: usize) -> Option<(usize, &str)> {
    let before = text.get(..cursor)?;
    let after = text.get(cursor..)?;
    if after
        .chars()
        .next()
        .is_some_and(|next| !next.is_whitespace())
    {
        return None;
    }

    // Check for an unclosed quoted mention on the current line (`@"my file`),
    // because spaces inside it must not end the token.
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    let line = &before[line_start..];
    if let Some(offset) = line.rfind("@\"") {
        let at = line_start + offset;
        let query = &before[at + 2..];
        if !query.contains('"') && has_trigger_boundary(before, at) {
            return Some((at, query));
        }
    }

    let word_start = before
        .char_indices()
        .rev()
        .find(|(_, character)| character.is_whitespace())
        .map_or(0, |(index, character)| index + character.len_utf8());
    let mut start = word_start;
    let mut word = &before[start..];
    // Allow mentions right after an opening bracket, e.g. `(@src/main`,
    // without breaking paths containing brackets like `@app/[id]/page.tsx`.
    while let Some(prefix) = word.chars().next() {
        if "([{".contains(prefix) {
            start += prefix.len_utf8();
            word = &before[start..];
        } else {
            break;
        }
    }
    let query = word.strip_prefix('@')?;
    Some((start, query))
}

fn has_trigger_boundary(before: &str, at: usize) -> bool {
    before[..at]
        .chars()
        .next_back()
        .is_none_or(|previous| previous.is_whitespace() || "([{".contains(previous))
}

/// Byte ranges of `@file` and `@"file with spaces"` mentions in `text`, in order.
///
/// Uses the same trigger boundary as [`typed_token`] so emails
/// (`user@example.com`) and mid-word `@` characters are ignored. Bare `@`
/// without a following name is skipped.
pub(crate) fn find_mentions(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut index = 0;
    while index < text.len() {
        let Some(offset) = text[index..].find('@') else {
            break;
        };
        let at = index + offset;
        if !has_trigger_boundary(text, at) {
            index = at + 1;
            continue;
        }
        let rest = &text[at + 1..];
        if let Some(quoted) = rest.strip_prefix('"') {
            let line_end = quoted.find('\n').unwrap_or(quoted.len());
            let line = &quoted[..line_end];
            let (content_len, end) = match line.find('"') {
                Some(close) => (close, at + 2 + close + 1),
                None => (line.len(), at + 2 + line.len()),
            };
            if content_len > 0 {
                ranges.push(at..end);
            }
            index = end;
        } else {
            let token_len = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let trimmed = trim_trailing_punctuation(&rest[..token_len]);
            if !trimmed.is_empty() && !trimmed.starts_with('@') {
                ranges.push(at..at + 1 + trimmed.len());
            }
            index = at + 1 + token_len;
        }
    }
    ranges
}

/// Strips trailing sentence punctuation from an unquoted mention while keeping
/// closing brackets that balance an opening bracket inside the path
/// (e.g. `@app/[id]` keeps `]`, whereas `(@src/chat.rs)` drops `)`).
fn trim_trailing_punctuation(mut token: &str) -> &str {
    loop {
        let Some(last) = token.chars().next_back() else {
            break;
        };
        let strip = match last {
            '.' | ',' | ';' | ':' | '!' | '?' => true,
            ')' => token.matches(')').count() > token.matches('(').count(),
            ']' => token.matches(']').count() > token.matches('[').count(),
            '}' => token.matches('}').count() > token.matches('{').count(),
            _ => false,
        };
        if strip {
            token = &token[..token.len() - last.len_utf8()];
        } else {
            break;
        }
    }
    token
}

/// The mention token without any trailing space (`@path` or `@"path with spaces"`).
/// Directories keep their trailing `/` (and unclosed opening quote if spaced)
/// so the user can continue narrowing down inside them.
pub(super) fn format_token(entry: &MentionEntry) -> String {
    let needs_quotes = entry.path.chars().any(char::is_whitespace);
    match (entry.is_dir, needs_quotes) {
        (true, true) => format!("@\"{}", entry.path),
        (true, false) => format!("@{}", entry.path),
        (false, true) => format!("@\"{}\"", entry.path),
        (false, false) => format!("@{}", entry.path),
    }
}

/// Text inserted into the composer when accepting `entry`.
///
/// Files get a trailing space so the menu closes and prose can follow; folders
/// keep the trailing `/` without a space so the user can continue narrowing
/// down inside them. Paths containing whitespace are quoted.
pub(super) fn format_insertion(entry: &MentionEntry) -> String {
    let token = format_token(entry);
    if entry.is_dir {
        token
    } else {
        format!("{token} ")
    }
}

/// Indices of entries matching `query`, capped at `MAX_RESULTS`.
///
/// Ranking: basename prefix, path prefix, basename substring, path substring,
/// then fuzzy subsequence on the path. Empty queries return the pre-sorted
/// shallow-first listing.
pub(crate) fn matching(entries: &[MentionEntry], query: &str) -> Vec<usize> {
    let normalized = query.replace('\\', "/").to_lowercase();
    if normalized.is_empty() {
        return (0..entries.len().min(MAX_RESULTS)).collect();
    }
    let mut ranked: Vec<(u8, usize, usize, usize, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let (rank, penalty) = match_rank(entry, &normalized)?;
            Some((rank, penalty, entry.depth, entry.lower_path.len(), index))
        })
        .collect();
    ranked.sort_unstable();
    ranked.truncate(MAX_RESULTS);
    ranked.into_iter().map(|entry| entry.4).collect()
}

fn match_rank(entry: &MentionEntry, query: &str) -> Option<(u8, usize)> {
    if entry.lower_name.starts_with(query) {
        return Some((0, 0));
    }
    if entry.lower_path.starts_with(query) {
        return Some((1, 0));
    }
    if entry.lower_name.contains(query) {
        return Some((2, entry.lower_name.find(query).unwrap_or(0)));
    }
    if entry.lower_path.contains(query) {
        return Some((3, entry.lower_path.find(query).unwrap_or(0)));
    }
    fuzzy_penalty(&entry.lower_path, query).map(|penalty| (4, penalty))
}

/// Returns a lower-is-better penalty if every character of `query` appears in
/// `path` in order, favoring consecutive runs and segment boundaries.
fn fuzzy_penalty(path: &str, query: &str) -> Option<usize> {
    let mut query_chars = query.chars();
    let mut target = query_chars.next()?;
    let mut prev_pos: Option<usize> = None;
    let mut prev_char: Option<char> = None;
    let mut penalty = 0usize;
    for (pos, character) in path.chars().enumerate() {
        if character == target {
            match prev_pos {
                None => {
                    let at_boundary =
                        pos == 0 || prev_char.is_some_and(|before| "/_-.".contains(before));
                    if !at_boundary {
                        penalty += 10 + pos;
                    }
                }
                Some(previous) => {
                    let gap = pos - previous - 1;
                    let at_boundary = prev_char.is_some_and(|before| "/_-.".contains(before));
                    if gap > 0 {
                        penalty += if at_boundary { 1 } else { gap + 2 };
                    }
                }
            }
            prev_pos = Some(pos);
            match query_chars.next() {
                Some(next) => target = next,
                None => return Some(penalty),
            }
        }
        prev_char = Some(character);
    }
    None
}

/// Lists workspace files and their parent directories.
///
/// Uses `git ls-files` inside a git work tree so `.gitignore` rules are
/// respected automatically, falling back to a bounded directory walk.
pub(crate) fn list_workspace_files(workspace: &Path) -> Vec<MentionEntry> {
    if let Some(files) = git_files(workspace) {
        return build_entries(files, Vec::new());
    }
    let (files, dirs) = walk_directory(workspace);
    build_entries(files, dirs)
}

fn git_files(workspace: &Path) -> Option<Vec<String>> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(workspace)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    crate::platform::hide_console(&mut command);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let mut files = Vec::new();
    for record in output.stdout.split(|&byte| byte == 0) {
        if record.is_empty() {
            continue;
        }
        let Ok(raw) = std::str::from_utf8(record) else {
            continue;
        };
        let normalized = raw.replace('\\', "/");
        if normalized.ends_with(".DS_Store") || normalized.starts_with("../") {
            continue;
        }
        files.push(normalized);
        if files.len() >= MAX_INDEXED_ENTRIES {
            break;
        }
    }
    Some(files)
}

fn walk_directory(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = stack.pop() {
        let Ok(read) = fs::read_dir(&directory) else {
            continue;
        };
        for item in read.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            if SKIPPED_NAMES.contains(&name.as_str()) {
                continue;
            }
            let Ok(file_type) = item.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let path = item.path();
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            let relative = relative.to_string_lossy().replace('\\', "/");
            if file_type.is_dir() {
                dirs.push(relative);
                if depth + 1 < MAX_WALK_DEPTH {
                    stack.push((path, depth + 1));
                }
            } else if file_type.is_file() {
                files.push(relative);
            }
            if files.len() + dirs.len() >= MAX_INDEXED_ENTRIES {
                return (files, dirs);
            }
        }
    }
    (files, dirs)
}

fn build_entries(files: Vec<String>, extra_dirs: Vec<String>) -> Vec<MentionEntry> {
    let mut seen_files = HashSet::new();
    let mut seen_dirs = HashSet::new();
    let mut entries = Vec::new();

    for file in files {
        let trimmed = file.trim_end_matches('/');
        if trimmed.is_empty() || !seen_files.insert(trimmed.to_string()) {
            continue;
        }
        let mut parent = trimmed;
        while let Some((dir, _)) = parent.rsplit_once('/') {
            if !seen_dirs.insert(dir.to_string()) {
                break;
            }
            parent = dir;
        }
        entries.push(MentionEntry::new(trimmed.to_string(), false));
    }

    for dir in extra_dirs {
        let trimmed = dir.trim_end_matches('/');
        if !trimmed.is_empty() {
            seen_dirs.insert(trimmed.to_string());
        }
    }

    for dir in seen_dirs {
        entries.push(MentionEntry::new(dir, true));
    }

    entries.sort_by(|left, right| {
        left.depth
            .cmp(&right.depth)
            .then_with(|| right.is_dir.cmp(&left.is_dir))
            .then_with(|| left.lower_path.cmp(&right.lower_path))
    });
    if entries.len() > MAX_INDEXED_ENTRIES {
        entries.truncate(MAX_INDEXED_ENTRIES);
    }
    entries
}

/// Extracts the path inside a `@path` or `@"path with spaces"` token.
pub(crate) fn parse_mention_path(token: &str) -> &str {
    let rest = token.strip_prefix('@').unwrap_or(token);
    if let Some(quoted) = rest.strip_prefix('"') {
        quoted.strip_suffix('"').unwrap_or(quoted)
    } else {
        rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entries() -> Vec<MentionEntry> {
        build_entries(
            vec![
                "Cargo.toml".into(),
                "README.md".into(),
                "src/chat.rs".into(),
                "src/chat/slash.rs".into(),
                "src/chat/overlays.rs".into(),
                "src/file_tree.rs".into(),
                "docs/my notes.md".into(),
            ],
            Vec::new(),
        )
    }

    #[test]
    fn detects_at_tokens_and_ignores_emails_and_mid_word_positions() {
        assert_eq!(typed_token("@", 1), Some((0, "")));
        assert_eq!(typed_token("@src/ch", 7), Some((0, "src/ch")));
        assert_eq!(typed_token("fix @Cargo", 10), Some((4, "Cargo")));
        assert_eq!(typed_token("see (@src/m", 11), Some((5, "src/m")));
        let multiline = "посмотри\n@src";
        assert_eq!(
            typed_token(multiline, multiline.len()),
            Some(("посмотри\n".len(), "src"))
        );
        assert_eq!(
            typed_token("see @app/[id]/page", 18),
            Some((4, "app/[id]/page"))
        );
        // Quoted paths allow spaces while open.
        assert_eq!(typed_token("read @\"my notes", 15), Some((5, "my notes")));
        assert_eq!(
            typed_token("see @\"done.md\" and @src", 23),
            Some((19, "src"))
        );
        assert_eq!(typed_token("see @\"done.md\" ", 15), None);
        // Not triggered inside emails, paths, or when editing the middle of a word.
        assert_eq!(typed_token("email user@example.com", 22), None);
        assert_eq!(typed_token("path/@foo", 9), None);
        assert_eq!(typed_token("@Cargo.toml", 4), None);
        assert_eq!(typed_token("@Cargo.toml next", 16), None);
        assert_eq!(typed_token("hello", 5), None);
    }

    #[test]
    fn formats_files_and_folders_with_quoting_when_needed() {
        let file = MentionEntry::new("src/chat.rs".into(), false);
        let dir = MentionEntry::new("src/chat".into(), true);
        let spaced_file = MentionEntry::new("docs/my notes.md".into(), false);
        let spaced_dir = MentionEntry::new("docs/my folder".into(), true);

        assert_eq!(format_insertion(&file), "@src/chat.rs ");
        assert_eq!(format_insertion(&dir), "@src/chat/");
        assert_eq!(format_insertion(&spaced_file), "@\"docs/my notes.md\" ");
        assert_eq!(format_insertion(&spaced_dir), "@\"docs/my folder/");
    }

    #[test]
    fn ranks_prefix_matches_before_substring_and_fuzzy() {
        let entries = sample_entries();
        let names = |query| -> Vec<String> {
            matching(&entries, query)
                .into_iter()
                .map(|index| entries[index].path.to_string())
                .collect()
        };

        // Empty query puts shallow items first, folders before files.
        assert_eq!(names("")[..4], ["docs/", "src/", "Cargo.toml", "README.md"]);
        // Basename prefix puts `src/chat/` and `src/chat.rs` first.
        assert_eq!(names("chat")[..2], ["src/chat/", "src/chat.rs"]);
        // Path prefix finds entries inside `src/chat/`.
        assert!(names("src/chat/").contains(&"src/chat/slash.rs".to_string()));
        // Backslashes normalize to `/` for Windows-style typing.
        assert!(names("src\\chat\\sl").contains(&"src/chat/slash.rs".to_string()));
        // Fuzzy subsequence finds nested files.
        assert_eq!(names("s/c/sl")[0], "src/chat/slash.rs");
        // No match yields empty list.
        assert!(names("zzzzz").is_empty());
    }

    #[test]
    fn walk_directory_skips_noise_folders_and_lists_files_and_dirs() {
        let root = std::env::temp_dir().join(format!("pi-gpui-mention-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
        fs::create_dir_all(root.join(".git/objects")).unwrap();
        fs::write(root.join("README.md"), "hi").unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("node_modules/pkg/index.js"), "").unwrap();
        fs::write(root.join(".git/objects/abc"), "").unwrap();

        let (files, dirs) = walk_directory(&root);
        let entries = build_entries(files, dirs);
        let paths: Vec<&str> = entries.iter().map(|entry| entry.path.as_ref()).collect();
        assert_eq!(paths, vec!["src/", "README.md", "src/main.rs"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn finds_mention_ranges_without_emails_or_trailing_punctuation() {
        fn extract(text: &str) -> Vec<&str> {
            find_mentions(text)
                .into_iter()
                .map(|range| &text[range])
                .collect()
        }
        assert_eq!(
            extract("Fix @src/chat.rs, and check (@README.md)."),
            vec!["@src/chat.rs", "@README.md"]
        );
        assert_eq!(
            extract("Read @\"docs/my notes.md\" and @app/[id]/page.tsx!"),
            vec!["@\"docs/my notes.md\"", "@app/[id]/page.tsx"]
        );
        assert_eq!(extract("Edit (@app/[id])"), vec!["@app/[id]"]);
        assert_eq!(extract("Typing @\"my notes"), vec!["@\"my notes"]);
        assert_eq!(extract("привет @src/chat.rs 你好"), vec!["@src/chat.rs"]);
        assert!(extract("Email user@example.com or bare @ or @\"\" or @@foo").is_empty());
        assert_eq!(parse_mention_path("@src/chat.rs"), "src/chat.rs");
        assert_eq!(
            parse_mention_path("@\"docs/my notes.md\""),
            "docs/my notes.md"
        );
    }
}

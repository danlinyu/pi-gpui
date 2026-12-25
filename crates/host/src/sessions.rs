//! pi's session files: where they live and short summaries of them, for the
//! app and the host. Read-only, and it blocks on the filesystem.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

const TITLE_MAX_CHARS: usize = 80;

/// Makes a message readable for a title (the app shortens attachment paths).
pub type Display<'a> = &'a dyn Fn(&str) -> String;

#[derive(Clone, Debug)]
pub struct SessionSummary {
    pub path: PathBuf,
    pub title: String,
    pub modified: SystemTime,
}

/// How a setup runs pi (see `setups.rs`). Empty for the default setup: the
/// pi found on the system, with its own agent directory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Launch {
    /// The machine pi runs on, as in `ssh <host>`; `None` for this one. The
    /// paths below are then paths there.
    pub host: Option<String>,
    /// The pi to run instead of the one found on the system.
    pub executable: Option<PathBuf>,
    /// pi's config directory (accounts, settings, extensions, sessions)
    /// instead of `~/.pi/agent`.
    pub agent_dir: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    /// More arguments for the pi of a session.
    pub args: Vec<String>,
}

impl Launch {
    /// The agent directory pi uses with this launch: the setup's, else the
    /// one the environment names, else `~/.pi/agent`.
    pub fn agent_directory(&self) -> Option<PathBuf> {
        self.agent_dir
            .clone()
            .or_else(|| self.variable("PI_CODING_AGENT_DIR").map(PathBuf::from))
            .or_else(|| home_directory().map(|home| home.join(".pi/agent")))
    }

    /// A variable as pi will see it: the setup's own, else the app's.
    pub fn variable(&self, name: &str) -> Option<OsString> {
        self.env
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| OsString::from(value))
            .or_else(|| std::env::var_os(name))
    }
}

/// The session folders of every launch, without repeats, in their order.
pub fn directories(workspace: &Path, launches: &[Launch]) -> Vec<PathBuf> {
    let mut directories = Vec::new();
    for launch in launches {
        for directory in session_directories_of(workspace, launch) {
            if !directories.contains(&directory) {
                directories.push(directory);
            }
        }
    }
    directories
}

/// Every session file in `directories` with its time of change.
pub fn files_in(directories: &[PathBuf]) -> Vec<(PathBuf, SystemTime)> {
    let mut seen = HashSet::new();
    let mut files = Vec::new();
    for directory in directories {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_none_or(|extension| extension != "jsonl")
            {
                continue;
            }
            let Ok(modified) = entry.metadata().and_then(|metadata| metadata.modified()) else {
                continue;
            };
            if seen.insert(path.clone()) {
                files.push((path, modified));
            }
        }
    }
    files
}

/// The most recently modified sessions whose header `cwd` is `workspace`.
/// Sessions without a user message and without a name are skipped: pi creates
/// them, but there is nothing to resume.
pub fn list(
    workspace: &Path,
    launches: &[Launch],
    limit: usize,
    display: Display,
) -> Vec<SessionSummary> {
    let mut candidates = files_in(&directories(workspace, launches));
    candidates.sort_by(|left, right| right.1.cmp(&left.1));
    candidates
        .into_iter()
        .filter_map(|(path, modified)| {
            let title = read_title(&path, workspace, display)?;
            Some(SessionSummary {
                path,
                title,
                modified,
            })
        })
        .take(limit)
        .collect()
}

/// Where a pi started with `launch` keeps the sessions of `workspace`.
pub fn session_directories_of(workspace: &Path, launch: &Launch) -> Vec<PathBuf> {
    let agent_directory = launch.agent_directory();

    let base = launch
        .variable("PI_CODING_AGENT_SESSION_DIR")
        .map(PathBuf::from)
        .or_else(|| setting_session_dir(&workspace.join(".pi/settings.json")))
        .or_else(|| {
            agent_directory
                .as_ref()
                .and_then(|directory| setting_session_dir(&directory.join("settings.json")))
        })
        .or_else(|| agent_directory.map(|directory| directory.join("sessions")));

    let Some(base) = base else {
        return Vec::new();
    };
    let base = if base.is_relative() {
        workspace.join(base)
    } else {
        base
    };
    vec![base.join(encode_workspace(workspace)), base]
}

pub fn setting_session_dir(settings_path: &Path) -> Option<PathBuf> {
    let settings: Value = serde_json::from_slice(&fs::read(settings_path).ok()?).ok()?;
    settings["sessionDir"].as_str().map(PathBuf::from)
}

/// `/Users/me/project` → `--Users-me-project--`, as documented in pi's session format.
pub fn encode_workspace(workspace: &Path) -> String {
    let path = workspace.to_string_lossy();
    let trimmed = path.trim_start_matches(['/', '\\']);
    format!("--{}--", trimmed.replace(['/', '\\', ':'], "-"))
}

/// Session name if one was set, otherwise the first user message. Only lines
/// that can matter are parsed as JSON, so large sessions stay cheap to scan.
pub fn read_title(path: &Path, workspace: &Path, display: Display) -> Option<String> {
    let mut reader = BufReader::new(File::open(path).ok()?);
    let mut line = Vec::new();

    reader.read_until(b'\n', &mut line).ok()?;
    let header: Value = serde_json::from_slice(trim_line(&line)).ok()?;
    if header["type"] != "session" || !same_directory(header["cwd"].as_str()?, workspace) {
        return None;
    }

    let mut first_user_text: Option<String> = None;
    let mut session_name: Option<String> = None;
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let text = trim_line(&line);
        let is_session_info = contains(text, br#""type":"session_info""#);
        let is_user_message = first_user_text.is_none() && contains(text, br#""role":"user""#);
        if !is_session_info && !is_user_message {
            continue;
        }
        let Ok(entry) = serde_json::from_slice::<Value>(text) else {
            continue;
        };
        if entry["type"] == "session_info" {
            // The latest entry wins; an absent name clears an earlier one.
            session_name = entry["name"]
                .as_str()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string);
        } else if entry["type"] == "message" && entry["message"]["role"] == "user" {
            first_user_text = Some(message_text(&entry["message"]));
        }
    }

    let title = session_name.or(first_user_text.map(|text| typed_text(&text)))?;
    Some(one_line(&display(&title), TITLE_MAX_CHARS))
}

pub fn message_text(message: &Value) -> String {
    if let Some(text) = message["content"].as_str() {
        return text.to_string();
    }
    message["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The skills a sent message loads and the text after them. pi keeps a
/// message that used `/skill:name` with the skill's instructions in front,
/// each in a `<skill name="…" location="…">…</skill>` block.
pub fn split_skill_blocks(text: &str) -> (Vec<&str>, &str) {
    let mut names = Vec::new();
    let mut rest = text;
    loop {
        let Some(after) = rest.trim_start().strip_prefix("<skill name=\"") else {
            break;
        };
        let (Some(name_end), Some(block_end)) = (after.find('"'), after.find("\n</skill>")) else {
            break;
        };
        if name_end > block_end {
            break;
        }
        names.push(&after[..name_end]);
        rest = &after[block_end + "\n</skill>".len()..];
    }
    if names.is_empty() {
        (names, text)
    } else {
        (names, rest.trim_start())
    }
}

/// A sent message as it was typed: the skill instructions in front become
/// `/skill:name` again, unless the text already names the skill.
pub fn typed_text(text: &str) -> String {
    let (skills, rest) = split_skill_blocks(text);
    let mut typed = String::new();
    for skill in skills {
        let command = format!("/skill:{skill}");
        if !rest.contains(&command) {
            typed.push_str(&command);
            typed.push(' ');
        }
    }
    typed.push_str(rest);
    typed.trim_end().to_string()
}

pub fn one_line(text: &str, limit: usize) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    match line.char_indices().nth(limit) {
        Some((index, _)) => format!("{}…", &line[..index]),
        None => line.to_string(),
    }
}

pub fn home_directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let variable = "USERPROFILE";
    #[cfg(not(target_os = "windows"))]
    let variable = "HOME";
    std::env::var_os(variable).map(PathBuf::from)
}

pub fn same_directory(cwd: &str, workspace: &Path) -> bool {
    let cwd = Path::new(cwd);
    cwd == workspace || canonical(cwd).is_ok_and(|cwd| cwd == workspace)
}

pub fn trim_line(line: &[u8]) -> &[u8] {
    let mut end = line.len();
    while end > 0 && matches!(line[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    &line[..end]
}

pub fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// `path` with its symlinks resolved, written the way the rest of the system
/// writes it. On Windows `canonicalize` answers in the verbatim form,
/// `\\?\C:\Users\me`: pi names its session folders after the plain path,
/// and `cmd.exe` cannot work in a verbatim one.
pub fn canonical(path: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    path.canonicalize()
        .map(|path| without_verbatim_prefix(&path))
}

/// The path without Windows' verbatim prefix; any other path, and every path
/// on other systems, comes back as it is. Also for paths saved by versions
/// that kept the prefix.
pub fn without_verbatim_prefix(path: &std::path::Path) -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(plain) = path.to_str().and_then(strip_verbatim) {
        return std::path::PathBuf::from(plain);
    }
    path.to_path_buf()
}

/// `\\?\C:\Users\me` → `C:\Users\me`, `\\?\UNC\server\share` → `\\server\share`.
#[cfg(any(target_os = "windows", test))]
pub fn strip_verbatim(text: &str) -> Option<String> {
    let rest = text.strip_prefix(r"\\?\")?;
    Some(match rest.strip_prefix(r"UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => rest.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verbatim_prefix_comes_off_a_windows_path() {
        assert_eq!(
            strip_verbatim(r"\\?\C:\Users\JC").as_deref(),
            Some(r"C:\Users\JC")
        );
        assert_eq!(
            strip_verbatim(r"\\?\UNC\server\share\project").as_deref(),
            Some(r"\\server\share\project")
        );
        assert_eq!(strip_verbatim(r"C:\Users\JC"), None);
        assert_eq!(strip_verbatim(r"\\server\share"), None);
        assert_eq!(strip_verbatim("/Users/me"), None);
    }

    /// The folder pi keeps a project's sessions in is named after this path.
    #[cfg(target_os = "windows")]
    #[test]
    fn a_canonical_path_is_a_plain_one() {
        let path = canonical(&std::env::temp_dir()).unwrap();
        assert!(!path.to_string_lossy().starts_with(r"\\?\"), "{path:?}");
        assert!(path.is_dir());
    }
}

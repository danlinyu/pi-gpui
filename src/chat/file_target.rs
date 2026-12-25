//! The files a message names that open in the app on a click: `@file`
//! mentions and the path of a `read`, `write` or `edit` call.

use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use super::mention;
use crate::remote_path;
use crate::sessions;

/// A path as pi or the user wrote it, and the line to show in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FileTarget {
    path: String,
    line: Option<u32>,
}

/// What a [`FileTarget`] is on disk.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum FoundTarget {
    File { path: PathBuf, line: Option<u32> },
    Folder(PathBuf),
    Missing(PathBuf),
}

impl FileTarget {
    /// The file of a `read`, `write` or `edit` call; a `read` of a part of
    /// the file goes to its first line.
    pub(super) fn from_tool(tool: &str, args: &Value) -> Option<Self> {
        if !matches!(tool, "read" | "write" | "edit") {
            return None;
        }
        let path = args["path"].as_str().or(args["file_path"].as_str())?;
        let line = (tool == "read").then(|| line_number(&args["offset"]));
        Self::new(path, line.flatten())
    }

    /// The file of an `@path` or `@"path with spaces"` mention.
    pub(super) fn from_mention(token: &str) -> Option<Self> {
        Self::new(mention::parse_mention_path(token), None)
    }

    fn new(path: &str, line: Option<u32>) -> Option<Self> {
        (!path.trim().is_empty()).then(|| Self {
            path: path.to_string(),
            line,
        })
    }

    /// A finished `edit` reports the first line it changed.
    pub(super) fn set_changed_line(&mut self, details: &Value) {
        if let Some(line) = line_number(&details["firstChangedLine"]) {
            self.line = Some(line);
        }
    }

    /// Looks for the file on disk, so never on the UI thread. The path as
    /// written wins over one with a `:line` cut off.
    pub(super) fn find(&self, workspace: &Path) -> FoundTarget {
        for (path, line) in self.candidates(workspace) {
            match crate::place::metadata(&path) {
                Ok(metadata) if metadata.is_dir => return FoundTarget::Folder(path),
                Ok(_) => return FoundTarget::File { path, line },
                // The file tab says why it cannot be read.
                Err(error) if error.kind() == ErrorKind::PermissionDenied => {
                    return FoundTarget::File { path, line };
                }
                Err(_) => {}
            }
        }
        FoundTarget::Missing(resolve(&self.path, workspace))
    }

    /// The path as written, then without `:12`, `:10-40` or `:12:5`.
    fn candidates(&self, workspace: &Path) -> Vec<(PathBuf, Option<u32>)> {
        let mut candidates = vec![(resolve(&self.path, workspace), self.line)];
        let mut path = self.path.as_str();
        for _ in 0..2 {
            let Some((shorter, line)) = split_line(path) else {
                break;
            };
            path = shorter;
            candidates.push((resolve(path, workspace), Some(line)));
        }
        candidates
    }
}

/// A 1-based line number; models sometimes send numbers as text.
fn line_number(value: &Value) -> Option<u32> {
    let number = match value {
        Value::String(text) => text.trim().parse().ok()?,
        _ => value.as_u64()?,
    };
    u32::try_from(number).ok().filter(|line| *line > 0)
}

/// `src/a.rs:10-40` is `src/a.rs` and 10.
fn split_line(path: &str) -> Option<(&str, u32)> {
    let (path, lines) = path.rsplit_once(':')?;
    let (first, last) = lines.split_once('-').unwrap_or((lines, lines));
    last.parse::<u32>().ok()?;
    let line = first.parse().ok()?;
    (!path.is_empty()).then_some((path, line))
}

/// Where pi's tools look for `path`: `~` is the home folder and a relative
/// path starts in the project. `.` and `..` are resolved without the disk, so
/// one file has one tab.
fn resolve(path: &str, workspace: &Path) -> PathBuf {
    let shell_path = (cfg!(target_os = "windows") && !remote_path::is_remote(workspace))
        .then(|| windows_shell_path(path))
        .flatten();
    let path = shell_path.as_deref().unwrap_or(path);
    let in_home = path
        .strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with(std::path::is_separator))
        .and_then(|rest| {
            let rest = rest.trim_start_matches(std::path::is_separator);
            Some(sessions::home_of(workspace)?.join(rest))
        });
    // An absolute path of pi on another machine is a path there.
    let full = in_home.unwrap_or_else(|| {
        if remote_path::is_remote(workspace) && path.starts_with('/') {
            remote_path::beside(workspace, path)
        } else {
            workspace.join(path)
        }
    });
    let mut resolved = PathBuf::new();
    for component in full.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            component => resolved.push(component),
        }
    }
    resolved
}

/// `/c/work/a.rs` (Git Bash) and `/mnt/c/…` (WSL) as `C:\work\a.rs`, like
/// pi does on Windows.
fn windows_shell_path(path: &str) -> Option<String> {
    let rest = path.strip_prefix('/')?;
    let rest = rest
        .strip_prefix("mnt/")
        .or_else(|| rest.strip_prefix("cygdrive/"))
        .unwrap_or(rest);
    let (drive, rest) = rest.split_once('/').unwrap_or((rest, ""));
    let is_drive = drive.len() == 1 && drive.starts_with(|c: char| c.is_ascii_alphabetic());
    (is_drive && !path.contains('\\'))
        .then(|| format!("{}:\\{}", drive.to_uppercase(), rest.replace('/', "\\")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn target(path: &str, line: Option<u32>) -> FileTarget {
        FileTarget::new(path, line).unwrap()
    }

    #[test]
    fn file_tools_name_their_file_and_line() {
        let from = |tool, args| FileTarget::from_tool(tool, &args);
        assert_eq!(
            from(
                "read",
                json!({ "path": "src/a.rs", "offset": 10, "limit": 40 })
            ),
            Some(target("src/a.rs", Some(10)))
        );
        assert_eq!(
            from("read", json!({ "path": "src/a.rs", "offset": "10" })),
            Some(target("src/a.rs", Some(10)))
        );
        assert_eq!(
            from("read", json!({ "path": "src/a.rs", "offset": null })),
            Some(target("src/a.rs", None))
        );
        assert_eq!(
            from("write", json!({ "file_path": "src/a.rs", "content": "" })),
            Some(target("src/a.rs", None))
        );
        assert_eq!(from("bash", json!({ "path": "src/a.rs" })), None);
        assert_eq!(from("read", json!({ "path": "  " })), None);
        assert_eq!(from("read", Value::Null), None);

        let mut edit = from("edit", json!({ "path": "src/a.rs" })).unwrap();
        edit.set_changed_line(&Value::Null);
        assert_eq!(edit, target("src/a.rs", None));
        edit.set_changed_line(&json!({ "diff": "", "firstChangedLine": 7 }));
        assert_eq!(edit, target("src/a.rs", Some(7)));
    }

    #[test]
    fn mentions_name_their_file() {
        assert_eq!(
            FileTarget::from_mention("@\"docs/my notes.md\""),
            Some(target("docs/my notes.md", None))
        );
        assert_eq!(FileTarget::from_mention("@"), None);
    }

    #[test]
    fn line_suffixes_are_cut_off_after_the_path_as_written() {
        let workspace = std::env::temp_dir().join("project");
        let candidates = |path: &str| target(path, None).candidates(&workspace);
        let file = workspace.join("src").join("a.rs");
        let at = |suffix: &str, line| {
            let path = workspace.join("src").join(format!("a.rs{suffix}"));
            (path, line)
        };
        assert_eq!(candidates("src/a.rs"), [at("", None)]);
        assert_eq!(
            candidates("src/a.rs:10-40"),
            [at(":10-40", None), at("", Some(10))]
        );
        assert_eq!(
            candidates("src/a.rs:12:5"),
            [at(":12:5", None), at(":12", Some(5)), at("", Some(12))]
        );
        assert_eq!(candidates("src/a.rs:x"), [at(":x", None)]);
        assert_eq!(candidates("src/a.rs:-"), [at(":-", None)]);
        // The same file however it is written.
        assert_eq!(resolve("./src/../src/a.rs", &workspace), file);
        assert_eq!(resolve("src/", &workspace), workspace.join("src"));
        assert_eq!(resolve(&file.to_string_lossy(), Path::new("other")), file);
    }

    #[test]
    fn tilde_is_the_home_folder_only_on_its_own() {
        let home = sessions::home_directory().unwrap();
        let workspace = std::env::temp_dir();
        assert_eq!(resolve("~/a.rs", &workspace), home.join("a.rs"));
        assert_eq!(resolve("~", &workspace), home);
        assert_eq!(resolve("~backup", &workspace), workspace.join("~backup"));
    }

    #[test]
    fn windows_shell_paths_get_their_drive() {
        let native = |path: &str| windows_shell_path(path);
        assert_eq!(native("/c/work/a.rs").as_deref(), Some("C:\\work\\a.rs"));
        assert_eq!(native("/mnt/d/a.rs").as_deref(), Some("D:\\a.rs"));
        assert_eq!(native("/c").as_deref(), Some("C:\\"));
        assert_eq!(native("/etc/hosts"), None);
        assert_eq!(native("C:\\work\\a.rs"), None);
        assert_eq!(native("//server/c"), None);
    }

    #[test]
    fn targets_are_found_on_disk() {
        let root = std::env::temp_dir().join(format!("pi-gpui-target-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/a.rs"), "one\ntwo\n").unwrap();
        let find = |path: &str| target(path, None).find(&root);
        let file = |line| FoundTarget::File {
            path: root.join("src").join("a.rs"),
            line,
        };
        assert_eq!(find("src/a.rs"), file(None));
        assert_eq!(find("src/a.rs:2"), file(Some(2)));
        assert_eq!(target("src/a.rs", Some(2)).find(&root), file(Some(2)));
        assert_eq!(find("src/"), FoundTarget::Folder(root.join("src")));
        assert_eq!(
            find("src/b.rs"),
            FoundTarget::Missing(root.join("src").join("b.rs"))
        );
        // A file whose name ends like a line number is that file. Windows has
        // no `:` in file names.
        #[cfg(not(target_os = "windows"))]
        {
            let odd = root.join("src").join("a.rs:2");
            std::fs::write(&odd, "x").unwrap();
            assert_eq!(
                find("src/a.rs:2"),
                FoundTarget::File {
                    path: odd,
                    line: None
                }
            );
        }
        std::fs::remove_dir_all(&root).ok();
    }
}

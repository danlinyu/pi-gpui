//! Lightweight anonymous Git file checkpoints per user turn.
//!
//! Snapshots are captured with `git add -A` + `git write-tree` against a
//! temporary `GIT_INDEX_FILE`, so the repository's real index, commits,
//! branches, and `.gitignore`d build artifacts are never touched.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_INDEX_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub root: PathBuf,
    pub tree_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointDiff {
    /// `(change_code, relative_path)` comparing checkpoint -> current worktree
    /// (`'A'` = added after checkpoint, `'M'` = modified, `'D'` = deleted).
    pub files: Vec<(char, String)>,
}

/// Captures an anonymous git tree snapshot of the working tree (tracked +
/// non-ignored untracked files). Returns `None` outside a git repository.
/// Blocking: always run on a background thread.
pub fn capture(workspace: &Path) -> Option<Checkpoint> {
    let root_str = git_stdout(workspace, &["rev-parse", "--show-toplevel"], None).ok()?;
    let root = PathBuf::from(root_str.trim());
    let tree_hash = snapshot_tree(&root).ok()?;
    Some(Checkpoint { root, tree_hash })
}

/// Computes which files changed between `checkpoint` and the current worktree.
/// Blocking: always run on a background thread.
pub fn diff_summary(checkpoint: &Checkpoint) -> Result<CheckpointDiff, String> {
    let current = snapshot_tree(&checkpoint.root)?;
    if current == checkpoint.tree_hash {
        return Ok(CheckpointDiff { files: Vec::new() });
    }
    let out = git_stdout(
        &checkpoint.root,
        &[
            "-c",
            "core.quotePath=false",
            "diff-tree",
            "-r",
            "--no-renames",
            "--name-status",
            "-z",
            &checkpoint.tree_hash,
            &current,
        ],
        None,
    )?;
    let files = parse_diff_tree_z(&out);
    Ok(CheckpointDiff { files })
}

/// Restores workspace files on disk to match `checkpoint` without altering the
/// repository's real `.git/index` or `.gitignore`d files.
/// Returns the number of changed files restored. Blocking.
pub fn restore(checkpoint: &Checkpoint) -> Result<usize, String> {
    let diff = diff_summary(checkpoint)?;
    if diff.files.is_empty() {
        return Ok(0);
    }
    let count = diff.files.len();

    // 1. Remove files that were created after the checkpoint.
    for (code, rel_path) in &diff.files {
        if *code == 'A' {
            let full = checkpoint.root.join(rel_path);
            if full.exists() && crate::platform::move_to_trash(&full).is_err() {
                if full.is_dir() {
                    fs::remove_dir_all(&full).map_err(|error| error.to_string())?;
                } else {
                    fs::remove_file(&full).map_err(|error| error.to_string())?;
                }
            }
        }
    }

    // 2. Restore modified/deleted files via a temporary index so real staging stays intact.
    let temp = TempIndex::new();
    git_stdout(
        &checkpoint.root,
        &["read-tree", &checkpoint.tree_hash],
        Some(&temp.path),
    )?;
    let mut to_checkout: Vec<&str> = diff
        .files
        .iter()
        .filter(|(code, _)| *code != 'A')
        .map(|(_, path)| path.as_str())
        .collect();
    if !to_checkout.is_empty() {
        let mut args = vec!["checkout-index", "-f", "--"];
        args.append(&mut to_checkout);
        git_stdout(&checkpoint.root, &args, Some(&temp.path))?;
    }
    Ok(count)
}

fn snapshot_tree(root: &Path) -> Result<String, String> {
    let temp = TempIndex::new();
    git_stdout(root, &["add", "-A"], Some(&temp.path))?;
    let hash = git_stdout(root, &["write-tree"], Some(&temp.path))?;
    Ok(hash.trim().to_string())
}

struct TempIndex {
    path: PathBuf,
}

impl TempIndex {
    fn new() -> Self {
        let seq = TEMP_INDEX_SEQ.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("pi-gpui-cp-{}-{seq}.index", std::process::id()));
        let _ = fs::remove_file(&path);
        Self { path }
    }
}

impl Drop for TempIndex {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn parse_diff_tree_z(output: &str) -> Vec<(char, String)> {
    let mut result = Vec::new();
    let mut parts = output.split('\0').filter(|part| !part.is_empty());
    while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
        if let Some(code) = status.chars().next() {
            result.push((code, path.to_string()));
        }
    }
    result
}

fn git_stdout(
    directory: &Path,
    args: &[&str],
    index_file: Option<&Path>,
) -> Result<String, String> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(directory)
        .args(args)
        .stdin(Stdio::null());
    if let Some(index) = index_file {
        command.env("GIT_INDEX_FILE", index);
    }
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("changes-could-not-run-git", error = error))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            t!("changes-git-exited-with", status = output.status)
        } else {
            stderr
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_and_restores_modified_deleted_and_added_files_without_touching_ignored() {
        let dir = std::env::temp_dir().join(format!("pi-gpui-cp-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        git_stdout(&dir, &["init"], None).unwrap();
        git_stdout(&dir, &["config", "user.email", "test@example.com"], None).unwrap();
        git_stdout(&dir, &["config", "user.name", "Test"], None).unwrap();
        fs::write(dir.join(".gitignore"), "ignored.log\n").unwrap();
        fs::write(dir.join("keep.txt"), "original\n").unwrap();
        fs::write(dir.join("delete_me.txt"), "still here\n").unwrap();
        git_stdout(
            &dir,
            &["add", ".gitignore", "keep.txt", "delete_me.txt"],
            None,
        )
        .unwrap();
        git_stdout(&dir, &["commit", "-m", "initial"], None).unwrap();
        fs::write(dir.join("ignored.log"), "build artifact\n").unwrap();

        let cp = capture(&dir).expect("checkpoint created");
        assert!(diff_summary(&cp).unwrap().files.is_empty());

        // Simulate agent edits: modify one, delete one, add one.
        fs::write(dir.join("keep.txt"), "mutated by agent\n").unwrap();
        fs::remove_file(dir.join("delete_me.txt")).unwrap();
        fs::write(dir.join("new_agent_file.txt"), "extra\n").unwrap();

        let diff = diff_summary(&cp).unwrap();
        assert_eq!(diff.files.len(), 3);

        let restored = restore(&cp).unwrap();
        assert_eq!(restored, 3);
        assert_eq!(
            fs::read_to_string(dir.join("keep.txt")).unwrap(),
            "original\n"
        );
        assert_eq!(
            fs::read_to_string(dir.join("delete_me.txt")).unwrap(),
            "still here\n"
        );
        assert!(!dir.join("new_agent_file.txt").exists());
        // Ignored files must survive untouched.
        assert_eq!(
            fs::read_to_string(dir.join("ignored.log")).unwrap(),
            "build artifact\n"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}

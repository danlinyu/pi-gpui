//! Isolated Git worktree sessions so parallel agents work on separate branches
//! without clobbering each other's files.
//!
//! All git calls run directly with separate arguments (never via a shell) and
//! must be called from a background thread.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const WORKTREES_DIR: &str = ".pi-worktrees";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeInfo {
    /// Root path of this linked worktree.
    pub path: PathBuf,
    /// Root path of the primary repository this worktree belongs to.
    pub main_repo: PathBuf,
    /// Branch checked out in this worktree (e.g. `pi-wt/session-1`).
    pub branch: String,
}

/// Creates a new linked git worktree under `<repo>/.pi-worktrees/<slug>` on a
/// fresh branch off `HEAD`. Adds `.pi-worktrees/` to `.git/info/exclude` so
/// the main repo's `git status` stays clean without touching `.gitignore`.
pub fn create_worktree(repo: &Path) -> Result<WorktreeInfo, String> {
    let root = git_stdout(repo, &["rev-parse", "--show-toplevel"])?;
    let main_repo = canonical_or_self(PathBuf::from(root.trim()));
    // Make sure the repo has at least one commit (`HEAD`).
    git_stdout(&main_repo, &["rev-parse", "--verify", "--quiet", "HEAD"])
        .map_err(|_| t!("worktree-needs-commit"))?;

    let common_dir = resolve_git_path(&main_repo, "--git-common-dir")?;
    ensure_excluded(&common_dir);

    let container = main_repo.join(WORKTREES_DIR);
    fs::create_dir_all(&container).map_err(|error| error.to_string())?;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut slug = format!("wt-{stamp}");
    let mut counter = 1u32;
    while container.join(&slug).exists() {
        slug = format!("wt-{stamp}-{counter}");
        counter += 1;
    }
    let worktree_path = container.join(&slug);
    let branch = format!("pi-wt/{slug}");

    let path_str = worktree_path.to_string_lossy().into_owned();
    git_stdout(
        &main_repo,
        &["worktree", "add", "-b", &branch, &path_str, "HEAD"],
    )?;

    Ok(WorktreeInfo {
        path: canonical_or_self(worktree_path),
        main_repo,
        branch,
    })
}

/// Returns `Some(WorktreeInfo)` when `workspace` is inside a linked git worktree
/// (not the primary checkout).
pub fn inspect(workspace: &Path) -> Option<WorktreeInfo> {
    let top = git_stdout(workspace, &["rev-parse", "--show-toplevel"]).ok()?;
    let git_dir = resolve_git_path(workspace, "--git-dir").ok()?;
    let common_dir = resolve_git_path(workspace, "--git-common-dir").ok()?;
    if git_dir == common_dir {
        return None;
    }
    let main_repo = if common_dir.file_name().and_then(|n| n.to_str()) == Some(".git") {
        common_dir.parent()?.to_path_buf()
    } else {
        common_dir
    };
    let branch = git_stdout(workspace, &["symbolic-ref", "--short", "-q", "HEAD"])
        .or_else(|_| git_stdout(workspace, &["rev-parse", "--short", "HEAD"]))
        .ok()?
        .trim()
        .to_string();
    Some(WorktreeInfo {
        path: canonical_or_self(PathBuf::from(top.trim())),
        main_repo: canonical_or_self(main_repo),
        branch,
    })
}

/// Merges the worktree's branch back into the primary repository's current branch.
pub fn merge_back(info: &WorktreeInfo) -> Result<String, String> {
    let wt_status = git_stdout(&info.path, &["status", "--porcelain"])?;
    if !wt_status.trim().is_empty() {
        return Err(t!("worktree-commit-first"));
    }
    let main_status = git_stdout(&info.main_repo, &["status", "--porcelain"])?;
    if !main_status.trim().is_empty() {
        return Err(t!("worktree-main-dirty"));
    }
    let out = git_stdout(&info.main_repo, &["merge", "--no-edit", &info.branch])?;
    let summary = out
        .lines()
        .next()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .unwrap_or("Merged");
    Ok(t!(
        "worktree-merged",
        branch = info.branch,
        summary = summary
    ))
}

/// Removes a linked worktree (refusing if it has uncommitted changes) and
/// deletes its branch if already merged.
pub fn remove_worktree(info: &WorktreeInfo) -> Result<(), String> {
    let path_str = info.path.to_string_lossy().into_owned();
    git_stdout(&info.main_repo, &["worktree", "remove", &path_str])?;
    // Safe delete: keeps the branch if unmerged commits still exist.
    let _ = git_stdout(&info.main_repo, &["branch", "-d", &info.branch]);
    Ok(())
}

fn ensure_excluded(common_dir: &Path) {
    let info_dir = common_dir.join("info");
    let exclude = info_dir.join("exclude");
    let existing = fs::read_to_string(&exclude).unwrap_or_default();
    let entry = format!("{WORKTREES_DIR}/");
    if existing.lines().any(|line| line.trim() == entry) {
        return;
    }
    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&entry);
    updated.push('\n');
    if fs::create_dir_all(&info_dir).is_ok() {
        let _ = fs::write(&exclude, updated);
    }
}

fn resolve_git_path(workspace: &Path, flag: &str) -> Result<PathBuf, String> {
    let raw = git_stdout(workspace, &["rev-parse", flag])?;
    let p = PathBuf::from(raw.trim());
    let resolved = if p.is_absolute() {
        p
    } else {
        workspace.join(p)
    };
    Ok(canonical_or_self(resolved))
}

fn canonical_or_self(path: PathBuf) -> PathBuf {
    crate::platform::canonical(&path).unwrap_or(path)
}

fn git_stdout(directory: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(directory)
        .args(args)
        .stdin(Stdio::null());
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
    fn creates_inspects_merges_and_removes_git_worktree() {
        let dir = std::env::temp_dir().join(format!("pi-gpui-wt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        git_stdout(&dir, &["init"]).unwrap();
        git_stdout(&dir, &["config", "user.email", "test@example.com"]).unwrap();
        git_stdout(&dir, &["config", "user.name", "Test"]).unwrap();
        fs::write(dir.join("hello.txt"), "v1\n").unwrap();
        git_stdout(&dir, &["add", "hello.txt"]).unwrap();
        git_stdout(&dir, &["commit", "-m", "initial"]).unwrap();

        // Main checkout is not a linked worktree.
        assert_eq!(inspect(&dir), None);

        // Create worktree; main repo status must remain clean.
        let wt = create_worktree(&dir).unwrap();
        assert!(wt.path.is_dir());
        assert_eq!(
            git_stdout(&dir, &["status", "--porcelain"]).unwrap().trim(),
            ""
        );

        let inspected = inspect(&wt.path).expect("linked worktree detected");
        assert_eq!(inspected.branch, wt.branch);
        assert_eq!(inspected.main_repo, wt.main_repo);

        // Commit a change inside the worktree and merge back.
        fs::write(wt.path.join("hello.txt"), "v2\n").unwrap();
        git_stdout(&wt.path, &["add", "hello.txt"]).unwrap();
        git_stdout(&wt.path, &["commit", "-m", "update"]).unwrap();

        merge_back(&wt).unwrap();
        assert_eq!(fs::read_to_string(dir.join("hello.txt")).unwrap(), "v2\n");

        remove_worktree(&wt).unwrap();
        assert!(!wt.path.exists());

        let _ = fs::remove_dir_all(&dir);
    }
}

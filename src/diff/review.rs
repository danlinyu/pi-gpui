//! Milestone 5 Review & Ship helpers for the Changes panel:
//! - Inline review comments and structured agent review prompt generation
//! - Side-by-side (split) diff row pairing
//! - Single-hunk unified patch reconstruction and `git apply` stage/unstage/discard
//! - Branch diff (`merge-base..HEAD`) and remote ahead/behind + GitHub PR/CI lookup

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

use super::{DiffLine, FileDiff, FileStatus, LineKind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffViewMode {
    #[default]
    Unified,
    Split,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffScope {
    #[default]
    WorkingTree,
    Branch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentSide {
    Old,
    New,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewComment {
    pub id: u64,
    pub path: String,
    pub line: u32,
    pub side: CommentSide,
    pub code_snippet: String,
    pub body: String,
}

/// Formats collected inline review comments into a structured prompt ready to
/// send directly to the active `pi` chat session.
pub fn format_review_prompt(comments: &[ReviewComment], branch_scope: bool) -> String {
    if comments.is_empty() {
        return String::new();
    }
    let mut out = String::from(if branch_scope {
        "Please address these inline code review comments on my branch changes:\n\n"
    } else {
        "Please address these inline code review comments on my current git changes:\n\n"
    });
    let mut by_file: Vec<(&str, Vec<&ReviewComment>)> = Vec::new();
    for comment in comments {
        if let Some((_, list)) = by_file.iter_mut().find(|(path, _)| *path == comment.path) {
            list.push(comment);
        } else {
            by_file.push((&comment.path, vec![comment]));
        }
    }
    for (path, list) in by_file {
        let mention = if path.contains(char::is_whitespace) {
            format!("@\"{path}\"")
        } else {
            format!("@{path}")
        };
        out.push_str(&format!("### {mention}\n"));
        for comment in list {
            let side_note = match comment.side {
                CommentSide::Old => format!("line {} (removed)", comment.line),
                CommentSide::New => format!("line {}", comment.line),
            };
            let snippet = comment.code_snippet.trim();
            if snippet.is_empty() {
                out.push_str(&format!("- **{side_note}**: {}\n", comment.body.trim()));
            } else {
                let compact = if snippet.len() > 120 {
                    let mut end = 120;
                    while end > 0 && !snippet.is_char_boundary(end) {
                        end -= 1;
                    }
                    format!("{}…", &snippet[..end])
                } else {
                    snippet.to_string()
                };
                out.push_str(&format!(
                    "- **{side_note}** (`{}`): {}\n",
                    compact.replace('`', "'"),
                    comment.body.trim()
                ));
            }
        }
        out.push('\n');
    }
    out.push_str("Make the requested edits directly and summarize what you changed.");
    out
}

/// One row of a side-by-side (split) diff view, referencing indices in `FileDiff::lines`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitRow {
    Hunk {
        line_index: usize,
        hunk_index: usize,
    },
    Pair {
        left: Option<usize>,
        right: Option<usize>,
    },
}

/// Pairs unified `DiffLine`s into aligned left (old) / right (new) rows.
pub fn pair_split_rows(lines: &[DiffLine]) -> Vec<SplitRow> {
    let mut rows = Vec::with_capacity(lines.len());
    let mut index = 0;
    let mut hunk_index = 0;
    while index < lines.len() {
        match lines[index].kind {
            LineKind::Hunk => {
                rows.push(SplitRow::Hunk {
                    line_index: index,
                    hunk_index,
                });
                hunk_index += 1;
                index += 1;
            }
            LineKind::Context => {
                rows.push(SplitRow::Pair {
                    left: Some(index),
                    right: Some(index),
                });
                index += 1;
            }
            LineKind::Removed | LineKind::Added => {
                let mut removed = Vec::new();
                let mut added = Vec::new();
                while index < lines.len() {
                    match lines[index].kind {
                        LineKind::Removed => {
                            removed.push(index);
                            index += 1;
                        }
                        LineKind::Added => {
                            added.push(index);
                            index += 1;
                        }
                        _ => break,
                    }
                }
                let count = removed.len().max(added.len());
                for slot in 0..count {
                    rows.push(SplitRow::Pair {
                        left: removed.get(slot).copied(),
                        right: added.get(slot).copied(),
                    });
                }
            }
        }
    }
    rows
}

/// Byte/line span of one `@@ ... @@` hunk within `FileDiff::lines`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HunkSpan {
    pub hunk_index: usize,
    pub start: usize,
    pub end: usize,
}

/// Finds all hunk spans in a `FileDiff::lines` slice.
pub fn hunk_spans(lines: &[DiffLine]) -> Vec<HunkSpan> {
    let mut starts = Vec::new();
    for (ix, line) in lines.iter().enumerate() {
        if line.kind == LineKind::Hunk {
            starts.push(ix);
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(hunk_index, &start)| {
            let end = starts.get(hunk_index + 1).copied().unwrap_or(lines.len());
            HunkSpan {
                hunk_index,
                start,
                end,
            }
        })
        .collect()
}

/// Reconstructs a self-contained unified git patch for a single hunk so it can
/// be passed to `git apply --cached`, `git apply --cached -R`, or `git apply -R`.
pub fn build_single_hunk_patch(file: &FileDiff, hunk_index: usize) -> Option<String> {
    if file.binary || matches!(file.status, FileStatus::Untracked | FileStatus::Renamed) {
        return None;
    }
    let spans = hunk_spans(&file.lines);
    let span = spans.get(hunk_index)?;
    let hunk_header = &file.lines[span.start];
    if hunk_header.kind != LineKind::Hunk {
        return None;
    }

    let old_path = file.old_path.as_deref().unwrap_or(&file.path);
    let mut patch = String::new();
    patch.push_str(&format!("diff --git a/{old_path} b/{}\n", file.path));
    match file.status {
        FileStatus::Added => {
            patch.push_str("--- /dev/null\n");
            patch.push_str(&format!("+++ b/{}\n", file.path));
        }
        FileStatus::Deleted => {
            patch.push_str(&format!("--- a/{old_path}\n"));
            patch.push_str("+++ /dev/null\n");
        }
        _ => {
            patch.push_str(&format!("--- a/{old_path}\n"));
            patch.push_str(&format!("+++ b/{}\n", file.path));
        }
    }
    patch.push_str(&hunk_header.text);
    patch.push('\n');
    for line in &file.lines[span.start + 1..span.end] {
        let prefix = match line.kind {
            LineKind::Context => ' ',
            LineKind::Added => '+',
            LineKind::Removed => '-',
            LineKind::Hunk => continue,
        };
        patch.push(prefix);
        patch.push_str(&line.text);
        patch.push('\n');
    }
    Some(patch)
}

/// Pipes a unified patch into `git apply` with `args` in a local repository.
pub fn apply_patch_stdin(root: &Path, args: &[&str], patch: &str) -> Result<(), String> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .arg("apply")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::platform::hide_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not run git apply: {error}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(patch.as_bytes())
            .map_err(|error| format!("Could not write patch to git apply: {error}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("git apply failed: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("git apply exited with {}", output.status)
        } else {
            stderr
        });
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunkAction {
    Stage,
    Unstage,
    Discard,
}

/// Applies a single hunk stage/unstage/discard operation in a local repository.
pub fn run_hunk_action(
    root: &Path,
    file: &FileDiff,
    hunk_index: usize,
    action: HunkAction,
) -> Result<(), String> {
    let patch = build_single_hunk_patch(file, hunk_index)
        .ok_or_else(|| "Could not build patch for this hunk.".to_string())?;
    match action {
        HunkAction::Stage => {
            apply_patch_stdin(root, &["--cached", "--unidiff-zero", "--recount"], &patch)
        }
        HunkAction::Unstage => apply_patch_stdin(
            root,
            &["--cached", "-R", "--unidiff-zero", "--recount"],
            &patch,
        ),
        HunkAction::Discard => {
            // Try working-tree revert first; if the hunk was already staged, revert index + tree.
            if file.staged && !file.unstaged {
                apply_patch_stdin(
                    root,
                    &["--index", "-R", "--unidiff-zero", "--recount"],
                    &patch,
                )
            } else {
                apply_patch_stdin(root, &["-R", "--unidiff-zero", "--recount"], &patch).or_else(
                    |_| {
                        apply_patch_stdin(
                            root,
                            &["--index", "-R", "--unidiff-zero", "--recount"],
                            &patch,
                        )
                    },
                )
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitHubRemote {
    /// Target repository owner (prefers `upstream` when working in a fork).
    pub target_owner: String,
    /// Target repository name.
    pub target_repo: String,
    /// Fork/origin owner pushing the head branch.
    pub head_owner: String,
    /// Fork/origin repo name.
    pub head_repo: String,
}

impl GitHubRemote {
    pub fn compare_url(&self, base_branch: &str, branch: &str) -> String {
        if self.target_owner.eq_ignore_ascii_case(&self.head_owner)
            && self.target_repo.eq_ignore_ascii_case(&self.head_repo)
        {
            format!(
                "https://github.com/{}/{}/compare/{}...{}?expand=1",
                self.target_owner, self.target_repo, base_branch, branch
            )
        } else {
            format!(
                "https://github.com/{}/{}/compare/{}...{}:{}:{}?expand=1",
                self.target_owner,
                self.target_repo,
                base_branch,
                self.head_owner,
                self.head_repo,
                branch
            )
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CiCheckState {
    Passed,
    Pending,
    Failed,
    Neutral,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiCheck {
    pub name: String,
    pub state: CiCheckState,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequestInfo {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub state: String,
    pub checks: Vec<CiCheck>,
}

impl PullRequestInfo {
    pub fn check_counts(&self) -> (usize, usize, usize) {
        let mut passed = 0;
        let mut pending = 0;
        let mut failed = 0;
        for check in &self.checks {
            match check.state {
                CiCheckState::Passed | CiCheckState::Neutral => passed += 1,
                CiCheckState::Pending => pending += 1,
                CiCheckState::Failed => failed += 1,
            }
        }
        (passed, pending, failed)
    }

    pub fn failing_checks(&self) -> Vec<&CiCheck> {
        self.checks
            .iter()
            .filter(|check| check.state == CiCheckState::Failed)
            .collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShipInfo {
    pub upstream_branch: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub base_branch: Option<String>,
    pub branch_commits_ahead: usize,
    pub github: Option<GitHubRemote>,
    pub head_sha: Option<String>,
    pub gh_available: bool,
}

/// Parses a GitHub remote URL (`git@github.com:o/r.git`, `https://github.com/o/r`,
/// `ssh://git@github.com/o/r.git`) into `(owner, repo)`.
pub fn parse_github_url(url: &str) -> Option<(String, String)> {
    let trimmed = url.trim().trim_end_matches('/');
    let rest = trimmed
        .strip_prefix("git@github.com:")
        .or_else(|| trimmed.strip_prefix("ssh://git@github.com/"))
        .or_else(|| trimmed.strip_prefix("https://github.com/"))
        .or_else(|| trimmed.strip_prefix("http://github.com/"))?;
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let mut parts = rest.split('/');
    let owner = parts.next()?.trim();
    let repo = parts.next()?.trim();
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner.to_string(), repo.to_string()))
}

/// Parses `git rev-list --left-right --count @{u}...HEAD` (`behind\tahead`).
pub fn parse_ahead_behind(output: &str) -> (usize, usize) {
    let mut parts = output.split_whitespace();
    let behind = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let ahead = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (ahead, behind)
}

/// Resolves the best base branch reference for branch diff (`upstream/main`,
/// `origin/main`, `main`, `upstream/master`, `origin/master`, `master`).
pub fn detect_base_branch<F>(mut run_git: F) -> Option<String>
where
    F: FnMut(&[&str]) -> Option<String>,
{
    if let Some(sym) = run_git(&["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]) {
        let name = sym.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    for candidate in [
        "upstream/main",
        "origin/main",
        "main",
        "upstream/master",
        "origin/master",
        "master",
    ] {
        if run_git(&["rev-parse", "--verify", "--quiet", candidate]).is_some() {
            return Some(candidate.to_string());
        }
    }
    None
}

/// Strips leading remote prefix (`origin/main` -> `main`) for GitHub compare URLs.
pub fn short_branch_name(reference: &str) -> &str {
    reference
        .strip_prefix("upstream/")
        .or_else(|| reference.strip_prefix("origin/"))
        .unwrap_or(reference)
}

/// Loads local git ship metadata (ahead/behind, base branch, GitHub remotes) without network I/O.
pub fn load_ship_info(root: &Path, branch: Option<&str>) -> ShipInfo {
    let run = |args: &[&str]| -> Option<String> {
        super::git(root, args)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let upstream_branch = run(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]);
    let (ahead, behind) = if upstream_branch.is_some() {
        run(&["rev-list", "--left-right", "--count", "@{u}...HEAD"])
            .map(|out| parse_ahead_behind(&out))
            .unwrap_or((0, 0))
    } else {
        (0, 0)
    };
    let base_branch = detect_base_branch(run);
    let branch_commits_ahead = base_branch
        .as_deref()
        .and_then(|base| run(&["rev-list", "--count", &format!("{base}..HEAD")]))
        .and_then(|count| count.parse::<usize>().ok())
        .unwrap_or(0);
    let origin_gh = run(&["remote", "get-url", "origin"]).and_then(|u| parse_github_url(&u));
    let upstream_gh = run(&["remote", "get-url", "upstream"]).and_then(|u| parse_github_url(&u));
    let github = match (origin_gh, upstream_gh) {
        (Some((ho, hr)), Some((to, tr))) => Some(GitHubRemote {
            target_owner: to,
            target_repo: tr,
            head_owner: ho,
            head_repo: hr,
        }),
        (Some((o, r)), None) | (None, Some((o, r))) => Some(GitHubRemote {
            target_owner: o.clone(),
            target_repo: r.clone(),
            head_owner: o,
            head_repo: r,
        }),
        (None, None) => None,
    };
    let head_sha = run(&["rev-parse", "HEAD"]);
    let gh_available =
        !crate::remote_path::is_remote(root) && crate::pi::find_on_path("gh").is_some();
    let _ = branch;
    ShipInfo {
        upstream_branch,
        ahead,
        behind,
        base_branch,
        branch_commits_ahead,
        github,
        head_sha,
        gh_available,
    }
}

/// Fetches open PR and CI check status off-thread, using `gh` CLI when available
/// or falling back to GitHub's REST API via `curl` for public repositories.
pub fn fetch_pr_status(root: &Path, branch: &str, ship: &ShipInfo) -> Option<PullRequestInfo> {
    if crate::remote_path::is_remote(root) {
        return None;
    }
    if ship.gh_available
        && let Some(pr) = fetch_pr_via_gh(root)
    {
        return Some(pr);
    }
    let gh = ship.github.as_ref()?;
    fetch_pr_via_github_api(gh, branch)
}

fn fetch_pr_via_gh(root: &Path) -> Option<PullRequestInfo> {
    let mut command = Command::new("gh");
    command.current_dir(root).args([
        "pr",
        "view",
        "--json",
        "number,title,url,state,statusCheckRollup",
    ]);
    crate::platform::hide_console(&mut command);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let json: Value = serde_json::from_slice(&output.stdout).ok()?;
    parse_gh_pr_json(&json)
}

/// Parses `gh pr view --json number,title,url,state,statusCheckRollup`.
pub fn parse_gh_pr_json(json: &Value) -> Option<PullRequestInfo> {
    let number = json["number"].as_u64()?;
    let url = json["url"].as_str()?.to_string();
    let title = json["title"].as_str().unwrap_or_default().to_string();
    let state = json["state"].as_str().unwrap_or("OPEN").to_string();
    if state.eq_ignore_ascii_case("CLOSED") || state.eq_ignore_ascii_case("MERGED") {
        return None;
    }
    let mut checks = Vec::new();
    if let Some(items) = json["statusCheckRollup"].as_array() {
        for item in items {
            let name = item["name"]
                .as_str()
                .or_else(|| item["context"].as_str())
                .unwrap_or("check")
                .to_string();
            let status = item["status"]
                .as_str()
                .or_else(|| item["state"].as_str())
                .unwrap_or("");
            let conclusion = item["conclusion"].as_str().unwrap_or("");
            let state = classify_check(status, conclusion);
            let check_url = item["detailsUrl"]
                .as_str()
                .or_else(|| item["targetUrl"].as_str())
                .map(str::to_string);
            checks.push(CiCheck {
                name,
                state,
                url: check_url,
            });
        }
    }
    Some(PullRequestInfo {
        number,
        title,
        url,
        state,
        checks,
    })
}

fn fetch_pr_via_github_api(gh: &GitHubRemote, branch: &str) -> Option<PullRequestInfo> {
    // Check target repo first (e.g. upstream), then origin repo if different.
    let candidates = if gh.target_owner.eq_ignore_ascii_case(&gh.head_owner)
        && gh.target_repo.eq_ignore_ascii_case(&gh.head_repo)
    {
        vec![(&gh.target_owner, &gh.target_repo)]
    } else {
        vec![
            (&gh.target_owner, &gh.target_repo),
            (&gh.head_owner, &gh.head_repo),
        ]
    };
    for (owner, repo) in candidates {
        let url = format!(
            "https://api.github.com/repos/{owner}/{repo}/pulls?head={}:{branch}&state=open&per_page=1",
            gh.head_owner
        );
        let Some(pulls) = curl_json(&url) else {
            continue;
        };
        let Some(first) = pulls.as_array().and_then(|arr| arr.first()) else {
            continue;
        };
        let sha = first["head"]["sha"].as_str();
        let checks_json = sha.and_then(|sha| {
            curl_json(&format!(
                "https://api.github.com/repos/{owner}/{repo}/commits/{sha}/check-runs?per_page=50"
            ))
        });
        if let Some(pr) = parse_github_api_pr(first, checks_json.as_ref()) {
            return Some(pr);
        }
    }
    None
}

/// Parses a GitHub REST API pull request object plus optional check-runs payload.
pub fn parse_github_api_pr(pr: &Value, checks_json: Option<&Value>) -> Option<PullRequestInfo> {
    let number = pr["number"].as_u64()?;
    let url = pr["html_url"].as_str()?.to_string();
    let title = pr["title"].as_str().unwrap_or_default().to_string();
    let state = pr["state"].as_str().unwrap_or("open").to_string();
    let mut checks = Vec::new();
    if let Some(runs) = checks_json.and_then(|val| val["check_runs"].as_array()) {
        for run in runs {
            let name = run["name"].as_str().unwrap_or("check").to_string();
            let status = run["status"].as_str().unwrap_or("");
            let conclusion = run["conclusion"].as_str().unwrap_or("");
            let check_url = run["html_url"].as_str().map(str::to_string);
            checks.push(CiCheck {
                name,
                state: classify_check(status, conclusion),
                url: check_url,
            });
        }
    }
    Some(PullRequestInfo {
        number,
        title,
        url,
        state,
        checks,
    })
}

fn classify_check(status: &str, conclusion: &str) -> CiCheckState {
    let st = status.to_ascii_lowercase();
    let co = conclusion.to_ascii_lowercase();
    if matches!(
        co.as_str(),
        "failure" | "timed_out" | "cancelled" | "action_required" | "startup_failure"
    ) || matches!(st.as_str(), "failure" | "error")
    {
        CiCheckState::Failed
    } else if matches!(
        st.as_str(),
        "queued" | "in_progress" | "pending" | "waiting"
    ) || (st == "completed" && co.is_empty())
    {
        CiCheckState::Pending
    } else if matches!(co.as_str(), "neutral" | "skipped") {
        CiCheckState::Neutral
    } else if co == "success" || st == "success" {
        CiCheckState::Passed
    } else {
        CiCheckState::Pending
    }
}

fn curl_json(url: &str) -> Option<Value> {
    let mut command = Command::new("curl");
    command.args([
        "-sS",
        "-f",
        "--max-time",
        "8",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: pi-gpui",
        url,
    ]);
    crate::platform::hide_console(&mut command);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

/// Builds a prompt asking the active agent to investigate and fix failing CI checks.
pub fn build_fix_ci_prompt(root: &Path, pr: &PullRequestInfo, gh_available: bool) -> String {
    let failed = pr.failing_checks();
    let names: Vec<String> = failed
        .iter()
        .map(|check| match &check.url {
            Some(url) => format!("- {} ({url})", check.name),
            None => format!("- {}", check.name),
        })
        .collect();
    let mut prompt = format!(
        "CI checks are failing on PR #{} ({}):\n{}\n\n",
        pr.number,
        pr.url,
        names.join("\n")
    );
    if gh_available {
        let mut command = Command::new("gh");
        command
            .current_dir(root)
            .args(["pr", "checks", "--fail-fast"]);
        crate::platform::hide_console(&mut command);
        if let Ok(output) = command.output() {
            let text = String::from_utf8_lossy(&output.stdout);
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                prompt.push_str("`gh pr checks` output:\n```\n");
                prompt.push_str(&trimmed.chars().take(2000).collect::<String>());
                prompt.push_str("\n```\n\n");
            }
        }
    }
    prompt.push_str(
        "Please reproduce the failure locally (run the relevant tests/linter/build), fix the root cause, and verify everything passes.",
    );
    prompt
}

/// Creates a PR via `gh pr create --fill` when available, returning the created URL,
/// or falls back to returning the pre-filled GitHub compare URL to open in a browser.
pub fn create_or_open_pr_url(
    root: &Path,
    branch: &str,
    ship: &ShipInfo,
) -> Result<(String, bool), String> {
    if ship.gh_available && !crate::remote_path::is_remote(root) {
        let mut command = Command::new("gh");
        command.current_dir(root).args(["pr", "create", "--fill"]);
        crate::platform::hide_console(&mut command);
        if let Ok(output) = command.output()
            && output.status.success()
        {
            let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if url.starts_with("http") {
                return Ok((url, true));
            }
        }
    }
    let gh = ship
        .github
        .as_ref()
        .ok_or_else(|| "No GitHub remote configured for this repository.".to_string())?;
    let base = ship
        .base_branch
        .as_deref()
        .map(short_branch_name)
        .unwrap_or("main");
    Ok((gh.compare_url(base, branch), false))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    use serde_json::json;

    use super::*;

    struct TempRepo(PathBuf);

    impl TempRepo {
        fn new(label: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let dir = std::env::temp_dir().join(format!(
                "pi-gpui-review-{label}-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn write(&self, rel: &str, content: &str) {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn git(&self, args: &[&str]) -> String {
            let out = Command::new("git")
                .arg("-C")
                .arg(&self.0)
                .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
                .args(["-c", "commit.gpgSign=false"])
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).into_owned()
        }
    }

    impl Drop for TempRepo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn pairs_unified_diff_lines_for_split_view() {
        let lines = vec![
            DiffLine {
                kind: LineKind::Hunk,
                text: "@@ -1,4 +1,5 @@".into(),
                old_line: Some(1),
                new_line: Some(1),
            },
            DiffLine {
                kind: LineKind::Context,
                text: "ctx".into(),
                old_line: Some(1),
                new_line: Some(1),
            },
            DiffLine {
                kind: LineKind::Removed,
                text: "old1".into(),
                old_line: Some(2),
                new_line: Some(2),
            },
            DiffLine {
                kind: LineKind::Added,
                text: "new1".into(),
                old_line: None,
                new_line: Some(2),
            },
            DiffLine {
                kind: LineKind::Added,
                text: "new2".into(),
                old_line: None,
                new_line: Some(3),
            },
            DiffLine {
                kind: LineKind::Context,
                text: "end".into(),
                old_line: Some(3),
                new_line: Some(4),
            },
        ];
        assert_eq!(
            pair_split_rows(&lines),
            vec![
                SplitRow::Hunk {
                    line_index: 0,
                    hunk_index: 0,
                },
                SplitRow::Pair {
                    left: Some(1),
                    right: Some(1),
                },
                SplitRow::Pair {
                    left: Some(2),
                    right: Some(3),
                },
                SplitRow::Pair {
                    left: None,
                    right: Some(4),
                },
                SplitRow::Pair {
                    left: Some(5),
                    right: Some(5),
                },
            ]
        );
    }

    #[test]
    fn formats_review_comments_grouped_by_file() {
        let prompt = format_review_prompt(
            &[
                ReviewComment {
                    id: 1,
                    path: "src/diff.rs".into(),
                    line: 42,
                    side: CommentSide::New,
                    code_snippet: "let x = unwrap();".into(),
                    body: "Avoid unwrap here".into(),
                },
                ReviewComment {
                    id: 2,
                    path: "my docs/readme.md".into(),
                    line: 10,
                    side: CommentSide::Old,
                    code_snippet: "Old heading".into(),
                    body: "Keep this note".into(),
                },
            ],
            false,
        );
        assert!(prompt.contains("### @src/diff.rs"));
        assert!(prompt.contains("line 42"));
        assert!(prompt.contains("Avoid unwrap here"));
        assert!(prompt.contains("### @\"my docs/readme.md\""));
        assert!(prompt.contains("line 10 (removed)"));
    }

    #[test]
    fn stages_unstages_and_discards_individual_hunks() {
        let repo = TempRepo::new("hunk-actions");
        repo.git(&["init", "-q"]);
        let original = (1..=20).map(|n| format!("line {n}\n")).collect::<String>();
        repo.write("sample.txt", &original);
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "init"]);

        // Modify two well-separated lines to produce 2 distinct hunks.
        let modified = original
            .replace("line 2\n", "line 2 edited\n")
            .replace("line 19\n", "line 19 edited\n");
        repo.write("sample.txt", &modified);

        let raw = repo.git(&["diff", "--no-color", "HEAD"]);
        let files = super::super::parse_diff(&raw);
        assert_eq!(files.len(), 1);
        assert_eq!(hunk_spans(&files[0].lines).len(), 2);

        // Stage ONLY hunk 0 (line 2).
        run_hunk_action(&repo.0, &files[0], 0, HunkAction::Stage).unwrap();
        let staged = repo.git(&["diff", "--cached"]);
        assert!(staged.contains("line 2 edited"));
        assert!(!staged.contains("line 19 edited"));

        // Unstage hunk 0.
        run_hunk_action(&repo.0, &files[0], 0, HunkAction::Unstage).unwrap();
        let staged_after = repo.git(&["diff", "--cached"]);
        assert!(staged_after.trim().is_empty());

        // Discard ONLY hunk 1 (line 19), preserving hunk 0 (line 2).
        run_hunk_action(&repo.0, &files[0], 1, HunkAction::Discard).unwrap();
        let on_disk = fs::read_to_string(repo.0.join("sample.txt")).unwrap();
        assert!(on_disk.contains("line 2 edited\n"));
        assert!(on_disk.contains("line 19\n"));
        assert!(!on_disk.contains("line 19 edited\n"));
    }

    #[test]
    fn parses_github_remotes_and_pr_checks() {
        assert_eq!(
            parse_github_url("git@github.com:danlinyu/pi-gpui.git"),
            Some(("danlinyu".into(), "pi-gpui".into()))
        );
        assert_eq!(
            parse_github_url("https://github.com/bytesbay/pi-gpui"),
            Some(("bytesbay".into(), "pi-gpui".into()))
        );
        assert_eq!(
            parse_github_url("ssh://git@github.com/bytesbay/pi-gpui.git"),
            Some(("bytesbay".into(), "pi-gpui".into()))
        );
        assert_eq!(parse_ahead_behind("2\t5\n"), (5, 2));

        let gh_pr = parse_gh_pr_json(&json!({
            "number": 67,
            "title": "Add usage bar",
            "url": "https://github.com/bytesbay/pi-gpui/pull/67",
            "state": "OPEN",
            "statusCheckRollup": [
                { "name": "linux", "status": "COMPLETED", "conclusion": "SUCCESS" },
                { "name": "windows", "status": "COMPLETED", "conclusion": "FAILURE", "detailsUrl": "https://example.com/1" },
                { "name": "macos", "status": "IN_PROGRESS", "conclusion": "" }
            ]
        }))
        .unwrap();
        assert_eq!(gh_pr.number, 67);
        assert_eq!(gh_pr.check_counts(), (1, 1, 1));
        assert_eq!(gh_pr.failing_checks().len(), 1);

        let api_pr = parse_github_api_pr(
            &json!({
                "number": 63,
                "title": "Composer buttons",
                "html_url": "https://github.com/bytesbay/pi-gpui/pull/63",
                "state": "open"
            }),
            Some(&json!({
                "check_runs": [
                    { "name": "linux", "status": "completed", "conclusion": "success" },
                    { "name": "macos", "status": "completed", "conclusion": "success" }
                ]
            })),
        )
        .unwrap();
        assert_eq!(api_pr.check_counts(), (2, 0, 0));
    }
}

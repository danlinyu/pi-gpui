//! The Changes panel: `git diff` of the active session's project against
//! HEAD (or branch base), untracked files included, with Unified & Split views,
//! inline review comments sent to the agent, per-file and per-hunk
//! stage/unstage/discard, compact commit box, and Push/PR/CI controls.
//! Git commands run directly with separate arguments on a background thread,
//! never through a shell.

mod review;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, App, Context, ElementId, Entity, EventEmitter, Focusable, FontWeight, Global,
    HighlightStyle, Hsla, MouseButton, ScrollHandle, StyledText, Subscription, Task, Window, div,
    px,
};

use crate::chat::Submit;
use crate::place;
use crate::remote_path;
use crate::sessions;
use crate::settings::Settings;
use crate::text_input::TextInput;
use crate::ui::prelude::*;
use crate::ui::{AnimationTicker, SyntaxColors};

use review::{
    CiCheckState, CommentSide, DiffScope, DiffViewMode, HunkAction, PullRequestInfo, ReviewComment,
    ShipInfo, SplitRow, build_fix_ci_prompt, create_or_open_pr_url, fetch_pr_status,
    format_review_prompt, load_ship_info, pair_split_rows, run_hunk_action, short_branch_name,
};

/// Saved preference: show side-by-side Split diff when the panel has room.
pub struct SplitChanges(pub bool);

impl Global for SplitChanges {}

const SPLIT_MIN_WIDTH: f32 = 480.;
const SPLIT_WIDTH: f32 = 640.;

pub fn widened(now: f32, room: f32) -> f32 {
    if room < SPLIT_MIN_WIDTH {
        return now;
    }
    now.max(SPLIT_WIDTH.min(room))
}

fn split_chosen(cx: &App) -> bool {
    cx.try_global::<SplitChanges>()
        .is_some_and(|choice| choice.0)
}

/// Lines drawn per file; the rest is summarized. Keeps a huge generated
/// file from building thousands of elements.
const MAX_LINES_PER_FILE: usize = 1_500;
/// Untracked files larger than this are listed without content.
const MAX_UNTRACKED_BYTES: u64 = 512 * 1024;

pub enum DiffEvent {
    OpenFile {
        path: PathBuf,
        line: Option<u32>,
    },
    AskAgent(String),
    /// A git write operation (stage, discard, commit) changed repository state.
    Changed,
    /// Widen the Changes dock when Split view is selected in a narrow dock.
    Widen {
        window_width: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileStatus {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
}

impl FileStatus {
    fn letter(self) -> &'static str {
        match self {
            FileStatus::Modified => "M",
            FileStatus::Added => "A",
            FileStatus::Deleted => "D",
            FileStatus::Renamed => "R",
            FileStatus::Untracked => "U",
        }
    }

    pub fn color(self) -> Color {
        match self {
            FileStatus::Modified | FileStatus::Renamed => Color::Warning,
            FileStatus::Added | FileStatus::Untracked => Color::Success,
            FileStatus::Deleted => Color::Error,
        }
    }

    fn description(self) -> String {
        match self {
            FileStatus::Modified => t!("changes-modified"),
            FileStatus::Added => t!("changes-added"),
            FileStatus::Deleted => t!("changes-deleted"),
            FileStatus::Renamed => t!("changes-renamed"),
            FileStatus::Untracked => t!("changes-untracked"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Hunk,
    Context,
    Added,
    Removed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: LineKind,
    pub text: String,
    /// 1-based line number in the old (base) file, if present.
    pub old_line: Option<u32>,
    /// 1-based line number in the working-tree / new file, used to jump there on click.
    pub new_line: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub old_path: Option<String>,
    pub status: FileStatus,
    pub staged: bool,
    pub unstaged: bool,
    pub binary: bool,
    pub additions: usize,
    pub deletions: usize,
    pub lines: Vec<DiffLine>,
}

impl FileDiff {
    /// First changed 1-based line in the working-tree file, for jumping straight
    /// to the diff when opening a file from the Changes panel.
    pub fn first_changed_line(&self) -> Option<u32> {
        self.lines
            .iter()
            .find(|line| matches!(line.kind, LineKind::Added | LineKind::Removed))
            .and_then(|line| line.new_line)
            .or_else(|| self.lines.iter().find_map(|line| line.new_line))
    }
}

#[derive(Clone, Debug)]
pub struct Changes {
    pub root: PathBuf,
    pub branch: Option<String>,
    pub has_head: bool,
    pub scope: DiffScope,
    pub base_branch_label: Option<String>,
    pub ship: ShipInfo,
    pub files: Vec<FileDiff>,
}

enum State {
    /// No session is open, so there is no project to look at.
    NoProject,
    Loading,
    NotARepository,
    Failed(String),
    Loaded(Box<Changes>),
}

#[derive(Clone, Debug)]
struct ActiveComment {
    path: String,
    line: u32,
    side: CommentSide,
    code_snippet: String,
    editing_id: Option<u64>,
}

enum DiscardTarget {
    File(FileDiff),
    Hunk { file: FileDiff, hunk_index: usize },
}

pub struct DiffPanel {
    workspace: Option<PathBuf>,
    state: State,
    /// Unified or side-by-side split diff rendering.
    view_mode: DiffViewMode,
    /// Last rendered panel width, in logical pixels.
    width: f32,
    /// Uncommitted working-tree changes or full branch diff vs base branch.
    scope: DiffScope,
    /// A refresh is in flight while the previous result stays on screen.
    refreshing: bool,
    /// A git write operation (stage/unstage/discard/commit/push) is running.
    busy: bool,
    /// Inline confirmation before discarding a file or a single hunk.
    confirm_discard: Option<DiscardTarget>,
    /// Short feedback message from the last git / PR action.
    notice: Option<(String, Color)>,
    commit_input: Entity<TextInput>,
    _commit_subscription: Subscription,
    comment_input: Entity<TextInput>,
    _comment_subscription: Subscription,
    review_comments: Vec<ReviewComment>,
    next_comment_id: u64,
    active_comment: Option<ActiveComment>,
    pr_info: Option<PullRequestInfo>,
    pr_loading: bool,
    pr_loaded_key: Option<(PathBuf, String, Option<String>)>,
    _pr_task: Task<()>,
    _language_subscription: Subscription,
    expanded: HashSet<String>,
    scroll: ScrollHandle,
    _task: Task<()>,
    _action_task: Task<()>,
    animation: AnimationTicker,
}

impl EventEmitter<DiffEvent> for DiffPanel {}

impl DiffPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let commit_input =
            cx.new(|cx| TextInput::single_line(t!("changes-commit-placeholder"), cx));
        let commit_subscription = cx.observe(&commit_input, |_, _, cx| cx.notify());
        let comment_input =
            cx.new(|cx| TextInput::single_line(t!("changes-review-comment-placeholder"), cx));
        let comment_subscription = cx.observe(&comment_input, |_, _, cx| cx.notify());
        let language_subscription = cx.observe_global::<crate::i18n::UserLanguages>(|this, cx| {
            this.commit_input.update(cx, |input, cx| {
                input.set_placeholder(t!("changes-commit-placeholder"), cx)
            });
            this.comment_input.update(cx, |input, cx| {
                input.set_placeholder(t!("changes-review-comment-placeholder"), cx)
            });
            cx.notify();
        });
        Self {
            workspace: None,
            state: State::NoProject,
            view_mode: DiffViewMode::Unified,
            width: SPLIT_WIDTH,
            scope: DiffScope::WorkingTree,
            refreshing: false,
            busy: false,
            confirm_discard: None,
            notice: None,
            commit_input,
            _commit_subscription: commit_subscription,
            comment_input,
            _comment_subscription: comment_subscription,
            review_comments: Vec::new(),
            next_comment_id: 0,
            active_comment: None,
            pr_info: None,
            pr_loading: false,
            pr_loaded_key: None,
            _pr_task: Task::ready(()),
            _language_subscription: language_subscription,
            expanded: HashSet::new(),
            scroll: ScrollHandle::new(),
            _task: Task::ready(()),
            _action_task: Task::ready(()),
            animation: AnimationTicker::default(),
        }
    }

    /// Follows the active session's project. Returns true when it changed.
    pub fn set_workspace(&mut self, workspace: Option<PathBuf>, cx: &mut Context<Self>) -> bool {
        if self.workspace == workspace {
            return false;
        }
        self.workspace = workspace;
        self.expanded.clear();
        self.confirm_discard = None;
        self.notice = None;
        self.review_comments.clear();
        self.active_comment = None;
        self.pr_info = None;
        self.pr_loading = false;
        self.pr_loaded_key = None;
        self._pr_task = Task::ready(());
        self.state = if self.workspace.is_some() {
            State::Loading
        } else {
            State::NoProject
        };
        self._task = Task::ready(());
        self._action_task = Task::ready(());
        self.refreshing = false;
        self.busy = false;
        cx.notify();
        true
    }

    pub fn workspace(&self) -> Option<&Path> {
        self.workspace.as_deref()
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refresh_with_pr(false, cx);
    }

    fn refresh_with_pr(&mut self, force_pr: bool, cx: &mut Context<Self>) {
        let Some(workspace) = self.workspace.clone() else {
            return;
        };
        if self.refreshing {
            return;
        }
        let scope = self.scope;
        self.refreshing = true;
        let load = cx.background_spawn(async move { load_changes(&workspace, scope) });
        self._task = cx.spawn(async move |this, cx| {
            let result = load.await;
            this.update(cx, |this, cx| {
                this.refreshing = false;
                this.state = match result {
                    Ok(Some(changes)) => State::Loaded(Box::new(changes)),
                    Ok(None) => State::NotARepository,
                    Err(error) => {
                        eprintln!("pi-gpui: git diff failed: {error}");
                        State::Failed(error)
                    }
                };
                this.maybe_refresh_pr(force_pr, cx);
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn maybe_refresh_pr(&mut self, force: bool, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let Some(branch) = changes.branch.clone() else {
            self.pr_info = None;
            return;
        };
        if remote_path::is_remote(&changes.root)
            || (!changes.ship.gh_available && changes.ship.github.is_none())
        {
            return;
        }
        let key = (
            changes.root.clone(),
            branch.clone(),
            changes.ship.head_sha.clone(),
        );
        if !force && self.pr_loaded_key.as_ref() == Some(&key) {
            return;
        }
        if self.pr_loading {
            return;
        }
        let root = changes.root.clone();
        let ship = changes.ship.clone();
        self.pr_loading = true;
        self.pr_loaded_key = Some(key);
        let task = cx.background_spawn(async move { fetch_pr_status(&root, &branch, &ship) });
        self._pr_task = cx.spawn(async move |this, cx| {
            let info = task.await;
            this.update(cx, |this, cx| {
                this.pr_loading = false;
                this.pr_info = info;
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn set_scope(&mut self, scope: DiffScope, cx: &mut Context<Self>) {
        if self.scope == scope {
            return;
        }
        self.scope = scope;
        self.confirm_discard = None;
        self.active_comment = None;
        self.refresh(cx);
    }

    pub fn set_width(&mut self, width: f32) {
        self.width = width;
    }

    fn effective_view_mode(&self, cx: &App) -> DiffViewMode {
        let split = split_chosen(cx) || self.view_mode == DiffViewMode::Split;
        if split && self.width >= SPLIT_MIN_WIDTH {
            DiffViewMode::Split
        } else {
            DiffViewMode::Unified
        }
    }

    fn set_view_mode(&mut self, mode: DiffViewMode, window: &Window, cx: &mut Context<Self>) {
        if mode == DiffViewMode::Split && self.width < SPLIT_MIN_WIDTH {
            cx.emit(DiffEvent::Widen {
                window_width: f32::from(window.viewport_size().width),
            });
        }
        self.view_mode = mode;
        cx.set_global(SplitChanges(mode == DiffViewMode::Split));
        cx.notify();
    }

    /// "3 files  +12 −4" for the panel header.
    pub fn summary(&self) -> Option<String> {
        let State::Loaded(changes) = &self.state else {
            return None;
        };
        if changes.files.is_empty() {
            return None;
        }
        let additions: usize = changes.files.iter().map(|file| file.additions).sum();
        let deletions: usize = changes.files.iter().map(|file| file.deletions).sum();
        let staged = changes.files.iter().filter(|file| file.staged).count();
        let files = t!("changes-files", count = changes.files.len());
        if changes.scope == DiffScope::Branch {
            let base = changes.base_branch_label.as_deref().unwrap_or("main");
            return Some(format!("vs {base} · {files}  +{additions} −{deletions}"));
        }
        if staged > 0 {
            let staged_part = t!("changes-staged-count", count = staged);
            Some(format!(
                "{files} · {staged_part}  +{additions} −{deletions}"
            ))
        } else {
            Some(format!("{files}  +{additions} −{deletions}"))
        }
    }

    fn toggle_file(&mut self, path: &str, cx: &mut Context<Self>) {
        if !self.expanded.remove(path) {
            self.expanded.insert(path.to_string());
        }
        cx.notify();
    }

    fn run_git_action<F>(&mut self, work: F, clear_commit_on_ok: bool, cx: &mut Context<Self>)
    where
        F: FnOnce() -> Result<Option<String>, String> + Send + 'static,
    {
        if self.busy {
            return;
        }
        self.busy = true;
        self.confirm_discard = None;
        let task = cx.background_spawn(async move { work() });
        self._action_task = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(message) => {
                        this.notice = message.map(|text| (text, Color::Success));
                        if clear_commit_on_ok {
                            this.commit_input.update(cx, |input, cx| input.clear(cx));
                        }
                        cx.emit(DiffEvent::Changed);
                        this.refresh(cx);
                    }
                    Err(error) => {
                        this.notice = Some((error, Color::Error));
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn stage_file(&mut self, path: String, old_path: Option<String>, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let root = changes.root.clone();
        self.run_git_action(
            move || {
                stage_path(&root, &path, old_path.as_deref())?;
                Ok(None)
            },
            false,
            cx,
        );
    }

    fn unstage_file(&mut self, path: String, old_path: Option<String>, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let root = changes.root.clone();
        let has_head = changes.has_head;
        self.run_git_action(
            move || {
                unstage_path(&root, &path, old_path.as_deref(), has_head)?;
                Ok(None)
            },
            false,
            cx,
        );
    }

    fn stage_all(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let root = changes.root.clone();
        self.run_git_action(
            move || {
                git(&root, &["add", "-A"]).map_err(GitError::message)?;
                Ok(None)
            },
            false,
            cx,
        );
    }

    fn unstage_all(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let root = changes.root.clone();
        let has_head = changes.has_head;
        self.run_git_action(
            move || {
                if has_head {
                    git(&root, &["reset", "-q", "HEAD"]).map_err(GitError::message)?;
                } else {
                    git(&root, &["rm", "--cached", "-q", "-r", "."]).map_err(GitError::message)?;
                }
                Ok(None)
            },
            false,
            cx,
        );
    }

    fn confirm_discard_now(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let Some(target) = self.confirm_discard.take() else {
            return;
        };
        let root = changes.root.clone();
        let has_head = changes.has_head;
        match target {
            DiscardTarget::File(file) => {
                self.run_git_action(
                    move || {
                        discard_path(&root, &file, has_head)?;
                        Ok(None)
                    },
                    false,
                    cx,
                );
            }
            DiscardTarget::Hunk { file, hunk_index } => {
                self.run_git_action(
                    move || {
                        run_hunk_action(&root, &file, hunk_index, HunkAction::Discard)?;
                        Ok(None)
                    },
                    false,
                    cx,
                );
            }
        }
    }

    fn apply_hunk(
        &mut self,
        file: FileDiff,
        hunk_index: usize,
        action: HunkAction,
        cx: &mut Context<Self>,
    ) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        if remote_path::is_remote(&changes.root) {
            return;
        }
        if action == HunkAction::Discard {
            self.confirm_discard = Some(DiscardTarget::Hunk { file, hunk_index });
            cx.notify();
            return;
        }
        let root = changes.root.clone();
        self.run_git_action(
            move || {
                run_hunk_action(&root, &file, hunk_index, action)?;
                Ok(None)
            },
            false,
            cx,
        );
    }

    fn push_branch(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let Some(branch) = changes.branch.clone() else {
            return;
        };
        let root = changes.root.clone();
        let has_upstream = changes.ship.upstream_branch.is_some();
        if self.busy {
            return;
        }
        self.busy = true;
        self.confirm_discard = None;
        let task = cx.background_spawn(async move {
            if has_upstream {
                git(&root, &["push"]).map_err(GitError::message)?;
            } else {
                git(&root, &["push", "-u", "origin", &branch]).map_err(GitError::message)?;
            }
            Ok::<_, String>(t!("changes-pushed-branch", branch = branch))
        });
        self._action_task = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(message) => {
                        this.notice = Some((message, Color::Success));
                        this.refresh_with_pr(true, cx);
                    }
                    Err(error) => {
                        this.notice = Some((error, Color::Error));
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn create_or_open_pr(&mut self, cx: &mut Context<Self>) {
        if let Some(pr) = &self.pr_info {
            cx.open_url(&pr.url);
            return;
        }
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let Some(branch) = changes.branch.clone() else {
            return;
        };
        let root = changes.root.clone();
        let ship = changes.ship.clone();
        if self.busy {
            return;
        }
        self.busy = true;
        let task = cx.background_spawn(async move { create_or_open_pr_url(&root, &branch, &ship) });
        self._action_task = cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok((url, created)) => {
                        cx.open_url(&url);
                        if created {
                            this.notice = Some((t!("changes-pr-created"), Color::Success));
                            this.refresh_with_pr(true, cx);
                        }
                    }
                    Err(error) => {
                        this.notice = Some((error, Color::Error));
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn ask_agent_fix_ci(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let Some(pr) = self.pr_info.clone() else {
            return;
        };
        let root = changes.root.clone();
        let gh_available = changes.ship.gh_available;
        let task =
            cx.background_spawn(async move { build_fix_ci_prompt(&root, &pr, gh_available) });
        self._action_task = cx.spawn(async move |this, cx| {
            let prompt = task.await;
            this.update(cx, |_, cx| {
                cx.emit(DiffEvent::AskAgent(prompt));
            })
            .ok();
        });
    }

    fn start_comment(
        &mut self,
        path: String,
        line: u32,
        side: CommentSide,
        code_snippet: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_comment = Some(ActiveComment {
            path,
            line,
            side,
            code_snippet,
            editing_id: None,
        });
        self.comment_input.update(cx, |input, cx| input.clear(cx));
        let focus = self.comment_input.read(cx).focus_handle(cx);
        window.focus(&focus);
        cx.notify();
    }

    fn edit_comment(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(comment) = self.review_comments.iter().find(|c| c.id == id).cloned() else {
            return;
        };
        self.active_comment = Some(ActiveComment {
            path: comment.path,
            line: comment.line,
            side: comment.side,
            code_snippet: comment.code_snippet,
            editing_id: Some(comment.id),
        });
        self.comment_input
            .update(cx, |input, cx| input.set_text(comment.body, cx));
        let focus = self.comment_input.read(cx).focus_handle(cx);
        window.focus(&focus);
        cx.notify();
    }

    fn save_active_comment(&mut self, cx: &mut Context<Self>) {
        let body = self.comment_input.read(cx).text().trim().to_string();
        if body.is_empty() {
            return;
        }
        let Some(active) = self.active_comment.take() else {
            return;
        };
        if let Some(editing_id) = active.editing_id {
            if let Some(existing) = self
                .review_comments
                .iter_mut()
                .find(|comment| comment.id == editing_id)
            {
                existing.body = body;
            }
        } else {
            self.next_comment_id += 1;
            self.review_comments.push(ReviewComment {
                id: self.next_comment_id,
                path: active.path,
                line: active.line,
                side: active.side,
                code_snippet: active.code_snippet,
                body,
            });
        }
        self.comment_input.update(cx, |input, cx| input.clear(cx));
        cx.notify();
    }

    fn delete_comment(&mut self, id: u64, cx: &mut Context<Self>) {
        self.review_comments.retain(|comment| comment.id != id);
        if self
            .active_comment
            .as_ref()
            .is_some_and(|active| active.editing_id == Some(id))
        {
            self.active_comment = None;
        }
        cx.notify();
    }

    fn send_review_comments(&mut self, cx: &mut Context<Self>) {
        if self.review_comments.is_empty() {
            return;
        }
        let prompt = format_review_prompt(&self.review_comments, self.scope == DiffScope::Branch);
        self.review_comments.clear();
        self.active_comment = None;
        cx.emit(DiffEvent::AskAgent(prompt));
        cx.notify();
    }

    fn commit(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let staged_count = changes.files.iter().filter(|file| file.staged).count();
        if staged_count == 0 {
            self.notice = Some((t!("changes-stage-before-commit"), Color::Warning));
            cx.notify();
            return;
        }
        let message = self.commit_input.read(cx).text().trim().to_string();
        if message.is_empty() {
            return;
        }
        let root = changes.root.clone();
        self.run_git_action(
            move || {
                git(&root, &["commit", "-m", &message]).map_err(GitError::message)?;
                let hash = git(&root, &["rev-parse", "--short", "HEAD"])
                    .ok()
                    .map(|out| out.trim().to_string())
                    .filter(|hash| !hash.is_empty());
                let notice = match hash {
                    Some(hash) => t!("changes-committed-hash", hash = hash),
                    None => t!("changes-committed"),
                };
                Ok(Some(notice))
            },
            true,
            cx,
        );
    }

    fn suggest_commit(&mut self, cx: &mut Context<Self>) {
        let State::Loaded(changes) = &self.state else {
            return;
        };
        let suggestion = suggest_commit_message(&changes.files);
        if !suggestion.is_empty() {
            self.commit_input
                .update(cx, |input, cx| input.set_text(suggestion, cx));
            cx.notify();
        }
    }

    fn ask_agent_review_file(&self, path: &str, cx: &mut Context<Self>) {
        let mention = if path.contains(char::is_whitespace) {
            format!("@\"{path}\"")
        } else {
            format!("@{path}")
        };
        let prompt = format!(
            "Review my uncommitted git diff in {mention} for bugs, edge cases, and suggested fixes."
        );
        cx.emit(DiffEvent::AskAgent(prompt));
    }

    fn ask_agent_review_all(&self, cx: &mut Context<Self>) {
        cx.emit(DiffEvent::AskAgent(
            "Review all uncommitted git changes in this repository for bugs, regressions, and suggested improvements."
                .to_string(),
        ));
    }

    fn render_message(&self, message: String) -> AnyElement {
        v_flex()
            .flex_1()
            .items_center()
            .justify_center()
            .px(px(24.))
            .child(
                div().text_center().child(
                    Label::new(message)
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                ),
            )
            .into_any_element()
    }

    fn render_file(&self, file: &FileDiff, root: &Path, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let expanded = self.expanded.contains(&file.path);
        let (directory, name) = match file.path.rsplit_once('/') {
            Some((directory, name)) => (format!("{directory}/"), name.to_string()),
            None => (String::new(), file.path.clone()),
        };
        let toggle_path = file.path.clone();
        let full_path = root.join(&file.path);
        let tooltip = match &file.old_path {
            Some(old_path) => t!("changes-renamed-from", path = old_path),
            None => format!(
                "{}: {}",
                file.status.description(),
                sessions::display_path(&full_path)
            ),
        };
        let can_open = file.status != FileStatus::Deleted;
        let working_scope = self.scope == DiffScope::WorkingTree;
        let show_stage = working_scope && (!file.staged || file.unstaged);
        let show_unstage = working_scope && file.staged;
        let stage_path_arg = file.path.clone();
        let stage_old_arg = file.old_path.clone();
        let unstage_path_arg = file.path.clone();
        let unstage_old_arg = file.old_path.clone();
        let review_path = file.path.clone();
        let discard_target = file.clone();
        let file_comment_count = self
            .review_comments
            .iter()
            .filter(|comment| comment.path == file.path)
            .count();

        let header = h_flex()
            .id(ElementId::Name(format!("diff-file:{}", file.path).into()))
            .h(ui_px(28., cx))
            .pl(px(6.))
            .pr(px(4.))
            .gap(px(5.))
            .rounded(px(5.))
            .cursor_pointer()
            .hover(|style| style.bg(colors.element_hover))
            .tooltip(Tooltip::text(tooltip))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_file(&toggle_path, cx)))
            .child(
                Icon::new(if expanded {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .size(IconSize::XSmall)
                .color(Color::Muted),
            )
            .child(
                // One scaled letter.
                div().flex_none().w(ui_px(12., cx)).child(
                    Label::new(file.status.letter())
                        .size(LabelSize::XSmall)
                        .weight(FontWeight::MEDIUM)
                        .color(file.status.color()),
                ),
            )
            .when(file.staged, |this| {
                this.child(Indicator::dot(Color::Success))
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(4.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .child(Label::new(name).size(LabelSize::Small)),
                    )
                    .child(
                        div().min_w(px(0.)).child(
                            Label::new(directory)
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder)
                                .truncate(),
                        ),
                    ),
            )
            .when(file_comment_count > 0, |this| {
                this.child(
                    h_flex()
                        .flex_none()
                        .h(ui_px(16., cx))
                        .px(px(5.))
                        .gap(px(3.))
                        .rounded_full()
                        .bg(colors.text_accent.opacity(0.18))
                        .child(
                            Icon::new(IconName::Message)
                                .size(IconSize::XSmall)
                                .color(Color::Accent),
                        )
                        .child(
                            Label::new(format!("{file_comment_count}"))
                                .size(LabelSize::XSmall)
                                .color(Color::Accent),
                        ),
                )
            })
            .when(file.additions > 0, |this| {
                this.child(
                    Label::new(format!("+{}", file.additions))
                        .size(LabelSize::XSmall)
                        .color(Color::Success),
                )
            })
            .when(file.deletions > 0, |this| {
                this.child(
                    Label::new(format!("−{}", file.deletions))
                        .size(LabelSize::XSmall)
                        .color(Color::Error),
                )
            })
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(1.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .when(can_open, |this| {
                        let open_path = full_path.clone();
                        let editor_path = full_path.clone();
                        let first_line = file.first_changed_line();
                        this.child(
                            IconButton::new(
                                ElementId::Name(format!("diff-open:{}", file.path).into()),
                                IconName::File,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(t!("chat-open-file")))
                            .on_click(cx.listener(
                                move |_, _, _, cx| {
                                    cx.emit(DiffEvent::OpenFile {
                                        path: open_path.clone(),
                                        line: first_line,
                                    });
                                },
                            )),
                        )
                        .child(
                            IconButton::new(
                                ElementId::Name(format!("diff-editor:{}", file.path).into()),
                                IconName::Pencil,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(t!("changes-open-in-editor")))
                            .on_click(move |_, _, _| {
                                crate::platform::open_in_editor_at(&editor_path, first_line);
                            }),
                        )
                    })
                    .when(show_stage, |this| {
                        this.child(
                            IconButton::new(
                                ElementId::Name(format!("diff-stage:{}", file.path).into()),
                                IconName::Plus,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .disabled(self.busy)
                            .tooltip(Tooltip::text(t!("changes-stage-file")))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.stage_file(
                                        stage_path_arg.clone(),
                                        stage_old_arg.clone(),
                                        cx,
                                    );
                                },
                            )),
                        )
                    })
                    .when(show_unstage, |this| {
                        this.child(
                            IconButton::new(
                                ElementId::Name(format!("diff-unstage:{}", file.path).into()),
                                IconName::Dash,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .disabled(self.busy)
                            .tooltip(Tooltip::text(t!("changes-unstage-file")))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.unstage_file(
                                        unstage_path_arg.clone(),
                                        unstage_old_arg.clone(),
                                        cx,
                                    );
                                },
                            )),
                        )
                    })
                    .child(
                        IconButton::new(
                            ElementId::Name(format!("diff-review:{}", file.path).into()),
                            IconName::Sparkle,
                        )
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("changes-ask-review")))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ask_agent_review_file(&review_path, cx);
                        })),
                    )
                    .when(working_scope, |this| {
                        this.child(
                            IconButton::new(
                                ElementId::Name(format!("diff-discard:{}", file.path).into()),
                                IconName::Rewind,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .disabled(self.busy)
                            .tooltip(Tooltip::text(t!("changes-discard-file")))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.confirm_discard =
                                        Some(DiscardTarget::File(discard_target.clone()));
                                    cx.notify();
                                },
                            )),
                        )
                    }),
            );

        let body = expanded.then(|| self.render_file_lines(root, &full_path, file, cx));
        v_flex().child(header).children(body).into_any_element()
    }

    fn render_hunk_header(
        &self,
        root: &Path,
        file: &FileDiff,
        hunk_index: usize,
        header_text: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let can_hunk_act = self.scope == DiffScope::WorkingTree
            && !remote_path::is_remote(root)
            && !file.binary
            && !matches!(file.status, FileStatus::Untracked | FileStatus::Renamed);
        let show_stage = can_hunk_act && (!file.staged || file.unstaged);
        let show_unstage = can_hunk_act && file.staged;
        let show_discard = can_hunk_act && file.status == FileStatus::Modified;
        h_flex()
            .w_full()
            .px(px(6.))
            .gap(px(4.))
            .bg(colors.info_background.opacity(0.5))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_color(colors.text_muted)
                    .child(header_text),
            )
            .when(can_hunk_act, |this| {
                let stage_file = file.clone();
                let unstage_file = file.clone();
                let discard_file = file.clone();
                this.child(
                    h_flex()
                        .flex_none()
                        .gap(px(2.))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .when(show_stage, |this| {
                            this.child(
                                IconButton::new(
                                    ElementId::Name(
                                        format!("hunk-stage:{}:{hunk_index}", file.path).into(),
                                    ),
                                    IconName::Plus,
                                )
                                .size(ButtonSize::Compact)
                                .icon_size(IconSize::XSmall)
                                .disabled(self.busy)
                                .tooltip(Tooltip::text(t!("changes-stage-hunk")))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.apply_hunk(
                                            stage_file.clone(),
                                            hunk_index,
                                            HunkAction::Stage,
                                            cx,
                                        );
                                    },
                                )),
                            )
                        })
                        .when(show_unstage, |this| {
                            this.child(
                                IconButton::new(
                                    ElementId::Name(
                                        format!("hunk-unstage:{}:{hunk_index}", file.path).into(),
                                    ),
                                    IconName::Dash,
                                )
                                .size(ButtonSize::Compact)
                                .icon_size(IconSize::XSmall)
                                .disabled(self.busy)
                                .tooltip(Tooltip::text(t!("changes-unstage-hunk")))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.apply_hunk(
                                            unstage_file.clone(),
                                            hunk_index,
                                            HunkAction::Unstage,
                                            cx,
                                        );
                                    },
                                )),
                            )
                        })
                        .when(show_discard, |this| {
                            this.child(
                                IconButton::new(
                                    ElementId::Name(
                                        format!("hunk-discard:{}:{hunk_index}", file.path).into(),
                                    ),
                                    IconName::Rewind,
                                )
                                .size(ButtonSize::Compact)
                                .icon_size(IconSize::XSmall)
                                .disabled(self.busy)
                                .tooltip(Tooltip::text(t!("changes-discard-hunk")))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.apply_hunk(
                                            discard_file.clone(),
                                            hunk_index,
                                            HunkAction::Discard,
                                            cx,
                                        );
                                    },
                                )),
                            )
                        }),
                )
            })
            .into_any_element()
    }

    fn render_inline_comments(
        &self,
        path: &str,
        line: u32,
        side: CommentSide,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let mut elements = Vec::new();
        for comment in self
            .review_comments
            .iter()
            .filter(|c| c.path == path && c.line == line && c.side == side)
        {
            if self
                .active_comment
                .as_ref()
                .is_some_and(|active| active.editing_id == Some(comment.id))
            {
                continue;
            }
            let comment_id = comment.id;
            let side_tag = match comment.side {
                CommentSide::Old => format!("−L{}", comment.line),
                CommentSide::New => format!("L{}", comment.line),
            };
            elements.push(
                h_flex()
                    .mx(px(8.))
                    .my(px(3.))
                    .px(px(8.))
                    .py(px(5.))
                    .gap(px(6.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(colors.text_accent.opacity(0.35))
                    .bg(colors.elevated_surface_background)
                    .font_family(Settings::get(cx).ui_font_family.clone())
                    .child(
                        Label::new(side_tag)
                            .size(LabelSize::XSmall)
                            .weight(FontWeight::MEDIUM)
                            .color(Color::Accent),
                    )
                    .child(
                        div().flex_1().min_w(px(0.)).child(
                            Label::new(comment.body.clone())
                                .size(LabelSize::XSmall)
                                .color(Color::Default),
                        ),
                    )
                    .child(
                        IconButton::new(
                            ElementId::Name(format!("edit-comment:{comment_id}").into()),
                            IconName::Pencil,
                        )
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("changes-review-edit")))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.edit_comment(comment_id, window, cx);
                            },
                        )),
                    )
                    .child(
                        IconButton::new(
                            ElementId::Name(format!("delete-comment:{comment_id}").into()),
                            IconName::Close,
                        )
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("changes-review-delete")))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.delete_comment(comment_id, cx);
                        })),
                    )
                    .into_any_element(),
            );
        }

        if let Some(active) = &self.active_comment
            && active.path == path
            && active.line == line
            && active.side == side
        {
            let can_save = !self.comment_input.read(cx).text().trim().is_empty();
            elements.push(
                v_flex()
                    .mx(px(8.))
                    .my(px(4.))
                    .p(px(6.))
                    .gap(px(6.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.text_accent.opacity(0.5))
                    .bg(colors.panel_background)
                    .font_family(Settings::get(cx).ui_font_family.clone())
                    .on_action(cx.listener(|this, _: &Submit, _, cx| this.save_active_comment(cx)))
                    .child(
                        div()
                            .rounded(px(4.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.editor_background)
                            .child(self.comment_input.clone()),
                    )
                    .child(
                        h_flex()
                            .justify_end()
                            .gap(px(6.))
                            .child(
                                Button::new("cancel-review-comment", t!("hub-cancel"))
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Subtle)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_comment = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("save-review-comment", t!("changes-review-save"))
                                    .size(ButtonSize::Compact)
                                    .style(ButtonStyle::Tinted(TintColor::Accent))
                                    .disabled(!can_save)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_active_comment(cx);
                                    })),
                            ),
                    )
                    .into_any_element(),
            );
        }

        elements
    }

    fn render_file_lines(
        &self,
        root: &Path,
        full_path: &Path,
        file: &FileDiff,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let font = Settings::get(cx).buffer_font_family.clone();
        if file.binary {
            return div()
                .px(px(28.))
                .py(px(4.))
                .child(
                    Label::new(t!("changes-binary-file"))
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .into_any_element();
        }
        if file.lines.is_empty() {
            return div()
                .px(px(28.))
                .py(px(4.))
                .child(
                    Label::new(t!("changes-no-text-changes"))
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .into_any_element();
        }
        let hidden = file.lines.len().saturating_sub(MAX_LINES_PER_FILE);
        let shown = &file.lines[..file.lines.len().min(MAX_LINES_PER_FILE)];
        let texts: Vec<String> = shown
            .iter()
            .map(|line| line.text.replace('\t', "    "))
            .collect();
        let highlights = line_highlights(&file.path, shown, &texts, &colors.syntax);
        let rows: Vec<AnyElement> = match self.effective_view_mode(cx) {
            DiffViewMode::Unified => {
                self.render_unified_lines(root, full_path, file, shown, &texts, &highlights, cx)
            }
            DiffViewMode::Split => {
                self.render_split_lines(root, full_path, file, shown, &texts, &highlights, cx)
            }
        };
        v_flex()
            .mx(px(4.))
            .mb(px(6.))
            .py(px(2.))
            .rounded(px(4.))
            .overflow_hidden()
            .bg(colors.editor_background)
            .border_1()
            .border_color(colors.border_variant)
            .font_family(font)
            .text_size(ui_px(11.5, cx))
            .line_height(ui_px(17., cx))
            .children(rows)
            .when(hidden > 0, |this| {
                this.child(
                    div().px(px(16.)).py(px(4.)).child(
                        Label::new(t!("changes-more-lines", count = hidden))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    ),
                )
            })
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_unified_lines(
        &self,
        root: &Path,
        full_path: &Path,
        file: &FileDiff,
        shown: &[DiffLine],
        texts: &[String],
        highlights: &[Vec<(Range<usize>, Hsla)>],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let can_jump = file.status != FileStatus::Deleted;
        let mut out = Vec::with_capacity(shown.len());
        let mut hunk_index = 0usize;
        for (line_ix, line) in shown.iter().enumerate() {
            if line.kind == LineKind::Hunk {
                out.push(self.render_hunk_header(
                    root,
                    file,
                    hunk_index,
                    texts[line_ix].clone(),
                    cx,
                ));
                hunk_index += 1;
                continue;
            }
            let (sign, background, text_color, comment_side, comment_line) = match line.kind {
                LineKind::Context => (
                    " ",
                    None,
                    colors.text_muted,
                    CommentSide::New,
                    line.new_line,
                ),
                LineKind::Added => (
                    "+",
                    Some(colors.success.opacity(0.14)),
                    colors.text,
                    CommentSide::New,
                    line.new_line,
                ),
                LineKind::Removed => (
                    "−",
                    Some(colors.error.opacity(0.14)),
                    colors.text,
                    CommentSide::Old,
                    line.old_line.or(line.new_line),
                ),
                LineKind::Hunk => unreachable!(),
            };
            let target_line = can_jump.then_some(line.new_line).flatten();
            let line_num_text = comment_line.map_or_else(String::new, |n| format!("{n}"));
            let spans = &highlights[line_ix];
            let text = texts[line_ix].clone();

            let row = h_flex()
                .id(ElementId::Name(
                    format!("diff-line:{}:{line_ix}", file.path).into(),
                ))
                .items_start()
                .when_some(background, |this, background| this.bg(background))
                .when_some(comment_line, |this, line_num| {
                    let path = file.path.clone();
                    let snippet = line.text.clone();
                    this.child(
                        div()
                            .id(ElementId::Name(
                                format!("diff-comment-btn:{}:{line_ix}", file.path).into(),
                            ))
                            .flex_none()
                            .w(ui_px(16., cx))
                            .text_center()
                            .cursor_pointer()
                            .text_color(colors.text_placeholder)
                            .hover(|style| {
                                style
                                    .bg(colors.text_accent.opacity(0.2))
                                    .text_color(colors.text_accent)
                            })
                            .tooltip(Tooltip::text(t!("changes-review-add-comment")))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.start_comment(
                                    path.clone(),
                                    line_num,
                                    comment_side,
                                    snippet.clone(),
                                    window,
                                    cx,
                                );
                            }))
                            .child("+"),
                    )
                })
                .child(
                    div()
                        .flex_none()
                        .w(ui_px(32., cx))
                        .pr(px(4.))
                        .text_right()
                        .text_color(colors.text_placeholder)
                        .child(line_num_text),
                )
                .child(
                    div()
                        .flex_none()
                        .w(ui_px(14., cx))
                        .text_center()
                        .text_color(colors.text_placeholder)
                        .child(sign),
                )
                .child(
                    div()
                        .id(ElementId::Name(
                            format!("diff-code:{}:{line_ix}", file.path).into(),
                        ))
                        .flex_1()
                        .min_w(px(0.))
                        .pr(px(6.))
                        .text_color(text_color)
                        .when_some(target_line, |this, target| {
                            let path = full_path.to_path_buf();
                            this.cursor_pointer()
                                .hover(|style| style.bg(colors.ghost_element_hover))
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    cx.emit(DiffEvent::OpenFile {
                                        path: path.clone(),
                                        line: Some(target),
                                    });
                                }))
                        })
                        .child(styled_diff_code(text, spans)),
                )
                .into_any_element();
            out.push(row);
            if let Some(line_num) = comment_line {
                out.extend(self.render_inline_comments(&file.path, line_num, comment_side, cx));
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn render_split_lines(
        &self,
        root: &Path,
        full_path: &Path,
        file: &FileDiff,
        shown: &[DiffLine],
        texts: &[String],
        highlights: &[Vec<(Range<usize>, Hsla)>],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let can_jump = file.status != FileStatus::Deleted;
        let split_rows = pair_split_rows(shown);
        let mut out = Vec::with_capacity(split_rows.len());

        for (row_ix, split_row) in split_rows.into_iter().enumerate() {
            match split_row {
                SplitRow::Hunk {
                    line_index,
                    hunk_index,
                } => {
                    out.push(self.render_hunk_header(
                        root,
                        file,
                        hunk_index,
                        texts[line_index].clone(),
                        cx,
                    ));
                }
                SplitRow::Pair { left, right } => {
                    let render_cell = |side_tag: &'static str,
                                       idx: Option<usize>,
                                       side: CommentSide|
                     -> AnyElement {
                        let Some(ix) = idx else {
                            return div()
                                .flex_1()
                                .min_w(px(0.))
                                .bg(colors.panel_background.opacity(0.4))
                                .child(" ")
                                .into_any_element();
                        };
                        let line = &shown[ix];
                        let (bg, text_color, num) = match line.kind {
                            LineKind::Removed => (
                                Some(colors.error.opacity(0.14)),
                                colors.text,
                                line.old_line.or(line.new_line),
                            ),
                            LineKind::Added => (
                                Some(colors.success.opacity(0.14)),
                                colors.text,
                                line.new_line,
                            ),
                            LineKind::Context => (
                                None,
                                colors.text_muted,
                                if side == CommentSide::Old {
                                    line.old_line
                                } else {
                                    line.new_line
                                },
                            ),
                            LineKind::Hunk => (None, colors.text_muted, None),
                        };
                        let jump = (side == CommentSide::New && can_jump)
                            .then_some(line.new_line)
                            .flatten();
                        h_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .items_start()
                            .overflow_hidden()
                            .when_some(bg, |this, bg| this.bg(bg))
                            .when_some(num, |this, line_num| {
                                let path = file.path.clone();
                                let snippet = line.text.clone();
                                this.child(
                                    div()
                                        .id(ElementId::Name(
                                            format!(
                                                "split-comment:{}:{side_tag}:{row_ix}",
                                                file.path
                                            )
                                            .into(),
                                        ))
                                        .flex_none()
                                        .w(ui_px(14., cx))
                                        .text_center()
                                        .cursor_pointer()
                                        .text_color(colors.text_placeholder)
                                        .hover(|style| {
                                            style
                                                .bg(colors.text_accent.opacity(0.2))
                                                .text_color(colors.text_accent)
                                        })
                                        .tooltip(Tooltip::text(t!("changes-review-add-comment")))
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.start_comment(
                                                path.clone(),
                                                line_num,
                                                side,
                                                snippet.clone(),
                                                window,
                                                cx,
                                            );
                                        }))
                                        .child("+"),
                                )
                            })
                            .child(
                                div()
                                    .flex_none()
                                    .w(ui_px(28., cx))
                                    .pr(px(4.))
                                    .text_right()
                                    .text_color(colors.text_placeholder)
                                    .child(num.map_or_else(String::new, |n| format!("{n}"))),
                            )
                            .child(
                                div()
                                    .id(ElementId::Name(
                                        format!("split-code:{}:{side_tag}:{row_ix}", file.path)
                                            .into(),
                                    ))
                                    .flex_1()
                                    .min_w(px(0.))
                                    .pr(px(4.))
                                    .text_color(text_color)
                                    .when_some(jump, |this, target| {
                                        let path = full_path.to_path_buf();
                                        this.cursor_pointer()
                                            .hover(|style| style.bg(colors.ghost_element_hover))
                                            .on_click(cx.listener(move |_, _, _, cx| {
                                                cx.emit(DiffEvent::OpenFile {
                                                    path: path.clone(),
                                                    line: Some(target),
                                                });
                                            }))
                                    })
                                    .child(styled_diff_code(texts[ix].clone(), &highlights[ix])),
                            )
                            .into_any_element()
                    };

                    out.push(
                        h_flex()
                            .w_full()
                            .items_start()
                            .child(render_cell("L", left, CommentSide::Old))
                            .child(div().flex_none().w(px(1.)).bg(colors.border_variant))
                            .child(render_cell("R", right, CommentSide::New))
                            .into_any_element(),
                    );
                    if let Some(ix) = left
                        && let Some(line_num) = shown[ix].old_line.or(shown[ix].new_line)
                    {
                        out.extend(self.render_inline_comments(
                            &file.path,
                            line_num,
                            CommentSide::Old,
                            cx,
                        ));
                    }
                    if let Some(ix) = right
                        && let Some(line_num) = shown[ix].new_line
                    {
                        out.extend(self.render_inline_comments(
                            &file.path,
                            line_num,
                            CommentSide::New,
                            cx,
                        ));
                    }
                }
            }
        }
        out
    }

    fn render_commit_box(&self, changes: &Changes, cx: &mut Context<Self>) -> Option<AnyElement> {
        if changes.scope == DiffScope::Branch || changes.files.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let staged = changes.files.iter().filter(|file| file.staged).count();
        let has_message = !self.commit_input.read(cx).text().trim().is_empty();
        let can_commit = staged > 0 && has_message && !self.busy;
        let commit_label = if staged > 0 {
            t!("changes-commit-staged", count = staged)
        } else {
            t!("changes-commit")
        };

        Some(
            v_flex()
                .flex_none()
                .gap(px(6.))
                .p(px(8.))
                .border_t_1()
                .border_color(colors.border_variant)
                .bg(colors.panel_background)
                .on_action(cx.listener(|this, _: &Submit, _, cx| this.commit(cx)))
                .child(
                    div()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.editor_background)
                        .child(self.commit_input.clone()),
                )
                .child(
                    h_flex()
                        .gap(px(6.))
                        .child(
                            div().flex_1().min_w(px(0.)).child(
                                Label::new(if staged > 0 {
                                    t!("changes-staged-count", count = staged)
                                } else {
                                    t!("changes-none-staged")
                                })
                                .size(LabelSize::XSmall)
                                .color(Color::Muted)
                                .truncate(),
                            ),
                        )
                        .child(
                            IconButton::new("suggest-commit", IconName::Sparkle)
                                .size(ButtonSize::Compact)
                                .icon_size(IconSize::XSmall)
                                .disabled(self.busy)
                                .tooltip(Tooltip::text(t!("changes-suggest-commit")))
                                .on_click(cx.listener(|this, _, _, cx| this.suggest_commit(cx))),
                        )
                        .child(
                            Button::new("commit-changes", commit_label)
                                .size(ButtonSize::Default)
                                .style(if can_commit {
                                    ButtonStyle::Tinted(TintColor::Accent)
                                } else {
                                    ButtonStyle::Filled
                                })
                                .disabled(!can_commit)
                                .loading(self.busy)
                                .tooltip(Tooltip::text(if staged == 0 {
                                    t!("changes-stage-before-commit")
                                } else {
                                    t!("changes-commit-tooltip")
                                }))
                                .on_click(cx.listener(|this, _, _, cx| this.commit(cx))),
                        ),
                )
                .into_any_element(),
        )
    }
    fn render_ship_bar(&self, changes: &Changes, cx: &mut Context<Self>) -> Option<AnyElement> {
        if remote_path::is_remote(&changes.root) {
            return None;
        }
        let branch = changes.branch.as_deref()?;
        let colors = cx.theme().colors.clone();
        let ship = &changes.ship;
        let base_short = ship.base_branch.as_deref().map(short_branch_name);
        let on_base_branch = base_short.is_some_and(|base| base == branch);

        let push_label = if ship.ahead > 0 {
            format!("{} ↑{}", t!("changes-push"), ship.ahead)
        } else if ship.upstream_branch.is_none() {
            t!("changes-publish-branch")
        } else {
            t!("changes-push")
        };
        let push_tooltip = if ship.behind > 0 {
            t!(
                "changes-push-ahead-behind",
                ahead = ship.ahead,
                behind = ship.behind
            )
        } else if ship.upstream_branch.is_none() {
            t!("changes-publish-branch-tooltip", branch = branch)
        } else {
            t!("changes-push-tooltip")
        };

        let mut row = h_flex()
            .flex_none()
            .h(ui_px(28., cx))
            .px(px(8.))
            .gap(px(6.))
            .border_b_1()
            .border_color(colors.border_variant)
            .bg(colors.panel_background)
            .child(
                Button::new("ship-push", push_label)
                    .icon(IconName::ArrowUp)
                    .size(ButtonSize::Compact)
                    .style(if ship.ahead > 0 || ship.upstream_branch.is_none() {
                        ButtonStyle::Tinted(TintColor::Accent)
                    } else {
                        ButtonStyle::Subtle
                    })
                    .disabled(self.busy)
                    .tooltip(Tooltip::text(push_tooltip))
                    .on_click(cx.listener(|this, _, _, cx| this.push_branch(cx))),
            );

        if let Some(pr) = &self.pr_info {
            let pr_url = pr.url.clone();
            let pr_tooltip = format!("PR #{}: {}", pr.number, pr.title);
            let (passed, pending, failed) = pr.check_counts();
            let total = pr.checks.len();
            row = row.child(
                Button::new("ship-open-pr", format!("PR #{}", pr.number))
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .tooltip(Tooltip::text(pr_tooltip))
                    .on_click(move |_, _, cx| cx.open_url(&pr_url)),
            );
            if total > 0 {
                let check_summary: String = pr
                    .checks
                    .iter()
                    .map(|c| {
                        let mark = match c.state {
                            CiCheckState::Passed | CiCheckState::Neutral => "✓",
                            CiCheckState::Pending => "⋯",
                            CiCheckState::Failed => "✕",
                        };
                        format!("{mark} {}", c.name)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                let (ci_label, ci_color, ci_icon) = if failed > 0 {
                    (
                        t!("changes-ci-failed", count = failed),
                        Color::Error,
                        IconName::Warning,
                    )
                } else if pending > 0 {
                    (
                        format!("{passed}/{total}"),
                        Color::Warning,
                        IconName::LoadCircle,
                    )
                } else {
                    (format!("{passed}/{total}"), Color::Success, IconName::Check)
                };
                row = row.child(
                    h_flex()
                        .id("ship-ci-pill")
                        .flex_none()
                        .h(ui_px(20., cx))
                        .px(px(5.))
                        .gap(px(4.))
                        .rounded(px(4.))
                        .bg(colors.element_background)
                        .tooltip(Tooltip::text(check_summary))
                        .child(Icon::new(ci_icon).size(IconSize::XSmall).color(ci_color))
                        .child(Label::new(ci_label).size(LabelSize::XSmall).color(ci_color)),
                );
                if failed > 0 {
                    row = row.child(
                        Button::new("ship-fix-ci", t!("changes-fix-ci"))
                            .icon(IconName::Sparkle)
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Tinted(TintColor::Error))
                            .disabled(self.busy)
                            .tooltip(Tooltip::text(t!("changes-fix-ci-tooltip")))
                            .on_click(cx.listener(|this, _, _, cx| this.ask_agent_fix_ci(cx))),
                    );
                }
            }
        } else if self.pr_loading {
            row = row.child(
                h_flex()
                    .gap(px(4.))
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Muted))
                    .child(
                        Label::new(t!("changes-pr-checking"))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    ),
            );
        } else if ship.github.is_some() && (!on_base_branch || ship.branch_commits_ahead > 0) {
            row = row.child(
                Button::new("ship-create-pr", t!("changes-create-pr"))
                    .icon(IconName::Fork)
                    .size(ButtonSize::Compact)
                    .style(ButtonStyle::Subtle)
                    .disabled(self.busy)
                    .tooltip(Tooltip::text(t!("changes-create-pr-tooltip")))
                    .on_click(cx.listener(|this, _, _, cx| this.create_or_open_pr(cx))),
            );
        }

        Some(row.into_any_element())
    }

    fn render_review_tray(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.review_comments.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let count = self.review_comments.len();
        Some(
            h_flex()
                .flex_none()
                .h(ui_px(30., cx))
                .px(px(8.))
                .gap(px(6.))
                .border_b_1()
                .border_color(colors.text_accent.opacity(0.35))
                .bg(colors.info_background.opacity(0.55))
                .child(
                    Icon::new(IconName::Message)
                        .size(IconSize::XSmall)
                        .color(Color::Accent),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(t!("changes-review-count", count = count))
                            .size(LabelSize::XSmall)
                            .weight(FontWeight::MEDIUM)
                            .color(Color::Default)
                            .truncate(),
                    ),
                )
                .child(
                    Button::new("send-review-comments", t!("changes-review-send"))
                        .icon(IconName::Sparkle)
                        .size(ButtonSize::Compact)
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .on_click(cx.listener(|this, _, _, cx| this.send_review_comments(cx))),
                )
                .child(
                    IconButton::new("clear-review-comments", IconName::Trash)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("changes-review-clear")))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.review_comments.clear();
                            this.active_comment = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }
}

fn styled_diff_code(text: String, spans: &[(Range<usize>, Hsla)]) -> StyledText {
    if text.is_empty() {
        StyledText::new(" ")
    } else {
        StyledText::new(text).with_highlights(spans.iter().map(|(range, color)| {
            let style = HighlightStyle {
                color: Some(*color),
                ..HighlightStyle::default()
            };
            (range.clone(), style)
        }))
    }
}

impl Render for DiffPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let loading = matches!(self.state, State::Loading);
        self.animation.set_active(
            loading || self.refreshing || self.busy || self.pr_loading,
            cx,
        );
        let colors = cx.theme().colors.clone();
        let (branch, has_files, any_unstaged, any_staged, has_base_branch, base_label) =
            match &self.state {
                State::Loaded(changes) => (
                    changes.branch.clone(),
                    !changes.files.is_empty(),
                    changes.scope == DiffScope::WorkingTree
                        && changes
                            .files
                            .iter()
                            .any(|file| !file.staged || file.unstaged),
                    changes.scope == DiffScope::WorkingTree
                        && changes.files.iter().any(|file| file.staged),
                    changes.ship.base_branch.is_some(),
                    changes
                        .ship
                        .base_branch
                        .as_deref()
                        .map(short_branch_name)
                        .map(str::to_string),
                ),
                _ => (None, false, false, false, false, None),
            };
        let ship_bar = match &self.state {
            State::Loaded(changes) => self.render_ship_bar(changes, cx),
            _ => None,
        };
        let review_tray = self.render_review_tray(cx);
        let commit_box = match &self.state {
            State::Loaded(changes) => self.render_commit_box(changes, cx),
            _ => None,
        };
        let content = match &self.state {
            State::NoProject => self.render_message(t!("changes-no-session")),
            State::Loading => h_flex()
                .flex_1()
                .justify_center()
                .gap(px(8.))
                .child(Spinner::new().size(IconSize::Small).color(Color::Muted))
                .child(LoadingLabel::new(t!("changes-reading-git-diff")).size(LabelSize::Small))
                .into_any_element(),
            State::NotARepository => self.render_message(t!("changes-not-a-repository")),
            State::Failed(error) => {
                self.render_message(t!("changes-git-diff-failed", error = error))
            }
            State::Loaded(changes) if changes.files.is_empty() => {
                if changes.scope == DiffScope::Branch {
                    let base = changes.base_branch_label.as_deref().unwrap_or("main");
                    self.render_message(t!("changes-branch-none", base = base))
                } else {
                    self.render_message(t!("changes-none"))
                }
            }
            State::Loaded(changes) => {
                let root = changes.root.clone();
                let files: Vec<AnyElement> = changes
                    .files
                    .iter()
                    .map(|file| self.render_file(file, &root, cx))
                    .collect();
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(
                        div()
                            .id("diff-files")
                            .track_scroll(&self.scroll)
                            .size_full()
                            .overflow_y_scroll()
                            .px(px(6.))
                            .pb(px(10.))
                            .children(files),
                    )
                    .child(Scrollbar::new("diff-scrollbar", self.scroll.clone()))
                    .into_any_element()
            }
        };
        let toolbar = self.workspace.is_some().then(|| {
            let scope = self.scope;
            let view_mode = self.view_mode;
            let branch_tooltip = match &base_label {
                Some(base) => t!("changes-scope-branch-tooltip", base = base),
                None => t!("changes-scope-branch"),
            };
            h_flex()
                .flex_none()
                .h(ui_px(30., cx))
                .pl(px(10.))
                .pr(px(6.))
                .gap(px(5.))
                .border_b_1()
                .border_color(colors.border_variant)
                .when_some(branch, |this, branch| {
                    this.child(
                        h_flex()
                            .id("changes-branch-pill")
                            .flex_none()
                            .max_w(px(100.))
                            .gap(px(4.))
                            .px(px(5.))
                            .h(ui_px(20., cx))
                            .rounded(px(4.))
                            .bg(colors.element_background)
                            .tooltip(Tooltip::text(t!("changes-branch", branch = branch)))
                            .child(
                                Icon::new(IconName::Fork)
                                    .size(IconSize::XSmall)
                                    .color(Color::Accent),
                            )
                            .child(
                                div().min_w(px(0.)).child(
                                    Label::new(branch)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Default)
                                        .truncate(),
                                ),
                            ),
                    )
                })
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(self.summary().unwrap_or_else(|| t!("changes-title")))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted)
                            .truncate(),
                    ),
                )
                .when(has_base_branch, |this| {
                    this.child(
                        h_flex()
                            .flex_none()
                            .h(ui_px(20., cx))
                            .p(px(1.))
                            .rounded(px(4.))
                            .bg(colors.element_background)
                            .child(
                                div()
                                    .id("diff-scope-working")
                                    .px(px(5.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .rounded(px(3.))
                                    .cursor_pointer()
                                    .when(scope == DiffScope::WorkingTree, |this| {
                                        this.bg(colors.ghost_element_selected)
                                    })
                                    .tooltip(Tooltip::text(t!("changes-scope-working-tooltip")))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_scope(DiffScope::WorkingTree, cx)
                                    }))
                                    .child(
                                        Label::new(t!("changes-scope-working"))
                                            .size(LabelSize::XSmall)
                                            .color(if scope == DiffScope::WorkingTree {
                                                Color::Default
                                            } else {
                                                Color::Muted
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("diff-scope-branch")
                                    .px(px(5.))
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .rounded(px(3.))
                                    .cursor_pointer()
                                    .when(scope == DiffScope::Branch, |this| {
                                        this.bg(colors.ghost_element_selected)
                                    })
                                    .tooltip(Tooltip::text(branch_tooltip))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_scope(DiffScope::Branch, cx)
                                    }))
                                    .child(
                                        Label::new(t!("changes-scope-branch"))
                                            .size(LabelSize::XSmall)
                                            .color(if scope == DiffScope::Branch {
                                                Color::Default
                                            } else {
                                                Color::Muted
                                            }),
                                    ),
                            ),
                    )
                })
                .child(
                    h_flex()
                        .flex_none()
                        .h(ui_px(20., cx))
                        .p(px(1.))
                        .rounded(px(4.))
                        .bg(colors.element_background)
                        .child(
                            div()
                                .id("diff-view-unified")
                                .px(px(5.))
                                .h_full()
                                .flex()
                                .items_center()
                                .rounded(px(3.))
                                .cursor_pointer()
                                .when(view_mode == DiffViewMode::Unified, |this| {
                                    this.bg(colors.ghost_element_selected)
                                })
                                .tooltip(Tooltip::text(t!("changes-view-unified-tooltip")))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.set_view_mode(DiffViewMode::Unified, window, cx)
                                }))
                                .child(
                                    Label::new(t!("changes-view-unified"))
                                        .size(LabelSize::XSmall)
                                        .color(if view_mode == DiffViewMode::Unified {
                                            Color::Default
                                        } else {
                                            Color::Muted
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .id("diff-view-split")
                                .px(px(5.))
                                .h_full()
                                .flex()
                                .items_center()
                                .rounded(px(3.))
                                .cursor_pointer()
                                .when(view_mode == DiffViewMode::Split, |this| {
                                    this.bg(colors.ghost_element_selected)
                                })
                                .tooltip(Tooltip::text(t!("changes-view-split-tooltip")))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.set_view_mode(DiffViewMode::Split, window, cx)
                                }))
                                .child(
                                    Label::new(t!("changes-view-split"))
                                        .size(LabelSize::XSmall)
                                        .color(if view_mode == DiffViewMode::Split {
                                            Color::Default
                                        } else {
                                            Color::Muted
                                        }),
                                ),
                        ),
                )
                .when(any_unstaged, |this| {
                    this.child(
                        IconButton::new("stage-all-diff", IconName::Plus)
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .disabled(self.busy)
                            .tooltip(Tooltip::text(t!("changes-stage-all")))
                            .on_click(cx.listener(|this, _, _, cx| this.stage_all(cx))),
                    )
                })
                .when(any_staged, |this| {
                    this.child(
                        IconButton::new("unstage-all-diff", IconName::Dash)
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .disabled(self.busy)
                            .tooltip(Tooltip::text(t!("changes-unstage-all")))
                            .on_click(cx.listener(|this, _, _, cx| this.unstage_all(cx))),
                    )
                })
                .when(has_files, |this| {
                    this.child(
                        IconButton::new("review-all-diff", IconName::Sparkle)
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(t!("changes-ask-review-all")))
                            .on_click(cx.listener(|this, _, _, cx| this.ask_agent_review_all(cx))),
                    )
                })
                .child(
                    IconButton::new("refresh-diff", IconName::Refresh)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .loading(self.refreshing)
                        .tooltip(Tooltip::text(t!("changes-refresh")))
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_with_pr(true, cx))),
                )
        });

        let discard_banner = self.confirm_discard.as_ref().map(|target| {
            let prompt = match target {
                DiscardTarget::File(file) => t!("changes-discard-confirm", path = file.path),
                DiscardTarget::Hunk { file, hunk_index } => t!(
                    "changes-discard-hunk-confirm",
                    hunk = hunk_index + 1,
                    path = file.path
                ),
            };
            v_flex()
                .flex_none()
                .gap(px(6.))
                .px(px(10.))
                .py(px(8.))
                .border_b_1()
                .border_color(colors.error.opacity(0.35))
                .bg(colors.error_background)
                .child(
                    Label::new(prompt)
                        .size(LabelSize::XSmall)
                        .color(Color::Default),
                )
                .child(
                    h_flex()
                        .gap(px(6.))
                        .child(
                            Button::new("confirm-discard", t!("changes-discard"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Tinted(TintColor::Error))
                                .disabled(self.busy)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.confirm_discard_now(cx)),
                                ),
                        )
                        .child(
                            Button::new("cancel-discard", t!("hub-cancel"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirm_discard = None;
                                    cx.notify();
                                })),
                        ),
                )
        });

        let notice_banner = self.notice.as_ref().map(|(text, color)| {
            h_flex()
                .flex_none()
                .gap(px(6.))
                .px(px(10.))
                .py(px(6.))
                .border_b_1()
                .border_color(colors.border_variant)
                .bg(colors.elevated_surface_background)
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(text.clone())
                            .size(LabelSize::XSmall)
                            .color(*color)
                            .truncate(),
                    ),
                )
                .child(
                    IconButton::new("dismiss-diff-notice", IconName::Close)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.notice = None;
                            cx.notify();
                        })),
                )
        });

        v_flex()
            .size_full()
            .children(toolbar)
            .children(ship_bar)
            .children(review_tray)
            .children(discard_banner)
            .children(notice_banner)
            .child(content)
            .children(commit_box)
    }
}

/// `Ok(None)` when the folder is not inside a git work tree.
fn load_changes(workspace: &Path, scope: DiffScope) -> Result<Option<Changes>, String> {
    let root = match git(workspace, &["rev-parse", "--show-toplevel"]) {
        Ok(output) => remote_path::beside(workspace, output.trim_end_matches(['\n', '\r'])),
        Err(GitError::Failed(_)) => return Ok(None),
        Err(GitError::Spawn(error)) => return Err(error),
    };
    let branch = git(&root, &["symbolic-ref", "--short", "-q", "HEAD"])
        .or_else(|_| git(&root, &["rev-parse", "--short", "HEAD"]))
        .ok()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty());
    let base = head_base(&root).map_err(GitError::message)?;
    let has_head = base == "HEAD";
    let ship = load_ship_info(&root, branch.as_deref());

    if scope == DiffScope::Branch {
        let base_ref = ship.base_branch.clone();
        let base_branch_label = base_ref
            .as_deref()
            .map(short_branch_name)
            .map(str::to_string);
        let mut files = if let (true, Some(base_ref)) = (has_head, base_ref.as_deref()) {
            let merge_base = git(&root, &["merge-base", base_ref, "HEAD"])
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| base_ref.to_string());
            let range = format!("{merge_base}..HEAD");
            let diff = git(
                &root,
                &[
                    "-c",
                    "core.quotePath=false",
                    "diff",
                    "--no-color",
                    "--no-ext-diff",
                    "--find-renames",
                    &range,
                ],
            )
            .map_err(GitError::message)?;
            parse_diff(&diff)
        } else {
            Vec::new()
        };
        files.sort_by(|left, right| left.path.cmp(&right.path));
        return Ok(Some(Changes {
            root,
            branch,
            has_head,
            scope,
            base_branch_label,
            ship,
            files,
        }));
    }

    let status_out = git(
        &root,
        &[
            "-c",
            "core.quotePath=false",
            "status",
            "--porcelain=v1",
            "-z",
        ],
    )
    .unwrap_or_default();
    let stage_map = parse_porcelain_z(&status_out);
    let diff = git(
        &root,
        &[
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--find-renames",
            &base,
        ],
    )
    .map_err(GitError::message)?;
    let mut files = parse_diff(&diff);
    for file in &mut files {
        if let Some(&(staged, unstaged)) = stage_map.get(&file.path) {
            file.staged = staged;
            file.unstaged = unstaged;
        } else {
            file.unstaged = true;
        }
    }
    let untracked = git(&root, &["ls-files", "--others", "--exclude-standard", "-z"])
        .map_err(GitError::message)?;
    for path in untracked.split('\0').filter(|path| !path.is_empty()) {
        files.push(untracked_file(&root, path));
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(Some(Changes {
        root,
        branch,
        has_head,
        scope,
        base_branch_label: ship
            .base_branch
            .as_deref()
            .map(short_branch_name)
            .map(str::to_string),
        ship,
        files,
    }))
}

fn stage_path(root: &Path, path: &str, old_path: Option<&str>) -> Result<(), String> {
    if let Some(old_path) = old_path {
        git(root, &["add", "-A", "--", old_path, path]).map_err(GitError::message)?;
    } else {
        git(root, &["add", "-A", "--", path]).map_err(GitError::message)?;
    }
    Ok(())
}

fn unstage_path(
    root: &Path,
    path: &str,
    old_path: Option<&str>,
    has_head: bool,
) -> Result<(), String> {
    if has_head {
        if let Some(old_path) = old_path {
            git(root, &["reset", "-q", "HEAD", "--", old_path, path]).map_err(GitError::message)?;
        } else {
            git(root, &["reset", "-q", "HEAD", "--", path]).map_err(GitError::message)?;
        }
    } else {
        git(root, &["rm", "--cached", "-q", "-r", "--", path]).map_err(GitError::message)?;
    }
    Ok(())
}

fn discard_path(root: &Path, file: &FileDiff, has_head: bool) -> Result<(), String> {
    match file.status {
        FileStatus::Untracked => remove_or_trash(&root.join(&file.path)),
        FileStatus::Added => {
            let _ = git(root, &["rm", "--cached", "-q", "-f", "--", &file.path]);
            let full = root.join(&file.path);
            if full.exists() {
                remove_or_trash(&full)?;
            }
            Ok(())
        }
        FileStatus::Renamed => {
            if let Some(old_path) = &file.old_path {
                if has_head {
                    git(root, &["reset", "-q", "HEAD", "--", old_path, &file.path])
                        .map_err(GitError::message)?;
                    git(root, &["checkout", "HEAD", "--", old_path]).map_err(GitError::message)?;
                }
                let full = root.join(&file.path);
                if full.exists() {
                    remove_or_trash(&full)?;
                }
                Ok(())
            } else {
                git(root, &["checkout", "HEAD", "--", &file.path]).map_err(GitError::message)?;
                Ok(())
            }
        }
        FileStatus::Modified | FileStatus::Deleted => {
            if has_head {
                git(root, &["checkout", "HEAD", "--", &file.path]).map_err(GitError::message)?;
            } else {
                git(root, &["checkout", "--", &file.path]).map_err(GitError::message)?;
            }
            Ok(())
        }
    }
}

fn remove_or_trash(path: &Path) -> Result<(), String> {
    if crate::platform::move_to_trash(path).is_ok() {
        return Ok(());
    }
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|error| error.to_string())
    } else if path.exists() {
        fs::remove_file(path).map_err(|error| error.to_string())
    } else {
        Ok(())
    }
}

/// Parses `git status --porcelain=v1 -z` into `path -> (staged, unstaged)`.
pub(crate) fn parse_porcelain_z(output: &str) -> HashMap<String, (bool, bool)> {
    let mut map = HashMap::new();
    let mut parts = output.split('\0');
    while let Some(entry) = parts.next() {
        let bytes = entry.as_bytes();
        if bytes.len() < 4 || bytes[2] != b' ' {
            continue;
        }
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        let path = &entry[3..];
        if matches!(x, 'R' | 'C') {
            // Rename/copy emits a second NUL-terminated old path immediately after.
            let _ = parts.next();
        }
        let staged = !matches!(x, ' ' | '?' | '!');
        let unstaged = !matches!(y, ' ' | '!');
        map.insert(path.to_string(), (staged, unstaged));
    }
    map
}

/// Produces a concise Conventional Commit draft from staged (or all) changed files.
pub(crate) fn suggest_commit_message(files: &[FileDiff]) -> String {
    let staged: Vec<&FileDiff> = files.iter().filter(|file| file.staged).collect();
    let selected: Vec<&FileDiff> = if staged.is_empty() {
        files.iter().collect()
    } else {
        staged
    };
    if selected.is_empty() {
        return String::new();
    }
    let all_docs = selected.iter().all(|file| {
        file.path.ends_with(".md") || file.path.starts_with("docs/") || file.path.ends_with(".ftl")
    });
    let all_tests = selected
        .iter()
        .all(|file| file.path.contains("test") || file.path.contains("spec"));
    let all_new = selected
        .iter()
        .all(|file| matches!(file.status, FileStatus::Added | FileStatus::Untracked));
    let kind = if all_docs {
        "docs"
    } else if all_tests {
        "test"
    } else if all_new {
        "feat"
    } else {
        "chore"
    };

    let names: Vec<&str> = selected
        .iter()
        .map(|file| file.path.rsplit('/').next().unwrap_or(&file.path))
        .collect();
    let verb = if all_new { "add" } else { "update" };
    match names.as_slice() {
        [only] => format!("{kind}: {verb} {only}"),
        [first, second] => format!("{kind}: {verb} {first} and {second}"),
        [first, ..] => format!("{kind}: {verb} {first} and {} more files", names.len() - 1),
        [] => String::new(),
    }
}

/// What to diff against: HEAD, or the empty tree in a fresh repository.
fn head_base(root: &Path) -> Result<String, GitError> {
    match git(root, &["rev-parse", "--verify", "--quiet", "HEAD"]) {
        Ok(_) => Ok("HEAD".to_string()),
        Err(_) => Ok(git(root, &["hash-object", "-t", "tree", "/dev/null"])?
            .trim()
            .to_string()),
    }
}

/// A change of one kind since HEAD, as lines of the new file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Changed,
    Deleted,
}

/// One hunk of a file's diff since HEAD. `first_line` is the 1-based new-file
/// line the hunk starts at; a deletion sits at the boundary before that line.
/// `lines` is the number of changed new lines, or deleted old lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeBlock {
    pub first_line: u32,
    pub lines: u32,
    pub kind: ChangeKind,
}

/// Reads the `@@ -old +new @@` hunk headers of a `-U0` diff.
pub fn parse_change_blocks(patch: &str) -> Vec<ChangeBlock> {
    let mut blocks = Vec::new();
    for line in patch.lines() {
        let Some(rest) = line.strip_prefix("@@ ") else {
            continue;
        };
        let Some((old, rest)) = rest.split_once(' ') else {
            continue;
        };
        let Some((new, _)) = rest.split_once(' ') else {
            continue;
        };
        let Some((_, old_len)) = parse_range(old.strip_prefix('-')) else {
            continue;
        };
        let Some((new_start, new_len)) = parse_range(new.strip_prefix('+')) else {
            continue;
        };
        let block = match (old_len, new_len) {
            (0, lines) => ChangeBlock {
                first_line: new_start,
                lines,
                kind: ChangeKind::Added,
            },
            (lines, 0) => ChangeBlock {
                first_line: new_start + 1,
                lines,
                kind: ChangeKind::Deleted,
            },
            (_, lines) => ChangeBlock {
                first_line: new_start,
                lines,
                kind: ChangeKind::Changed,
            },
        };
        blocks.push(block);
    }
    blocks
}

/// `5,3` as `(5, 3)`; a range without a count has one line, unless it starts at 0.
fn parse_range(range: Option<&str>) -> Option<(u32, u32)> {
    let range = range?;
    let (start, len) = match range.split_once(',') {
        Some((start, len)) => (start, Some(len)),
        None => (range, None),
    };
    let start: u32 = start.parse().ok()?;
    let len = match len {
        Some(len) => len.parse().ok()?,
        None => u32::from(start > 0),
    };
    Some((start, len))
}

/// The log git appends to whenever HEAD of the file's repository moves (a
/// commit, a checkout, a reset), or `None` outside a repository.
pub fn head_log(file: &Path) -> Option<PathBuf> {
    let (directory, _) = location(file)?;
    let git_directory = file_git(&directory, &["rev-parse", "--absolute-git-dir"]).ok()?;
    let git_directory = git_directory.trim_end_matches(['\n', '\r']);
    Some(remote_path::beside(file, git_directory).join("logs/HEAD"))
}

/// The changes since HEAD of a file with `line_count` lines, from top to
/// bottom. Empty when it is unchanged, ignored, binary or not in a work tree.
pub fn file_changes(file: &Path, line_count: u32) -> Vec<ChangeBlock> {
    let Some((directory, name)) = location(file) else {
        return Vec::new();
    };
    let Ok(base) = head_base(&directory) else {
        return Vec::new();
    };
    let Ok(patch) = file_git(
        &directory,
        &[
            "diff",
            "--no-color",
            "--no-ext-diff",
            // Its output has other line numbers than the file.
            "--no-textconv",
            "--inter-hunk-context=0",
            "-U0",
            &base,
            "--",
            &name,
        ],
    ) else {
        return Vec::new();
    };
    let blocks = parse_change_blocks(&patch);
    if !blocks.is_empty() {
        return blocks;
    }
    let untracked = file_git(
        &directory,
        &["ls-files", "--others", "--exclude-standard", "--", &name],
    )
    .is_ok_and(|output| !output.is_empty());
    if !untracked {
        return Vec::new();
    }
    vec![ChangeBlock {
        first_line: 1,
        lines: line_count,
        kind: ChangeKind::Added,
    }]
}

/// The folder and name of a file behind any symlinks. Git runs in that folder,
/// so a file outside the project is compared in its own repository.
fn location(file: &Path) -> Option<(PathBuf, String)> {
    let file = place::canonical(file).ok()?;
    let name = file.file_name()?.to_str()?.to_string();
    Some((file.parent()?.to_path_buf(), name))
}

/// Git for one open file. It runs on its own while pi works in the same
/// repository, so it takes no locks. As in Zed, no fsmonitor hook is started.
fn file_git(directory: &Path, arguments: &[&str]) -> Result<String, GitError> {
    let mut all = vec![
        "--no-optional-locks",
        // `[id].tsx` is a name, not a pattern.
        "--literal-pathspecs",
        "-c",
        "core.fsmonitor=false",
        // Keeps the patch small when HEAD has a huge version of the file.
        "-c",
        "core.bigFileThreshold=16m",
    ];
    all.extend(arguments);
    git(directory, &all)
}

enum GitError {
    Spawn(String),
    Failed(String),
}

impl GitError {
    fn message(self) -> String {
        match self {
            GitError::Spawn(message) | GitError::Failed(message) => message,
        }
    }
}

fn git(directory: &Path, arguments: &[&str]) -> Result<String, GitError> {
    let output = place::git(directory, arguments).map_err(|error| {
        GitError::Spawn(if place::is_offline(&error) {
            error.to_string()
        } else {
            t!("changes-could-not-run-git", error = error)
        })
    })?;
    if !output.success {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(GitError::Failed(if stderr.is_empty() {
            t!("changes-git-exited-with", status = output.status)
        } else {
            stderr
        }));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn untracked_file(root: &Path, path: &str) -> FileDiff {
    let mut file = FileDiff {
        path: path.to_string(),
        old_path: None,
        status: FileStatus::Untracked,
        staged: false,
        unstaged: true,
        binary: false,
        additions: 0,
        deletions: 0,
        lines: Vec::new(),
    };
    let full_path = root.join(path);
    let too_big =
        place::metadata(&full_path).is_ok_and(|metadata| metadata.len > MAX_UNTRACKED_BYTES);
    match place::read(&full_path, MAX_UNTRACKED_BYTES) {
        Ok(bytes) if !too_big && !bytes.contains(&0) => {
            let text = String::from_utf8_lossy(&bytes);
            file.lines = text
                .lines()
                .enumerate()
                .map(|(ix, line)| DiffLine {
                    kind: LineKind::Added,
                    text: line.to_string(),
                    old_line: None,
                    new_line: Some((ix + 1) as u32),
                })
                .collect();
            file.additions = file.lines.len();
        }
        _ => file.binary = true,
    }
    file
}

/// Parses `git diff` output (unified format, no color).
pub fn parse_diff(output: &str) -> Vec<FileDiff> {
    let mut files: Vec<FileDiff> = Vec::new();
    let mut in_hunk = false;
    let mut next_old_line: Option<u32> = None;
    let mut next_new_line: Option<u32> = None;
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            in_hunk = false;
            next_old_line = None;
            next_new_line = None;
            let path = rest
                .split_once(" b/")
                .map(|(_, path)| path)
                .unwrap_or(rest)
                .to_string();
            files.push(FileDiff {
                path,
                old_path: None,
                status: FileStatus::Modified,
                staged: false,
                unstaged: false,
                binary: false,
                additions: 0,
                deletions: 0,
                lines: Vec::new(),
            });
            continue;
        }
        let Some(file) = files.last_mut() else {
            continue;
        };
        if line.starts_with("@@") {
            in_hunk = true;
            let (hunk_old, hunk_new) =
                parse_hunk_starts(line).map_or((None, None), |(old, new)| (Some(old), Some(new)));
            next_old_line = hunk_old;
            next_new_line = hunk_new;
            file.lines.push(DiffLine {
                kind: LineKind::Hunk,
                text: line.to_string(),
                old_line: hunk_old.map(|n| n.max(1)),
                new_line: hunk_new.map(|n| n.max(1)),
            });
            continue;
        }
        if !in_hunk {
            if line.starts_with("new file mode") {
                file.status = FileStatus::Added;
            } else if line.starts_with("deleted file mode") {
                file.status = FileStatus::Deleted;
            } else if let Some(from) = line.strip_prefix("rename from ") {
                file.status = FileStatus::Renamed;
                file.old_path = Some(from.to_string());
            } else if let Some(to) = line.strip_prefix("rename to ") {
                file.path = to.to_string();
            } else if line.starts_with("Binary files ") {
                file.binary = true;
            } else if let Some(path) = line.strip_prefix("+++ b/") {
                file.path = path.to_string();
            }
            continue;
        }
        let (kind, text) = match line.as_bytes().first() {
            Some(b'+') => (LineKind::Added, &line[1..]),
            Some(b'-') => (LineKind::Removed, &line[1..]),
            Some(b' ') => (LineKind::Context, &line[1..]),
            // "\ No newline at end of file" and anything unexpected.
            _ => continue,
        };
        let (old_line, new_line) = match kind {
            LineKind::Added => {
                file.additions += 1;
                let current = next_new_line;
                if let Some(n) = &mut next_new_line {
                    *n = n.saturating_add(1);
                }
                (None, current.map(|n| n.max(1)))
            }
            LineKind::Removed => {
                file.deletions += 1;
                let current_old = next_old_line;
                if let Some(n) = &mut next_old_line {
                    *n = n.saturating_add(1);
                }
                (
                    current_old.map(|n| n.max(1)),
                    next_new_line.map(|n| n.max(1)),
                )
            }
            LineKind::Context => {
                let current_old = next_old_line;
                if let Some(n) = &mut next_old_line {
                    *n = n.saturating_add(1);
                }
                let current_new = next_new_line;
                if let Some(n) = &mut next_new_line {
                    *n = n.saturating_add(1);
                }
                (current_old.map(|n| n.max(1)), current_new.map(|n| n.max(1)))
            }
            LineKind::Hunk => (None, None),
        };
        file.lines.push(DiffLine {
            kind,
            text: text.to_string(),
            old_line,
            new_line,
        });
    }
    files
}

fn parse_hunk_starts(header: &str) -> Option<(u32, u32)> {
    let rest = header.strip_prefix("@@ ")?;
    let (old_part, rest) = rest.split_once(' ')?;
    let (new_part, _) = rest.split_once(' ')?;
    let (old_start, _) = parse_range(old_part.strip_prefix('-'))?;
    let (new_start, _) = parse_range(new_part.strip_prefix('+'))?;
    Some((old_start, new_start))
}

/// Syntax colors for each diff line, as ranges within the line's text. The
/// new side (context and added lines) and the old side (context and removed
/// lines) are highlighted as two continuous texts, so strings and comments
/// that span lines keep their colors. Hunk headers stay plain.
fn line_highlights(
    path: &str,
    lines: &[DiffLine],
    texts: &[String],
    colors: &SyntaxColors,
) -> Vec<Vec<(Range<usize>, Hsla)>> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let language = name
        .rsplit_once('.')
        .map_or(name, |(_, extension)| extension);
    let mut new_side = String::new();
    let mut old_side = String::new();
    // For each line: which side it is read from, and where it starts there.
    let mut places = Vec::with_capacity(lines.len());
    for (line, text) in lines.iter().zip(texts) {
        let place = match line.kind {
            LineKind::Hunk => None,
            LineKind::Context => {
                old_side.push_str(text);
                old_side.push('\n');
                Some((true, push_line(&mut new_side, text)))
            }
            LineKind::Added => Some((true, push_line(&mut new_side, text))),
            LineKind::Removed => Some((false, push_line(&mut old_side, text))),
        };
        places.push(place);
    }
    let new_spans = crate::highlight::highlight(&new_side, Some(language), colors);
    let old_spans = crate::highlight::highlight(&old_side, Some(language), colors);
    places
        .into_iter()
        .zip(texts)
        .map(|(place, text)| {
            let Some((new, start)) = place else {
                return Vec::new();
            };
            let Some(spans) = (if new { &new_spans } else { &old_spans }) else {
                return Vec::new();
            };
            let end = start + text.len();
            let first = spans.partition_point(|(range, _)| range.end <= start);
            spans[first..]
                .iter()
                .take_while(|(range, _)| range.start < end)
                .map(|(range, color)| {
                    (
                        range.start.max(start) - start..range.end.min(end) - start,
                        *color,
                    )
                })
                .filter(|(range, _)| !range.is_empty())
                .collect()
        })
        .collect()
}

/// Appends `text` as a line and returns where it starts.
fn push_line(side: &mut String, text: &str) -> usize {
    let start = side.len();
    side.push_str(text);
    side.push('\n');
    start
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::*;

    #[test]
    fn highlights_each_side_of_a_rust_diff() {
        let lines = vec![
            DiffLine {
                kind: LineKind::Hunk,
                text: "@@ -1,2 +1,2 @@".into(),
                old_line: Some(1),
                new_line: Some(1),
            },
            DiffLine {
                kind: LineKind::Context,
                text: "fn main() {".into(),
                old_line: Some(1),
                new_line: Some(1),
            },
            DiffLine {
                kind: LineKind::Removed,
                text: "    let a = 1;".into(),
                old_line: Some(2),
                new_line: Some(2),
            },
            DiffLine {
                kind: LineKind::Added,
                text: "    let b = \"two\";".into(),
                old_line: None,
                new_line: Some(2),
            },
        ];
        let texts: Vec<String> = lines.iter().map(|line| line.text.clone()).collect();
        let colors = crate::ui::Theme::ayu(true).colors.syntax;
        let spans = line_highlights("src/main.rs", &lines, &texts, &colors);
        assert!(spans[0].is_empty(), "hunk headers stay plain");
        for (spans, text) in spans.iter().zip(&texts).skip(1) {
            assert!(!spans.is_empty(), "no colors in {text:?}");
            for (range, _) in spans {
                assert!(range.end <= text.len());
            }
        }
        let keyword = |index: usize, word: &str| {
            let start = texts[index].find(word).unwrap();
            spans[index].iter().any(|(range, _)| range.contains(&start))
        };
        assert!(keyword(1, "fn"));
        assert!(keyword(2, "let"));
        assert!(keyword(3, "\"two\""));
    }

    #[test]
    fn parses_change_blocks_from_zero_context_hunks() {
        let patch = "\
diff --git a/f.txt b/f.txt
index 1111111..2222222 100644
--- a/f.txt
+++ b/f.txt
@@ -5,3 +5,2 @@ fn main() {
-old
-other
+new
@@ -11,0 +11,2 @@
+added
+lines
@@ -20,2 +19,0 @@
-bye
-gone
\\ No newline at end of file
";
        let blocks = parse_change_blocks(patch);
        assert_eq!(
            blocks,
            [
                ChangeBlock {
                    first_line: 5,
                    lines: 2,
                    kind: ChangeKind::Changed,
                },
                ChangeBlock {
                    first_line: 11,
                    lines: 2,
                    kind: ChangeKind::Added,
                },
                ChangeBlock {
                    first_line: 20,
                    lines: 2,
                    kind: ChangeKind::Deleted,
                },
            ]
        );
        assert_eq!(
            parse_change_blocks("@@ -0,0 +1,3 @@\n+a\n+b\n+c\n"),
            [ChangeBlock {
                first_line: 1,
                lines: 3,
                kind: ChangeKind::Added,
            }]
        );
        assert_eq!(
            parse_change_blocks("@@ -1 +1 @@\nx\n"),
            [ChangeBlock {
                first_line: 1,
                lines: 1,
                kind: ChangeKind::Changed,
            }]
        );
        assert_eq!(
            parse_change_blocks("@@ -1,5 +0,0 @@\n-a\n"),
            [ChangeBlock {
                first_line: 1,
                lines: 5,
                kind: ChangeKind::Deleted,
            }]
        );
        assert!(parse_change_blocks("no hunks here\n+not a header\n").is_empty());
    }

    /// A new empty folder for a test, removed again when dropped.
    struct TestFolder(PathBuf);

    impl TestFolder {
        fn new(name: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos());
            let path =
                std::env::temp_dir().join(format!("pi-gpui-{name}-{}-{nanos}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            path
        }

        fn git(&self, arguments: &[&str]) {
            let output = Command::new("git")
                .arg("-C")
                .arg(&self.0)
                .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
                .args(["-c", "commit.gpgSign=false"])
                .args(arguments)
                .output()
                .unwrap();
            assert!(output.status.success(), "{arguments:?}: {output:?}");
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn block(kind: ChangeKind, first_line: u32, lines: u32) -> ChangeBlock {
        ChangeBlock {
            first_line,
            lines,
            kind,
        }
    }

    #[test]
    fn file_changes_reads_tracked_untracked_and_ignored_files() {
        use ChangeKind::{Added, Changed, Deleted};
        let repo = TestFolder::new("file-changes");
        repo.git(&["init", "-q"]);
        let file = repo.write("src/f.txt", "1\n2\n3\n4\n5\n");
        // Nothing is committed yet, so every line is new.
        assert_eq!(file_changes(&file, 5), [block(Added, 1, 5)]);
        repo.git(&["add", "."]);
        assert_eq!(file_changes(&file, 5), [block(Added, 1, 5)]);
        repo.git(&["commit", "-qm", "init"]);
        assert_eq!(file_changes(&file, 5), []);

        repo.write("src/f.txt", "1\n2\nX\n4\n");
        assert_eq!(
            file_changes(&file, 4),
            [block(Changed, 3, 1), block(Deleted, 5, 1)]
        );
        // Staged changes are changes since HEAD too.
        repo.git(&["add", "."]);
        assert_eq!(file_changes(&file, 4).len(), 2);

        let new = repo.write("new/new.txt", "a\nb\n");
        assert_eq!(file_changes(&new, 2), [block(Added, 1, 2)]);
        repo.write(".gitignore", "ignored.txt\n");
        let ignored = repo.write("ignored.txt", "x\n");
        assert_eq!(file_changes(&ignored, 1), []);

        let outside = TestFolder::new("file-changes-outside");
        let outside = outside.write("f.txt", "x\n");
        assert_eq!(file_changes(&outside, 1), []);
        assert_eq!(head_log(&outside), None);
        assert_eq!(file_changes(&repo.0.join("missing.txt"), 1), []);
    }

    #[test]
    fn file_changes_takes_the_name_literally() {
        let repo = TestFolder::new("file-changes-names");
        repo.git(&["init", "-q"]);
        // As a pattern `[id].txt` would match `i.txt` as well.
        let names = ["[id].txt", "i.txt", "-dash.txt", "żółw 🐢.txt"];
        for name in names {
            repo.write(name, "1\n2\n3\n");
        }
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "init"]);
        repo.write("i.txt", "changed\n2\n3\n");
        for name in ["[id].txt", "-dash.txt", "żółw 🐢.txt"] {
            assert_eq!(file_changes(&repo.0.join(name), 3), [], "{name}");
            let file = repo.write(name, "1\n2\nX\n");
            assert_eq!(
                file_changes(&file, 3),
                [block(ChangeKind::Changed, 3, 1)],
                "{name}"
            );
        }
    }

    #[test]
    fn file_changes_ignores_diff_settings_and_helpers_of_the_repository() {
        let repo = TestFolder::new("file-changes-config");
        repo.git(&["init", "-q"]);
        repo.write(".gitattributes", "*.txt diff=custom\n");
        let file = repo.write("f.txt", "1\n2\n3\n4\n5\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "init"]);
        for (key, value) in [
            ("diff.interHunkContext", "10"),
            ("diff.custom.textconv", "echo converted; false"),
            ("diff.custom.command", "false"),
            ("diff.external", "false"),
            ("core.fsmonitor", "touch fsmonitor-ran; false"),
            ("color.diff", "always"),
        ] {
            repo.git(&["config", key, value]);
        }
        repo.write("f.txt", "X\n2\n3\n4\nX\n");
        assert_eq!(
            file_changes(&file, 5),
            [
                block(ChangeKind::Changed, 1, 1),
                block(ChangeKind::Changed, 5, 1)
            ]
        );
        assert!(!repo.0.join("fsmonitor-ran").exists());
    }

    #[test]
    fn head_log_changes_with_a_commit_in_a_linked_worktree() {
        let repo = TestFolder::new("head-log");
        repo.git(&["init", "-q"]);
        repo.write("f.txt", "1\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "init"]);
        repo.git(&["worktree", "add", "-q", "linked"]);
        let linked = TestFolder(repo.0.join("linked"));
        let file = linked.write("f.txt", "2\n");
        let log = head_log(&file).unwrap();
        assert_ne!(Some(&log), head_log(&repo.0.join("f.txt")).as_ref());
        let before = fs::metadata(&log).unwrap().len();
        linked.git(&["commit", "-qam", "second"]);
        assert!(fs::metadata(&log).unwrap().len() > before);
        assert_eq!(file_changes(&file, 1), []);
    }

    #[cfg(unix)]
    #[test]
    fn file_changes_follows_a_link_into_another_repository() {
        let repo = TestFolder::new("file-changes-link");
        repo.git(&["init", "-q"]);
        let target = repo.write("f.txt", "1\n2\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "init"]);
        fs::write(&target, "1\n").unwrap();
        let project = TestFolder::new("file-changes-project");
        let link = project.0.join("link.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(file_changes(&link, 1), [block(ChangeKind::Deleted, 2, 1)]);
    }

    #[test]
    fn parses_modified_added_deleted_and_renamed_files() {
        let output = "\
diff --git a/src/main.rs b/src/main.rs
index 1111111..2222222 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@ fn main() {
 keep
-old
+new
\\ No newline at end of file
diff --git a/new.txt b/new.txt
new file mode 100644
index 0000000..3333333
--- /dev/null
+++ b/new.txt
@@ -0,0 +1 @@
+hello
diff --git a/gone.txt b/gone.txt
deleted file mode 100644
--- a/gone.txt
+++ /dev/null
@@ -1 +0,0 @@
-bye
diff --git a/a b.txt b/c d.txt
similarity index 100%
rename from a b.txt
rename to c d.txt
diff --git a/logo.png b/logo.png
index 4444444..5555555 100644
Binary files a/logo.png and b/logo.png differ
";
        let files = parse_diff(output);
        assert_eq!(files.len(), 5);
        assert_eq!(files[0].path, "src/main.rs");
        assert_eq!(files[0].status, FileStatus::Modified);
        assert_eq!((files[0].additions, files[0].deletions), (1, 1));
        assert_eq!(files[0].lines.len(), 4);
        assert_eq!(files[0].lines[0].kind, LineKind::Hunk);
        assert_eq!(files[0].lines[1].new_line, Some(1));
        assert_eq!(files[0].lines[2].new_line, Some(2));
        assert_eq!(files[0].lines[3].new_line, Some(2));
        assert_eq!(files[0].first_changed_line(), Some(2));
        assert_eq!(files[1].status, FileStatus::Added);
        assert_eq!(files[1].additions, 1);
        assert_eq!(files[2].status, FileStatus::Deleted);
        assert_eq!(files[2].path, "gone.txt");
        assert_eq!(files[3].status, FileStatus::Renamed);
        assert_eq!(files[3].path, "c d.txt");
        assert_eq!(files[3].old_path.as_deref(), Some("a b.txt"));
        assert!(files[4].binary);
    }

    #[test]
    fn parses_porcelain_staged_unstaged_and_renames() {
        let out = "M  staged.rs\0 M unstaged.rs\0MM both.rs\0R  new name.rs\0old name.rs\0?? untracked.txt\0";
        let map = parse_porcelain_z(out);
        assert_eq!(map.get("staged.rs"), Some(&(true, false)));
        assert_eq!(map.get("unstaged.rs"), Some(&(false, true)));
        assert_eq!(map.get("both.rs"), Some(&(true, true)));
        assert_eq!(map.get("new name.rs"), Some(&(true, false)));
        assert!(!map.contains_key("old name.rs"));
        assert_eq!(map.get("untracked.txt"), Some(&(false, true)));
    }

    #[test]
    fn suggests_conventional_commit_messages() {
        let make = |path: &str, status: FileStatus, staged: bool| FileDiff {
            path: path.to_string(),
            old_path: None,
            status,
            staged,
            unstaged: !staged,
            binary: false,
            additions: 1,
            deletions: 0,
            lines: Vec::new(),
        };
        assert_eq!(
            suggest_commit_message(&[make("src/drafts.rs", FileStatus::Added, true)]),
            "feat: add drafts.rs"
        );
        assert_eq!(
            suggest_commit_message(&[
                make("docs/README.md", FileStatus::Modified, true),
                make("src/ignored.rs", FileStatus::Modified, false),
            ]),
            "docs: update README.md"
        );
        assert_eq!(
            suggest_commit_message(&[
                make("src/a.rs", FileStatus::Modified, false),
                make("src/b.rs", FileStatus::Modified, false),
                make("src/c.rs", FileStatus::Modified, false),
            ]),
            "chore: update a.rs and 2 more files"
        );
    }
}

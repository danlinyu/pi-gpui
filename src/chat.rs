//! One pi session: transcript, composer and its own `pi --mode rpc` process.

mod dialog;
mod file_target;
mod find;
mod log_viewer;
pub(crate) mod mention;
mod overlays;
mod plugin_form;
mod plugin_prompt;
mod plugin_view;
mod remote;
mod slash;
mod tree;
mod usage;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{
    AnyElement, App, AsyncApp, Context, Corner, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, FontWeight, Global, KeyBinding, ListAlignment, ListState, MouseButton, Pixels,
    ScrollHandle, SharedString, Subscription, Task, WeakEntity, Window, actions, anchored,
    deferred, div, list, px,
};
use serde_json::{Value, json};

use crate::attachments::{self, Picture};
use crate::composer_keys;
use crate::drafts;
use crate::jsonl::{Ending, JsonlMessage, JsonlProcess, LinkChange};
use crate::markdown;
use crate::pi::{self, Installation};
use crate::plugins::{self, CommandContext, PluginEvent, PluginRegistry};
use crate::remote_path;
use crate::selectable::{SelectableText, SelectionEvent, TextSelection};
use crate::session_links::{self, KnownProjects, LinkSpec, LinkState, SessionLinkRule};
use crate::sessions;
use crate::text_input::{self, Commands, TextInput};
use crate::ui::AnimationTicker;
use crate::ui::prelude::*;
use file_target::{FileTarget, FoundTarget};

actions!(
    chat,
    [
        Submit,
        QueueMessage,
        CancelRun,
        ToggleModelPicker,
        DismissModelPicker,
        CopySelection,
        ToggleTree,
        Compact,
        TreeUp,
        TreeDown,
        TreeFirst,
        TreeLast,
        TreePreviousBranch,
        TreeNextBranch,
        TreeGo,
        TreeGoWithSummary,
        TreeFork,
        TreeClose,
        LogClose,
        SlashUp,
        SlashDown,
        SlashComplete,
        SlashDismiss,
        HistoryUp,
        HistoryDown,
        DialogUp,
        DialogDown,
        DialogConfirm,
        ReleasePluginView,
        PromptCancel,
        FindInSession,
        FindNext,
        FindPrevious,
        CloseFind,
    ]
);

const KEY_CONTEXT: &str = "Chat";
const MODEL_PICKER_CONTEXT: &str = "ModelPicker";
const TREE_CONTEXT: &str = "SessionTree";
const SLASH_CONTEXT: &str = "SlashMenu";
const HISTORY_CONTEXT: &str = "ComposerHistory";
/// What the message field says while it is empty.
fn composer_placeholder() -> String {
    t!("chat-message-placeholder")
}
/// Ignore the chip click that arrives right after a click outside closed the picker.
const PICKER_REOPEN_GUARD: Duration = Duration::from_millis(250);
/// Upper bound of pi records applied per UI update, so a burst cannot hold
/// the foreground thread long enough to delay input.
const MAX_RECORDS_PER_UPDATE: usize = 256;
const LIST_OVERDRAW: f32 = 600.;
/// Horizontal row padding at scale 1; the fork button sits in the left one.
const ROW_GUTTER: f32 = 28.;
/// Room between the fork button and the message it belongs to.
const FORK_BUTTON_GAP: f32 = 8.;
const ROW_GROUP: &str = "chat-row";
const TOOL_OUTPUT_PREVIEW_LINES: usize = 12;
const TOOL_OUTPUT_PREVIEW_CHARS: usize = 2_000;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", Submit, Some(text_input::KEY_CONTEXT)),
        // As in pi's terminal. While pi has nothing to do it stays a new line.
        KeyBinding::new("alt-enter", QueueMessage, Some(text_input::KEY_CONTEXT)),
        KeyBinding::new("escape", CancelRun, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-m"),
            ToggleModelPicker,
            Some(KEY_CONTEXT),
        ),
        // Text selected in the transcript; the composer has its own cmd-c.
        KeyBinding::new(
            &crate::keys::binding("cmd-c"),
            CopySelection,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("escape", DismissModelPicker, Some(MODEL_PICKER_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-t"),
            ToggleTree,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-c"),
            Compact,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("up", TreeUp, Some(TREE_CONTEXT)),
        KeyBinding::new("k", TreeUp, Some(TREE_CONTEXT)),
        KeyBinding::new("down", TreeDown, Some(TREE_CONTEXT)),
        KeyBinding::new("j", TreeDown, Some(TREE_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-up"),
            TreeFirst,
            Some(TREE_CONTEXT),
        ),
        KeyBinding::new("home", TreeFirst, Some(TREE_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-down"),
            TreeLast,
            Some(TREE_CONTEXT),
        ),
        KeyBinding::new("end", TreeLast, Some(TREE_CONTEXT)),
        KeyBinding::new("left", TreePreviousBranch, Some(TREE_CONTEXT)),
        KeyBinding::new("right", TreeNextBranch, Some(TREE_CONTEXT)),
        KeyBinding::new("enter", TreeGo, Some(TREE_CONTEXT)),
        KeyBinding::new("alt-enter", TreeGoWithSummary, Some(TREE_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-enter"),
            TreeFork,
            Some(TREE_CONTEXT),
        ),
        KeyBinding::new("escape", TreeClose, Some(TREE_CONTEXT)),
        KeyBinding::new("escape", LogClose, Some(log_viewer::LOG_CONTEXT)),
        KeyBinding::new("up", SlashUp, Some(SLASH_CONTEXT)),
        KeyBinding::new("down", SlashDown, Some(SLASH_CONTEXT)),
        KeyBinding::new("tab", SlashComplete, Some(SLASH_CONTEXT)),
        KeyBinding::new("escape", SlashDismiss, Some(SLASH_CONTEXT)),
        KeyBinding::new("up", HistoryUp, Some(HISTORY_CONTEXT)),
        KeyBinding::new("down", HistoryDown, Some(HISTORY_CONTEXT)),
        KeyBinding::new("up", DialogUp, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new("down", DialogDown, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new("enter", DialogConfirm, Some(dialog::DIALOG_CONTEXT)),
        KeyBinding::new(
            "escape",
            ReleasePluginView,
            Some(plugin_view::PLUGIN_VIEW_CONTEXT),
        ),
        KeyBinding::new("escape", PromptCancel, Some(plugin_prompt::PROMPT_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-f"),
            FindInSession,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-g"), FindNext, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-g"),
            FindPrevious,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("escape", CloseFind, Some(find::FIND_CONTEXT)),
    ]);
    // The usual find keys on Linux and Windows.
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([
        KeyBinding::new("f3", FindNext, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-f3", FindPrevious, Some(KEY_CONTEXT)),
    ]);
    // The terminal's copy shortcut on Linux; compact is Ctrl+Alt+C there (keys.rs).
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([KeyBinding::new(
        "ctrl-shift-c",
        CopySelection,
        Some(KEY_CONTEXT),
    )]);
}

/// Whether step details (thought text, tool output) start expanded, for all
/// chats. Steps themselves are always shown. Toggled from the title bar and
/// remembered by the hub; toggling also resets per-item choices.
pub struct DetailsExpanded {
    pub expanded: bool,
}

impl Global for DetailsExpanded {}

/// The height the user dragged the preview in the session tree to, for all
/// chats; `None` until then (the preview is as tall as its text, up to a
/// third of the tree). Remembered by the hub.
pub struct TreePreviewHeight(pub Option<f32>);

impl Global for TreePreviewHeight {}

/// Smallest preview, and the least the list above it keeps.
const TREE_PREVIEW_MIN: f32 = 60.;
const TREE_LIST_MIN: f32 = 90.;

/// Horizontal padding of a chat row. The left one holds the fork button,
/// which follows `ui_font_scale`: 2 px, the button, and the gap to the
/// message, 28 px in all at scale 1. A bigger button gets a wider padding,
/// or it would lie over the first letters of the message from about 1.5.
/// A smaller one does not narrow it, and the padding is whole pixels: up
/// to scale 1 a message stands where it always did, and above it the
/// message moves in by no more than the button grew.
fn row_gutter(settings: &crate::settings::Settings) -> Pixels {
    let needed = px(2.) + ButtonSize::Compact.height(settings) + px(FORK_BUTTON_GAP);
    needed.ceil().max(px(ROW_GUTTER))
}

/// Where the fork button starts, from the left edge of the message: its
/// own width and the gap before that edge.
fn fork_buttons_left(settings: &crate::settings::Settings) -> Pixels {
    -(ButtonSize::Compact.height(settings) + px(FORK_BUTTON_GAP))
}

/// Where the fork button starts, from the top of the message. One button is
/// level with the first text line; with the "go back" button under it, the
/// two sit around the middle of that line. Message text does not scale, so
/// the middles stay (9 and 10 px down) and the buttons grow around them.
fn fork_buttons_top(two: bool, settings: &crate::settings::Settings) -> Pixels {
    let button = ButtonSize::Compact.height(settings);
    if two {
        px(10.) - button
    } else {
        px(9.) - button / 2.
    }
}

fn details_expanded(cx: &App) -> bool {
    cx.try_global::<DetailsExpanded>()
        .is_some_and(|details| details.expanded)
}

#[derive(Clone, PartialEq)]
struct ModelInfo {
    provider: SharedString,
    id: SharedString,
    name: SharedString,
    context_window: Option<u64>,
    /// Runs on this computer or in its network; there is nothing to pay.
    is_local: bool,
}

impl ModelInfo {
    fn from_value(value: &Value) -> Option<Self> {
        let provider = value["provider"].as_str()?;
        let id = value["id"].as_str()?;
        let is_local = value["baseUrl"]
            .as_str()
            .is_some_and(usage::is_local_endpoint)
            || usage::is_local_provider_name(provider);
        Some(Self {
            provider: SharedString::from(provider.to_string()),
            id: SharedString::from(id.to_string()),
            name: SharedString::from(value["name"].as_str().unwrap_or(id).to_string()),
            context_window: value["contextWindow"].as_u64(),
            is_local,
        })
    }

    fn matches(&self, query: &str) -> bool {
        let haystack = format!("{} {} {}", self.name, self.id, self.provider).to_lowercase();
        query
            .split_whitespace()
            .all(|token| haystack.contains(&token.to_lowercase()))
    }
}

struct ModelPicker {
    filter: Entity<TextInput>,
    highlighted: usize,
    scroll: ScrollHandle,
    scroll_to_highlight: bool,
    _filter_subscription: Subscription,
}

struct PendingRestore {
    row: usize,
    checkpoint: crate::checkpoints::Checkpoint,
    /// `None` while the diff summary is being computed off-thread.
    diff: Option<Result<crate::checkpoints::CheckpointDiff, String>>,
    restoring: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ExecutionMode {
    #[default]
    Auto,
    Ask,
    Plan,
}

impl ExecutionMode {
    fn next(self) -> Self {
        match self {
            ExecutionMode::Auto => ExecutionMode::Ask,
            ExecutionMode::Ask => ExecutionMode::Plan,
            ExecutionMode::Plan => ExecutionMode::Auto,
        }
    }

    fn as_arg(self) -> &'static str {
        match self {
            ExecutionMode::Auto => "auto",
            ExecutionMode::Ask => "ask",
            ExecutionMode::Plan => "plan",
        }
    }

    fn label(self) -> String {
        match self {
            ExecutionMode::Auto => t!("chat-mode-auto"),
            ExecutionMode::Ask => t!("chat-mode-ask"),
            ExecutionMode::Plan => t!("chat-mode-plan"),
        }
    }

    fn tooltip(self) -> String {
        match self {
            ExecutionMode::Auto => t!("chat-mode-auto-tooltip"),
            ExecutionMode::Ask => t!("chat-mode-ask-tooltip"),
            ExecutionMode::Plan => t!("chat-mode-plan-tooltip"),
        }
    }

    fn color(self) -> Color {
        match self {
            ExecutionMode::Auto => Color::Muted,
            ExecutionMode::Ask => Color::Warning,
            ExecutionMode::Plan => Color::Accent,
        }
    }
}

enum Connection {
    Ready(JsonlProcess),
    Failed(String),
    Exited(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChatStatus {
    Ready,
    Busy,
    Stopped,
}

/// What the bar at the bottom of the window shows about a session.
pub struct UsageSnapshot {
    pub model: SharedString,
    pub provider: SharedString,
    pub is_local: bool,
    pub subscription: bool,
    /// Share of the context window in use, once pi knows it.
    pub context: Option<f32>,
    /// pi compacts soon, or the window is almost full.
    pub context_is_short: bool,
    /// Name and used percent.
    pub limits: Vec<(String, f32)>,
    pub cost: f64,
}

/// Semantic changes the sidebar cares about. Streaming text does not emit.
pub enum ChatEvent {
    /// Title, session file or running state changed.
    Changed,
    /// The model, its context, the plan limits or the cost changed.
    UsageChanged,
    /// pi finished all automatic work; the session file is up to date.
    Settled,
    /// `/new`: start a new session in the same project.
    NewSession,
    /// A session link in a tool call was clicked; `workspace` is a project
    /// in the sidebar.
    OpenSession { workspace: PathBuf, file: PathBuf },
    /// `/login [provider]` or `/logout`: the app's provider settings.
    Login { provider: Option<String> },
    /// An `@file` mention or the path of a file tool was clicked.
    OpenFile { path: PathBuf, line: Option<u32> },
    /// The clicked file is not on disk.
    FileMissing(PathBuf),
    /// A run finished or pi is waiting on user input (desktop notification when unfocused).
    Notify { body: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ShellCommand<'a> {
    command: &'a str,
    exclude_from_context: bool,
}

/// `!command` and `!!command`, as in pi's terminal: the second one keeps the
/// command and its output from the model.
fn parse_shell_command(message: &str) -> Option<ShellCommand<'_>> {
    let rest = message.trim().strip_prefix('!')?;
    let (command, exclude_from_context) = match rest.strip_prefix('!') {
        Some(rest) => (rest.trim(), true),
        None => (rest.trim(), false),
    };
    (!command.is_empty()).then_some(ShellCommand {
        command,
        exclude_from_context,
    })
}

/// Where the `!` or `!!` of a shell command is, from the first one typed.
fn shell_prefix(message: &str) -> Option<std::ops::Range<usize>> {
    let start = message.len() - message.trim_start().len();
    let rest = &message[start..];
    let marks = if rest.starts_with("!!") { 2 } else { 1 };
    rest.starts_with('!').then(|| start..start + marks)
}

/// A message that waits until pi is done.
struct QueuedMessage {
    id: u64,
    /// As it was in the message field, to edit it again.
    draft: drafts::Draft,
    /// The same with paths in place of the chips.
    text: String,
}

/// Where a message on its way to pi comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Composer,
    /// `steer`: the person sent it now instead of letting it wait.
    Queue {
        id: u64,
        steer: bool,
    },
}

/// A `!command` that runs now.
struct RunningBash {
    /// Of the request; its output events carry it too.
    id: String,
    row: usize,
    /// The end of what it has printed so far.
    output: String,
}

impl RunningBash {
    /// As much as pi keeps of the output of a command.
    const KEPT_BYTES: usize = 50 * 1024;

    fn append(&mut self, text: &str) {
        self.output.push_str(text);
        // Cut now and then, not for every chunk.
        if self.output.len() > 2 * Self::KEPT_BYTES {
            let mut start = self.output.len() - Self::KEPT_BYTES;
            while !self.output.is_char_boundary(start) {
                start += 1;
            }
            self.output.drain(..start);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SummaryKind {
    Compaction,
    Branch,
}

#[derive(Clone, PartialEq)]
enum SummaryState {
    Running,
    Done,
    Failed(String),
    Aborted,
}

/// What the agent asked a tool to do, as far as the one line in the header
/// does not say it: a long command, the content of a new file, options.
#[derive(Clone, Default)]
struct ToolCall {
    /// Everything; empty when the header says it all.
    text: Arc<str>,
    /// The first part of it, for the transcript.
    preview: SharedString,
    /// Of the text, for its colors.
    language: Option<String>,
}

impl ToolCall {
    /// A command that is one line up to this long needs no second look.
    const SHORT: usize = 60;
    const PREVIEW_LINES: usize = 30;
    const PREVIEW_CHARS: usize = 4_000;

    fn new(tool: &str, args: &Value) -> Self {
        let (text, language) = Self::text(tool, args);
        if text.is_empty() {
            return Self::default();
        }
        Self {
            preview: first_lines(&text, Self::PREVIEW_LINES, Self::PREVIEW_CHARS).into(),
            text: text.into(),
            language,
        }
    }

    fn text(tool: &str, args: &Value) -> (String, Option<String>) {
        let Some(fields) = args.as_object() else {
            return (String::new(), None);
        };
        // What the header shows in full is not repeated.
        let in_header = PREFERRED_KEYS
            .into_iter()
            .find(|key| args[*key].is_string())
            .filter(|key| {
                let value = args[*key].as_str().unwrap_or_default().trim_end();
                !value.contains('\n') && value.chars().count() <= Self::SHORT
            });
        let rest = || {
            fields
                .iter()
                .filter(move |(key, _)| Some(key.as_str()) != in_header)
        };
        // A command or a file reads best as it is.
        let body = match tool {
            _ if is_shell(tool) => Some(("command", "bash".to_string())),
            "write" => Some(("content", String::new())),
            _ => None,
        };
        if let Some((key, language)) = body
            && let Some(value) = args[key].as_str()
        {
            if in_header == Some(key) {
                return (String::new(), None);
            }
            let language = if key == "content" {
                args["path"]
                    .as_str()
                    .or(args["file_path"].as_str())
                    .and_then(tool_output_language)
                    .map(str::to_string)
            } else {
                Some(language)
            };
            return (value.trim_end().to_string(), language);
        }
        let lines: Vec<String> = rest()
            .map(|(key, value)| match value.as_str() {
                Some(text) if text.contains('\n') => format!("{key}:\n{}", text.trim_end()),
                Some(text) => format!("{key}: {text}"),
                None if value.is_object() || value.is_array() => format!(
                    "{key}: {}",
                    serde_json::to_string_pretty(value).unwrap_or_default()
                ),
                None => format!("{key}: {value}"),
            })
            .collect();
        (lines.join("\n"), None)
    }

    fn is_cut(&self) -> bool {
        self.preview.len() < self.text.len()
    }
}

/// The start of `text`, on whole characters, at most so long.
fn first_lines(text: &str, lines: usize, chars: usize) -> String {
    let end = text
        .match_indices('\n')
        .nth(lines - 1)
        .map_or(text.len(), |(end, _)| end);
    let end = text[..end]
        .char_indices()
        .nth(chars)
        .map_or(end, |(end, _)| end);
    text[..end].to_string()
}

/// A tool call's output beyond the row's preview.
#[derive(Clone, Default)]
struct ToolLog {
    /// The latest output pi reported. bash sends its last 2,000 lines or
    /// 50 KB, whichever is less, and saves the whole output to `file`.
    text: Arc<str>,
    /// The complete output, when pi saved it because it was cut.
    file: Option<PathBuf>,
    started: Option<Instant>,
    duration_ms: Option<u64>,
}

/// The session tree overlay (`/tree`, ⌘⇧T).
struct TreeView {
    /// `None` until `get_entries` answers.
    lines: Option<Vec<tree::TreeLine>>,
    selected: usize,
    scroll: ScrollHandle,
    scroll_to_selected: bool,
    focus: FocusHandle,
    /// Tracks the preview under the list, for its size when a drag starts.
    preview_scroll: ScrollHandle,
    /// Height of the preview, once dragged (see `TreePreviewHeight`).
    preview_height: Option<f32>,
    /// A drag of the preview's top edge: the pointer's y and the preview's
    /// height when it started, and the height the list and the preview share.
    preview_drag: Option<(f32, f32, f32)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolStatus {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Info,
    Warning,
    Error,
}

/// Rows are append-only. Indices therefore stay stable, which keeps
/// `ListState::splice` bookkeeping trivial.
enum Row {
    User {
        text: SharedString,
        steering: bool,
        /// Pasted images (their paths are in the text) and inline images.
        images: Vec<Picture>,
        /// When it was sent, Unix ms.
        at: Option<i64>,
    },
    Assistant {
        /// When pi started answering, Unix ms.
        at: Option<i64>,
        text: String,
        /// Thinking content blocks, in order.
        thinking: Vec<String>,
        streaming: bool,
        error: Option<String>,
        /// Thoughts the user opened or closed (index into `split_thoughts`),
        /// overriding the global default. Kept in the row so they survive
        /// scrolling the virtualized list.
        thought_overrides: BTreeMap<usize, bool>,
        /// Measured while the answer was being written.
        speed: Option<Speed>,
    },
    Tool {
        name: String,
        detail: String,
        /// What `detail` leaves out of the call.
        call: ToolCall,
        /// The file of a `read`, `write` or `edit`, opened by a click on it.
        file: Option<FileTarget>,
        status: ToolStatus,
        output: String,
        /// Images the tool returned (e.g. `read` on a picture).
        images: Vec<Picture>,
        /// The user's choice; `None` follows the global default.
        expanded: Option<bool>,
        /// The tool call id when a plugin draws a live view in this row.
        view: Option<SharedString>,
        /// Everything the tool printed, for the log viewer.
        log: ToolLog,
        /// Other pi sessions this call points to (see `session_links`).
        links: Vec<LinkSpec>,
    },
    Notice {
        tone: Tone,
        text: String,
    },
    /// A compaction (manual or automatic) or a branch summary.
    Summary {
        kind: SummaryKind,
        state: SummaryState,
        summary: String,
        tokens_before: Option<u64>,
        tokens_after: Option<u64>,
        expanded: bool,
    },
    /// A question from an extension (see `dialog`).
    Dialog(dialog::DialogRow),
}

/// How fast an answer came: the tokens the model wrote and how long that
/// took. Known only for answers written while the session is open; pi does
/// not record when the first token arrived.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Speed {
    tokens: u64,
    seconds: f32,
}

impl Speed {
    /// Shorter than this a measurement says more about how the events were
    /// batched than about the model.
    const SHORTEST: Duration = Duration::from_millis(500);

    /// From the first piece of output to the end of the message. A model
    /// that reasons without showing it has been writing since the message
    /// started, and its hidden tokens are in `output`, so then the clock
    /// starts there.
    fn measure(
        output: u64,
        hidden_reasoning: bool,
        started: Instant,
        first_output: Option<Instant>,
        ended: Instant,
    ) -> Option<Self> {
        let from = if hidden_reasoning {
            started
        } else {
            first_output?
        };
        let elapsed = ended.checked_duration_since(from)?;
        (output > 0 && elapsed >= Self::SHORTEST).then_some(Self {
            tokens: output,
            seconds: elapsed.as_secs_f32(),
        })
    }

    /// `48 tok/s`, or `7.4 tok/s` for a slow one.
    fn label(&self) -> String {
        let rate = self.tokens as f32 / self.seconds;
        let rate = if rate < 10. {
            format!("{rate:.1}")
        } else {
            format!("{rate:.0}")
        };
        t!("chat-speed-rate", rate = rate)
    }

    /// `1.2k tokens in 25.7 s`.
    fn detail(&self) -> String {
        t!(
            "chat-speed-detail",
            tokens = format_tokens(self.tokens),
            seconds = format!("{:.1}", self.seconds)
        )
    }
}

/// A fork in progress: pi forks only from a user message, so a fork from
/// any other item continues after its turn (or clones the whole branch when
/// it is in the last turn).
enum Forking {
    /// Waiting for `get_fork_messages` to find the entry id of a user message.
    Resolving {
        /// Position among user messages, counted from the last one.
        from_end: usize,
        text: String,
        /// Put the message back in the composer (a fork from that message).
        edit: bool,
    },
    /// `fork` or `clone` was sent.
    Switching { edit: bool },
}

/// A move to a transcript message (the row's "go back here" button), waiting
/// for `get_entries` to find the message's entry.
struct Jumping {
    kind: tree::NodeKind,
    /// Position among the transcript's messages of this kind, counted from
    /// the last one.
    from_end: usize,
    text: String,
}

pub struct ChatView {
    /// How plugins name this open session (`sessions.*`).
    handle: String,
    /// pi commands sent for plugins, by request id.
    plugin_calls: HashMap<String, remote::PluginCall>,
    workspace: PathBuf,
    session_file: Option<PathBuf>,
    /// What the text in the composer is kept for (see `drafts`).
    draft_owner: drafts::Owner,
    session_name: Option<String>,
    installation: Installation,
    connection: Connection,
    /// The connection to the machine of this session is gone, and why; pi
    /// there goes on working.
    offline: Option<String>,
    /// This pi continues one that ended while nobody was connected.
    continues_after_gap: bool,
    /// pi may be in the middle of its work when this window comes to it:
    /// what it says waits for the history in `held`.
    catching_up: bool,
    held: Vec<Value>,
    /// Attachments and skills of a message on their way to the machine.
    preparing: bool,
    _prepare_task: Task<()>,
    loading_history: bool,
    /// A prompt was sent and pi has not started (or rejected) it yet.
    pending_prompt: bool,
    /// Set when rows were replaced wholesale; the list must be reset, not spliced.
    needs_list_reset: bool,
    /// The history from `get_messages` is in `rows`.
    history_loaded: bool,
    /// A line from session search to scroll to once the history is shown.
    reveal: Option<String>,
    /// After scrolling to the message: move this far into it (share of its
    /// height) once it has been laid out, so the line itself is in view.
    reveal_within: Option<(usize, f32)>,
    model: Option<ModelInfo>,
    thinking_level: Option<String>,
    thinking_levels: Vec<SharedString>,
    available_models: Option<Vec<ModelInfo>>,
    model_picker: Option<ModelPicker>,
    /// `set_model` was sent and not answered yet.
    switching_model: bool,
    forking: Option<Forking>,
    jumping: Option<Jumping>,
    /// The session switched to a fork; the sidebar should reload its list.
    forked: bool,
    /// Built-in commands plus pi's (`get_commands`).
    slash_commands: Vec<slash::SlashCommand>,
    slash_highlight: usize,
    /// Composer text at which the user closed the menu with Esc.
    slash_dismissed: Option<SharedString>,
    slash_scroll: ScrollHandle,
    /// Project file index for `@` mentions, loaded lazily in the background.
    mention_state: mention::IndexState,
    mention_highlight: usize,
    /// Composer text at which the user closed the `@` menu with Esc.
    mention_dismissed: Option<SharedString>,
    mention_scroll: ScrollHandle,
    _mention_task: Task<()>,
    /// Position while stepping through previous user messages with Up/Down.
    history_index: Option<usize>,
    /// Exact composer text placed by history navigation; any edit leaves
    /// history mode, so Up and Down never overwrite text the user typed.
    history_recalled: Option<SharedString>,
    compacting: bool,
    tree: Option<TreeView>,
    /// The full output of one tool call (the row's log button).
    log_viewer: Option<log_viewer::LogViewer>,
    /// The tool call the log viewer shows just ended: load its full log.
    log_finished: Option<usize>,
    /// A tree navigation prompt in flight: request id and the text to put
    /// back into the composer (when moving to a user message).
    navigating: Option<(String, Option<String>)>,
    /// For the answer being written: when its message started and when its
    /// first output arrived (see `Speed`).
    answer_clock: Option<(Instant, Option<Instant>)>,
    /// The speed of the last answer measured in this session.
    last_speed: Option<Speed>,
    usage_stats: Option<usage::Stats>,
    usage_extra: Option<usage::Extra>,
    /// Plan limits from an extension the person installed.
    reported_limits: Option<usage::Reported>,
    /// Sections extensions add to the usage popover, by their status key.
    usage_sections: BTreeMap<String, usage::Section>,
    /// Free tokens below which pi compacts, `None` when auto-compaction is off.
    compaction_reserve: Option<u64>,
    _reserve_task: Task<()>,
    usage_open: bool,
    usage_closed_at: Option<Instant>,
    /// `/session` asked for the stats; show them as a notice too.
    stats_notice: bool,
    /// Re-renders the open popover every second for the cache countdown.
    _usage_tick: Task<()>,
    picker_closed_at: Option<Instant>,
    running: bool,
    /// When the current agent run started (shown as elapsed time in Mission Control).
    run_started_at: Option<Instant>,
    /// Guardrail mode enforced by `extensions/pi-gpui-bridge.ts` (`Auto`, `Ask`, `Plan`).
    execution_mode: ExecutionMode,
    /// True when the mode changed mid-run and should sync as soon as pi settles.
    pending_mode_sync: bool,
    /// Anonymous git checkpoints captured right before user turns (row index -> snapshot).
    checkpoints: HashMap<usize, crate::checkpoints::Checkpoint>,
    /// Inline confirmation banner shown before restoring files to a checkpoint.
    pending_restore: Option<PendingRestore>,
    /// Sent one by one, each when pi is done with the one before.
    queue: Vec<QueuedMessage>,
    last_queued: u64,
    /// The last run was stopped or failed: the queue waits for the next one
    /// the person starts.
    queue_held: bool,
    running_bash: Option<RunningBash>,
    /// Set when a manual `!command` completes so the hub refreshes diff/files.
    bash_settled: bool,
    rows: Vec<Row>,
    list_state: ListState,
    active_assistant: Option<usize>,
    tool_rows: HashMap<String, usize>,
    next_request_id: u64,
    composer: Entity<TextInput>,
    focus_handle: FocusHandle,
    _events_task: Task<()>,
    _composer_subscription: Subscription,
    plugins: Entity<PluginRegistry>,
    _plugins_subscription: Subscription,
    /// What each linked session file turned out to be (see `session_links`).
    link_states: HashMap<PathBuf, LinkState>,
    /// Links can open once their project is added to the sidebar.
    _projects_subscription: Subscription,
    _details_subscription: Subscription,
    /// Fonts and the theme change row heights and colors: re-measure.
    _appearance_subscriptions: [Subscription; 3],
    /// Parsed answer per assistant row, keyed by a hash of its text.
    markdown_cache: HashMap<usize, (u64, markdown::Document)>,
    selection: Entity<TextSelection>,
    _selection_subscriptions: [Subscription; 2],
    _attach_task: Task<()>,
    /// Files were picked: the cursor goes back to the message field.
    focus_composer: bool,
    animation: AnimationTicker,
    /// The extension dialog pi is waiting on.
    dialog: Option<dialog::PendingDialog>,
    /// Move focus to the new dialog on the next render.
    focus_dialog: bool,
    /// Free text typed for a select; answers the input it leads to.
    queued_dialog_answer: Option<String>,
    /// Keyboard focus of the plugin view the user clicked into.
    view_focus: FocusHandle,
    /// The call whose view has the keyboard, and the modifiers it last saw.
    focused_view: Option<(SharedString, gpui::Modifiers)>,
    _frames_subscription: Subscription,
    /// Fields of plugin prompts open in this chat's tool calls.
    prompt_fields: Vec<plugin_prompt::PromptField>,
    /// Move focus to the newest prompt on the next render.
    focus_prompt: bool,
    /// Find in the session (⌘F), while its bar is open.
    find: Option<find::FindBar>,
}

impl EventEmitter<ChatEvent> for ChatView {}

impl ChatView {
    /// Starts pi right away: a new session, or `session_file` resumed with its history.
    pub fn new(
        workspace: PathBuf,
        session_file: Option<PathBuf>,
        installation: Installation,
        plugins: Entity<PluginRegistry>,
        cx: &mut Context<Self>,
    ) -> Self {
        let handle = remote::next_handle();
        let draft_owner = match &session_file {
            Some(file) => drafts::Owner::Session(file.clone()),
            None => drafts::Owner::new_session(&workspace, &handle, cx),
        };
        let composer = cx.new(|cx| {
            let mut input = TextInput::new(composer_placeholder(), cx)
                .with_attachments()
                .with_mentions();
            if let Some(draft) = drafts::get(&draft_owner, cx) {
                input.set_draft(draft, cx);
            }
            input
        });
        // The send button's state depends on the composer text.
        let composer_subscription = cx.observe(&composer, |this, composer, cx| {
            this.slash_highlight = 0;
            this.mention_highlight = 0;
            if this.slash_matches(cx).is_empty() && this.mention_token(cx).is_some() {
                this.ensure_mention_index(cx);
            }
            if this.history_index.is_some()
                && this.history_recalled.as_ref() != Some(&composer.read(cx).text())
            {
                this.history_index = None;
                this.history_recalled = None;
            }
            this.save_draft(cx);
            this.sync_composer_vertical_passthrough(cx);
            cx.notify();
        });
        // Plugin buttons in the composer reflect plugin state (e.g. recording),
        // and plugin prompts open and close in tool calls.
        let plugins_subscription = cx.observe(&plugins, |this, _, cx| {
            this.sync_plugin_prompts(cx);
            cx.notify();
        });
        // Plugin views repaint with every frame.
        let frames = plugins.read(cx).frames().clone();
        let frames_subscription = cx.observe(&frames, |_, _, cx| cx.notify());
        // The global default wins again: forget per-item choices. Heights change.
        let details_subscription = cx.observe_global::<DetailsExpanded>(|this, cx| {
            for row in &mut this.rows {
                match row {
                    Row::Assistant {
                        thought_overrides, ..
                    } => thought_overrides.clear(),
                    Row::Tool { expanded, .. } => *expanded = None,
                    _ => {}
                }
            }
            this.list_state.reset(this.rows.len());
            cx.notify();
        });
        let appearance_subscriptions = [
            cx.observe_global::<crate::settings::Settings>(|this, cx| {
                this.list_state.reset(this.rows.len());
                if let Some(viewer) = &this.log_viewer {
                    viewer.remeasure();
                }
                cx.notify();
            }),
            cx.observe_global::<crate::ui::Theme>(|this, cx| {
                this.list_state.reset(this.rows.len());
                cx.notify();
            }),
            // Another language: the texts that were made once are made again.
            cx.observe_global::<crate::i18n::UserLanguages>(|this, cx| {
                let placeholder = this.placeholder_now();
                this.composer
                    .update(cx, |composer, cx| composer.set_placeholder(placeholder, cx));
                let builtin = slash::builtin();
                for command in &mut this.slash_commands {
                    let fresh = builtin.iter().find(|fresh| {
                        matches!(command.source, slash::Source::App) && fresh.name == command.name
                    });
                    if let Some(fresh) = fresh {
                        command.description = fresh.description.clone();
                        command.arguments = fresh.arguments.clone();
                    }
                }
                this.list_state.reset(this.rows.len());
                cx.notify();
            }),
        ];
        let focus_handle = cx.focus_handle();
        // Relative file links in answers point into the project.
        let link_base = workspace.clone();
        let selection =
            cx.new(|_| TextSelection::new(focus_handle.clone()).with_link_base(link_base));
        let selection_subscriptions = [
            cx.observe(&selection, |_, _, cx| cx.notify()),
            cx.subscribe(&selection, |this, _, event: &SelectionEvent, cx| {
                let SelectionEvent::OpenMention(mention) = event;
                if let Some(target) = FileTarget::from_mention(mention) {
                    this.open_file_target(target, cx);
                }
            }),
        ];
        let mut this = Self {
            handle,
            plugin_calls: HashMap::new(),
            workspace,
            draft_owner,
            session_file,
            session_name: None,
            installation,
            connection: Connection::Failed(String::new()),
            loading_history: false,
            offline: None,
            continues_after_gap: false,
            catching_up: false,
            held: Vec::new(),
            preparing: false,
            _prepare_task: Task::ready(()),
            forking: None,
            jumping: None,
            forked: false,
            slash_commands: slash::builtin(),
            slash_highlight: 0,
            slash_dismissed: None,
            slash_scroll: ScrollHandle::new(),
            mention_state: mention::IndexState::Unloaded,
            mention_highlight: 0,
            mention_dismissed: None,
            mention_scroll: ScrollHandle::new(),
            _mention_task: Task::ready(()),
            history_index: None,
            history_recalled: None,
            compacting: false,
            tree: None,
            log_viewer: None,
            log_finished: None,
            navigating: None,
            answer_clock: None,
            last_speed: None,
            usage_stats: None,
            usage_extra: None,
            reported_limits: None,
            usage_sections: BTreeMap::new(),
            compaction_reserve: None,
            _reserve_task: Task::ready(()),
            usage_open: false,
            usage_closed_at: None,
            stats_notice: false,
            _usage_tick: Task::ready(()),
            pending_prompt: false,
            needs_list_reset: false,
            history_loaded: false,
            reveal: None,
            reveal_within: None,
            model: None,
            thinking_level: None,
            thinking_levels: Vec::new(),
            available_models: None,
            model_picker: None,
            switching_model: false,
            picker_closed_at: None,
            running: false,
            run_started_at: None,
            execution_mode: ExecutionMode::Auto,
            pending_mode_sync: false,
            checkpoints: HashMap::new(),
            pending_restore: None,
            queue: Vec::new(),
            last_queued: 0,
            queue_held: false,
            running_bash: None,
            bash_settled: false,
            rows: Vec::new(),
            list_state: ListState::new(0, ListAlignment::Bottom, px(LIST_OVERDRAW)),
            active_assistant: None,
            tool_rows: HashMap::new(),
            next_request_id: 0,
            composer,
            focus_handle,
            _events_task: Task::ready(()),
            _composer_subscription: composer_subscription,
            plugins,
            _plugins_subscription: plugins_subscription,
            link_states: HashMap::new(),
            _projects_subscription: cx.observe_global::<KnownProjects>(|_, cx| cx.notify()),
            _details_subscription: details_subscription,
            _appearance_subscriptions: appearance_subscriptions,
            markdown_cache: HashMap::new(),
            selection,
            _selection_subscriptions: selection_subscriptions,
            _attach_task: Task::ready(()),
            focus_composer: false,
            animation: AnimationTicker::default(),
            dialog: None,
            focus_dialog: false,
            queued_dialog_answer: None,
            view_focus: cx.focus_handle(),
            focused_view: None,
            _frames_subscription: frames_subscription,
            prompt_fields: Vec::new(),
            focus_prompt: false,
            find: None,
        };
        this.start_process(cx);
        this
    }

    pub fn composer_focus_handle(&self, cx: &App) -> FocusHandle {
        self.composer.read(cx).focus_handle(cx)
    }

    /// Text a plugin sends to the composer of the active chat.
    pub fn apply_plugin_edit(&mut self, event: &PluginEvent, cx: &mut Context<Self>) {
        match event {
            PluginEvent::ComposerInsert {
                text,
                replace_last,
                space_before,
            } => self.composer.update(cx, |composer, cx| {
                composer.insert_text(text, *replace_last, *space_before, cx)
            }),
            PluginEvent::ComposerSetText(text) => {
                let text = text.clone();
                self.composer
                    .update(cx, |composer, cx| composer.set_text(text, cx));
            }
            PluginEvent::Notify { .. } | PluginEvent::Request(_) => {}
        }
    }

    fn run_plugin_command(&mut self, command: &str, cx: &mut Context<Self>) {
        let context = CommandContext {
            workspace: Some(self.workspace.clone()),
            session: self.session_file.clone(),
        };
        self.plugins.update(cx, |registry, cx| {
            registry.run_command(command, context, cx)
        });
    }

    /// Renames the session through pi (`set_session_name`).
    pub fn rename(&mut self, name: &str) {
        self.send_all([json!({ "type": "set_session_name", "name": name })]);
    }

    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    /// Opens a file named in the chat in a file tab, or shows a folder in the
    /// system's file manager. The disk is read off the UI thread.
    fn open_file_target(&self, target: FileTarget, cx: &mut Context<Self>) {
        let workspace = self.workspace.clone();
        let find = cx.background_spawn(async move {
            let found = target.find(&workspace);
            if let FoundTarget::Folder(path) = &found {
                crate::platform::reveal_in_file_manager(path);
            }
            found
        });
        cx.spawn(async move |this, cx| {
            let event = match find.await {
                FoundTarget::File { path, line } => ChatEvent::OpenFile { path, line },
                FoundTarget::Missing(path) => ChatEvent::FileMissing(path),
                FoundTarget::Folder(_) => return,
            };
            this.update(cx, |_, cx| cx.emit(event)).ok();
        })
        .detach();
    }

    /// Scrolls to the newest message containing `line` (from session
    /// search), now or once the history has loaded. A line on another branch
    /// of the tree is not in the transcript; then nothing moves.
    pub fn reveal_line(&mut self, line: String, cx: &mut Context<Self>) {
        self.reveal = Some(line);
        if self.history_loaded || self.session_file.is_none() {
            self.apply_reveal();
        }
        cx.notify();
    }

    /// Starts reading the header of every linked session file not seen yet.
    fn inspect_new_links(&mut self, cx: &mut Context<Self>) {
        let new: Vec<PathBuf> = self
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Tool { links, .. } => Some(links),
                _ => None,
            })
            .flatten()
            .map(|link| link.file.clone())
            .filter(|file| !self.link_states.contains_key(file))
            .collect();
        for file in new {
            self.link_states.insert(file.clone(), LinkState::Checking);
            let inspect = cx.background_spawn({
                let file = file.clone();
                async move { session_links::inspect(&file) }
            });
            cx.spawn(async move |this, cx| {
                let state = inspect.await;
                this.update(cx, |this, cx| {
                    this.link_states.insert(file, state);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// The session links of a tool row: a button per link, or the reason it
    /// can't open.
    fn render_session_links(
        &self,
        index: usize,
        links: &[LinkSpec],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if links.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let projects = cx.try_global::<KnownProjects>();
        let items = links.iter().enumerate().map(|(position, link)| {
            let state = self
                .link_states
                .get(&link.file)
                .cloned()
                .unwrap_or(LinkState::Checking);
            let shown = sessions::display_path(&link.file);
            // (label, sidebar project, short reason, tooltip)
            let (title, target, reason, tooltip_text) = match state {
                LinkState::Checking => (
                    link.label.clone().unwrap_or(shown.clone()),
                    None,
                    None,
                    t!("chat-link-checking", session = shown),
                ),
                LinkState::Unavailable { short, long } => (
                    link.label.clone().unwrap_or(shown.clone()),
                    None,
                    Some(short),
                    long,
                ),
                LinkState::Session { workspace, title } => {
                    let label = link.label.as_ref().map_or(title.clone(), |label| {
                        if title.is_empty() {
                            label.clone()
                        } else {
                            format!("{label}: {title}")
                        }
                    });
                    match projects.and_then(|projects| projects.find(&workspace)) {
                        Some(project) => (
                            label,
                            Some(project.clone()),
                            None,
                            t!("chat-link-open", session = shown),
                        ),
                        None => {
                            let name = workspace
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_else(|| sessions::display_path(&workspace));
                            (
                                label,
                                None,
                                Some(t!("chat-link-project-missing", project = name)),
                                t!(
                                    "chat-link-add-project",
                                    folder = sessions::display_path(&workspace)
                                ),
                            )
                        }
                    }
                }
            };
            let is_current = self.session_file.as_deref() == Some(link.file.as_path());
            let openable = target.is_some() && !is_current;
            let tooltip_text = if is_current {
                t!("chat-link-current")
            } else {
                tooltip_text
            };
            let file = link.file.clone();
            h_flex()
                .gap(px(8.))
                .min_w(px(0.))
                .child(
                    h_flex()
                        .id(ElementId::Name(
                            format!("session-link:{index}:{position}").into(),
                        ))
                        .flex_none()
                        .max_w(px(360.))
                        .gap(px(5.))
                        .h(ui_px(22., cx))
                        .px(px(7.))
                        .rounded(px(5.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .when(openable, |this| {
                            this.cursor_pointer()
                                .bg(colors.element_background)
                                .hover(|style| style.bg(colors.element_hover))
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    if let Some(workspace) = target.clone() {
                                        cx.emit(ChatEvent::OpenSession {
                                            workspace,
                                            file: file.clone(),
                                        });
                                    }
                                }))
                        })
                        .when(!openable, |this| this.opacity(0.6))
                        .tooltip(Tooltip::text(tooltip_text))
                        .child(Icon::new(IconName::Message).size(IconSize::XSmall).color(
                            if openable {
                                Color::Accent
                            } else {
                                Color::Muted
                            },
                        ))
                        .child(
                            Label::new(title)
                                .size(LabelSize::XSmall)
                                .color(if openable {
                                    Color::Default
                                } else {
                                    Color::Muted
                                })
                                .truncate(),
                        ),
                )
                .when_some(reason, |this, reason| {
                    this.child(
                        div().flex_1().min_w(px(0.)).child(
                            Label::new(reason)
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder)
                                .truncate(),
                        ),
                    )
                })
        });
        Some(
            v_flex()
                .gap(px(4.))
                .px(px(8.))
                .py(px(6.))
                .border_t_1()
                .border_color(colors.border_variant)
                .children(items)
                .into_any_element(),
        )
    }

    fn apply_reveal(&mut self) {
        let Some(line) = self.reveal.take() else {
            return;
        };
        let found = self.rows.iter().enumerate().rev().find_map(|(index, row)| {
            let text: &str = match row {
                Row::User { text, .. } => text,
                Row::Assistant { text, .. } => text,
                _ => return None,
            };
            let at = text.find(line.as_str())?;
            Some((index, at as f32 / text.len().max(1) as f32))
        });
        if let Some((item_ix, share)) = found {
            self.list_state.scroll_to(gpui::ListOffset {
                item_ix,
                offset_in_item: px(0.),
            });
            self.reveal_within = (share > 0.05).then_some((item_ix, share));
        }
    }

    pub fn session_file(&self) -> Option<&Path> {
        self.session_file.as_deref()
    }

    /// True from the moment a prompt or manual command is sent, so the sidebar reacts immediately.
    pub fn is_running(&self) -> bool {
        self.running || self.pending_prompt || self.running_bash.is_some()
    }

    pub fn is_waiting_for_input(&self) -> bool {
        self.dialog.is_some()
    }

    pub fn queued_count(&self) -> usize {
        self.queue.len()
    }

    pub fn run_elapsed(&self) -> Option<Duration> {
        self.run_started_at.map(|started| started.elapsed())
    }

    pub fn current_activity(&self) -> Option<String> {
        self.activity()
    }

    pub fn stop_now(&mut self, cx: &mut Context<Self>) {
        self.request_abort(cx);
    }

    pub fn title(&self) -> String {
        if let Some(name) = &self.session_name {
            return name.clone();
        }
        self.rows
            .iter()
            .find_map(|row| match row {
                Row::User { text, .. } => Some(sessions::one_line(
                    &attachments::display_text(&sessions::typed_text(text)),
                    80,
                )),
                _ => None,
            })
            .unwrap_or_else(|| t!("chat-new-session"))
    }

    /// Starts a fresh pi for the same session, so it picks up updated pi,
    /// extensions, skills and settings. The transcript is read again from
    /// the session file; the composer keeps its text.
    pub fn restart(&mut self, installation: Installation, cx: &mut Context<Self>) {
        // Stop reading the old pi first: its exit must not show as a failure.
        self._events_task = Task::ready(());
        self.connection = Connection::Failed(String::new());
        self.installation = installation;
        if self.is_unsent_session() {
            // The project may run on another setup now.
            drafts::remove(&self.draft_owner, cx);
            self.draft_owner = drafts::Owner::new_session(&self.workspace, &self.handle, cx);
            self.save_draft(cx);
        }
        self.fail_plugin_calls(cx);
        // Restores the composer if a question was using it; the rows go anyway.
        self.close_dialog(dialog::DialogState::Closed, &mut Vec::new(), cx);
        self.queued_dialog_answer = None;
        self.focused_view = None;
        self.queue_held = true;
        self.running = false;
        self.run_started_at = None;
        self.pending_prompt = false;
        self.running_bash = None;
        self.bash_settled = false;
        self.switching_model = false;
        self.forking = None;
        self.jumping = None;
        self.forked = false;
        self.compacting = false;
        self.navigating = None;
        self.answer_clock = None;
        self.last_speed = None;
        // The new pi may not have the extension that added them.
        self.usage_sections.clear();
        self.tree = None;
        self.log_viewer = None;
        self.model_picker = None;
        self.history_index = None;
        self.history_recalled = None;
        self.rows.clear();
        self.checkpoints.clear();
        self.pending_restore = None;
        self.tool_rows.clear();
        self.active_assistant = None;
        self.markdown_cache.clear();
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        self.list_state.reset(0);
        self.start_process(cx);
        self.list_state.reset(self.rows.len());
    }

    fn start_process(&mut self, cx: &mut Context<Self>) {
        // Replacing the task drops the previous pump before a new process starts.
        self._events_task = Task::ready(());
        self.running = false;
        let extensions = self.plugins.read(cx).pi_extensions().to_vec();
        let spawned = pi::spawn_pi(
            &self.installation,
            &self.workspace,
            self.session_file.as_deref(),
            &extensions,
        );
        match spawned {
            Ok((process, receiver)) => {
                eprintln!(
                    "pi-gpui: started pi in {} ({})",
                    self.workspace.display(),
                    self.session_file.as_deref().map_or_else(
                        || "new session".to_string(),
                        |file| file.display().to_string()
                    )
                );
                self.connection = Connection::Ready(process);
                self._events_task =
                    cx.spawn(async move |this, cx| pump_events(this, receiver, cx).await);
                let mut commands = vec![
                    json!({ "type": "get_state" }),
                    json!({ "type": "get_commands" }),
                ];
                self.offline = None;
                self.held.clear();
                self.preparing = false;
                self.catching_up = false;
                if self.rows.is_empty() && self.session_file.is_some() {
                    self.loading_history = true;
                    self.catching_up = remote_path::is_remote(&self.workspace);
                    commands.push(json!({ "type": "get_messages" }));
                }
                if self.execution_mode != ExecutionMode::Auto && pi::bridge_extension().is_some() {
                    commands.push(json!({
                        "type": "prompt",
                        "message": format!("/{} {}", pi::MODE_COMMAND, self.execution_mode.as_arg()),
                    }));
                    self.pending_mode_sync = false;
                }
                for command in commands {
                    if let Err(error) = self.send(command) {
                        self.push_notice(Tone::Error, error);
                    }
                }
            }
            Err(error) => {
                let message = t!(
                    "chat-could-not-start",
                    program = self.installation.executable.display(),
                    error = error
                );
                eprintln!("pi-gpui: {message}");
                self.connection = Connection::Failed(message);
            }
        }
        cx.emit(ChatEvent::Changed);
        cx.notify();
    }

    /// When pi compacts by itself; read from its settings files.
    fn read_compaction_reserve(&mut self, cx: &mut Context<Self>) {
        let Some(model) = &self.model else {
            return;
        };
        let (provider, id) = (model.provider.clone(), model.id.clone());
        let workspace = self.workspace.clone();
        let launch = self.installation.launch.clone();
        let read = cx.background_spawn(async move {
            usage::compaction_reserve(&workspace, &launch, &provider, &id)
        });
        self._reserve_task = cx.spawn(async move |this, cx| {
            let reserve = read.await;
            this.update(cx, |this, cx| {
                if this.compaction_reserve != reserve {
                    this.compaction_reserve = reserve;
                    cx.notify();
                }
            })
            .ok();
        });
    }

    /// Sends a command with a fresh request id and returns the id.
    fn send(&mut self, mut command: Value) -> Result<String, String> {
        let Connection::Ready(process) = &self.connection else {
            return Err(t!("chat-pi-is-not-connected"));
        };
        self.next_request_id += 1;
        let id = format!("ui-{}", self.next_request_id);
        if let Some(object) = command.as_object_mut() {
            object.insert("id".into(), json!(id));
        }
        process.send(command).map(|()| id)
    }

    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            let text = self.composer.read(cx).submit_text();
            if self.submit_to_dialog(&text, cx) {
                return;
            }
        }
        if let Some(&index) = self.slash_matches(cx).get(self.slash_highlight) {
            self.accept_slash(index, true, window, cx);
            return;
        }
        if let Some(&index) = self.mention_matches(cx).get(self.mention_highlight) {
            self.accept_mention(index, cx);
            return;
        }
        // Chips for pasted files and images become their paths here.
        let text = self.composer.read(cx).submit_text();
        let message = text.trim();
        if message.is_empty() || !matches!(self.connection, Connection::Ready(_)) {
            return;
        }
        if self.compacting || self.navigating.is_some() {
            return;
        }
        if let Some((name, arguments)) = slash::parse(message) {
            let (name, arguments) = (name.to_string(), arguments.to_string());
            if self.run_builtin(&name, &arguments, window, cx) {
                self.composer.update(cx, |composer, cx| composer.clear(cx));
                cx.notify();
                return;
            }
        }
        if let Some(shell) = parse_shell_command(message) {
            if self.run_shell_command(shell.command, shell.exclude_from_context, cx) {
                self.history_index = None;
                self.history_recalled = None;
                self.composer.update(cx, |composer, cx| composer.clear(cx));
            }
            cx.notify();
            return;
        }

        let text = text.clone();
        let files = self.composer.read(cx).draft().attachments;
        self.deliver(text, files, Origin::Composer, cx);
    }

    /// The message waits until pi is done; sending it would steer the run.
    fn queue_message(&mut self, _: &QueueMessage, window: &mut Window, cx: &mut Context<Self>) {
        let composer = self.composer.read(cx);
        if composer.is_ime_composing_or_just_committed() {
            return;
        }
        let text = composer.submit_text();
        let message = text.trim();
        // Nothing to wait for: a new line, as before.
        if !self.running || self.dialog.is_some() || message.is_empty() {
            cx.propagate();
            return;
        }
        // The app and the shell do these right away, pi does not see them.
        let builtin = slash::parse(message).is_some_and(|(name, _)| {
            slash::builtin()
                .iter()
                .any(|command| command.name.as_ref() == name)
        });
        if builtin || parse_shell_command(message).is_some() {
            self.submit(&Submit, window, cx);
            return;
        }
        let draft = composer.draft();
        self.last_queued += 1;
        self.queue.push(QueuedMessage {
            id: self.last_queued,
            draft,
            text,
        });
        self.history_index = None;
        self.history_recalled = None;
        self.composer.update(cx, |composer, cx| composer.clear(cx));
        self.save_draft(cx);
        cx.notify();
    }

    /// Sends a prompt generated by another panel (or queues it if pi is busy).
    pub fn send_or_queue_text(&mut self, text: String, cx: &mut Context<Self>) {
        if text.trim().is_empty() {
            return;
        }
        self.last_queued += 1;
        let id = self.last_queued;
        self.queue.push(QueuedMessage {
            id,
            draft: drafts::Draft {
                text: text.clone().into(),
                attachments: Vec::new(),
            },
            text,
        });
        self.queue_held = false;
        self.save_draft(cx);
        self.send_queued(cx);
        cx.notify();
    }

    /// Sends the next message of the queue once pi has nothing else to do.
    fn send_queued(&mut self, cx: &mut Context<Self>) {
        let ready = matches!(self.connection, Connection::Ready(_))
            && self.offline.is_none()
            && !self.is_running()
            && !self.queue_held
            && !self.loading_history
            && !self.compacting
            && !self.preparing
            && self.navigating.is_none()
            && self.jumping.is_none()
            && self.forking.is_none();
        if ready && let Some(next) = self.queue.first() {
            self.send_from_queue(next.id, false, cx);
        }
    }

    fn send_from_queue(&mut self, id: u64, steer: bool, cx: &mut Context<Self>) {
        let ready = matches!(self.connection, Connection::Ready(_)) && !self.compacting;
        if let Some(message) = self.queue.iter().find(|message| message.id == id)
            && ready
        {
            let (text, files) = (message.text.clone(), message.draft.attachments.clone());
            self.deliver(text, files, Origin::Queue { id, steer }, cx);
        }
    }

    /// Puts a waiting message back into the message field, before what is
    /// there.
    fn edit_queued(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(position) = self.queue.iter().position(|message| message.id == id) else {
            return;
        };
        let message = self.queue.remove(position);
        self.composer.update(cx, |composer, cx| {
            let draft = message.draft.followed_by(composer.draft());
            composer.set_draft(draft, cx)
        });
        window.focus(&self.composer_focus_handle(cx));
        self.save_draft(cx);
        cx.notify();
    }

    fn remove_queued(&mut self, id: u64, cx: &mut Context<Self>) {
        self.queue.retain(|message| message.id != id);
        self.save_draft(cx);
        cx.notify();
    }

    /// Sends a message with its files. For a pi on another machine it first
    /// copies the files there and reads the skills from there.
    fn deliver(
        &mut self,
        text: String,
        files: Vec<attachments::Attachment>,
        origin: Origin,
        cx: &mut Context<Self>,
    ) {
        let message = text.trim();
        let Some(host) = remote_path::host(&self.workspace).map(str::to_string) else {
            // Skills named in the message come with their instructions; the
            // row holds the message as pi will keep it.
            let (sent, kept) = slash::with_skills(message, &self.slash_commands);
            let images = attachments::image_paths_in(message)
                .into_iter()
                .map(Picture::File)
                .collect();
            self.send_message(sent, kept, images, origin, cx);
            return;
        };
        if self.preparing {
            return;
        }
        let files: Vec<PathBuf> = files.into_iter().map(|file| file.path).collect();
        let images: Vec<Picture> = files
            .iter()
            .filter(|path| attachments::is_image(path))
            .cloned()
            .map(Picture::File)
            .collect();
        let commands = self.slash_commands.clone();
        self.preparing = true;
        let prepare = cx.background_spawn({
            let mut message = message.to_string();
            async move {
                for file in files {
                    let there = attachments::upload(&host, &file)?;
                    message = message.replace(&file.display().to_string(), &there);
                }
                Ok::<_, String>(slash::with_skills(&message, &commands))
            }
        });
        self._prepare_task = cx.spawn(async move |this, cx| {
            let prepared = prepare.await;
            this.update(cx, |this, cx| {
                this.preparing = false;
                let still_wanted = match origin {
                    // Edited meanwhile: the person decides again.
                    Origin::Composer => this.composer.read(cx).submit_text() == text,
                    // Taken out of the queue, or pi has other work by now.
                    Origin::Queue { id, steer } => {
                        this.queue.iter().any(|message| message.id == id)
                            && (steer || !this.is_running())
                    }
                };
                match prepared {
                    Ok(_) if !still_wanted => {}
                    Ok((sent, kept)) => this.send_message(sent, kept, images, origin, cx),
                    Err(error) => {
                        this.queue_held |= origin != Origin::Composer;
                        let previous_len = this.rows.len();
                        this.push_notice(Tone::Error, error);
                        this.sync_list(previous_len, Vec::new());
                    }
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn send_message(
        &mut self,
        sent: String,
        kept: String,
        images: Vec<Picture>,
        origin: Origin,
        cx: &mut Context<Self>,
    ) {
        let steering = self.running;
        let mut command = json!({ "type": "prompt", "message": sent });
        if steering {
            command["streamingBehavior"] = json!("steer");
        }

        let previous_len = self.rows.len();
        match self.send(command) {
            Ok(_) => {
                let user_row_index = self.rows.len();
                self.rows.push(Row::User {
                    at: Some(now_ms()),
                    text: SharedString::from(kept),
                    steering,
                    images,
                });
                self.capture_checkpoint(user_row_index, cx);
                self.pending_prompt = true;
                match origin {
                    Origin::Composer => {
                        self.history_index = None;
                        self.history_recalled = None;
                        self.composer.update(cx, |composer, cx| composer.clear(cx));
                    }
                    Origin::Queue { id, .. } => {
                        self.queue.retain(|message| message.id != id);
                        self.save_draft(cx);
                    }
                }
                // Sending is an explicit "show me the latest": re-enter follow mode.
                self.list_state.reset(self.rows.len());
                cx.emit(ChatEvent::Changed);
            }
            Err(error) => {
                self.queue_held |= origin != Origin::Composer;
                self.push_notice(Tone::Error, error);
                self.sync_list(previous_len, Vec::new());
            }
        }
    }

    fn cycle_execution_mode(&mut self, cx: &mut Context<Self>) {
        self.execution_mode = self.execution_mode.next();
        self.sync_execution_mode();
        cx.notify();
    }

    fn sync_execution_mode(&mut self) {
        if pi::bridge_extension().is_none() || !matches!(self.connection, Connection::Ready(_)) {
            return;
        }
        if self.running || self.pending_prompt {
            self.pending_mode_sync = true;
            return;
        }
        self.pending_mode_sync = false;
        let _ = self.send(json!({
            "type": "prompt",
            "message": format!("/{} {}", pi::MODE_COMMAND, self.execution_mode.as_arg()),
        }));
    }

    fn run_shell_command(
        &mut self,
        command: &str,
        exclude_from_context: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let previous_len = self.rows.len();
        if self.running_bash.is_some() {
            self.push_notice(Tone::Info, t!("chat-bash-already-running"));
            self.sync_list(previous_len, Vec::new());
            return false;
        }
        let mut rpc = json!({ "type": "bash", "command": command });
        if exclude_from_context {
            rpc["excludeFromContext"] = json!(true);
        }
        match self.send(rpc) {
            Ok(id) => {
                let row_index = self.rows.len();
                self.rows.push(Row::Tool {
                    name: "bash (manual)".to_string(),
                    detail: tool_detail(&json!({ "command": command })),
                    call: ToolCall::new("bash", &json!({ "command": command })),
                    file: None,
                    status: ToolStatus::Running,
                    output: String::new(),
                    images: Vec::new(),
                    expanded: Some(true),
                    view: None,
                    log: ToolLog {
                        started: Some(Instant::now()),
                        ..ToolLog::default()
                    },
                    links: Vec::new(),
                });
                self.running_bash = Some(RunningBash {
                    id,
                    row: row_index,
                    output: String::new(),
                });
                self.list_state.reset(self.rows.len());
                cx.emit(ChatEvent::Changed);
                true
            }
            Err(error) => {
                self.push_notice(Tone::Error, error);
                self.sync_list(previous_len, Vec::new());
                false
            }
        }
    }

    fn cancel_run(&mut self, _: &CancelRun, _window: &mut Window, cx: &mut Context<Self>) {
        if self.composer.read(cx).is_ime_composing_or_just_committed() {
            return;
        }
        // Esc first dismisses the question pi waits on, then stops the run.
        if self.dialog.is_some() {
            self.cancel_dialog(cx);
            return;
        }
        self.request_abort(cx);
    }

    fn request_abort(&mut self, cx: &mut Context<Self>) {
        if !self.running && !self.compacting && self.running_bash.is_none() {
            return;
        }
        let mut commands = Vec::new();
        if self.running || self.compacting {
            commands.push(json!({ "type": "abort" }));
        }
        if self.running_bash.is_some() {
            commands.push(json!({ "type": "abort_bash" }));
        }
        for command in commands {
            if let Err(error) = self.send(command) {
                let previous_len = self.rows.len();
                self.push_notice(Tone::Error, error);
                self.sync_list(previous_len, Vec::new());
                cx.notify();
            }
        }
    }

    fn apply_batch(&mut self, batch: Vec<JsonlMessage>, cx: &mut Context<Self>) {
        let previous_len = self.rows.len();
        let summary_before = (self.is_running(), self.title(), self.session_file.clone());
        let usage_before = (
            self.model.clone(),
            self.usage_stats.clone(),
            self.usage_extra.clone(),
            self.last_speed,
            self.reported_limits.clone(),
        );
        let mut changed = Vec::new();
        let mut settled = false;
        let mut notify_complete = false;
        self.forward_to_plugins(&batch, cx);
        for message in batch {
            match message {
                JsonlMessage::Record(record) => {
                    if record["type"] == "agent_settled" {
                        settled = true;
                        if record["aborted"].as_bool() != Some(true) {
                            notify_complete = true;
                        }
                    }
                    self.apply_record(&record, &mut changed, cx);
                }
                JsonlMessage::Malformed(line) => self.push_notice(
                    Tone::Warning,
                    t!(
                        "chat-unrecognized-line-from-pi",
                        line = truncate_chars(&line, 300)
                    ),
                ),
                JsonlMessage::Exited {
                    status,
                    stderr_tail,
                } => self.on_process_exited(status, stderr_tail, &mut changed, cx),
                JsonlMessage::Link(LinkChange::Lost(reason)) => self.offline = Some(reason),
                JsonlMessage::Link(LinkChange::Back) => self.offline = None,
                JsonlMessage::Link(LinkChange::Gone) => self.come_back(&mut changed, cx),
                JsonlMessage::Link(LinkChange::Missed) => {
                    self.offline = None;
                    self.reload_transcript(cx);
                    self.held.clear();
                    self.catching_up = true;
                }
            }
        }
        self.inspect_new_links(cx);
        // A streamed link definition can change earlier text even off screen.
        if let Some(key) = self.selection.read(cx).group_key()
            && let Some(&index) = changed.iter().find(|index| key == format!("{index}:md"))
            && let Some(Row::Assistant { text, .. }) = self.rows.get(index)
        {
            let document = cached_answer(&mut self.markdown_cache, index, text);
            self.selection.update(cx, |selection, cx| {
                selection.validate_document(&document.text, cx)
            });
        }
        if std::mem::take(&mut self.needs_list_reset) {
            self.list_state.reset(self.rows.len());
            self.apply_reveal();
        } else {
            self.sync_list(previous_len, changed);
        }
        if summary_before != (self.is_running(), self.title(), self.session_file.clone()) {
            cx.emit(ChatEvent::Changed);
        }
        if usage_before
            != (
                self.model.clone(),
                self.usage_stats.clone(),
                self.usage_extra.clone(),
                self.last_speed,
                self.reported_limits.clone(),
            )
        {
            cx.emit(ChatEvent::UsageChanged);
        }
        if settled || std::mem::take(&mut self.forked) || std::mem::take(&mut self.bash_settled) {
            cx.emit(ChatEvent::Settled);
        }
        if notify_complete && !self.is_running() {
            cx.emit(ChatEvent::Notify {
                body: t!("notify-run-finished"),
            });
        }
        self.send_queued(cx);
        cx.notify();
    }

    /// Tells the list which rows need re-measuring: changed existing rows are
    /// replaced one-for-one, new rows are appended. Never resets the list, so
    /// the reader's scroll position survives streaming.
    fn sync_list(&mut self, previous_len: usize, mut changed: Vec<usize>) {
        changed.sort_unstable();
        changed.dedup();
        for index in changed.into_iter().filter(|index| *index < previous_len) {
            self.list_state.splice(index..index + 1, 1);
        }
        if self.rows.len() > previous_len {
            self.list_state
                .splice(previous_len..previous_len, self.rows.len() - previous_len);
        }
    }

    /// What happened while the history of a pi that was already working was
    /// on its way. Messages that are in the history came with it.
    fn apply_held(&mut self, history: &[Value], cx: &mut Context<Self>) {
        if self.running {
            // The calls of the last answer that have no result yet.
            let last = history
                .iter()
                .rev()
                .find(|message| message["role"] == "assistant");
            let calls = last.and_then(|message| message["content"].as_array());
            let results: Vec<&Value> = history
                .iter()
                .rev()
                .take_while(|message| message["role"] != "assistant")
                .map(|message| &message["toolCallId"])
                .collect();
            for call in calls.into_iter().flatten() {
                let row = call["id"]
                    .as_str()
                    .filter(|_| !results.contains(&&call["id"]))
                    .and_then(|id| self.tool_rows.get(id));
                if let Some(Row::Tool { status, .. }) = row.and_then(|row| self.rows.get_mut(*row))
                {
                    *status = ToolStatus::Running;
                }
            }
        }
        let mut held = std::mem::take(&mut self.held);
        let known = |message: &Value| {
            let same = |other: &Value| {
                other["role"] == message["role"] && other["timestamp"] == message["timestamp"]
            };
            message["timestamp"].is_i64() && history.iter().rev().take(50).any(same)
        };
        let finished = held
            .iter()
            .rposition(|record| record["type"] == "message_end" && known(&record["message"]));
        if let Some(finished) = finished {
            // Tool calls of the same time update their rows; twice is fine.
            let mut index = 0;
            held.retain(|record| {
                let is_message = record["type"]
                    .as_str()
                    .is_some_and(|kind| kind.starts_with("message_"));
                index += 1;
                !(is_message && index <= finished + 1)
            });
        }
        let mut changed = Vec::new();
        for record in held {
            self.apply_record(&record, &mut changed, cx);
        }
        // The answer in progress began before anyone here looked at a clock.
        self.answer_clock = None;
    }

    fn apply_record(&mut self, record: &Value, changed: &mut Vec<usize>, cx: &mut Context<Self>) {
        let record_type = record["type"].as_str().unwrap_or_default();
        if self.catching_up
            && (record_type.starts_with("message_") || record_type.starts_with("tool_execution_"))
        {
            self.held.push(record.clone());
            return;
        }
        match record_type {
            "response" => self.apply_response(record, changed, cx),
            "agent_start" => {
                self.running = true;
                self.run_started_at = Some(Instant::now());
                self.pending_prompt = false;
            }
            "agent_settled" => {
                self.running = false;
                self.run_started_at = None;
                self.pending_prompt = false;
                let failed = self.rows.iter().rev().find_map(|row| match row {
                    Row::Assistant { error, .. } => Some(error.is_some()),
                    _ => None,
                });
                self.queue_held = record["aborted"].as_bool() == Some(true) || failed == Some(true);
                self.close_dialog(dialog::DialogState::Closed, changed, cx);
                self.queued_dialog_answer = None;
                self.finish_streaming(changed);
                self.request_stats();
                if self.pending_mode_sync {
                    self.sync_execution_mode();
                }
                let aborted = record["aborted"].as_bool() == Some(true);
                if aborted {
                    self.push_notice(Tone::Warning, t!("chat-run-stopped"));
                }
            }
            "message_start" if record["message"]["role"] == "assistant" => {
                self.finish_streaming(changed);
                self.rows.push(Row::Assistant {
                    at: record["message"]["timestamp"].as_i64().or(Some(now_ms())),
                    text: String::new(),
                    thinking: Vec::new(),
                    streaming: true,
                    error: None,
                    thought_overrides: BTreeMap::new(),
                    speed: None,
                });
                self.active_assistant = Some(self.rows.len() - 1);
                self.answer_clock = Some((Instant::now(), None));
            }
            "message_update" => {
                self.apply_message_update(&record["assistantMessageEvent"], changed)
            }
            "message_end" if record["message"]["role"] == "assistant" => {
                self.apply_assistant_end(&record["message"], changed);
            }
            // Its row came with the history.
            "tool_execution_start"
                if record["toolCallId"]
                    .as_str()
                    .is_some_and(|call_id| self.tool_rows.contains_key(call_id)) => {}
            "tool_execution_start" => {
                let name = record["toolName"].as_str().unwrap_or("tool").to_string();
                let detail = tool_detail(&record["args"]);
                self.rows.push(Row::Tool {
                    file: FileTarget::from_tool(&name, &record["args"]),
                    call: ToolCall::new(&name, &record["args"]),
                    name,
                    detail,
                    status: ToolStatus::Running,
                    output: String::new(),
                    images: Vec::new(),
                    expanded: None,
                    view: None,
                    log: ToolLog {
                        started: Some(Instant::now()),
                        ..ToolLog::default()
                    },
                    links: session_links::collect(
                        self.plugins.read(cx).session_link_rules(),
                        record["toolName"].as_str().unwrap_or_default(),
                        &record["args"],
                        &Value::Null,
                        &self.workspace,
                    ),
                });
                if let Some(call_id) = record["toolCallId"].as_str() {
                    self.tool_rows
                        .insert(call_id.to_string(), self.rows.len() - 1);
                    self.open_plugin_view(record, call_id, cx);
                    let context = CommandContext {
                        workspace: Some(self.workspace.clone()),
                        session: self.session_file.clone(),
                    };
                    let tool = record["toolName"].as_str().unwrap_or_default();
                    self.plugins.update(cx, |registry, cx| {
                        registry.tool_started(tool, call_id, &record["args"], &context, cx)
                    });
                }
            }
            "bash_execution_update" => {
                if let Some(bash) = &mut self.running_bash
                    && record["id"].as_str() == Some(bash.id.as_str())
                    && let Some(Row::Tool { output, log, .. }) = self.rows.get_mut(bash.row)
                {
                    bash.append(record["delta"].as_str().unwrap_or_default());
                    *output = tail_lines(&bash.output);
                    log.text = Arc::from(bash.output.as_str());
                    changed.push(bash.row);
                }
            }
            "tool_execution_update" | "tool_execution_end" => {
                let finished = record_type == "tool_execution_end";
                let result = if finished {
                    &record["result"]
                } else {
                    &record["partialResult"]
                };
                let index = record["toolCallId"]
                    .as_str()
                    .and_then(|call_id| self.tool_rows.get(call_id).copied());
                let rules = self.plugins.read(cx).session_link_rules().to_vec();
                if let Some(index) = index
                    && let Some(Row::Tool {
                        name,
                        file,
                        status,
                        output,
                        images,
                        log,
                        links,
                        ..
                    }) = self.rows.get_mut(index)
                {
                    for link in session_links::collect(
                        &rules,
                        name,
                        &record["args"],
                        &result["details"],
                        &self.workspace,
                    ) {
                        if !links.contains(&link) {
                            links.push(link);
                        }
                    }
                    if let Some(file) = file {
                        file.set_changed_line(&result["details"]);
                    }
                    let text = tool_result_text(name, result);
                    // Live output shows its newest lines; a finished bash
                    // too, since the end (errors, exit code) matters most.
                    *output = if !finished || is_shell(name) {
                        tail_lines(&text)
                    } else {
                        preview_lines(&text)
                    };
                    log.text = Arc::from(text);
                    if let Some(file) = result["details"]["fullOutputPath"].as_str() {
                        log.file = Some(remote_path::beside(&self.workspace, file));
                    }
                    if finished {
                        log.duration_ms = record["durationMs"].as_u64().or_else(|| {
                            log.started
                                .map(|started| started.elapsed().as_millis() as u64)
                        });
                        if self
                            .log_viewer
                            .as_ref()
                            .is_some_and(|viewer| viewer.row == index)
                        {
                            self.log_finished = Some(index);
                        }
                    }
                    // Partial results may carry images too (a live preview, frames).
                    let pictures = Picture::from_content(&result["content"]);
                    if finished || !pictures.is_empty() {
                        *images = pictures;
                    }
                    if finished {
                        *status = if record["isError"].as_bool() == Some(true) {
                            ToolStatus::Failed
                        } else {
                            ToolStatus::Done
                        };
                    }
                    changed.push(index);
                }
                if finished && let Some(call_id) = record["toolCallId"].as_str() {
                    self.close_call_prompts(call_id, cx);
                }
            }
            "auto_retry_start" => self.push_notice(
                Tone::Warning,
                t!(
                    "chat-retry",
                    attempt = record["attempt"],
                    attempts = record["maxAttempts"],
                    error = record["errorMessage"]
                        .as_str()
                        .map_or_else(|| t!("chat-provider-error-short"), str::to_string)
                ),
            ),
            "auto_retry_end" if record["success"].as_bool() == Some(false) => self.push_notice(
                Tone::Error,
                record["finalError"]
                    .as_str()
                    .map_or_else(|| t!("chat-retries-did-not-help"), str::to_string),
            ),
            "compaction_start" => {
                self.compacting = true;
                if self.running_summary().is_none() {
                    self.rows.push(Row::Summary {
                        kind: SummaryKind::Compaction,
                        state: SummaryState::Running,
                        summary: String::new(),
                        tokens_before: None,
                        tokens_after: None,
                        expanded: false,
                    });
                }
            }
            "compaction_end" => {
                self.compacting = false;
                self.request_stats();
                let state = if record["result"].is_object() {
                    SummaryState::Done
                } else if record["aborted"].as_bool() == Some(true) {
                    SummaryState::Aborted
                } else {
                    SummaryState::Failed(
                        record["errorMessage"]
                            .as_str()
                            .map_or_else(|| t!("chat-compaction-failed"), str::to_string),
                    )
                };
                if let Some(index) = self.finish_summary(state, &record["result"]) {
                    changed.push(index);
                }
            }
            "extension_error" => self.push_notice(
                Tone::Error,
                t!(
                    "chat-extension-error",
                    extension = record["extensionPath"].as_str().unwrap_or("?"),
                    error = record["error"].as_str().unwrap_or("?")
                ),
            ),
            "extension_ui_request" => self.apply_extension_request(record, changed, cx),
            _ => {}
        }
    }

    fn apply_response(&mut self, record: &Value, changed: &mut Vec<usize>, cx: &mut Context<Self>) {
        if self.finish_plugin_call(record, cx) {
            return;
        }
        let command = record["command"].as_str().unwrap_or("?");
        // Only "started" leads to agent_start; anything else ends the wait here.
        if command == "prompt" && record["data"]["disposition"] != "started" {
            self.pending_prompt = false;
        }
        if command == "set_model" {
            self.switching_model = false;
        }
        let is_navigation = self
            .navigating
            .as_ref()
            .is_some_and(|(id, _)| record["id"].as_str() == Some(id.as_str()));
        let bash_row = (command == "bash")
            .then(|| {
                let matches_id = self
                    .running_bash
                    .as_ref()
                    .is_some_and(|bash| record["id"].as_str().is_none_or(|id| id == bash.id));
                matches_id
                    .then(|| self.running_bash.take().map(|bash| bash.row))
                    .flatten()
            })
            .flatten();
        if record["success"].as_bool() == Some(false) {
            if let Some(index) = bash_row {
                let error = record["error"]
                    .as_str()
                    .map_or_else(|| t!("chat-unknown-error"), str::to_string);
                if let Some(Row::Tool {
                    status,
                    output,
                    log,
                    ..
                }) = self.rows.get_mut(index)
                {
                    *status = ToolStatus::Failed;
                    *output = tail_lines(&error);
                    log.text = Arc::from(error);
                    log.duration_ms = log.started.map(|s| s.elapsed().as_millis() as u64);
                    changed.push(index);
                }
                return;
            }
            if matches!(command, "get_fork_messages" | "fork" | "clone") {
                self.forking = None;
            }
            if command == "get_entries" {
                self.jumping = None;
            }
            if is_navigation {
                self.navigating = None;
            }
            if command == "compact" {
                self.compacting = false;
                let error = record["error"]
                    .as_str()
                    .map_or_else(|| t!("chat-unknown-error"), str::to_string);
                self.finish_summary(SummaryState::Failed(error), &Value::Null);
                return;
            }
            let error = record["error"]
                .as_str()
                .map_or_else(|| t!("chat-unknown-error"), str::to_string);
            self.push_notice(Tone::Error, format!("{command}: {error}"));
            return;
        }
        let data = &record["data"];
        match command {
            "get_state" => {
                self.model = ModelInfo::from_value(&data["model"]);
                self.thinking_level = data["thinkingLevel"].as_str().map(str::to_string);
                self.running = data["isStreaming"].as_bool().unwrap_or(false);
                self.session_name = data["sessionName"].as_str().map(str::to_string);
                if let Some(file) = data["sessionFile"].as_str() {
                    let file = remote_path::beside(&self.workspace, file);
                    self.session_file = Some(file.clone());
                    if let drafts::Owner::Session(session) = &mut self.draft_owner {
                        *session = file;
                    }
                }
            }
            "get_messages" if self.loading_history => {
                self.loading_history = false;
                let messages = data["messages"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                // Notices that arrived during startup stay after the history.
                let rules = self.plugins.read(cx).session_link_rules().to_vec();
                let (mut rows, tool_rows) = history_rows(messages, &rules, &self.workspace);
                rows.append(&mut self.rows);
                self.rows = rows;
                if std::mem::take(&mut self.continues_after_gap) && was_cut_off(messages) {
                    self.push_notice(Tone::Warning, t!("remote-chat-cut-off"));
                }
                if std::mem::take(&mut self.catching_up) {
                    self.tool_rows = tool_rows;
                    self.apply_held(messages, cx);
                }
                self.needs_list_reset = true;
                self.history_loaded = true;
                self.sync_composer_vertical_passthrough(cx);
                // A fork that has messages keeps its text like any session.
                self.save_draft(cx);
                self.request_stats();
            }
            "get_available_models" => {
                let mut models: Vec<ModelInfo> = data["models"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(ModelInfo::from_value)
                    .collect();
                // Group by provider, keeping pi's order inside each group.
                models.sort_by(|left, right| left.provider.cmp(&right.provider));
                self.available_models = Some(models);
            }
            "set_model" => {
                if let Some(model) = ModelInfo::from_value(data) {
                    eprintln!("pi-gpui: switched model to {}/{}", model.provider, model.id);
                    self.model = Some(model);
                }
                // The new model may support other thinking levels.
                self.send_all([
                    json!({ "type": "get_available_thinking_levels" }),
                    json!({ "type": "get_state" }),
                    json!({ "type": "get_session_stats" }),
                ]);
            }
            "get_available_thinking_levels" => {
                self.thinking_levels = data["levels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|level| level.as_str())
                    .map(|level| SharedString::from(level.to_string()))
                    .collect();
            }
            "set_thinking_level" => self.send_all([json!({ "type": "get_state" })]),
            "get_fork_messages" => self.continue_fork(data),
            "fork" | "clone" => self.finish_fork(data, cx),
            "prompt" if is_navigation => {
                if let Some((_, text)) = self.navigating.take() {
                    if let Some(text) = text {
                        let text = sessions::typed_text(&text);
                        self.composer
                            .update(cx, |composer, cx| composer.set_text(text, cx));
                    }
                    self.reload_transcript(cx);
                }
            }
            "get_commands" => {
                self.slash_commands = slash::builtin();
                self.slash_commands
                    .extend(slash::from_pi(data, &self.workspace));
            }
            "get_entries" => {
                if let Some(jump) = self.jumping.take() {
                    let previous_len = self.rows.len();
                    match tree::jump_target(data, jump.kind, jump.from_end, &jump.text) {
                        Some(line) => self.navigate_to(&line, false),
                        None => self
                            .push_notice(Tone::Error, t!("chat-go-back-not-in-tree").to_string()),
                    }
                    self.sync_list(previous_len, Vec::new());
                }
                if let Some(view) = &mut self.tree {
                    let (lines, current) = tree::flatten(data);
                    view.selected = current.unwrap_or(lines.len().saturating_sub(1));
                    view.lines = Some(lines);
                    view.scroll_to_selected = true;
                }
            }
            "compact" => {
                self.compacting = false;
                self.finish_summary(SummaryState::Done, data);
            }
            "set_session_name" => self.send_all([json!({ "type": "get_state" })]),
            "get_session_stats" => {
                self.usage_stats = Some(usage::Stats::from_session_stats(data));
                self.read_compaction_reserve(cx);
                if !std::mem::take(&mut self.stats_notice) {
                    return;
                }
                let context = match (
                    data["contextUsage"]["tokens"].as_u64(),
                    data["contextUsage"]["contextWindow"].as_u64(),
                ) {
                    (Some(tokens), Some(window)) => t!(
                        "chat-info-context",
                        tokens = format_tokens(tokens),
                        window = format_tokens(window),
                        percent = data["contextUsage"]["percent"]
                            .as_f64()
                            .unwrap_or_default()
                            .round()
                    ),
                    _ => t!("chat-info-context-unknown"),
                };
                self.push_notice(
                    Tone::Info,
                    t!(
                        "chat-info",
                        file = data["sessionFile"]
                            .as_str()
                            .map_or_else(|| t!("chat-info-not-saved"), str::to_string),
                        from_you = data["userMessages"],
                        answers = data["assistantMessages"],
                        tool_calls = data["toolCalls"],
                        input = format_tokens(data["tokens"]["input"].as_u64().unwrap_or_default()),
                        output =
                            format_tokens(data["tokens"]["output"].as_u64().unwrap_or_default()),
                        cache_read =
                            format_tokens(data["tokens"]["cacheRead"].as_u64().unwrap_or_default()),
                        cost = format!("{:.2}", data["cost"].as_f64().unwrap_or_default()),
                        context = context
                    ),
                );
            }
            "get_last_assistant_text" => match data["text"].as_str() {
                Some(text) if !text.is_empty() => {
                    crate::platform::write_clipboard(cx, text.to_string());
                    self.push_notice(Tone::Info, t!("chat-copied-the-last-answer"));
                }
                _ => self.push_notice(Tone::Info, t!("chat-nothing-to-copy")),
            },
            "export_html" => {
                if let Some(path) = data["path"].as_str() {
                    self.push_notice(Tone::Info, t!("chat-exported-to", path = path));
                    cx.open_with_system(Path::new(path));
                }
            }
            "bash" => {
                if let Some(index) = bash_row
                    && let Some(Row::Tool {
                        status,
                        output,
                        log,
                        ..
                    }) = self.rows.get_mut(index)
                {
                    let text = data["output"].as_str().unwrap_or_default();
                    let cancelled = data["cancelled"].as_bool() == Some(true);
                    let exit_code = data["exitCode"].as_i64();
                    *status = if !cancelled && exit_code == Some(0) {
                        ToolStatus::Done
                    } else {
                        ToolStatus::Failed
                    };
                    *output = if text.is_empty() && cancelled {
                        t!("chat-bash-cancelled")
                    } else if text.is_empty()
                        && let Some(code) = exit_code.filter(|&code| code != 0)
                    {
                        t!("chat-bash-exit-code", code = code)
                    } else {
                        tail_lines(text)
                    };
                    log.text = Arc::from(text);
                    log.file = data["fullOutputPath"]
                        .as_str()
                        .map(|file| remote_path::beside(&self.workspace, file));
                    log.duration_ms = log.started.map(|s| s.elapsed().as_millis() as u64);
                    if self
                        .log_viewer
                        .as_ref()
                        .is_some_and(|viewer| viewer.row == index)
                    {
                        self.log_finished = Some(index);
                    }
                    changed.push(index);
                } else if !self.loading_history {
                    // The transcript was read again while the command ran:
                    // its row is in the session now.
                    self.reload_transcript(cx);
                }
                self.bash_settled = true;
            }
            _ => {}
        }
    }

    fn send_all(&mut self, commands: impl IntoIterator<Item = Value>) {
        for command in commands {
            if let Err(error) = self.send(command) {
                self.push_notice(Tone::Error, error);
                return;
            }
        }
    }

    /// Refreshes the numbers behind the context ring (silently).
    fn request_stats(&mut self) {
        if matches!(self.connection, Connection::Ready(_)) {
            let _ = self.send(json!({ "type": "get_session_stats" }));
        }
    }

    pub(super) fn is_local_model(&self) -> bool {
        self.model.as_ref().is_some_and(|model| model.is_local)
            || self.usage_extra.as_ref().is_some_and(|extra| extra.local)
    }

    pub fn usage_snapshot(&self) -> Option<UsageSnapshot> {
        let model = self.model.as_ref()?;
        let stats = self.usage_stats.as_ref();
        let context = stats.and_then(usage::Stats::context_fraction);
        let now = usage::now_ms();
        Some(UsageSnapshot {
            model: model.name.clone(),
            provider: model.provider.clone(),
            is_local: self.is_local_model(),
            subscription: self
                .usage_extra
                .as_ref()
                .is_some_and(|extra| extra.subscription),
            context,
            context_is_short: context.is_some_and(|used| self.context_is_short(used)),
            limits: self
                .plan_limits()
                .iter()
                // A window that has started again: how much is used is unknown.
                .filter(|limit| limit.resets_at.is_none_or(|at| at > now))
                .map(|limit| (limit.short_name(), limit.used_percent))
                .collect(),
            cost: stats.map_or(0., |stats| stats.cost),
        })
    }

    /// The plan limits of the model in use. An extension that asks the
    /// provider knows more than the headers of the last answer.
    fn plan_limits(&self) -> &[usage::PlanLimit] {
        let reported = self
            .reported_limits
            .as_ref()
            .filter(|reported| {
                self.model
                    .as_ref()
                    .is_some_and(|model| model.provider.as_ref() == reported.provider)
            })
            .map(|reported| reported.limits.as_slice())
            .filter(|limits| !limits.is_empty());
        let from_headers = || {
            self.usage_extra
                .as_ref()
                .map_or(&[][..], |extra| &extra.limits)
        };
        reported.unwrap_or_else(from_headers)
    }

    pub fn toggle_usage(&mut self, cx: &mut Context<Self>) {
        if self.usage_open {
            self.close_usage(cx);
            return;
        }
        // The click that closed it via "mouse down outside" must not reopen it.
        if self
            .usage_closed_at
            .is_some_and(|closed| closed.elapsed() < PICKER_REOPEN_GUARD)
        {
            return;
        }
        self.usage_open = true;
        self.request_stats();
        self._usage_tick = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        });
        cx.notify();
    }

    /// Closes the popover or menu over the chat. `false` when there is none.
    pub fn close_popup(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.usage_open {
            self.close_usage(cx);
            return true;
        }
        if self.model_picker.is_some() {
            self.close_model_picker(window, cx);
            return true;
        }
        self.selection
            .update(cx, TextSelection::dismiss_markdown_menu)
    }

    fn close_usage(&mut self, cx: &mut Context<Self>) {
        if self.usage_open {
            self.usage_open = false;
            self.usage_closed_at = Some(Instant::now());
            self._usage_tick = Task::ready(());
            cx.notify();
        }
    }

    /// Matching commands while a `/name` is being typed in the composer.
    fn slash_matches(&self, cx: &App) -> Vec<usize> {
        self.slash_typed(cx)
            .map(|(_, matches)| matches)
            .unwrap_or_default()
    }

    /// The `/name` being typed at the cursor, as its range in the composer's
    /// text, and the commands it matches: any command at the start of the
    /// message, skills anywhere after.
    fn slash_typed(&self, cx: &App) -> Option<(std::ops::Range<usize>, Vec<usize>)> {
        if self.tree.is_some() || self.model_picker.is_some() || self.history_index.is_some() {
            return None;
        }
        let composer = self.composer.read(cx);
        let text = composer.text();
        if self.slash_dismissed.as_ref() == Some(&text) {
            return None;
        }
        let cursor = composer.cursor()?;
        let (start, query) = slash::typed_token(&text, cursor)?;
        Some((
            start..cursor,
            slash::matching_at(&self.slash_commands, start, query),
        ))
    }

    fn move_slash_highlight(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.slash_matches(cx).len();
        if count == 0 {
            if self.move_mention_highlight(delta, cx) {
                return;
            }
            cx.propagate();
            return;
        }
        self.slash_highlight =
            (self.slash_highlight as isize + delta).rem_euclid(count as isize) as usize;
        self.slash_scroll.scroll_to_item(self.slash_highlight);
        cx.notify();
    }

    fn slash_up(&mut self, _: &SlashUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_slash_highlight(-1, cx);
    }

    fn slash_down(&mut self, _: &SlashDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_slash_highlight(1, cx);
    }

    fn slash_complete(&mut self, _: &SlashComplete, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(&index) = self.slash_matches(cx).get(self.slash_highlight) {
            self.accept_slash(index, false, window, cx);
            return;
        }
        if let Some(&index) = self.mention_matches(cx).get(self.mention_highlight) {
            self.accept_mention(index, cx);
            return;
        }
        cx.propagate();
    }

    fn slash_dismiss(&mut self, _: &SlashDismiss, _: &mut Window, cx: &mut Context<Self>) {
        if !self.slash_matches(cx).is_empty() {
            self.slash_dismissed = Some(self.composer.read(cx).text());
            self.sync_composer_vertical_passthrough(cx);
            cx.notify();
            return;
        }
        if !self.mention_matches(cx).is_empty() || self.mention_loading_visible(cx) {
            self.mention_dismissed = Some(self.composer.read(cx).text());
            self.sync_composer_vertical_passthrough(cx);
            cx.notify();
            return;
        }
        cx.propagate();
    }

    /// The `@query` being typed at the cursor, as its range and query string.
    pub(super) fn mention_token(&self, cx: &App) -> Option<(std::ops::Range<usize>, String)> {
        // A recalled message keeps Up and Down for history, like the slash menu.
        if self.tree.is_some() || self.model_picker.is_some() || self.history_index.is_some() {
            return None;
        }
        let composer = self.composer.read(cx);
        let text = composer.text();
        if self.mention_dismissed.as_ref() == Some(&text) {
            return None;
        }
        let cursor = composer.cursor()?;
        if composer.has_committed_mention_ending_at(cursor) {
            return None;
        }
        let (start, query) = mention::typed_token(&text, cursor)?;
        Some((start..cursor, query.to_string()))
    }

    fn mention_matches(&self, cx: &App) -> Vec<usize> {
        let mention::IndexState::Loaded {
            entries, matches, ..
        } = &self.mention_state
        else {
            return Vec::new();
        };
        let Some((_, query)) = self.mention_token(cx) else {
            return Vec::new();
        };
        matches.matching(entries, &query)
    }

    fn mention_loading_visible(&self, cx: &App) -> bool {
        matches!(self.mention_state, mention::IndexState::Loading)
            && self.mention_token(cx).is_some()
    }

    fn ensure_mention_index(&mut self, cx: &mut Context<Self>) {
        match &mut self.mention_state {
            mention::IndexState::Loading => return,
            mention::IndexState::Loaded {
                loaded_at,
                refreshing,
                ..
            } => {
                if *refreshing || loaded_at.elapsed() < mention::INDEX_TTL {
                    return;
                }
                *refreshing = true;
            }
            mention::IndexState::Unloaded => {
                self.mention_state = mention::IndexState::Loading;
            }
        }
        let workspace = self.workspace.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let load = cx.background_spawn({
            let cancel = cancel.clone();
            async move { mention::list_workspace_files(&workspace, &cancel) }
        });
        self._mention_task = cx.spawn(async move |this, cx| {
            let _cancel = mention::CancelOnDrop(cancel);
            let entries = load.await;
            this.update(cx, |this, cx| {
                let was_loading = matches!(this.mention_state, mention::IndexState::Loading);
                this.mention_state = mention::IndexState::Loaded {
                    entries,
                    loaded_at: Instant::now(),
                    refreshing: false,
                    matches: mention::MatchCache::default(),
                };
                if was_loading {
                    this.mention_highlight = 0;
                }
                this.sync_composer_vertical_passthrough(cx);
                cx.notify();
            })
            .ok();
        });
    }

    fn move_mention_highlight(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let count = self.mention_matches(cx).len();
        if count == 0 {
            return false;
        }
        self.mention_highlight =
            (self.mention_highlight as isize + delta).rem_euclid(count as isize) as usize;
        self.mention_scroll.scroll_to_item(self.mention_highlight);
        cx.notify();
        true
    }

    pub(super) fn accept_mention(&mut self, index: usize, cx: &mut Context<Self>) {
        let mention::IndexState::Loaded { entries, .. } = &self.mention_state else {
            return;
        };
        let Some(entry) = entries.get(index) else {
            return;
        };
        let is_dir = entry.is_dir;
        let token = mention::format_token(entry);
        let text = mention::format_insertion(entry);
        let typed = self.mention_token(cx).map(|(range, _)| range);
        self.composer.update(cx, |composer, cx| {
            if is_dir {
                match typed {
                    Some(range) => composer.replace_range(range, &text, cx),
                    None => composer.insert_text(&text, false, true, cx),
                }
            } else {
                composer.replace_with_mention(typed, &token, cx);
            }
        });
        self.mention_highlight = 0;
        self.mention_scroll.scroll_to_item(0);
        cx.notify();
    }

    /// Keeps the unsent text for the next time this session is opened.
    fn save_draft(&mut self, cx: &mut Context<Self>) {
        // An answer to a question and an old message brought back with Up are
        // not drafts.
        if self.composer_answers_dialog() || self.history_index.is_some() {
            return;
        }
        // pi writes the file of a new session with its first message.
        if self.is_unsent_session()
            && self.has_prompt_history()
            && let Some(file) = self.session_file.clone()
        {
            drafts::remove(&self.draft_owner, cx);
            self.draft_owner = drafts::Owner::Session(file);
        }
        // Messages that wait are only here, so they are kept like a draft.
        let draft = self
            .queue
            .iter()
            .rev()
            .fold(self.composer.read(cx).draft(), |rest, message| {
                message.draft.clone().followed_by(rest)
            });
        drafts::set(&self.draft_owner, draft, cx);
    }

    fn is_unsent_session(&self) -> bool {
        matches!(self.draft_owner, drafts::Owner::NewSession { .. })
    }

    /// A new session continues the text of one that was open, but had no
    /// message yet, when the app quit.
    pub fn take_over_draft(&mut self, cx: &mut Context<Self>) {
        if let Some(draft) = drafts::take_over(&self.draft_owner, cx) {
            self.composer
                .update(cx, |composer, cx| composer.set_draft(draft, cx));
        }
    }

    /// The user closes this session: without a message in it there is no way
    /// back to it, so its text goes too.
    pub fn discard_unsent_session(&self, cx: &mut Context<Self>) {
        if self.is_unsent_session() {
            drafts::remove(&self.draft_owner, cx);
        }
    }

    /// Whether pi goes on when this tab is closed: it is on another machine
    /// and there is a session to come back to.
    pub fn outlives_its_tab(&self) -> bool {
        remote_path::is_remote(&self.workspace)
            && self.session_file.is_some()
            && (!self.is_unsent_session() || self.has_prompt_history())
            && matches!(self.connection, Connection::Ready(_))
    }

    /// The tab closes; pi goes on. The view must not be used after this.
    pub fn leave_running(&mut self) {
        self._events_task = Task::ready(());
        let closed = Connection::Exited(String::new());
        if let Connection::Ready(process) = std::mem::replace(&mut self.connection, closed) {
            process.go_on();
        }
    }

    /// An extension waits for an answer here.
    pub fn asks(&self) -> bool {
        self.dialog.is_some()
    }

    fn has_prompt_history(&self) -> bool {
        self.rows.iter().any(|row| match row {
            Row::User { text, .. } => !sessions::typed_text(text).trim().is_empty(),
            _ => false,
        })
    }

    fn history_passthrough(&self, cx: &App) -> bool {
        if self.tree.is_some() || self.model_picker.is_some() || self.dialog.is_some() {
            return false;
        }
        if self.history_index.is_some() {
            return true;
        }
        self.composer.read(cx).text().is_empty() && self.has_prompt_history()
    }

    /// Up and Down go to the slash or `@` menu while it is open; prompt history only
    /// gets them at the first and last row, so a recalled multi-line message
    /// can still be walked line by line.
    fn sync_composer_vertical_passthrough(&mut self, cx: &mut Context<Self>) {
        let menu_open = !self.slash_matches(cx).is_empty() || !self.mention_matches(cx).is_empty();
        let history = !menu_open && self.history_passthrough(cx);
        self.composer.update(cx, |composer, _| {
            composer.set_vertical_passthrough(menu_open);
            composer.set_edge_passthrough(history);
        });
    }

    fn history_up(&mut self, _: &HistoryUp, _: &mut Window, cx: &mut Context<Self>) {
        self.step_prompt_history(-1, cx);
    }

    fn history_down(&mut self, _: &HistoryDown, _: &mut Window, cx: &mut Context<Self>) {
        self.step_prompt_history(1, cx);
    }

    fn step_prompt_history(&mut self, delta: isize, cx: &mut Context<Self>) {
        if !self.slash_matches(cx).is_empty()
            || !self.mention_matches(cx).is_empty()
            || self.tree.is_some()
            || self.model_picker.is_some()
            || self.dialog.is_some()
        {
            cx.propagate();
            return;
        }
        let entries = collect_prompt_history(&self.rows);
        let next = step_history_index(self.history_index, entries.len(), delta);
        if next == self.history_index {
            return;
        }
        self.history_index = next;
        match next {
            Some(index) => {
                let normalized: SharedString = entries[index].replace("\r\n", "\n").into();
                self.history_recalled = Some(normalized.clone());
                // Like pi's terminal: the cursor lands where the next press
                // in the same direction leaves the message.
                self.composer.update(cx, |composer, cx| {
                    composer.set_text(normalized, cx);
                    if delta < 0 {
                        composer.move_cursor_to_start(cx);
                    }
                });
            }
            None => {
                self.history_recalled = None;
                self.composer.update(cx, |composer, cx| composer.clear(cx));
            }
        }
        self.sync_composer_vertical_passthrough(cx);
        cx.notify();
    }

    /// Enter on a menu entry runs app commands whose arguments are optional;
    /// Tab, and every other command, completes the name so arguments can follow.
    fn accept_slash(
        &mut self,
        index: usize,
        run: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(command) = self.slash_commands.get(index).cloned() else {
            return;
        };
        let runs_now = run
            && command.source == slash::Source::App
            && command.arguments.is_none_or(|arguments| arguments.optional);
        if runs_now {
            self.composer.update(cx, |composer, cx| composer.clear(cx));
            self.run_builtin(&command.name, "", window, cx);
        } else {
            // Only the name being typed is replaced: the rest of the message
            // stays, wherever in it the name is.
            let text = format!("/{} ", command.name);
            let typed = self.slash_typed(cx).map(|(range, _)| range);
            self.composer.update(cx, |composer, cx| match typed {
                Some(range) => composer.replace_range(range, &text, cx),
                None => composer.set_text(text, cx),
            });
        }
        cx.notify();
    }

    /// Runs one of the app's commands. `false` when `name` is not one of
    /// them: the text then goes to pi, which knows its own commands.
    fn run_builtin(
        &mut self,
        name: &str,
        arguments: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let previous_len = self.rows.len();
        match name {
            "compact" => self.start_compaction(arguments),
            "tree" | "fork" => self.open_tree(window, cx),
            "clone" => {
                if self.can_fork() {
                    self.forking = Some(Forking::Switching { edit: false });
                    if let Err(error) = self.send(json!({ "type": "clone" })) {
                        self.forking = None;
                        self.push_notice(Tone::Error, error);
                    }
                } else {
                    self.push_notice(Tone::Info, t!("chat-wait-to-clone"));
                }
            }
            "model" => self.toggle_model_picker(&ToggleModelPicker, window, cx),
            "login" => cx.emit(ChatEvent::Login {
                provider: Some(arguments.to_string())
                    .filter(|provider| !provider.trim().is_empty()),
            }),
            "logout" => cx.emit(ChatEvent::Login { provider: None }),
            "new" => cx.emit(ChatEvent::NewSession),
            "name" if arguments.is_empty() => self.push_notice(Tone::Info, t!("chat-name-usage")),
            "name" => self.send_all([json!({ "type": "set_session_name", "name": arguments })]),
            "session" => {
                self.stats_notice = true;
                self.send_all([json!({ "type": "get_session_stats" })]);
            }
            "copy" => self.send_all([json!({ "type": "get_last_assistant_text" })]),
            "export" => self.send_all([json!({ "type": "export_html" })]),
            _ => return false,
        }
        self.sync_list(previous_len, Vec::new());
        true
    }

    /// Public helpers for the title-bar session actions menu.
    pub fn can_compact_now(&self) -> bool {
        self.can_compact()
    }

    pub fn can_clone_now(&self) -> bool {
        self.can_fork()
    }

    pub fn compact_now(&mut self, cx: &mut Context<Self>) {
        if !self.can_compact() {
            return;
        }
        let previous_len = self.rows.len();
        self.start_compaction("");
        self.sync_list(previous_len, Vec::new());
        cx.notify();
    }

    pub fn clone_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.run_builtin("clone", "", window, cx);
        cx.notify();
    }

    pub fn export_html(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.run_builtin("export", "", window, cx);
        cx.notify();
    }

    pub fn copy_last_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.run_builtin("copy", "", window, cx);
        cx.notify();
    }

    pub fn show_session_stats(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.run_builtin("session", "", window, cx);
        cx.notify();
    }

    pub fn prefill_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer.update(cx, |composer, cx| {
            composer.set_text("/name ".to_string(), cx)
        });
        window.focus(&self.composer_focus_handle(cx));
        cx.notify();
    }

    pub fn toggle_shell_mode_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer.update(cx, |composer, cx| {
            let text = composer.text();
            if let Some(rest) = text.strip_prefix('!') {
                composer.set_text(rest.to_string(), cx);
            } else {
                composer.set_text(format!("!{text}"), cx);
            }
        });
        window.focus(&self.composer_focus_handle(cx));
        cx.notify();
    }

    /// The "+" of the message field: files to attach, or only folders.
    fn prompt_attach(&mut self, directories_only: bool, cx: &mut Context<Self>) {
        let prompt = t!("chat-attach-prompt");
        #[cfg(target_os = "macos")]
        let picker = crate::platform::pick_paths(prompt, !directories_only);
        #[cfg(not(target_os = "macos"))]
        let picker = {
            let paths = cx.prompt_for_paths(attach_prompt_options(directories_only, prompt));
            async move {
                match paths.await {
                    Ok(Ok(paths)) => Ok(paths),
                    Ok(Err(error)) => Err(error.to_string()),
                    Err(_) => Ok(None),
                }
            }
        };
        self._attach_task = cx.spawn(async move |this, cx| {
            let picked = picker.await;
            this.update(cx, |this, cx| {
                match picked {
                    Ok(Some(paths)) => {
                        this.composer
                            .update(cx, |composer, cx| composer.attach_paths(&paths, cx));
                        this.focus_composer = true;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        let previous_len = this.rows.len();
                        this.push_notice(Tone::Error, t!("hub-picker-failed", error = error));
                        this.sync_list(previous_len, Vec::new());
                    }
                }
                cx.notify();
            })
            .ok();
        });
    }

    /// ⌘⇧C and the composer button: `/compact` without instructions.
    fn compact(&mut self, _: &Compact, _: &mut Window, cx: &mut Context<Self>) {
        if !self.can_compact() {
            return;
        }
        let previous_len = self.rows.len();
        self.start_compaction("");
        self.sync_list(previous_len, Vec::new());
        cx.notify();
    }

    fn can_compact(&self) -> bool {
        matches!(self.connection, Connection::Ready(_))
            && !self.compacting
            && !self.is_running()
            && !self.loading_history
            && !self.rows.is_empty()
    }

    fn start_compaction(&mut self, instructions: &str) {
        if self.compacting {
            return;
        }
        if self.is_running() || self.loading_history {
            self.push_notice(Tone::Info, t!("chat-wait-to-compact"));
            return;
        }
        let mut command = json!({ "type": "compact" });
        if !instructions.is_empty() {
            command["customInstructions"] = json!(instructions);
        }
        match self.send(command) {
            Ok(_) => {
                self.compacting = true;
                self.rows.push(Row::Summary {
                    kind: SummaryKind::Compaction,
                    state: SummaryState::Running,
                    summary: String::new(),
                    tokens_before: None,
                    tokens_after: None,
                    expanded: false,
                });
            }
            Err(error) => self.push_notice(Tone::Error, error),
        }
    }

    fn running_summary(&self) -> Option<usize> {
        self.rows.iter().rposition(|row| {
            matches!(
                row,
                Row::Summary {
                    state: SummaryState::Running,
                    ..
                }
            )
        })
    }

    /// Completes the running compaction row from a `compaction_end` result
    /// or the `compact` response, whichever comes first.
    fn finish_summary(&mut self, new_state: SummaryState, result: &Value) -> Option<usize> {
        let index = self.running_summary()?;
        if let Some(Row::Summary {
            state,
            summary,
            tokens_before,
            tokens_after,
            ..
        }) = self.rows.get_mut(index)
        {
            *state = new_state;
            *summary = result["summary"].as_str().unwrap_or_default().to_string();
            *tokens_before = result["tokensBefore"].as_u64();
            *tokens_after = result["estimatedTokensAfter"].as_u64();
        }
        self.list_state.splice(index..index + 1, 1);
        Some(index)
    }

    fn toggle_summary(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(Row::Summary { expanded, .. }) = self.rows.get_mut(row) {
            *expanded = !*expanded;
            self.list_state.splice(row..row + 1, 1);
            cx.notify();
        }
    }

    /// Reloads the transcript after pi moved to another point or session.
    fn reload_transcript(&mut self, cx: &mut Context<Self>) {
        self.log_viewer = None;
        self.running_bash = None;
        self.rows.clear();
        self.checkpoints.clear();
        self.pending_restore = None;
        self.tool_rows.clear();
        self.active_assistant = None;
        self.markdown_cache.clear();
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        self.loading_history = true;
        self.needs_list_reset = true;
        self.forked = true;
        self.send_all([
            json!({ "type": "get_state" }),
            json!({ "type": "get_messages" }),
        ]);
    }

    /// Opens or closes the session tree (also from the title bar).
    pub fn toggle_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tree.is_some() {
            self.close_tree(window, cx);
        } else {
            self.open_tree(window, cx);
        }
    }

    fn toggle_tree_action(&mut self, _: &ToggleTree, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_tree(window, cx);
    }

    fn open_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.connection, Connection::Ready(_)) || self.tree.is_some() {
            return;
        }
        let focus = cx.focus_handle();
        window.focus(&focus);
        self.tree = Some(TreeView {
            lines: None,
            selected: 0,
            scroll: ScrollHandle::new(),
            scroll_to_selected: false,
            focus,
            preview_scroll: ScrollHandle::new(),
            preview_height: cx
                .try_global::<TreePreviewHeight>()
                .and_then(|height| height.0),
            preview_drag: None,
        });
        self.send_all([json!({ "type": "get_entries" })]);
        cx.notify();
    }

    /// The preview's top edge was pressed: remember where, and how much room
    /// the list and the preview have between them.
    fn start_tree_preview_drag(&mut self, y: gpui::Pixels, cx: &mut Context<Self>) {
        let Some(view) = &mut self.tree else {
            return;
        };
        let preview = f32::from(view.preview_scroll.bounds().size.height);
        let list = f32::from(view.scroll.bounds().size.height);
        view.preview_drag = Some((f32::from(y), preview, list + preview));
        cx.notify();
    }

    /// Follows the pointer while the button is down. The hub saves the
    /// height when the drag ends.
    fn drag_tree_preview(&mut self, y: gpui::Pixels, pressed: bool, cx: &mut Context<Self>) {
        let Some(view) = &mut self.tree else {
            return;
        };
        let Some((start_y, start_height, shared)) = view.preview_drag else {
            return;
        };
        if !pressed {
            view.preview_drag = None;
            cx.set_global(TreePreviewHeight(view.preview_height));
            cx.notify();
            return;
        }
        let largest = (shared - TREE_LIST_MIN).max(TREE_PREVIEW_MIN);
        let height = start_height + start_y - f32::from(y);
        view.preview_height = Some(height.clamp(TREE_PREVIEW_MIN, largest));
        cx.notify();
    }

    fn close_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(view) = self.tree.take() {
            // A drag whose release happened outside the chat never ended.
            if view.preview_drag.is_some() {
                cx.set_global(TreePreviewHeight(view.preview_height));
            }
            window.focus(&self.composer.read(cx).focus_handle(cx));
            cx.notify();
        }
    }

    fn tree_close(&mut self, _: &TreeClose, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tree(window, cx);
    }

    fn select_tree_line(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(view) = &mut self.tree
            && let Some(lines) = &view.lines
            && index < lines.len()
        {
            view.selected = index;
            view.scroll_to_selected = true;
            cx.notify();
        }
    }

    fn tree_target(
        &self,
        step: impl Fn(&[tree::TreeLine], usize) -> Option<usize>,
    ) -> Option<usize> {
        let view = self.tree.as_ref()?;
        step(view.lines.as_deref()?, view.selected)
    }

    fn tree_up(&mut self, _: &TreeUp, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(|_, selected| selected.checked_sub(1)) {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_down(&mut self, _: &TreeDown, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(|_, selected| Some(selected + 1)) {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_first(&mut self, _: &TreeFirst, _: &mut Window, cx: &mut Context<Self>) {
        self.select_tree_line(0, cx);
    }

    fn tree_last(&mut self, _: &TreeLast, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(|lines, _| lines.len().checked_sub(1)) {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_previous_branch(
        &mut self,
        _: &TreePreviousBranch,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) =
            self.tree_target(|lines, selected| Some(tree::branch_start(lines, selected)))
        {
            self.select_tree_line(index, cx);
        }
    }

    fn tree_next_branch(&mut self, _: &TreeNextBranch, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.tree_target(tree::next_branch) {
            self.select_tree_line(index, cx);
        }
    }

    fn selected_tree_line(&self) -> Option<tree::TreeLine> {
        let view = self.tree.as_ref()?;
        view.lines.as_ref()?.get(view.selected).cloned()
    }

    fn tree_go(&mut self, _: &TreeGo, window: &mut Window, cx: &mut Context<Self>) {
        self.navigate_to_selected(false, window, cx);
    }

    fn tree_go_with_summary(
        &mut self,
        _: &TreeGoWithSummary,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.navigate_to_selected(true, window, cx);
    }

    /// Moves the session to the selected entry, as pi's `/tree` does: on a
    /// user message the session continues from before it and the message
    /// returns to the composer; on anything else it continues after it.
    fn navigate_to_selected(
        &mut self,
        summarize: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(line) = self.selected_tree_line() else {
            return;
        };
        let previous_len = self.rows.len();
        self.navigate_to(&line, summarize);
        self.sync_list(previous_len, Vec::new());
        self.close_tree(window, cx);
    }

    /// Sends the move to `line`; the caller syncs the list for the notices.
    fn navigate_to(&mut self, line: &tree::TreeLine, summarize: bool) {
        // Already there. A user message still moves: to before it.
        if line.current && line.kind != tree::NodeKind::User {
            return;
        }
        if !self.can_fork() {
            self.push_notice(Tone::Info, t!("chat-wait-to-move"));
        } else if pi::bridge_extension().is_none() {
            self.push_notice(Tone::Error, t!("chat-move-needs-extension"));
        } else {
            let mut message = format!("/{} {}", pi::NAVIGATE_COMMAND, line.id);
            if summarize {
                message.push_str(" summarize");
            }
            match self.send(json!({ "type": "prompt", "message": message })) {
                Ok(id) => {
                    let text = (line.kind == tree::NodeKind::User).then(|| line.text.clone());
                    self.navigating = Some((id, text));
                }
                Err(error) => self.push_notice(Tone::Error, error),
            }
        }
    }

    /// What the "go back here" button of `row` moves to: your messages and
    /// pi's answers with text, the entries the tree shows. The last answer
    /// is where the session already is.
    fn jump_kind(&self, row: usize) -> Option<tree::NodeKind> {
        match self.rows.get(row)? {
            Row::User { .. } => Some(tree::NodeKind::User),
            Row::Assistant { text, .. } if !text.trim().is_empty() => self.rows[row + 1..]
                .iter()
                .any(|later| {
                    matches!(
                        later,
                        Row::User { .. } | Row::Assistant { .. } | Row::Tool { .. }
                    )
                })
                .then_some(tree::NodeKind::Assistant),
            _ => None,
        }
    }

    /// Moves the session to the message in `row`, as picking it in the tree
    /// does: a user message returns to the composer and the session
    /// continues from before it; after an answer it continues from there.
    /// The branch that is left stays in the tree.
    fn jump_to_row(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(kind) = self.jump_kind(row) else {
            return;
        };
        if !self.can_fork() {
            return;
        }
        let same_kind = |row: &Row| match (kind, row) {
            (tree::NodeKind::User, Row::User { .. }) => true,
            (tree::NodeKind::Assistant, Row::Assistant { text, .. }) => !text.trim().is_empty(),
            _ => false,
        };
        let text = match &self.rows[row] {
            Row::User { text, .. } => text.to_string(),
            Row::Assistant { text, .. } => text.clone(),
            _ => return,
        };
        self.jumping = Some(Jumping {
            kind,
            from_end: self.rows[row + 1..]
                .iter()
                .filter(|row| same_kind(row))
                .count(),
            text,
        });
        if let Err(error) = self.send(json!({ "type": "get_entries" })) {
            self.jumping = None;
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
        }
        cx.notify();
    }

    /// Forks a new session from the selected user message.
    fn tree_fork(&mut self, _: &TreeFork, window: &mut Window, cx: &mut Context<Self>) {
        let Some(line) = self.selected_tree_line() else {
            return;
        };
        if line.kind != tree::NodeKind::User || !self.can_fork() {
            return;
        }
        self.forking = Some(Forking::Switching { edit: true });
        if let Err(error) = self.send(json!({ "type": "fork", "entryId": line.id })) {
            self.forking = None;
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
        }
        self.close_tree(window, cx);
    }

    /// Forks are possible only while pi is idle and the transcript is final.
    fn can_fork(&self) -> bool {
        matches!(self.connection, Connection::Ready(_))
            && !self.is_running()
            && !self.loading_history
            && self.forking.is_none()
            && self.jumping.is_none()
            && !self.compacting
            && self.navigating.is_none()
    }

    /// Starts a fork at `row`: from a user message, the new session ends just
    /// before it and the message returns to the composer, like pi's `/fork`.
    /// From any other item, the new session keeps everything up to the end of
    /// that item's turn.
    fn fork_from_row(&mut self, row: usize, cx: &mut Context<Self>) {
        if !self.can_fork() {
            return;
        }
        let user_rows: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| matches!(row, Row::User { .. }))
            .map(|(index, _)| index)
            .collect();
        let (target, edit) = if matches!(self.rows.get(row), Some(Row::User { .. })) {
            (Some(row), true)
        } else {
            (user_rows.iter().copied().find(|index| *index > row), false)
        };
        let command = match target {
            Some(target) => {
                let Some(Row::User { text, .. }) = self.rows.get(target) else {
                    return;
                };
                let position = user_rows.iter().position(|index| *index == target);
                self.forking = Some(Forking::Resolving {
                    from_end: user_rows.len() - 1 - position.unwrap_or_default(),
                    text: text.to_string(),
                    edit,
                });
                json!({ "type": "get_fork_messages" })
            }
            // The last turn: the fork is a copy of the whole branch.
            None => {
                self.forking = Some(Forking::Switching { edit: false });
                json!({ "type": "clone" })
            }
        };
        if let Err(error) = self.send(command) {
            self.forking = None;
            let previous_len = self.rows.len();
            self.push_notice(Tone::Error, error);
            self.sync_list(previous_len, Vec::new());
        }
        cx.notify();
    }

    /// Maps the chosen user row to pi's entry id and sends `fork`. Rows are
    /// matched from the end (history before a compaction is not in the
    /// transcript) and checked by text.
    fn continue_fork(&mut self, data: &Value) {
        let Some(Forking::Resolving {
            from_end,
            text,
            edit,
        }) = self.forking.take()
        else {
            return;
        };
        let messages: Vec<(&str, &str)> = data["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|message| {
                Some((
                    message["entryId"].as_str()?,
                    message["text"].as_str().unwrap_or_default(),
                ))
            })
            .collect();
        let same = |candidate: &str| candidate.trim() == text.trim();
        let expected = messages
            .len()
            .checked_sub(from_end + 1)
            .and_then(|index| messages.get(index))
            .filter(|(_, candidate)| same(candidate));
        let entry = expected
            .or_else(|| messages.iter().rev().find(|(_, candidate)| same(candidate)))
            .map(|(entry, _)| entry.to_string());
        let Some(entry) = entry else {
            self.push_notice(Tone::Error, t!("chat-fork-not-a-point"));
            return;
        };
        self.forking = Some(Forking::Switching { edit });
        if let Err(error) = self.send(json!({ "type": "fork", "entryId": entry })) {
            self.forking = None;
            self.push_notice(Tone::Error, error);
        }
    }

    /// pi now runs the new session: reload its transcript and state.
    fn finish_fork(&mut self, data: &Value, cx: &mut Context<Self>) {
        let Some(Forking::Switching { edit }) = self.forking.take() else {
            return;
        };
        if data["cancelled"].as_bool() == Some(true) {
            self.push_notice(Tone::Warning, t!("chat-fork-cancelled"));
            return;
        }
        // What was typed before stays with the session it was typed in.
        self.draft_owner = drafts::Owner::new_session(&self.workspace, &self.handle, cx);
        let text = sessions::typed_text(data["text"].as_str().unwrap_or_default());
        self.composer.update(cx, |composer, cx| {
            if edit && !text.is_empty() {
                composer.set_text(text, cx);
            } else {
                composer.clear(cx);
            }
        });
        self.reload_transcript(cx);
    }

    fn toggle_thought(&mut self, row: usize, thought: usize, cx: &mut Context<Self>) {
        let default = details_expanded(cx);
        if let Some(Row::Assistant {
            thought_overrides, ..
        }) = self.rows.get_mut(row)
        {
            let open = thought_overrides.get(&thought).copied().unwrap_or(default);
            thought_overrides.insert(thought, !open);
            self.list_state.splice(row..row + 1, 1);
            cx.notify();
        }
    }

    /// `open` is what the row shows now: a running command opens by itself.
    fn toggle_tool(&mut self, row: usize, open: bool, cx: &mut Context<Self>) {
        if let Some(Row::Tool { expanded, .. }) = self.rows.get_mut(row) {
            *expanded = Some(!open);
            self.list_state.splice(row..row + 1, 1);
            cx.notify();
        }
    }

    /// The whole command, or the arguments, above the output.
    fn render_tool_call(
        &self,
        row: usize,
        call: &ToolCall,
        colors: &crate::ui::ThemeColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let spans =
            crate::highlight::highlight(&call.preview, call.language.as_deref(), &colors.syntax)
                .map(|highlights| highlight_spans(&highlights))
                .unwrap_or_default();
        div()
            .px(px(8.))
            .py(px(6.))
            .border_t_1()
            .border_color(colors.border_variant)
            .child(
                SelectableText::new(
                    SharedString::from(format!("{row}:call")),
                    call.preview.clone(),
                    &self.selection,
                )
                .spans(spans)
                .size(LabelSize::XSmall)
                .monospace(),
            )
            .when(call.is_cut(), |this| {
                this.child(h_flex().pt(px(4.)).ml(px(-8.)).child(
                    Button::new(("tool-call-full", row), t!("chat-show-in-full")).on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.open_log(row, log_viewer::LogPart::Call, window, cx)
                        }),
                    ),
                ))
            })
            .into_any_element()
    }

    fn copy_selection(&mut self, _: &CopySelection, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.selection.read(cx).selected_text() {
            crate::platform::write_clipboard(cx, text);
        }
    }

    pub fn toggle_model_picker(
        &mut self,
        _: &ToggleModelPicker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model_picker.is_some() {
            self.close_model_picker(window, cx);
            return;
        }
        if self
            .picker_closed_at
            .is_some_and(|closed| closed.elapsed() < PICKER_REOPEN_GUARD)
            || !matches!(self.connection, Connection::Ready(_))
        {
            return;
        }
        let filter = cx.new(|cx| TextInput::single_line(t!("chat-search-models"), cx));
        let filter_subscription = cx.observe(&filter, |this, _, cx| {
            if let Some(picker) = &mut this.model_picker {
                picker.highlighted = 0;
                picker.scroll_to_highlight = true;
            }
            cx.notify();
        });
        window.focus(&filter.read(cx).focus_handle(cx));
        self.model_picker = Some(ModelPicker {
            filter,
            highlighted: self.current_model_index(cx).unwrap_or(0),
            scroll: ScrollHandle::new(),
            scroll_to_highlight: true,
            _filter_subscription: filter_subscription,
        });
        let mut commands = vec![json!({ "type": "get_available_thinking_levels" })];
        if self.available_models.is_none() {
            commands.push(json!({ "type": "get_available_models" }));
        }
        self.send_all(commands);
        cx.notify();
    }

    fn dismiss_model_picker(
        &mut self,
        _: &DismissModelPicker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_model_picker(window, cx);
    }

    fn close_model_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_picker.take().is_some() {
            self.picker_closed_at = Some(Instant::now());
            window.focus(&self.composer_focus_handle(cx));
            cx.notify();
        }
    }

    fn filtered_models(&self, cx: &App) -> Vec<ModelInfo> {
        let query = self
            .model_picker
            .as_ref()
            .map(|picker| picker.filter.read(cx).text())
            .unwrap_or_default();
        self.available_models
            .iter()
            .flatten()
            .filter(|model| model.matches(&query))
            .cloned()
            .collect()
    }

    fn current_model_index(&self, cx: &App) -> Option<usize> {
        let current = self.model.as_ref()?;
        self.filtered_models(cx)
            .iter()
            .position(|model| model.provider == current.provider && model.id == current.id)
    }

    fn move_model_highlight(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.filtered_models(cx).len();
        if let Some(picker) = &mut self.model_picker
            && count > 0
        {
            let next = (picker.highlighted as isize + delta).rem_euclid(count as isize);
            picker.highlighted = next as usize;
            picker.scroll_to_highlight = true;
            cx.notify();
        }
    }

    fn confirm_model(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picker) = &self.model_picker else {
            return;
        };
        let highlighted = picker.highlighted;
        if let Some(model) = self.filtered_models(cx).get(highlighted).cloned() {
            self.select_model(model, window, cx);
        }
    }

    fn select_model(&mut self, model: ModelInfo, window: &mut Window, cx: &mut Context<Self>) {
        self.close_model_picker(window, cx);
        if self.model.as_ref() == Some(&model) {
            return;
        }
        self.switching_model = true;
        self.send_all([json!({
            "type": "set_model",
            "provider": model.provider,
            "modelId": model.id,
        })]);
        cx.notify();
    }

    fn select_thinking_level(&mut self, level: SharedString, cx: &mut Context<Self>) {
        self.thinking_level = Some(level.to_string());
        self.send_all([json!({ "type": "set_thinking_level", "level": level })]);
        cx.notify();
    }

    fn apply_message_update(&mut self, event: &Value, changed: &mut Vec<usize>) {
        let Some(index) = self.active_assistant else {
            return;
        };
        // "start" only opens the stream; anything after it is output.
        if let Some((_, first_output @ None)) = &mut self.answer_clock
            && event["type"] != "start"
        {
            *first_output = Some(Instant::now());
        }
        let Some(Row::Assistant { text, thinking, .. }) = self.rows.get_mut(index) else {
            return;
        };
        let delta = event["delta"].as_str().unwrap_or_default();
        match event["type"].as_str() {
            Some("text_delta") => text.push_str(delta),
            Some("thinking_start") => thinking.push(String::new()),
            Some("thinking_delta") => match thinking.last_mut() {
                Some(block) => block.push_str(delta),
                None => thinking.push(delta.to_string()),
            },
            _ => return,
        }
        changed.push(index);
    }

    /// `message_end` carries the authoritative message; it replaces whatever
    /// was reconstructed from deltas.
    fn apply_assistant_end(&mut self, message: &Value, changed: &mut Vec<usize>) {
        let Some(index) = self.active_assistant.take() else {
            return;
        };
        let clock = self.answer_clock.take();
        let Some(Row::Assistant {
            text,
            thinking,
            streaming,
            error,
            speed,
            ..
        }) = self.rows.get_mut(index)
        else {
            return;
        };
        let (final_text, final_thinking) = assistant_blocks(message);
        if let Some((started, first_output)) = clock {
            let usage = &message["usage"];
            *speed = Speed::measure(
                usage["output"].as_u64().unwrap_or_default(),
                usage["reasoning"].as_u64().unwrap_or_default() > 0 && final_thinking.is_empty(),
                started,
                first_output,
                Instant::now(),
            );
            if speed.is_some() {
                self.last_speed = *speed;
            }
        }
        if !final_text.is_empty() || message["content"].is_array() {
            *text = final_text;
        }
        if !final_thinking.is_empty() {
            *thinking = final_thinking;
        }
        *streaming = false;
        *error = stop_error(message);
        changed.push(index);
    }

    fn finish_streaming(&mut self, changed: &mut Vec<usize>) {
        self.answer_clock = None;
        if let Some(index) = self.active_assistant.take()
            && let Some(Row::Assistant { streaming, .. }) = self.rows.get_mut(index)
        {
            *streaming = false;
            changed.push(index);
        }
    }

    fn apply_extension_request(
        &mut self,
        record: &Value,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.open_dialog(record, changed, cx) {
            return;
        }
        let method = record["method"].as_str().unwrap_or_default();
        match method {
            "notify" => {
                let tone = match record["notifyType"].as_str() {
                    Some("error") => Tone::Error,
                    Some("warning") => Tone::Warning,
                    _ => Tone::Info,
                };
                let text = record["message"].as_str().unwrap_or_default().to_string();
                self.push_notice(tone, text);
            }
            "set_editor_text" => {
                if let Some(text) = record["text"].as_str() {
                    let text = text.to_string();
                    self.composer
                        .update(cx, |composer, cx| composer.set_text(text, cx));
                }
            }
            "setStatus" if record["statusKey"] == usage::STATUS_KEY => {
                if let Some(extra) = record["statusText"].as_str().and_then(usage::Extra::parse) {
                    self.usage_extra = Some(extra);
                }
            }
            "setStatus" if record["statusKey"] == usage::LIMITS_KEY => {
                self.reported_limits = record["statusText"]
                    .as_str()
                    .and_then(usage::Reported::parse);
            }
            "setStatus" => {
                let key = record["statusKey"].as_str().unwrap_or_default();
                if key.starts_with(usage::SECTION_KEY) {
                    let text = record["statusText"].as_str();
                    match text.and_then(usage::Section::parse) {
                        Some(section) => self.usage_sections.insert(key.to_string(), section),
                        None => self.usage_sections.remove(key),
                    };
                }
            }
            // Other statuses, setWidget, setTitle: no UI for them yet.
            _ => {}
        }
    }

    fn on_process_exited(
        &mut self,
        status: Option<Ending>,
        stderr_tail: String,
        changed: &mut Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        self.running = false;
        self.run_started_at = None;
        self.pending_prompt = false;
        if let Some(RunningBash { row: index, .. }) = self.running_bash.take()
            && let Some(Row::Tool { status, .. }) = self.rows.get_mut(index)
        {
            *status = ToolStatus::Failed;
            changed.push(index);
        }
        self.finish_streaming(changed);
        changed.extend(interrupt_tools(&mut self.rows));
        self.close_dialog(dialog::DialogState::Closed, changed, cx);
        self.queued_dialog_answer = None;
        self.fail_plugin_calls(cx);
        let stderr_tail = stderr_tail.trim();
        let text = match status {
            // Another machine: nobody saw how pi ended, the reason says it all.
            None if remote_path::is_remote(&self.workspace) && !stderr_tail.is_empty() => {
                stderr_tail.to_string()
            }
            status => {
                let status = status.map_or_else(|| t!("chat-unknown-status"), |status| status.text);
                let mut text = t!("chat-pi-exited", status = status);
                if !stderr_tail.is_empty() {
                    text.push('\n');
                    text.push_str(stderr_tail);
                }
                text
            }
        };
        self.offline = None;
        self.connection = Connection::Exited(text.clone());
        self.push_notice(Tone::Error, text);
    }

    /// The connection is back and pi has ended meanwhile, mostly because it
    /// had nothing to do for long. The session is on the machine: go on with
    /// a new pi instead of asking the person to.
    fn come_back(&mut self, changed: &mut Vec<usize>, cx: &mut Context<Self>) {
        if self.pending_prompt {
            // A message that never arrived must not vanish with the restart.
            self.on_process_exited(None, t!("machine-pi-gone"), changed, cx);
            return;
        }
        // Not from here: the restart ends the task this runs in.
        cx.spawn(async move |this, cx| {
            this.update(cx, |this, cx| {
                this.restart(this.installation.clone(), cx);
                this.continues_after_gap = true;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn push_notice(&mut self, tone: Tone, text: String) {
        if tone != Tone::Info {
            eprintln!("pi-gpui: {text}");
        }
        if !text.trim().is_empty() {
            self.rows.push(Row::Notice { tone, text });
        }
    }

    /// What pi is doing right now, shown above the composer.
    fn activity(&self) -> Option<String> {
        if self.offline.is_some() {
            let host = remote_path::host(&self.workspace).unwrap_or_default();
            return Some(t!("remote-chat-offline", host = host));
        }
        if self.preparing {
            return Some(t!("remote-chat-sending"));
        }
        if self.forking.is_some() {
            return Some(t!("chat-status-forking"));
        }
        if self.navigating.is_some() || self.jumping.is_some() {
            return Some(t!("chat-status-moving"));
        }
        if self.compacting {
            return Some(t!("chat-status-compacting"));
        }
        if self.loading_history {
            return Some(t!("chat-status-loading"));
        }
        if !self.running {
            if self.running_bash.is_some() {
                return Some(t!("chat-status-running", tool = "bash"));
            }
            return self.pending_prompt.then(|| t!("chat-status-sending"));
        }
        if self.dialog.is_some() {
            return Some(t!("chat-status-waiting"));
        }
        let running_tool = self.rows.iter().rev().take(64).find_map(|row| match row {
            Row::Tool {
                name,
                status: ToolStatus::Running,
                ..
            } => Some(name.clone()),
            _ => None,
        });
        if let Some(name) = running_tool {
            return Some(t!("chat-status-running", tool = name));
        }
        let streaming = self.active_assistant.and_then(|index| self.rows.get(index));
        Some(match streaming {
            Some(Row::Assistant { text, .. }) if !text.is_empty() => t!("chat-status-writing"),
            Some(Row::Assistant { thinking, .. })
                if thinking.iter().any(|block| !block.is_empty()) =>
            {
                t!("chat-status-thinking")
            }
            _ => t!("chat-status-working"),
        })
    }

    pub fn model_label(&self) -> String {
        match (&self.model, &self.thinking_level) {
            (Some(model), Some(level)) => format!("{} · {level}", model.name),
            (Some(model), None) => model.name.to_string(),
            _ => t!("chat-model"),
        }
    }

    /// Coarse state for the window title bar.
    pub fn status(&self) -> ChatStatus {
        match &self.connection {
            Connection::Failed(_) | Connection::Exited(_) => ChatStatus::Stopped,
            Connection::Ready(_) if self.is_running() || self.loading_history => ChatStatus::Busy,
            Connection::Ready(_) => ChatStatus::Ready,
        }
    }

    fn render_connection_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let message = match &self.connection {
            Connection::Failed(message) | Connection::Exited(message) => message.clone(),
            Connection::Ready(_) => return None,
        };
        let colors = cx.theme().colors.clone();
        Some(
            h_flex()
                .items_start()
                .gap(px(8.))
                .mx(px(16.))
                .mt(px(12.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.error.opacity(0.4))
                .bg(colors.error_background)
                .child(
                    div()
                        .pt(px(2.))
                        .child(Icon::new(IconName::Warning).color(Color::Error)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .gap(px(8.))
                        .child(Label::new(message).size(LabelSize::Small))
                        .child(
                            h_flex().child(
                                Button::new("restart-pi", t!("chat-restart-pi"))
                                    .icon(IconName::Refresh)
                                    .style(ButtonStyle::Filled)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if remote_path::is_remote(&this.workspace) {
                                            // The session went on without this
                                            // window before pi ended.
                                            let installation = this.installation.clone();
                                            this.restart(installation, cx);
                                        } else {
                                            this.start_process(cx);
                                        }
                                    })),
                            ),
                        ),
                )
                .into_any_element(),
        )
    }

    fn render_row(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(find) = &mut self.find {
            find.drawn.push(index);
        }
        let Some(row) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let colors = cx.theme().colors.clone();
        let answer = match row {
            Row::Assistant { text, .. } if !text.is_empty() => {
                Some(cached_answer(&mut self.markdown_cache, index, text).clone())
            }
            _ => None,
        };

        let default_open = details_expanded(cx);
        let key = |part: &str| SharedString::from(format!("{index}:{part}"));

        let content = match row {
            Row::User {
                text,
                steering,
                images,
                ..
            } => v_flex()
                .gap(px(4.))
                .when(*steering, |this| {
                    this.child(
                        h_flex()
                            .gap(px(4.))
                            .child(
                                Icon::new(IconName::ArrowUp)
                                    .size(IconSize::XSmall)
                                    .color(Color::Accent),
                            )
                            .child(
                                Label::new(t!("chat-steering-message"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Accent),
                            ),
                    )
                })
                .child(
                    div()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.panel_background)
                        .map(|this| {
                            // The skills the message loads are shown by name;
                            // their instructions are for pi, not for reading.
                            let (skills, body) = sessions::split_skill_blocks(text);
                            this.when(!skills.is_empty(), |this| {
                                this.child(
                                    h_flex()
                                        .flex_wrap()
                                        .gap(px(4.))
                                        .when(!body.is_empty(), |this| this.mb(px(6.)))
                                        .children(skills.iter().map(|skill| {
                                            h_flex()
                                                .h(ui_px(20., cx))
                                                .px(px(6.))
                                                .gap(px(4.))
                                                .rounded(px(4.))
                                                .border_1()
                                                .border_color(colors.border_variant)
                                                .bg(colors.element_background)
                                                .child(
                                                    Icon::new(IconName::Sparkle)
                                                        .size(IconSize::XSmall)
                                                        .color(Color::Muted),
                                                )
                                                .child(
                                                    Label::new(skill.to_string())
                                                        .size(LabelSize::XSmall)
                                                        .color(Color::Muted),
                                                )
                                        })),
                                )
                            })
                            .when(!body.is_empty(), |this| {
                                let display = attachments::display_text(body);
                                let mention_color = crate::settings::Settings::get(cx)
                                    .mention_color
                                    .resolve(cx.theme());
                                let spans = mention::find_mentions(&display)
                                    .into_iter()
                                    .map(|range| {
                                        let token = display[range.clone()].to_string();
                                        (
                                            range,
                                            crate::selectable::SpanStyle {
                                                color: Some(mention_color),
                                                background: Some(mention_color.opacity(0.12)),
                                                mention: Some(token.into()),
                                                ..Default::default()
                                            },
                                        )
                                    })
                                    .collect();
                                this.child(
                                    SelectableText::new(key("user"), display, &self.selection)
                                        .spans(spans),
                                )
                            })
                        }),
                )
                .when(!images.is_empty(), |this| {
                    this.child(thumbnails(index, images, &colors))
                })
                .into_any_element(),
            Row::Assistant {
                text,
                thinking,
                streaming,
                error,
                thought_overrides,
                ..
            } => {
                let thoughts = split_thoughts(thinking);
                if text.is_empty() && thoughts.is_empty() && error.is_none() {
                    // Nothing to show yet; the activity line says what pi is doing.
                    return div().into_any_element();
                }
                let thinking_live = *streaming && text.is_empty();
                v_flex()
                    .gap(px(8.))
                    .when(!thoughts.is_empty(), |this| {
                        this.child(self.render_thoughts(
                            index,
                            &thoughts,
                            thought_overrides,
                            default_open,
                            thinking_live,
                            cx,
                        ))
                    })
                    .when_some(answer, |this, blocks| {
                        this.child(markdown::render(
                            &format!("{index}:md"),
                            blocks,
                            &self.selection,
                            window,
                            cx,
                        ))
                    })
                    .when_some(error.clone(), |this, error| {
                        this.child(
                            h_flex()
                                .items_start()
                                .gap(px(6.))
                                .px(px(10.))
                                .py(px(6.))
                                .rounded(px(6.))
                                .bg(colors.error_background)
                                .child(
                                    div().pt(px(2.)).child(
                                        Icon::new(IconName::Warning)
                                            .size(IconSize::XSmall)
                                            .color(Color::Error),
                                    ),
                                )
                                .child(
                                    SelectableText::new(key("error"), error, &self.selection)
                                        .size(LabelSize::Small),
                                ),
                        )
                    })
                    .into_any_element()
            }
            Row::Tool {
                name,
                detail,
                call,
                file,
                status,
                output,
                images,
                expanded,
                view,
                log,
                links,
            } => {
                let session_links = self.render_session_links(index, links, cx);
                let plugin_view = view
                    .as_ref()
                    .map(|call_id| self.render_plugin_view(call_id, name, cx));
                let plugin_prompt = self.render_plugin_prompt(index, window, cx);
                // The diff of a finished edit says the same, only better.
                let has_call =
                    !call.text.is_empty() && (name != "edit" || *status != ToolStatus::Done);
                let has_output = !output.is_empty() || !images.is_empty();
                let has_details = has_call || has_output;
                let running = *status == ToolStatus::Running;
                // Output streams in open, unless the user closed this row.
                let open = expanded.unwrap_or(default_open || (running && !output.is_empty()))
                    && has_details;
                let timing = match (running, log.started, log.duration_ms) {
                    (true, Some(started), _) => Some(format!("{} s", started.elapsed().as_secs())),
                    (false, _, Some(ms)) => Some(format_duration(ms)),
                    _ => None,
                };
                let log_button = (!log.text.is_empty() || log.file.is_some()).then(|| {
                    IconButton::new(("tool-log", index), IconName::Terminal)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(if running {
                            t!("chat-live-log")
                        } else {
                            t!("chat-full-log")
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_log(index, log_viewer::LogPart::Output, window, cx)
                        }))
                });
                let status_icon = match status {
                    ToolStatus::Running => Spinner::new()
                        .size(IconSize::XSmall)
                        .color(Color::Accent)
                        .into_any_element(),
                    ToolStatus::Done => Icon::new(IconName::Check)
                        .size(IconSize::XSmall)
                        .color(Color::Success)
                        .into_any_element(),
                    ToolStatus::Failed => Icon::new(IconName::Close)
                        .size(IconSize::XSmall)
                        .color(Color::Error)
                        .into_any_element(),
                };
                v_flex()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .overflow_hidden()
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .h(ui_px(28., cx))
                            .pl(px(8.))
                            .pr(px(4.))
                            .bg(colors.panel_background)
                            .child(status_icon)
                            .child(
                                Icon::new(tool_icon(name))
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted),
                            )
                            .child(
                                Label::new(name.clone())
                                    .size(LabelSize::Small)
                                    .weight(FontWeight::MEDIUM),
                            )
                            .child({
                                let label = Label::new(attachments::display_text(detail))
                                    .size(LabelSize::Small)
                                    .color(Color::Muted)
                                    .monospace()
                                    .truncate();
                                let header = h_flex().flex_1().min_w(px(0.)).h_full();
                                match file.clone() {
                                    // Only the path is clickable, not the
                                    // room right of it.
                                    Some(file) => header
                                        .child(
                                            div()
                                                .id(("tool-path", index))
                                                .min_w(px(0.))
                                                // The hover background reaches past
                                                // the text without moving it.
                                                .mx(px(-3.))
                                                .px(px(3.))
                                                .rounded(px(3.))
                                                .cursor_pointer()
                                                .hover(|style| style.bg(colors.ghost_element_hover))
                                                .tooltip(Tooltip::text(t!("chat-open-file")))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_file_target(file.clone(), cx)
                                                }))
                                                .child(label),
                                        )
                                        .into_any_element(),
                                    // A click on a command shows all of it.
                                    None if has_details => header
                                        .id(("tool-header", index))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toggle_tool(index, open, cx)
                                        }))
                                        .child(label)
                                        .into_any_element(),
                                    None => header.child(label).into_any_element(),
                                }
                            })
                            .when_some(timing, |this, timing| {
                                this.child(
                                    Label::new(timing)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder),
                                )
                            })
                            .children(log_button)
                            .when(has_details, |this| {
                                this.child(disclosure_button(
                                    ("tool-disclosure", index),
                                    open,
                                    if has_call {
                                        Disclosed::Details
                                    } else {
                                        Disclosed::Output
                                    },
                                    cx.listener(move |this, _, _, cx| {
                                        this.toggle_tool(index, open, cx)
                                    }),
                                ))
                            }),
                    )
                    .when(open && has_call, |this| {
                        this.child(self.render_tool_call(index, call, &colors, cx))
                    })
                    .when(open && has_output, |this| {
                        let spans = tool_output_spans(name, detail, output, &colors);
                        let base_color = if spans.is_empty() {
                            Color::Muted
                        } else {
                            Color::Default
                        };
                        this.child(
                            div()
                                .px(px(8.))
                                .py(px(6.))
                                .border_t_1()
                                .border_color(colors.border_variant)
                                .child(
                                    SelectableText::new(
                                        key("output"),
                                        SharedString::from(output.clone()),
                                        &self.selection,
                                    )
                                    .spans(spans)
                                    .size(LabelSize::XSmall)
                                    .color(base_color)
                                    .monospace(),
                                )
                                .when(!images.is_empty(), |this| {
                                    this.child(
                                        div().pt(px(6.)).child(thumbnails(index, images, &colors)),
                                    )
                                }),
                        )
                    })
                    .children(session_links)
                    .children(plugin_prompt)
                    .children(plugin_view)
                    .into_any_element()
            }
            Row::Summary {
                kind,
                state,
                summary,
                tokens_before,
                tokens_after,
                expanded,
            } => {
                let headline = match (kind, state) {
                    (SummaryKind::Branch, _) => t!("chat-summary-branch"),
                    (_, SummaryState::Running) => t!("chat-status-compacting"),
                    (_, SummaryState::Done) => t!("chat-summary-compacted"),
                    (_, SummaryState::Aborted) => t!("chat-summary-stopped"),
                    (_, SummaryState::Failed(error)) => {
                        let reason = error.strip_prefix("Compaction failed: ").unwrap_or(error);
                        t!("chat-summary-failed", reason = reason)
                    }
                };
                let detail = match (tokens_before, tokens_after) {
                    (Some(before), Some(after)) => {
                        t!(
                            "chat-summary-tokens",
                            before = format_tokens(*before),
                            after = format_tokens(*after)
                        )
                    }
                    (Some(before), None) => {
                        t!("chat-summary-from-tokens", before = format_tokens(*before))
                    }
                    _ => String::new(),
                };
                let icon = match state {
                    SummaryState::Running => Spinner::new()
                        .size(IconSize::XSmall)
                        .color(Color::Accent)
                        .into_any_element(),
                    SummaryState::Failed(_) => Icon::new(IconName::Warning)
                        .size(IconSize::XSmall)
                        .color(Color::Error)
                        .into_any_element(),
                    _ => Icon::new(IconName::Archive)
                        .size(IconSize::XSmall)
                        .color(Color::Muted)
                        .into_any_element(),
                };
                let has_summary = !summary.is_empty();
                let open = *expanded && has_summary;
                let body = open.then(|| {
                    let nodes = markdown::Document::new(summary);
                    div()
                        .px(px(14.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.elevated_surface_background)
                        .child(markdown::render(
                            &format!("{index}:summary"),
                            nodes,
                            &self.selection,
                            window,
                            cx,
                        ))
                });
                let rule = || div().flex_1().h(px(1.)).bg(colors.border_variant);
                v_flex()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .gap(px(10.))
                            .child(rule())
                            .child(
                                h_flex()
                                    .gap(px(6.))
                                    .flex_none()
                                    .child(icon)
                                    .child(Label::new(headline).size(LabelSize::Small).color(
                                        match state {
                                            SummaryState::Failed(_) => Color::Error,
                                            _ => Color::Muted,
                                        },
                                    ))
                                    .when(!detail.is_empty(), |this| {
                                        this.child(
                                            Label::new(detail)
                                                .size(LabelSize::XSmall)
                                                .color(Color::Placeholder),
                                        )
                                    })
                                    .when(has_summary, |this| {
                                        this.child(disclosure_button(
                                            ("summary-disclosure", index),
                                            open,
                                            Disclosed::Summary,
                                            cx.listener(move |this, _, _, cx| {
                                                this.toggle_summary(index, cx)
                                            }),
                                        ))
                                    }),
                            )
                            .child(rule()),
                    )
                    .children(body)
                    .into_any_element()
            }
            Row::Dialog(dialog) => self.render_dialog(index, dialog, cx),
            Row::Notice { tone, text } => {
                let (icon, color) = match tone {
                    Tone::Info => (IconName::Info, Color::Muted),
                    Tone::Warning => (IconName::Warning, Color::Warning),
                    Tone::Error => (IconName::Warning, Color::Error),
                };
                h_flex()
                    .items_start()
                    .gap(px(6.))
                    .child(
                        div()
                            .pt(px(2.))
                            .child(Icon::new(icon).size(IconSize::XSmall).color(color)),
                    )
                    .child(
                        SelectableText::new(
                            key("notice"),
                            SharedString::from(text.clone()),
                            &self.selection,
                        )
                        .size(LabelSize::Small)
                        .color(color),
                    )
                    .into_any_element()
            }
        };

        let forkable = !matches!(
            row,
            Row::Notice { .. } | Row::Summary { .. } | Row::Dialog(_)
        ) && self.can_fork();
        let sent_at = match row {
            Row::User { at, .. } | Row::Assistant { at, .. } => *at,
            _ => None,
        };
        let speed = match row {
            Row::Assistant { speed, .. } => *speed,
            _ => None,
        };
        let fork_tooltip = if matches!(row, Row::User { .. }) {
            t!("chat-fork-from-this-message")
        } else {
            t!("chat-fork-after-this-turn")
        };
        // Only where a fork is possible: both need pi idle.
        let jump = self.jump_kind(index).filter(|_| forkable);
        let copyable = match row {
            Row::Assistant { text, .. } => !text.is_empty(),
            Row::User { text, .. } => !text.is_empty(),
            _ => false,
        };
        // The copy button sits in the time pill: the right gutter belongs
        // to the scrollbar, which takes the pointer there.
        let copy_message = copyable.then(|| {
            div()
                .id(("copy-message", index))
                .flex()
                .items_center()
                .justify_center()
                .h_full()
                // A button the size of its icon's row: scales with the pill.
                .w(ui_px(20., cx))
                .map(|this| match sent_at {
                    Some(_) => this
                        .rounded_r(px(4.))
                        .border_l_1()
                        .border_color(colors.border_variant),
                    None => this.rounded(px(4.)),
                })
                .cursor_pointer()
                .hover(|style| style.bg(colors.ghost_element_hover))
                .active(|style| style.bg(colors.ghost_element_active))
                .tooltip(Tooltip::text(t!("chat-copy-message")))
                // Keep focus where it is (e.g. in the composer), like other buttons.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    let text = match this.rows.get(index) {
                        Some(Row::Assistant { text, .. }) => text.clone(),
                        Some(Row::User { text, .. }) => {
                            attachments::display_text(&sessions::typed_text(text))
                        }
                        _ => return,
                    };
                    crate::platform::write_clipboard(cx, text);
                }))
                .child(
                    Icon::new(IconName::Copy)
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                )
        });
        let restore_checkpoint = (matches!(row, Row::User { .. })
            && self.checkpoints.contains_key(&index)
            && !self.is_running())
        .then(|| {
            div()
                .id(("restore-checkpoint", index))
                .flex()
                .items_center()
                .justify_center()
                .h_full()
                .w(px(20.))
                .border_l_1()
                .border_color(colors.border_variant)
                .rounded_r(px(4.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.ghost_element_hover))
                .active(|style| style.bg(colors.ghost_element_active))
                .tooltip(Tooltip::text(t!("checkpoint-restore-tooltip")))
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.request_restore_checkpoint(index, cx);
                }))
                .child(
                    Icon::new(IconName::Rewind)
                        .size(IconSize::XSmall)
                        .color(Color::Warning),
                )
        });
        // Assistant rows have no card padding to clear the pill's overhang,
        // so reserve the 8 px the cards use.
        let has_pill = sent_at.is_some() || copy_message.is_some() || restore_checkpoint.is_some();
        let pill_space = if has_pill && matches!(row, Row::Assistant { .. }) {
            ui_px(8., cx)
        } else {
            px(0.)
        };
        div()
            .id(("row", index))
            .group(ROW_GROUP)
            .w_full()
            .flex()
            .justify_center()
            .px(row_gutter(crate::settings::Settings::get(cx)))
            .py(px(6.))
            .child(
                div()
                    .relative()
                    .w_full()
                    .when_some(
                        crate::settings::Settings::get(cx).content_max_width,
                        |this, width| this.max_w(px(width)),
                    )
                    .pt(pill_space)
                    .child(content)
                    .when(has_pill, |this| {
                        // A small pill on the row's top edge, like a chat app's
                        // hover toolbar; the full date is in its tooltip.
                        this.child(
                            h_flex()
                                .absolute()
                                // Astride the row's top edge at every scale.
                                .top(ui_px(-11., cx))
                                .right(px(8.))
                                .h(ui_px(17., cx))
                                .rounded(px(5.))
                                .border_1()
                                .border_color(colors.border_variant)
                                .bg(colors.editor_background)
                                .opacity(0.)
                                .group_hover(ROW_GROUP, |style| style.opacity(1.))
                                // A press on the pill does not start a selection
                                // in the text line under it.
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .when_some(sent_at, |this, at| {
                                    this.child(
                                        div()
                                            .id(("time", index))
                                            .px(px(6.))
                                            // An answer also says how fast it was written.
                                            .tooltip(Tooltip::text(match speed {
                                                Some(speed) => format!(
                                                    "{} · {}",
                                                    format_time(at, true),
                                                    speed.detail()
                                                ),
                                                None => format_time(at, true),
                                            }))
                                            .child(
                                                Label::new(match speed {
                                                    Some(speed) => format!(
                                                        "{} · {}",
                                                        format_time(at, false),
                                                        speed.label()
                                                    ),
                                                    None => format_time(at, false),
                                                })
                                                .size(LabelSize::XSmall)
                                                .color(Color::Muted),
                                            ),
                                    )
                                })
                                .children(copy_message)
                                .children(restore_checkpoint),
                        )
                    })
                    .when(forkable, |this| {
                        // In the row's left gutter, which is part of the row's
                        // hover area, so the button stays while the pointer moves to it.
                        let settings = crate::settings::Settings::get(cx);
                        // Level with the first text line, which the pill's space moves down.
                        let top = pill_space + fork_buttons_top(jump.is_some(), settings);
                        let left = fork_buttons_left(settings);
                        this.child(
                            v_flex()
                                .absolute()
                                .top(top)
                                .left(left)
                                .opacity(0.)
                                .group_hover(ROW_GROUP, |style| style.opacity(1.))
                                .child(
                                    IconButton::new(("fork", index), IconName::Fork)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::text(fork_tooltip))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.fork_from_row(index, cx)
                                        })),
                                )
                                .when_some(jump, |this, kind| {
                                    this.child(
                                        IconButton::new(("jump", index), IconName::Rewind)
                                            .size(ButtonSize::Compact)
                                            .icon_size(IconSize::XSmall)
                                            .tooltip(Tooltip::text(
                                                if kind == tree::NodeKind::User {
                                                    t!("chat-go-back-to-message")
                                                } else {
                                                    t!("chat-go-back-to-this-answer")
                                                },
                                            ))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.jump_to_row(index, cx)
                                            })),
                                    )
                                }),
                        )
                    }),
            )
            .into_any_element()
    }

    /// One line per thought with a disclosure button on the right; an open
    /// thought shows its full text once (the preview is not repeated).
    fn render_thoughts(
        &self,
        row: usize,
        thoughts: &[Thought],
        overrides: &BTreeMap<usize, bool>,
        default_open: bool,
        thinking_live: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let last = thoughts.len() - 1;
        let items = thoughts.iter().enumerate().map(|(position, thought)| {
            let expandable = thought.is_expandable();
            let open = expandable && overrides.get(&position).copied().unwrap_or(default_open);
            let live = thinking_live && position == last;

            let content = if open {
                v_flex()
                    .gap(px(2.))
                    .when_some(thought.title.clone(), |this, title| {
                        this.child(
                            Label::new(title)
                                .size(LabelSize::Small)
                                .color(Color::Muted)
                                .weight(FontWeight::MEDIUM),
                        )
                    })
                    .child(
                        SelectableText::new(
                            format!("{row}:thought:{position}"),
                            SharedString::from(thought.body.clone()),
                            &self.selection,
                        )
                        .size(LabelSize::Small)
                        .color(Color::Placeholder)
                        .italic(),
                    )
                    .into_any_element()
            } else if live {
                LoadingLabel::new(thought.preview())
                    .size(LabelSize::Small)
                    .into_any_element()
            } else {
                Label::new(thought.preview())
                    .size(LabelSize::Small)
                    .color(Color::Muted)
                    .italic()
                    .truncate()
                    .into_any_element()
            };

            h_flex()
                .items_start()
                .gap(px(4.))
                .child(div().flex_1().min_w(px(0.)).py(px(2.)).child(content))
                .when(expandable, |this| {
                    this.child(disclosure_button(
                        ("thought-disclosure", position),
                        open,
                        Disclosed::Thought,
                        cx.listener(move |this, _, _, cx| this.toggle_thought(row, position, cx)),
                    ))
                })
        });

        v_flex()
            .gap(px(2.))
            .pl(px(10.))
            .border_l_1()
            .border_color(colors.border_variant)
            .children(items)
            .into_any_element()
    }

    fn render_model_picker(&self, picker: &ModelPicker, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let models = self.filtered_models(cx);
        let highlighted = picker.highlighted.min(models.len().saturating_sub(1));

        let mut rows: Vec<AnyElement> = Vec::new();
        let mut highlighted_child = 0;
        let mut provider: Option<SharedString> = None;
        for (index, model) in models.iter().enumerate() {
            if provider.as_ref() != Some(&model.provider) {
                provider = Some(model.provider.clone());
                rows.push(
                    div()
                        .px(px(8.))
                        .pt(px(if index == 0 { 2. } else { 8. }))
                        .pb(px(2.))
                        .child(
                            Label::new(model.provider.to_uppercase())
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                        .into_any_element(),
                );
            }
            if index == highlighted {
                highlighted_child = rows.len();
            }
            let is_current = self.model.as_ref().is_some_and(|current| {
                current.provider == model.provider && current.id == model.id
            });
            let selected = model.clone();
            rows.push(
                ListItem::new(ElementId::Name(
                    format!("model:{}/{}", model.provider, model.id).into(),
                ))
                .toggle_state(index == highlighted)
                .start_slot(
                    div()
                        // The check mark's column: as wide as the icon gets.
                        .w(ui_px(14., cx))
                        .flex()
                        .justify_center()
                        .when(is_current, |this| {
                            this.child(
                                Icon::new(IconName::Check)
                                    .size(IconSize::XSmall)
                                    .color(Color::Accent),
                            )
                        }),
                )
                .child(
                    Label::new(model.name.clone())
                        .size(LabelSize::Small)
                        .truncate(),
                )
                .when_some(model.context_window.map(format_tokens), |this, context| {
                    this.end_slot(
                        Label::new(context)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_model(selected.clone(), window, cx)
                }))
                .into_any_element(),
            );
        }
        if picker.scroll_to_highlight {
            picker.scroll.scroll_to_item(highlighted_child);
        }

        let body = if self.available_models.is_none() {
            h_flex()
                .gap(px(6.))
                .px(px(10.))
                .py(px(10.))
                .child(Spinner::new().size(IconSize::XSmall))
                .child(LoadingLabel::new(t!("chat-loading-models")).size(LabelSize::Small))
                .into_any_element()
        } else if rows.is_empty() {
            div()
                .px(px(10.))
                .py(px(10.))
                .child(
                    Label::new(t!("chat-no-models-match"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
                .into_any_element()
        } else {
            div()
                .id("model-list")
                .max_h(px(300.))
                .overflow_y_scroll()
                .track_scroll(&picker.scroll)
                .p(px(4.))
                .children(rows)
                .into_any_element()
        };

        let current_level = self.thinking_level.clone().unwrap_or_default();
        v_flex()
            .id("model-picker")
            .key_context(MODEL_PICKER_CONTEXT)
            .w(px(380.))
            .mb(px(6.))
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .occlude()
            .on_action(cx.listener(Self::confirm_model))
            .on_action(cx.listener(Self::dismiss_model_picker))
            .on_action(
                cx.listener(|this, _: &text_input::Up, _, cx| this.move_model_highlight(-1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &text_input::Down, _, cx| this.move_model_highlight(1, cx)),
            )
            .on_mouse_down_out(
                cx.listener(|this, _, window, cx| this.close_model_picker(window, cx)),
            )
            .child(
                div()
                    .border_b_1()
                    .border_color(colors.border_variant)
                    .child(picker.filter.clone()),
            )
            .child(body)
            .when(self.thinking_levels.len() > 1, |this| {
                this.child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(4.))
                        .px(px(8.))
                        .py(px(6.))
                        .border_t_1()
                        .border_color(colors.border_variant)
                        .child(
                            div().mr(px(4.)).child(
                                Label::new(t!("chat-thinking-level"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Muted),
                            ),
                        )
                        .children(self.thinking_levels.iter().enumerate().map(
                            |(position, level)| {
                                let level = level.clone();
                                Button::new(("thinking-level", position), level.clone())
                                    .size(ButtonSize::Compact)
                                    .toggle_state(current_level == level.as_ref())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select_thinking_level(level.clone(), cx)
                                    }))
                            },
                        )),
                )
            })
            .into_any_element()
    }

    fn render_model_chip(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let open = self.model_picker.is_some();
        let chip = h_flex()
            .id("model-chip")
            .gap(px(4.))
            .h(ui_px(22., cx))
            .px(px(6.))
            .min_w(px(0.))
            .rounded(px(5.))
            .cursor_pointer()
            .when(open, |this| this.bg(colors.ghost_element_selected))
            .hover(|style| style.bg(colors.ghost_element_hover))
            .active(|style| style.bg(colors.ghost_element_active))
            // Keep focus in the composer; the picker focuses its own filter.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(|this, _, window, cx| {
                this.toggle_model_picker(&ToggleModelPicker, window, cx)
            }))
            .tooltip(Tooltip::with_keys(t!("chat-change-model"), "⌘⇧M"))
            .when(self.switching_model, |this| {
                this.child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
            })
            .child(
                Label::new(self.model_label())
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .truncate(),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(IconSize::XSmall)
                    .color(Color::Placeholder),
            );

        let picker = self
            .model_picker
            .as_ref()
            .map(|picker| self.render_model_picker(picker, cx));
        div()
            .relative()
            .flex()
            .min_w(px(0.))
            .child(chip)
            .when_some(picker, |this, picker| {
                // Anchored at the chip's top-left corner, opening upwards.
                this.child(
                    div().absolute().top_0().left_0().child(
                        deferred(
                            anchored()
                                .anchor(Corner::BottomLeft)
                                .snap_to_window_with_margin(px(8.))
                                .child(picker),
                        )
                        .with_priority(1),
                    ),
                )
            })
            .into_any_element()
    }

    fn capture_checkpoint(&self, row: usize, cx: &mut Context<Self>) {
        let workspace = self.workspace.clone();
        let capture = cx.background_spawn(async move { crate::checkpoints::capture(&workspace) });
        cx.spawn(async move |this, cx| {
            let Some(checkpoint) = capture.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if matches!(this.rows.get(row), Some(Row::User { .. })) {
                    this.checkpoints.insert(row, checkpoint);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn request_restore_checkpoint(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(checkpoint) = self.checkpoints.get(&row).cloned() else {
            return;
        };
        self.pending_restore = Some(PendingRestore {
            row,
            checkpoint: checkpoint.clone(),
            diff: None,
            restoring: false,
        });
        let probe =
            cx.background_spawn(async move { crate::checkpoints::diff_summary(&checkpoint) });
        cx.spawn(async move |this, cx| {
            let result = probe.await;
            this.update(cx, |this, cx| {
                if let Some(pending) = &mut this.pending_restore
                    && pending.row == row
                {
                    pending.diff = Some(result);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn execute_restore_checkpoint(&mut self, also_rewind_chat: bool, cx: &mut Context<Self>) {
        let Some(pending) = &mut self.pending_restore else {
            return;
        };
        if pending.restoring {
            return;
        }
        pending.restoring = true;
        let row = pending.row;
        let checkpoint = pending.checkpoint.clone();
        let work = cx.background_spawn(async move { crate::checkpoints::restore(&checkpoint) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.pending_restore = None;
                let previous_len = this.rows.len();
                match result {
                    Ok(count) => {
                        this.push_notice(
                            Tone::Info,
                            if count == 0 {
                                t!("checkpoint-already-matches")
                            } else {
                                t!("checkpoint-restored", count = count)
                            },
                        );
                        cx.emit(ChatEvent::Settled);
                        if also_rewind_chat && this.can_fork() {
                            this.jump_to_row(row, cx);
                        }
                    }
                    Err(error) => {
                        this.push_notice(
                            Tone::Error,
                            t!("checkpoint-restore-failed", error = error),
                        );
                    }
                }
                this.sync_list(previous_len, Vec::new());
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn render_restore_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pending = self.pending_restore.as_ref()?;
        let colors = cx.theme().colors.clone();
        let detail: AnyElement = match &pending.diff {
            None => h_flex()
                .gap(px(6.))
                .child(Spinner::new().size(IconSize::XSmall).color(Color::Muted))
                .child(
                    Label::new(t!("checkpoint-checking-diff"))
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                )
                .into_any_element(),
            Some(Err(error)) => Label::new(error.clone())
                .size(LabelSize::XSmall)
                .color(Color::Error)
                .into_any_element(),
            Some(Ok(diff)) if diff.files.is_empty() => Label::new(t!("checkpoint-already-matches"))
                .size(LabelSize::XSmall)
                .color(Color::Muted)
                .into_any_element(),
            Some(Ok(diff)) => {
                let preview: Vec<String> = diff
                    .files
                    .iter()
                    .take(5)
                    .map(|(code, path)| format!("{code} {path}"))
                    .collect();
                let mut text = preview.join(", ");
                if diff.files.len() > 5 {
                    text.push_str(&format!(" (+{})", diff.files.len() - 5));
                }
                Label::new(t!(
                    "checkpoint-files-will-change",
                    count = diff.files.len(),
                    files = text
                ))
                .size(LabelSize::XSmall)
                .color(Color::Muted)
                .into_any_element()
            }
        };
        let can_restore =
            matches!(&pending.diff, Some(Ok(diff)) if !diff.files.is_empty()) && !pending.restoring;
        let can_rewind = self.can_fork() && !pending.restoring;

        Some(
            v_flex()
                .w_full()
                .gap(px(6.))
                .p(px(10.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.warning.opacity(0.45))
                .bg(colors.warning_background)
                .child(
                    h_flex()
                        .gap(px(6.))
                        .child(
                            Icon::new(IconName::Rewind)
                                .size(IconSize::XSmall)
                                .color(Color::Warning),
                        )
                        .child(
                            Label::new(t!("checkpoint-confirm-title"))
                                .size(LabelSize::Small)
                                .weight(FontWeight::MEDIUM),
                        ),
                )
                .child(detail)
                .child(
                    h_flex()
                        .gap(px(6.))
                        .child(
                            Button::new("checkpoint-restore-files", t!("checkpoint-restore-only"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Tinted(TintColor::Accent))
                                .disabled(!can_restore)
                                .loading(pending.restoring)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.execute_restore_checkpoint(false, cx)
                                })),
                        )
                        .child(
                            Button::new(
                                "checkpoint-restore-both",
                                t!("checkpoint-restore-and-rewind"),
                            )
                            .size(ButtonSize::Compact)
                            .style(ButtonStyle::Outlined)
                            .disabled(!can_restore || !can_rewind)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.execute_restore_checkpoint(true, cx)
                            })),
                        )
                        .child(
                            Button::new("checkpoint-cancel", t!("hub-cancel"))
                                .size(ButtonSize::Compact)
                                .style(ButtonStyle::Subtle)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.pending_restore = None;
                                    cx.notify();
                                })),
                        ),
                )
                .into_any_element(),
        )
    }

    fn render_mode_chip(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.execution_mode;
        let colors = cx.theme().colors.clone();
        let color = mode.color();
        let ready = matches!(self.connection, Connection::Ready(_));
        h_flex()
            .id("execution-mode-chip")
            .flex_none()
            .h(ui_px(22., cx))
            .px(px(6.))
            .gap(px(4.))
            .rounded(px(5.))
            .when(mode != ExecutionMode::Auto, |this| {
                this.border_1().border_color(match mode {
                    ExecutionMode::Ask => colors.warning.opacity(0.4),
                    ExecutionMode::Plan => colors.info.opacity(0.4),
                    ExecutionMode::Auto => colors.border_variant,
                })
            })
            .when(ready, |this| {
                this.cursor_pointer()
                    .hover(|style| style.bg(colors.ghost_element_hover))
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_execution_mode(cx)))
            })
            .tooltip(Tooltip::text(mode.tooltip()))
            .child(Indicator::dot(color))
            .child(
                Label::new(mode.label())
                    .size(LabelSize::XSmall)
                    .color(color),
            )
    }

    /// The messages that wait, above the message field.
    fn render_queue(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.queue.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let ready = matches!(self.connection, Connection::Ready(_));
        let title = if self.queue_held && !self.is_running() {
            t!("chat-queue-held", count = self.queue.len())
        } else {
            t!("chat-queued-header", count = self.queue.len())
        };
        let send = if self.running {
            t!("chat-queue-steer-now")
        } else {
            t!("chat-queue-send-now")
        };
        let button = |name: &str, id: u64, icon: IconName, tooltip: String| {
            IconButton::new(ElementId::Name(format!("queue-{name}:{id}").into()), icon)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::text(tooltip))
        };
        let rows = self.queue.iter().map(|message| {
            let id = message.id;
            h_flex()
                .gap(px(4.))
                .pl(px(8.))
                .pr(px(4.))
                .py(px(3.))
                .rounded(px(5.))
                .bg(colors.element_background)
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(sessions::one_line(&message.draft.text, 200))
                            .size(LabelSize::Small)
                            .truncate(),
                    ),
                )
                .child(
                    button("send", id, IconName::ArrowUp, send.clone())
                        .disabled(!ready || self.preparing)
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.send_from_queue(id, true, cx)),
                        ),
                )
                .child(
                    button("edit", id, IconName::Pencil, t!("chat-queue-edit")).on_click(
                        cx.listener(move |this, _, window, cx| this.edit_queued(id, window, cx)),
                    ),
                )
                .child(
                    button("remove", id, IconName::Close, t!("chat-queue-remove"))
                        .on_click(cx.listener(move |this, _, _, cx| this.remove_queued(id, cx))),
                )
        });
        Some(
            v_flex()
                .id("message-queue")
                .w_full()
                .max_h(ui_px(180., cx))
                .overflow_y_scroll()
                .gap(px(4.))
                .p(px(6.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border_variant)
                .child(
                    div().px(px(2.)).child(
                        Label::new(title)
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    ),
                )
                .children(rows)
                .into_any_element(),
        )
    }

    fn render_composer(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        let ready = matches!(self.connection, Connection::Ready(_));
        let composer_focus = self.composer.read(cx).focus_handle(cx);
        let focused = composer_focus.is_focused(window);
        let slash_matches = self.slash_matches(cx);
        let restore_banner = self.render_restore_banner(cx);
        let slash_menu =
            (!slash_matches.is_empty()).then(|| self.render_slash_menu(&slash_matches, cx));
        let mention_menu = if slash_menu.is_none() {
            let mention_matches = self.mention_matches(cx);
            let loading = self.mention_loading_visible(cx);
            (!mention_matches.is_empty() || loading)
                .then(|| self.render_mention_menu(&mention_matches, loading, cx))
        } else {
            None
        };
        let menu_open = slash_menu.is_some() || mention_menu.is_some();
        let history_active = !menu_open && self.history_passthrough(cx);
        // Opening a dialog, the tree or the model picker turns history off too.
        let context = composer_keys::context(menu_open || self.dialog.is_some(), cx);
        self.composer.update(cx, |composer, _| {
            composer.set_edge_passthrough(history_active);
            composer.set_more_context(context);
        });
        let text_now = self.composer.read(cx).text();
        let has_text = !text_now.trim().is_empty();
        let is_shell_input = parse_shell_command(&text_now).is_some();
        let shell = shell_prefix(&text_now);
        let shell_note = shell.as_ref().map(|marks| {
            if marks.len() == 2 {
                t!("chat-shell-input-private")
            } else {
                t!("chat-shell-input")
            }
        });
        let commands = Commands {
            slash: match shell {
                Some(_) => Vec::new(),
                None => slash::named_ranges(&text_now, &self.slash_commands),
            },
            shell,
        };
        self.composer
            .update(cx, |composer, _| composer.set_commands(text_now, commands));
        let stoppable = self.running || self.running_bash.is_some();

        let queue_key =
            composer_keys::queue_label(cx).filter(|_| self.running && has_text && !is_shell_input);

        // Fixed height, so the list does not jump when activity appears.
        let activity_line = h_flex()
            .h(ui_px(22., cx))
            .gap(px(6.))
            .when_some(self.activity(), |this, activity| {
                this.child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                    .child(LoadingLabel::new(activity).size(LabelSize::Small))
            })
            .when(stoppable, |this| this.child(div().flex_1()))
            .when_some(queue_key, |this, queue_key| {
                this.child(
                    h_flex()
                        .gap(px(4.))
                        .mr(px(6.))
                        .child(
                            Label::new(t!("chat-to-queue"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                        .child(KeyHint::new(queue_key)),
                )
            })
            .when(stoppable, |this| {
                this.child(
                    h_flex()
                        .gap(px(4.))
                        .child(
                            Label::new(t!("chat-to-stop"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                        .child(KeyHint::new("Esc")),
                )
            });

        let send_tooltip = if is_shell_input {
            t!("chat-run-shell-command")
        } else if self.running {
            t!("chat-steer-the-run")
        } else {
            t!("chat-send")
        };
        let plugin_buttons: Vec<AnyElement> = {
            let registry = self.plugins.read(cx);
            registry
                .composer_commands()
                .map(|command| {
                    let active = registry.is_command_active(&command.id);
                    let tooltip = Tooltip::with_optional_keys(
                        command.title.clone(),
                        command
                            .keybinding
                            .as_deref()
                            .map(|keys| plugins::display_keys(keys).into()),
                    );
                    let command_id = command.id.clone();
                    IconButton::new(
                        ElementId::Name(format!("plugin-command:{}", command.id).into()),
                        command.icon,
                    )
                    .size(ButtonSize::Medium)
                    .when(active, |this| {
                        this.style(ButtonStyle::Tinted(TintColor::Error))
                    })
                    .tooltip(tooltip)
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.run_plugin_command(&command_id, cx)),
                    )
                    .into_any_element()
                })
                .collect()
        };

        let actions = h_flex()
            .gap(px(4.))
            .children(plugin_buttons)
            .when(stoppable, |this| {
                this.child(
                    IconButton::new("stop-run", IconName::Stop)
                        .style(ButtonStyle::Tinted(TintColor::Error))
                        .size(ButtonSize::Medium)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::with_keys(t!("chat-stop"), "Esc"))
                        .on_click(cx.listener(|this, _, _, cx| this.request_abort(cx))),
                )
            })
            .when(self.running && !is_shell_input, |this| {
                this.child(
                    Button::new("queue", t!("chat-queue-followup"))
                        .style(if has_text && ready {
                            ButtonStyle::Outlined
                        } else {
                            ButtonStyle::Subtle
                        })
                        .size(ButtonSize::Medium)
                        .disabled(!has_text || !ready)
                        .tooltip(Tooltip::with_keys(t!("chat-to-queue"), "⌥↩"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.queue_message(&QueueMessage, window, cx)
                        })),
                )
            })
            .child(
                IconButton::new(
                    "send",
                    if is_shell_input {
                        IconName::Terminal
                    } else {
                        IconName::ArrowUp
                    },
                )
                .style(if is_shell_input && ready {
                    ButtonStyle::Tinted(TintColor::Success)
                } else if has_text && ready {
                    ButtonStyle::Tinted(TintColor::Accent)
                } else {
                    ButtonStyle::Filled
                })
                .size(ButtonSize::Medium)
                .disabled(!has_text || !ready)
                .loading(self.pending_prompt && !self.running)
                .tooltip(Tooltip::with_keys(
                    send_tooltip,
                    composer_keys::send_label(cx),
                ))
                .on_click(cx.listener(|this, _, window, cx| this.submit(&Submit, window, cx))),
            );

        div()
            .flex_none()
            .w_full()
            .flex()
            .justify_center()
            .px(px(20.))
            .pt(px(2.))
            .pb(px(14.))
            .child(
                v_flex()
                    .w_full()
                    .when_some(
                        crate::settings::Settings::get(cx).content_max_width,
                        |this, width| this.max_w(px(width)),
                    )
                    .gap(px(6.))
                    .children(restore_banner)
                    .child(activity_line)
                    .children(self.render_queue(cx))
                    .child(
                        v_flex()
                            .relative()
                            .when(menu_open, |this| this.key_context(SLASH_CONTEXT))
                            .when(history_active, |this| this.key_context(HISTORY_CONTEXT))
                            // Files dropped from Finder become chips, like pasted ones.
                            .on_drop(cx.listener(
                                |this, paths: &gpui::ExternalPaths, window, cx| {
                                    let paths = paths.paths().to_vec();
                                    this.composer.update(cx, |composer, cx| {
                                        composer.attach_paths(&paths, cx)
                                    });
                                    window.focus(&this.composer.read(cx).focus_handle(cx));
                                },
                            ))
                            .drag_over::<gpui::ExternalPaths>({
                                let border = colors.text_accent;
                                move |style, _, _, _| style.border_color(border)
                            })
                            .children(slash_menu)
                            .children(mention_menu)
                            .w_full()
                            .rounded(px(8.))
                            .border_1()
                            .border_color(match (shell_note.is_some(), focused) {
                                (true, true) => colors.success.opacity(0.7),
                                (true, false) => colors.success.opacity(0.4),
                                (false, true) => colors.border_focused,
                                (false, false) => colors.border,
                            })
                            .bg(colors.panel_background)
                            .when(!ready, |this| this.opacity(0.6))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                window.focus(&composer_focus);
                                cx.stop_propagation();
                            })
                            .child(self.composer.clone())
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .px(px(8.))
                                    .pb(px(6.))
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .gap(px(2.))
                                            .child(self.render_model_chip(cx))
                                            .child(self.render_mode_chip(cx))
                                            .children(self.render_usage_ring(window, cx))
                                            .child(
                                                div()
                                                    .when(ready, |this| {
                                                        this.on_mouse_down(
                                                            MouseButton::Right,
                                                            cx.listener(|this, _, _, cx| {
                                                                this.prompt_attach(true, cx);
                                                            }),
                                                        )
                                                    })
                                                    .child(
                                                        IconButton::new(
                                                            "attach-files",
                                                            IconName::Plus,
                                                        )
                                                        .icon_size(IconSize::Small)
                                                        .disabled(!ready)
                                                        .tooltip(Tooltip::text(t!(
                                                            "chat-attach-files"
                                                        )))
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.prompt_attach(false, cx)
                                                        })),
                                                    ),
                                            )
                                            .child(
                                                IconButton::new("compact", IconName::Compact)
                                                    .icon_size(IconSize::Small)
                                                    .disabled(!self.can_compact())
                                                    .loading(self.compacting)
                                                    .tooltip(Tooltip::with_keys(
                                                        t!("chat-compact-context"),
                                                        "⌘⇧C",
                                                    ))
                                                    .on_click(cx.listener(
                                                        |this, _, window, cx| {
                                                            this.compact(&Compact, window, cx)
                                                        },
                                                    )),
                                            ),
                                    )
                                    .when_some(shell_note, |this, note| {
                                        this.child(
                                            div().min_w(px(0.)).child(
                                                Label::new(note)
                                                    .size(LabelSize::XSmall)
                                                    .color(Color::Success)
                                                    .truncate(),
                                            ),
                                        )
                                    })
                                    .child(actions),
                            ),
                    ),
            )
    }
}

impl Focusable for ChatView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for ChatView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((item_ix, share)) = self.reveal_within.take() {
            let list = self.list_state.clone();
            window.on_next_frame(move |window, _| {
                if let Some(bounds) = list.bounds_for_item(item_ix) {
                    let offset = (bounds.size.height * share - px(80.)).max(px(0.));
                    list.scroll_to(gpui::ListOffset {
                        item_ix,
                        offset_in_item: offset,
                    });
                    window.refresh();
                }
            });
            window.request_animation_frame();
        }
        self.find_before_render(window, cx);
        self.focus_pending_dialog(window, cx);
        self.focus_new_prompt(window, cx);
        if std::mem::take(&mut self.focus_composer) {
            window.focus(&self.composer_focus_handle(cx));
        }
        self.sync_plugin_view_focus(window, cx);
        let colors = cx.theme().colors.clone();
        let body = if self.rows.is_empty() {
            let content = match &self.connection {
                Connection::Ready(_) if self.loading_history => v_flex()
                    .items_center()
                    .gap(px(10.))
                    .child(Spinner::new().size(IconSize::Large).color(Color::Muted))
                    .child(LoadingLabel::new(t!("chat-loading-session-history"))),
                Connection::Ready(_) => v_flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        Icon::new(IconName::Sparkle)
                            .size(IconSize::Large)
                            .color(Color::Placeholder),
                    )
                    .child(Label::new(t!("chat-ready")).color(Color::Muted))
                    .child(
                        Label::new(t!("chat-empty-hint", key = composer_keys::send_label(cx)))
                            .size(LabelSize::Small)
                            .color(Color::Placeholder),
                    ),
                Connection::Failed(_) | Connection::Exited(_) => v_flex(),
            };
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(content)
                .into_any_element()
        } else {
            div()
                .relative()
                .flex_1()
                .min_h(px(0.))
                .child(
                    list(
                        self.list_state.clone(),
                        cx.processor(|this, index, window, cx| this.render_row(index, window, cx)),
                    )
                    .size_full(),
                )
                .child(Scrollbar::new("chat-scrollbar", self.list_state.clone()))
                .children(self.render_find_bar(cx))
                .when(self.selection.read(cx).markdown_menu().is_some(), |this| {
                    // Keep trackpad momentum from moving the row behind the open menu.
                    this.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .on_scroll_wheel(|_, _, cx| cx.stop_propagation()),
                    )
                })
                .into_any_element()
        };

        // Spinners and loading labels only move while pi is busy.
        let animating = self.running
            || self.pending_prompt
            || self.running_bash.is_some()
            || self.loading_history
            || self.switching_model
            || self.compacting
            || self.navigating.is_some()
            || self.forking.is_some()
            || self.tree.as_ref().is_some_and(|view| view.lines.is_none())
            || self.mention_loading_visible(cx);
        self.animation.set_active(animating, cx);
        // The picker scrolled to its highlight during this render's layout.
        if let Some(picker) = &mut self.model_picker {
            picker.scroll_to_highlight = false;
        }

        if let Some(view) = &mut self.tree
            && view.scroll_to_selected
        {
            view.scroll.scroll_to_item(view.selected);
            view.scroll_to_selected = false;
        }
        let tree_overlay = self.tree.as_ref().map(|view| self.render_tree(view, cx));
        let log_overlay = self.render_log_viewer(cx);

        let key_context = if self.dialog_takes_keys() {
            format!("{KEY_CONTEXT} {}", dialog::DIALOG_CONTEXT)
        } else {
            KEY_CONTEXT.to_string()
        };
        v_flex()
            .relative()
            .key_context(key_context.as_str())
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::dialog_up))
            .on_action(cx.listener(Self::dialog_down))
            .on_action(cx.listener(Self::dialog_confirm))
            .on_action(cx.listener(Self::release_plugin_view))
            .on_key_down(cx.listener(|this, event, window, cx| {
                // Only while the card has the keys, not while typing in the composer.
                if this.focus_handle.is_focused(window) {
                    this.dialog_key_down(event, cx);
                }
            }))
            .on_action(cx.listener(Self::toggle_tree_action))
            .on_action(cx.listener(Self::compact))
            .on_action(cx.listener(Self::tree_up))
            .on_action(cx.listener(Self::tree_down))
            .on_action(cx.listener(Self::tree_first))
            .on_action(cx.listener(Self::tree_last))
            .on_action(cx.listener(Self::tree_previous_branch))
            .on_action(cx.listener(Self::tree_next_branch))
            .on_action(cx.listener(Self::tree_go))
            .on_action(cx.listener(Self::tree_go_with_summary))
            .on_action(cx.listener(Self::tree_fork))
            .on_action(cx.listener(Self::tree_close))
            .on_action(cx.listener(Self::log_close))
            .on_action(cx.listener(Self::slash_up))
            .on_action(cx.listener(Self::slash_down))
            .on_action(cx.listener(Self::slash_complete))
            .on_action(cx.listener(Self::slash_dismiss))
            .on_action(cx.listener(Self::history_up))
            .on_action(cx.listener(Self::history_down))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::queue_message))
            .on_action(cx.listener(Self::cancel_run))
            .on_action(cx.listener(Self::toggle_model_picker))
            .on_action(cx.listener(Self::copy_selection))
            .on_action(cx.listener(Self::open_find))
            .on_action(
                cx.listener(|this, _: &FindNext, _, cx| this.find_step(find::Step::Next, cx)),
            )
            .on_action(
                cx.listener(|this, _: &FindPrevious, _, cx| {
                    this.find_step(find::Step::Previous, cx)
                }),
            )
            .size_full()
            .bg(colors.editor_background)
            .text_color(colors.text)
            // "Message size", which the interface scale leaves alone. Your
            // own messages inherit it; an answer's markdown sets the same
            // size itself, and interface text here has sizes of its own.
            .text_size(px(crate::settings::Settings::get(cx).agent_font_size))
            .line_height(px(crate::settings::Settings::get(cx).agent_line_height()))
            .children(self.render_connection_banner(cx))
            .child(body)
            .child(self.render_composer(window, cx))
            .children(tree_overlay)
            .children(log_overlay)
    }
}

async fn pump_events(
    this: WeakEntity<ChatView>,
    mut receiver: mpsc::Receiver<JsonlMessage>,
    cx: &mut AsyncApp,
) {
    while let Some(first) = receiver.next().await {
        let mut batch = vec![first];
        while batch.len() < MAX_RECORDS_PER_UPDATE {
            match receiver.try_next() {
                Ok(Some(message)) => batch.push(message),
                _ => break,
            }
        }
        if this
            .update(cx, |this, cx| this.apply_batch(batch, cx))
            .is_err()
        {
            return;
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|age| age.as_millis() as i64)
        .unwrap_or_default()
}

/// Local time of a Unix ms timestamp: "14:05" today, "12 Nov 14:05" on other
/// days (with the year when it is not this one); `full` always gives the
/// date with seconds.
fn format_time(at: i64, full: bool) -> String {
    let at = crate::platform::local_time(at);
    let today = crate::platform::local_time(now_ms());
    let time = format!("{:02}:{:02}", at.hour, at.minute);
    let (day, month, year) = (at.day, at.month.clamp(1, 12), at.year.to_string());
    if full {
        let time = format!("{time}:{:02}", at.second);
        return t!(
            "time-full",
            day = day,
            month = month,
            year = year,
            time = time
        );
    }
    if (at.year, at.month, at.day) == (today.year, today.month, today.day) {
        time
    } else if at.year == today.year {
        t!("time-this-year", day = day, month = month, time = time)
    } else {
        t!(
            "time-other-year",
            day = day,
            month = month,
            year = year,
            time = time
        )
    }
}

/// Rebuilds rows from `get_messages`. Tool calls come from the assistant's
/// `toolCall` blocks and are completed by the matching `toolResult` message,
/// the same shape the live stream produces from `tool_execution_*` events.
/// The rows of a session and the row of each tool call.
fn history_rows(
    messages: &[Value],
    link_rules: &[SessionLinkRule],
    workspace: &Path,
) -> (Vec<Row>, HashMap<String, usize>) {
    let mut rows = Vec::new();
    let mut tool_rows = HashMap::new();
    for message in messages {
        match message["role"].as_str().unwrap_or_default() {
            "user" => {
                let text = sessions::message_text(message);
                rows.push(Row::User {
                    at: message["timestamp"].as_i64(),
                    // Not the paths a skill's instructions mention.
                    images: Picture::of_message(
                        &message["content"],
                        sessions::split_skill_blocks(&text).1,
                    ),
                    text: SharedString::from(text),
                    steering: false,
                })
            }
            "assistant" => {
                let (text, thinking) = assistant_blocks(message);
                let error = stop_error(message);
                if !text.is_empty() || !thinking.is_empty() || error.is_some() {
                    rows.push(Row::Assistant {
                        at: message["timestamp"].as_i64(),
                        text,
                        thinking,
                        streaming: false,
                        error,
                        thought_overrides: BTreeMap::new(),
                        speed: None,
                    });
                }
                for block in message["content"].as_array().into_iter().flatten() {
                    if block["type"] != "toolCall" {
                        continue;
                    }
                    let name = block["name"].as_str().unwrap_or("tool").to_string();
                    rows.push(Row::Tool {
                        links: session_links::collect(
                            link_rules,
                            &name,
                            &block["arguments"],
                            &Value::Null,
                            workspace,
                        ),
                        file: FileTarget::from_tool(&name, &block["arguments"]),
                        call: ToolCall::new(&name, &block["arguments"]),
                        name,
                        detail: tool_detail(&block["arguments"]),
                        status: ToolStatus::Running,
                        output: String::new(),
                        images: Vec::new(),
                        expanded: None,
                        view: None,
                        log: ToolLog::default(),
                    });
                    if let Some(id) = block["id"].as_str() {
                        tool_rows.insert(id.to_string(), rows.len() - 1);
                    }
                }
            }
            "toolResult" => {
                let index = message["toolCallId"]
                    .as_str()
                    .and_then(|id| tool_rows.get(id).copied());
                if let Some(index) = index
                    && let Some(Row::Tool {
                        name,
                        file,
                        status,
                        output,
                        images,
                        log,
                        links,
                        ..
                    }) = rows.get_mut(index)
                {
                    for link in session_links::collect(
                        link_rules,
                        name,
                        &Value::Null,
                        &message["details"],
                        workspace,
                    ) {
                        if !links.contains(&link) {
                            links.push(link);
                        }
                    }
                    if let Some(file) = file {
                        file.set_changed_line(&message["details"]);
                    }
                    let text = tool_result_text(name, message);
                    *output = if is_shell(name) {
                        tail_lines(&text)
                    } else {
                        preview_lines(&text)
                    };
                    log.text = Arc::from(text);
                    log.file = message["details"]["fullOutputPath"]
                        .as_str()
                        .map(|file| remote_path::beside(workspace, file));
                    *images = Picture::from_content(&message["content"]);
                    *status = if message["isError"].as_bool() == Some(true) {
                        ToolStatus::Failed
                    } else {
                        ToolStatus::Done
                    };
                }
            }
            "bashExecution" => {
                let text = message["output"].as_str().unwrap_or_default();
                rows.push(Row::Tool {
                    name: "bash (manual)".to_string(),
                    detail: tool_detail(&json!({ "command": message["command"] })),
                    call: ToolCall::new("bash", &json!({ "command": message["command"] })),
                    file: None,
                    status: if message["exitCode"].as_i64() == Some(0) {
                        ToolStatus::Done
                    } else {
                        ToolStatus::Failed
                    },
                    output: tail_lines(text),
                    images: Vec::new(),
                    expanded: None,
                    view: None,
                    log: ToolLog {
                        text: Arc::from(text),
                        file: message["fullOutputPath"]
                            .as_str()
                            .map(|file| remote_path::beside(workspace, file)),
                        ..ToolLog::default()
                    },
                    links: Vec::new(),
                })
            }
            "compactionSummary" => rows.push(Row::Summary {
                kind: SummaryKind::Compaction,
                state: SummaryState::Done,
                summary: message["summary"].as_str().unwrap_or_default().to_string(),
                tokens_before: message["tokensBefore"].as_u64(),
                tokens_after: None,
                expanded: false,
            }),
            "branchSummary" => rows.push(Row::Summary {
                kind: SummaryKind::Branch,
                state: SummaryState::Done,
                summary: message["summary"].as_str().unwrap_or_default().to_string(),
                tokens_before: None,
                tokens_after: None,
                expanded: false,
            }),
            "custom" if message["display"].as_bool() == Some(true) => rows.push(Row::Notice {
                tone: Tone::Info,
                text: sessions::message_text(message),
            }),
            _ => {}
        }
    }
    // `apply_held` knows better about a pi that is at work.
    interrupt_tools(&mut rows);
    (rows, tool_rows)
}

/// Marks the calls that will never get a result: they must not look as if they
/// still ran. Returns the rows that changed.
fn interrupt_tools(rows: &mut [Row]) -> Vec<usize> {
    let mut changed = Vec::new();
    for (index, row) in rows.iter_mut().enumerate() {
        if let Row::Tool { status, .. } = row
            && *status == ToolStatus::Running
        {
            *status = ToolStatus::Failed;
            changed.push(index);
        }
    }
    changed
}

fn tool_icon(name: &str) -> IconName {
    match name {
        "bash" | "bash (manual)" => IconName::Terminal,
        "read" | "write" | "edit" | "ls" | "find" | "grep" => IconName::File,
        _ => IconName::Tool,
    }
}

fn stop_error(message: &Value) -> Option<String> {
    match message["stopReason"].as_str() {
        Some("error") => Some(
            message["errorMessage"]
                .as_str()
                .map_or_else(|| t!("chat-provider-error"), str::to_string),
        ),
        Some("aborted") => Some(t!("chat-response-interrupted")),
        _ => None,
    }
}

/// Text and thinking blocks of an assistant message.
fn assistant_blocks(message: &Value) -> (String, Vec<String>) {
    if let Some(text) = message["content"].as_str() {
        return (text.to_string(), Vec::new());
    }
    let mut text = Vec::new();
    let mut thinking = Vec::new();
    for block in message["content"].as_array().into_iter().flatten() {
        match block["type"].as_str() {
            Some("text") => text.extend(block["text"].as_str()),
            Some("thinking") => thinking.extend(
                block["thinking"]
                    .as_str()
                    .filter(|thought| !thought.trim().is_empty())
                    .map(str::to_string),
            ),
            _ => {}
        }
    }
    (text.join("\n\n"), thinking)
}

struct Thought {
    /// From a `**Heading**` line; untitled thoughts preview their first line.
    title: Option<String>,
    body: String,
}

impl Thought {
    fn preview(&self) -> String {
        self.title
            .clone()
            .unwrap_or_else(|| sessions::one_line(&self.body, 200))
    }

    /// Worth a disclosure button: there is more text than the one-line preview.
    fn is_expandable(&self) -> bool {
        if self.title.is_some() {
            !self.body.is_empty()
        } else {
            self.body
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count()
                > 1
                || self.body.chars().count() > 90
        }
    }
}

fn cached_answer<'a>(
    cache: &'a mut HashMap<usize, (u64, markdown::Document)>,
    index: usize,
    text: &str,
) -> &'a markdown::Document {
    let hash = text_hash(text);
    let entry = cache
        .entry(index)
        .or_insert_with(|| (hash, markdown::Document::new(text)));
    if entry.0 != hash {
        *entry = (hash, markdown::Document::new(text));
    }
    &entry.1
}

fn text_hash(text: &str) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// Image previews under a message or tool result. A click on an image file
/// opens it.
fn thumbnails(row: usize, images: &[Picture], colors: &crate::ui::ThemeColors) -> AnyElement {
    h_flex()
        .flex_wrap()
        .gap(px(8.))
        .children(images.iter().enumerate().map(|(position, picture)| {
            let path = match picture {
                Picture::File(path) => Some(path.clone()),
                Picture::Data(_) => None,
            };
            div()
                .id(ElementId::Name(format!("thumb-{row}-{position}").into()))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border_variant)
                .overflow_hidden()
                .when_some(path, |this, path| {
                    this.cursor_pointer()
                        .on_click(move |_, _, cx| cx.open_with_system(&path))
                })
                .child(
                    gpui::img(picture.source())
                        .max_w(px(320.))
                        .max_h(px(200.))
                        .object_fit(gpui::ObjectFit::Contain),
                )
        }))
        .into_any_element()
}

/// What a disclosure button opens.
#[derive(Clone, Copy)]
enum Disclosed {
    /// The call and its output.
    Details,
    Output,
    Summary,
    Thought,
}

/// A small chevron button that opens or closes a detail section.
fn disclosure_button(
    id: impl Into<ElementId>,
    open: bool,
    what: Disclosed,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> IconButton {
    IconButton::new(
        id,
        if open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        },
    )
    .size(ButtonSize::Compact)
    .icon_size(IconSize::XSmall)
    .tooltip(Tooltip::text(match (what, open) {
        (Disclosed::Details, true) => t!("chat-hide-details"),
        (Disclosed::Details, false) => t!("chat-show-details"),
        (Disclosed::Output, true) => t!("chat-hide-output"),
        (Disclosed::Output, false) => t!("chat-show-output"),
        (Disclosed::Summary, true) => t!("chat-hide-summary"),
        (Disclosed::Summary, false) => t!("chat-show-summary"),
        (Disclosed::Thought, true) => t!("chat-hide-thought"),
        (Disclosed::Thought, false) => t!("chat-show-thought"),
    }))
    .on_click(on_click)
}

/// Splits thinking into separate thoughts: every block is a thought, and
/// inside a block a line that is entirely `**Title**` starts a new one (the
/// format reasoning summaries use). Untitled thoughts take their first line.
fn split_thoughts(blocks: &[String]) -> Vec<Thought> {
    let mut thoughts = Vec::new();
    for block in blocks {
        let mut current: Option<Thought> = None;
        for line in block.lines() {
            let trimmed = line.trim();
            let heading = trimmed
                .strip_prefix("**")
                .and_then(|rest| rest.strip_suffix("**"))
                .filter(|title| !title.is_empty() && !title.contains("**"));
            if let Some(title) = heading {
                thoughts.extend(current.take());
                current = Some(Thought {
                    title: Some(title.trim().to_string()),
                    body: String::new(),
                });
            } else {
                let thought = current.get_or_insert_with(|| Thought {
                    title: None,
                    body: String::new(),
                });
                thought.body.push_str(line);
                thought.body.push('\n');
            }
        }
        thoughts.extend(current.take());
    }
    thoughts
        .into_iter()
        .filter_map(|mut thought| {
            thought.body = thought.body.trim().to_string();
            (thought.title.is_some() || !thought.body.is_empty()).then_some(thought)
        })
        .collect()
}

/// `200000` → `200K`, `1000000` → `1M`.
/// "850", "128k", "7.9M", "155M".
fn format_tokens(tokens: u64) -> String {
    match tokens {
        0..1_000 => tokens.to_string(),
        1_000..1_000_000 => format!("{}k", tokens / 1_000),
        1_000_000..10_000_000 => {
            let tenths = tokens / 100_000;
            if tenths.is_multiple_of(10) {
                format!("{}M", tenths / 10)
            } else {
                format!("{}.{}M", tenths / 10, tenths % 10)
            }
        }
        _ => format!("{}M", tokens / 1_000_000),
    }
}

fn content_text(result: &Value) -> String {
    if let Some(text) = result.as_str() {
        return text.to_string();
    }
    result["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Text shown for a tool call result: includes `details.diff` (or `details.patch`)
/// for `edit` results when not already present in `content`.
fn tool_result_text(name: &str, result: &Value) -> String {
    let text = content_text(result);
    if name == "edit"
        && let Some(diff) = result["details"]["diff"]
            .as_str()
            .or_else(|| result["details"]["patch"].as_str())
            .filter(|diff| !diff.trim().is_empty())
        && !text.contains(diff)
    {
        if text.is_empty() {
            return diff.to_string();
        }
        return format!("{text}\n{diff}");
    }
    text
}

/// Language token inferred from a file-oriented tool's detail string (e.g.
/// `src/chat.rs` or `src/chat.rs:10-40`). The detail is the whole path, which
/// may contain spaces.
fn tool_output_language(detail: &str) -> Option<&str> {
    let trimmed = detail.trim().trim_matches(['"', '\'']);
    let without_lines = match trimmed.rsplit_once(':') {
        Some((head, tail))
            if !head.is_empty()
                && tail
                    .chars()
                    .all(|character| character.is_ascii_digit() || character == '-') =>
        {
            head
        }
        _ => trimmed,
    };
    let path = Path::new(without_lines);
    if let Some(extension) = path.extension().and_then(|extension| extension.to_str()) {
        return Some(extension);
    }
    match path.file_name().and_then(|name| name.to_str()) {
        Some("Makefile" | "GNUmakefile") => Some("makefile"),
        Some("Dockerfile") => Some("dockerfile"),
        _ => None,
    }
}

/// Whether a session ends in the middle of pi's work.
fn was_cut_off(messages: &[Value]) -> bool {
    messages
        .iter()
        .rev()
        .find_map(|message| match message["role"].as_str() {
            Some("user" | "toolResult") => Some(true),
            Some("assistant") => Some(message["stopReason"] == "toolUse"),
            // A command of the person, a summary: look further back.
            _ => None,
        })
        .unwrap_or(false)
}

/// Syntax or diff highlights for a tool call's output preview.
fn highlight_spans(
    highlights: &[(std::ops::Range<usize>, gpui::Hsla)],
) -> Vec<(std::ops::Range<usize>, crate::selectable::SpanStyle)> {
    highlights
        .iter()
        .map(|(range, color)| {
            (
                range.clone(),
                crate::selectable::SpanStyle {
                    color: Some(*color),
                    ..Default::default()
                },
            )
        })
        .collect()
}

fn tool_output_spans(
    name: &str,
    detail: &str,
    output: &str,
    colors: &crate::ui::ThemeColors,
) -> Vec<(std::ops::Range<usize>, crate::selectable::SpanStyle)> {
    if crate::highlight::looks_like_diff(output, name == "edit") {
        return crate::highlight::highlight_diff(output, colors)
            .iter()
            .map(|(range, color, background)| {
                (
                    range.clone(),
                    crate::selectable::SpanStyle {
                        color: Some(*color),
                        background: *background,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }
    // Only `read` shows file content; `write` answers with a status line.
    if name != "read" {
        return Vec::new();
    }
    // A longer preview ends with a "… N more lines" note, which is not code.
    let code = if output.lines().count() > TOOL_OUTPUT_PREVIEW_LINES {
        output.rsplit_once('\n').map_or(output, |(code, _)| code)
    } else {
        output
    };
    if let Some(language) = tool_output_language(detail)
        && let Some(highlights) = crate::highlight::highlight(code, Some(language), &colors.syntax)
    {
        return highlight_spans(&highlights);
    }
    Vec::new()
}

/// The argument that says best what a call does.
const PREFERRED_KEYS: [&str; 7] = [
    "command",
    "path",
    "file_path",
    "pattern",
    "query",
    "url",
    "task",
];

fn tool_detail(args: &Value) -> String {
    let detail = PREFERRED_KEYS
        .iter()
        .find_map(|key| args[*key].as_str())
        .map(|value| match value.trim_end().split_once('\n') {
            // There is more than this line.
            Some((first, _)) => format!("{} …", first.trim_end()),
            None => value.trim_end().to_string(),
        })
        .unwrap_or_else(|| {
            if args.is_null() {
                String::new()
            } else {
                args.to_string()
            }
        });
    truncate_chars(&detail, 160)
}

fn preview_lines(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut preview = truncate_chars(
        &lines
            .iter()
            .take(TOOL_OUTPUT_PREVIEW_LINES)
            .copied()
            .collect::<Vec<_>>()
            .join("\n"),
        TOOL_OUTPUT_PREVIEW_CHARS,
    );
    if lines.len() > TOOL_OUTPUT_PREVIEW_LINES {
        preview.push('\n');
        preview.push_str(&t!(
            "chat-more-lines",
            count = lines.len() - TOOL_OUTPUT_PREVIEW_LINES
        ));
    }
    preview
}

/// The newest lines of output, for a command that is still running (or a
/// finished one, whose end says how it went).
fn tail_lines(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(TOOL_OUTPUT_PREVIEW_LINES);
    let tail = lines[start..].join("\n");
    // Keep the end of an overlong line, not its start.
    let tail = match tail.char_indices().rev().nth(TOOL_OUTPUT_PREVIEW_CHARS) {
        Some((index, _)) => format!("…{}", &tail[index..]),
        None => tail,
    };
    if start > 0 {
        format!("{}\n{tail}", t!("chat-earlier-lines", count = start))
    } else {
        tail
    }
}

fn is_shell(tool: &str) -> bool {
    tool == "bash" || tool == "bash (manual)" || tool == "powershell"
}

/// "850 ms", "4.2 s", "3 m 05 s".
fn format_duration(ms: u64) -> String {
    match ms {
        0..1_000 => t!("duration-ms", ms = ms),
        1_000..60_000 => t!("duration-s", seconds = format!("{:.1}", ms as f64 / 1000.)),
        _ => t!(
            "duration-m-s",
            minutes = ms / 60_000,
            seconds = format!("{:02}", ms / 1000 % 60)
        ),
    }
}

fn truncate_chars(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((index, _)) => format!("{}…", &text[..index]),
        None => text.to_string(),
    }
}

/// Previous user prompts in chronological order, restoring `/skill:` commands
/// from expanded skill blocks. Like pi's terminal, a repeated prompt appears
/// once, at the place it was last sent.
fn collect_prompt_history(rows: &[Row]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut history: Vec<String> = Vec::new();
    for row in rows.iter().rev() {
        let Row::User { text, .. } = row else {
            continue;
        };
        let typed = sessions::typed_text(text);
        let trimmed = typed.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
            history.push(trimmed.to_string());
        }
    }
    history.reverse();
    history
}

/// Moves `current` backward (`delta < 0`, Up) or forward (`delta > 0`, Down)
/// over `len` entries, returning `None` when stepping past the newest entry.
fn step_history_index(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    if delta < 0 {
        match current {
            None => Some(len - 1),
            // The history can shrink while browsing (moving in the session tree).
            Some(index) => Some(index.min(len).saturating_sub(1)),
        }
    } else if delta > 0 {
        match current {
            None => None,
            Some(index) if index + 1 < len => Some(index + 1),
            Some(_) => None,
        }
    } else {
        current
    }
}

/// Linux and Windows have no dialog for files and folders at once: one that
/// may pick folders shows only them.
#[cfg(not(target_os = "macos"))]
fn attach_prompt_options(directories_only: bool, prompt: String) -> gpui::PathPromptOptions {
    gpui::PathPromptOptions {
        files: !directories_only,
        directories: directories_only,
        multiple: true,
        prompt: Some(prompt.into()),
    }
}

#[cfg(test)]
mod tests {

    /// At scale 1 the padding is 28 px and the buttons stand at (-26, 0),
    /// or (-26, -8) when there are two, as they always did. At 2 the button
    /// is 36 px: with the fixed padding it covered 10 px of the message.
    #[test]
    fn a_tool_without_a_result_does_not_run_for_ever() {
        let call =
            |id: &str| json!({ "type": "toolCall", "id": id, "name": "bash", "arguments": {} });
        let messages = [
            json!({ "role": "assistant", "content": [call("a"), call("b")] }),
            json!({ "role": "toolResult", "toolCallId": "a", "content": [] }),
        ];
        let (mut rows, tool_rows) = history_rows(&messages, &[], Path::new("/w"));
        let status = |rows: &[Row], id: &str| match &rows[tool_rows[id]] {
            Row::Tool { status, .. } => *status,
            _ => panic!("not a tool"),
        };
        assert!(status(&rows, "a") == ToolStatus::Done);
        assert!(status(&rows, "b") == ToolStatus::Failed);
        // pi ends while a call runs.
        if let Row::Tool { status, .. } = &mut rows[tool_rows["b"]] {
            *status = ToolStatus::Running;
        }
        assert_eq!(interrupt_tools(&mut rows), [tool_rows["b"]]);
        assert!(status(&rows, "b") == ToolStatus::Failed);
        assert!(interrupt_tools(&mut rows).is_empty());
    }

    #[test]
    fn the_fork_button_stays_between_the_row_edge_and_the_message() {
        for (scale, gutter, left, one, two) in [
            (0.8, 28., -22.4, 1.8, -4.4),
            (1., 28., -26., 0., -8.),
            (1.2, 32., -29.6, -1.8, -11.6),
            (2., 46., -44., -9., -26.),
        ] {
            let settings = crate::settings::Settings {
                ui_font_scale: scale,
                ..Default::default()
            };
            let near = |pixels: Pixels, expected: f32| (pixels - px(expected)).abs() < px(0.001);
            assert_eq!(row_gutter(&settings), px(gutter));
            assert!(near(fork_buttons_left(&settings), left));
            assert!(near(fork_buttons_top(false, &settings), one));
            assert!(near(fork_buttons_top(true, &settings), two));
            // Inside the padding, and clear of the message.
            let button = ButtonSize::Compact.height(&settings);
            assert!(fork_buttons_left(&settings) >= -row_gutter(&settings));
            assert!(near(
                fork_buttons_left(&settings) + button,
                -FORK_BUTTON_GAP
            ));
        }
    }

    #[test]
    fn tail_keeps_the_newest_lines() {
        let text: String = (1..=30).map(|line| format!("line {line}\n")).collect();
        let tail = tail_lines(&text);
        assert!(tail.starts_with("… 18 earlier lines\nline 19"));
        assert!(tail.ends_with("line 30"));
        assert_eq!(tail_lines("one\ntwo"), "one\ntwo");
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(format_duration(850), "850 ms");
        assert_eq!(format_duration(4_210), "4.2 s");
        assert_eq!(format_duration(185_000), "3 m 05 s");
    }

    use super::*;

    #[test]
    fn assistant_blocks_split_text_and_thinking() {
        let message = json!({
            "content": [
                { "type": "thinking", "thinking": "plan" },
                { "type": "text", "text": "one" },
                { "type": "toolCall", "id": "x", "name": "bash", "arguments": {} },
                { "type": "text", "text": "two" }
            ]
        });
        assert_eq!(
            assistant_blocks(&message),
            ("one\n\ntwo".to_string(), vec!["plan".to_string()])
        );
    }

    #[test]
    fn speed_counts_from_the_first_output() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // 2 s of latency, then 120 tokens in 4 s.
        let speed = Speed::measure(120, false, start, Some(at(2_000)), at(6_000)).unwrap();
        assert_eq!(speed.label(), "30 tok/s");
        assert_eq!(speed.detail(), "120 tokens in 4.0 s");
        // Reasoning that was not shown was being written since the start.
        let speed = Speed::measure(120, true, start, Some(at(5_000)), at(6_000)).unwrap();
        assert_eq!(speed.label(), "20 tok/s");
        assert_eq!(
            Speed::measure(30, false, start, Some(at(1_000)), at(5_000)).map(|speed| speed.label()),
            Some("7.5 tok/s".to_string())
        );
        // Nothing to say about an answer that came at once, or without output.
        assert_eq!(
            Speed::measure(40, false, start, Some(at(1_000)), at(1_200)),
            None
        );
        assert_eq!(
            Speed::measure(0, false, start, Some(at(1_000)), at(9_000)),
            None
        );
        assert_eq!(Speed::measure(40, false, start, None, at(9_000)), None);
    }

    #[test]
    fn previews_respect_char_boundaries() {
        assert_eq!(truncate_chars("größe", 3), "grö…");
        let long = (1..=20)
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(preview_lines(&long).ends_with("… 8 more lines"));
    }

    #[test]
    fn history_pairs_tool_calls_with_results() {
        let messages = vec![
            json!({ "role": "system", "content": "" }),
            json!({ "role": "user", "content": "list files" }),
            json!({ "role": "assistant", "stopReason": "toolUse", "content": [
                { "type": "text", "text": "Checking" },
                { "type": "toolCall", "id": "a", "name": "bash", "arguments": { "command": "ls" } },
                { "type": "toolCall", "id": "b", "name": "read", "arguments": { "path": "x" } }
            ]}),
            json!({ "role": "toolResult", "toolCallId": "a", "isError": false,
                    "content": [{ "type": "text", "text": "src" }] }),
            json!({ "role": "assistant", "stopReason": "stop", "content": [{ "type": "text", "text": "done" }] }),
        ];
        let (rows, _) = history_rows(&messages, &[], Path::new("/w"));
        assert_eq!(rows.len(), 5);
        assert!(matches!(&rows[0], Row::User { text, .. } if text.as_ref() == "list files"));
        assert!(
            matches!(&rows[2], Row::Tool { status: ToolStatus::Done, output, .. } if output == "src")
        );
        // No result for "b": shown as interrupted, not running forever.
        assert!(matches!(
            &rows[3],
            Row::Tool {
                status: ToolStatus::Failed,
                ..
            }
        ));
        assert!(matches!(&rows[4], Row::Assistant { text, .. } if text == "done"));
    }

    #[test]
    fn thoughts_split_by_block_and_heading() {
        let blocks = vec![
            "**Inspecting the repo**\nLooking at src first.\n\n**Planning**\nThen tests."
                .to_string(),
            "Plain thought without a heading.\nSecond line.".to_string(),
        ];
        let thoughts = split_thoughts(&blocks);
        let previews: Vec<String> = thoughts.iter().map(Thought::preview).collect();
        assert_eq!(
            previews,
            [
                "Inspecting the repo",
                "Planning",
                "Plain thought without a heading."
            ]
        );
        assert_eq!(thoughts[0].body, "Looking at src first.");
        // The untitled thought keeps its full text and is not duplicated as a title.
        assert_eq!(thoughts[2].title, None);
        assert_eq!(
            thoughts[2].body,
            "Plain thought without a heading.\nSecond line."
        );
        assert!(thoughts[2].is_expandable());
        let short = split_thoughts(&["Short thought.".to_string()]);
        assert!(!short[0].is_expandable());
        assert!(split_thoughts(&["  ".to_string()]).is_empty());
    }

    #[test]
    fn token_counts_are_short() {
        assert_eq!(format_tokens(850), "850");
        assert_eq!(format_tokens(200_000), "200k");
        assert_eq!(format_tokens(1_000_000), "1M");
        assert_eq!(format_tokens(7_940_000), "7.9M");
        assert_eq!(format_tokens(155_300_000), "155M");
    }

    #[test]
    fn a_tool_call_shows_what_the_header_leaves_out() {
        let text = |tool: &str, args: Value| ToolCall::new(tool, &args).text.to_string();
        // The header has room for these.
        assert_eq!(text("bash", json!({ "command": "ls -la" })), "");
        assert_eq!(text("read", json!({ "path": "src/main.rs" })), "");
        assert_eq!(text("bash", Value::Null), "");
        // Not for these.
        let script = "set -e\ncargo build\n";
        assert_eq!(
            text("bash", json!({ "command": script })),
            "set -e\ncargo build"
        );
        let long = "x".repeat(200);
        assert_eq!(text("bash", json!({ "command": long })), long);
        assert_eq!(
            text("read", json!({ "path": "a.rs", "offset": 10 })),
            "offset: 10"
        );
        let write = ToolCall::new(
            "write",
            &json!({ "path": "a.rs", "content": "fn a() {}\n" }),
        );
        assert_eq!(&*write.text, "fn a() {}");
        assert_eq!(write.language.as_deref(), Some("rs"));
        assert!(!write.is_cut());

        let lines = vec!["é"; 100].join("\n");
        let call = ToolCall::new("bash", &json!({ "command": lines }));
        assert!(call.is_cut());
        assert_eq!(call.preview.lines().count(), ToolCall::PREVIEW_LINES);
        let call = ToolCall::new("bash", &json!({ "command": "é".repeat(9_000) }));
        assert_eq!(call.preview.chars().count(), ToolCall::PREVIEW_CHARS);
    }

    #[test]
    fn a_session_that_ends_in_the_middle_was_cut_off() {
        let user = json!({ "role": "user" });
        let result = json!({ "role": "toolResult" });
        let bash = json!({ "role": "bashExecution" });
        let assistant = |reason: &str| json!({ "role": "assistant", "stopReason": reason });
        assert!(!was_cut_off(&[]));
        assert!(!was_cut_off(&[user.clone(), assistant("stop")]));
        assert!(!was_cut_off(&[user.clone(), assistant("stop"), bash]));
        assert!(!was_cut_off(&[user.clone(), assistant("aborted")]));
        assert!(was_cut_off(std::slice::from_ref(&user)));
        assert!(was_cut_off(&[user.clone(), assistant("toolUse")]));
        assert!(was_cut_off(&[user, assistant("toolUse"), result]));
    }

    #[test]
    fn tool_detail_prefers_command() {
        assert_eq!(
            tool_detail(&json!({ "command": "ls -la\npwd" })),
            "ls -la …"
        );
        assert_eq!(tool_detail(&json!({ "command": "ls -la\n" })), "ls -la");
        assert_eq!(
            tool_detail(&json!({ "path": "src/main.rs" })),
            "src/main.rs"
        );
    }

    #[test]
    fn tool_outputs_detect_languages_and_edit_diffs() {
        assert_eq!(tool_output_language("src/chat.rs"), Some("rs"));
        assert_eq!(tool_output_language("src/chat.rs:10-40"), Some("rs"));
        assert_eq!(tool_output_language("Cargo.toml"), Some("toml"));
        assert_eq!(tool_output_language("Makefile"), Some("makefile"));
        assert_eq!(tool_output_language("README"), None);
        assert_eq!(tool_output_language("My Docs/notes.rs"), Some("rs"));

        let edit_result = json!({
            "content": [{ "type": "text", "text": "Successfully replaced text in src/a.rs." }],
            "details": { "diff": "-1 old\n+1 new" }
        });
        let text = tool_result_text("edit", &edit_result);
        assert_eq!(
            text,
            "Successfully replaced text in src/a.rs.\n-1 old\n+1 new"
        );

        let colors = crate::ui::Theme::ayu_dark().colors;
        let diff_spans = tool_output_spans("edit", "src/a.rs", &text, &colors);
        assert_eq!(diff_spans.len(), 2);
        let code_spans = tool_output_spans("read", "src/a.rs", "fn main() {}\n", &colors);
        assert!(!code_spans.is_empty());
        // `write` answers with a status line, not the file.
        let write_spans = tool_output_spans(
            "write",
            "src/new.go",
            "Successfully wrote to src/new.go",
            &colors,
        );
        assert!(write_spans.is_empty());
        // The "… N more lines" note under a long read stays plain.
        let preview = preview_lines(&"let x = 1;\n".repeat(TOOL_OUTPUT_PREVIEW_LINES + 9));
        let note_start = preview.rfind('\n').unwrap() + 1;
        let read_spans = tool_output_spans("read", "src/a.rs", &preview, &colors);
        assert!(!read_spans.is_empty());
        assert!(read_spans.iter().all(|(range, _)| range.end <= note_start));
    }

    #[test]
    fn prompt_history_keeps_last_occurrence_and_steps_cleanly() {
        let user = |text: &str| Row::User {
            at: None,
            text: SharedString::from(text.to_string()),
            steering: false,
            images: Vec::new(),
        };
        let rows = vec![
            user("first"),
            user("first"),
            user("   "),
            user(
                "<skill name=\"commit\" location=\"/tmp/SKILL.md\">\nReferences are relative to /tmp.\n\nbody\n</skill>\n\nfix bug",
            ),
            user("second"),
            user("first"),
        ];
        let history = collect_prompt_history(&rows);
        assert_eq!(history, vec!["/skill:commit fix bug", "second", "first"]);

        // Stepping Up from empty starts at the newest and stops at 0.
        assert_eq!(step_history_index(None, 3, -1), Some(2));
        assert_eq!(step_history_index(Some(2), 3, -1), Some(1));
        assert_eq!(step_history_index(Some(1), 3, -1), Some(0));
        assert_eq!(step_history_index(Some(0), 3, -1), Some(0));
        // Stepping Down returns to newer entries and then back to empty (None).
        assert_eq!(step_history_index(Some(0), 3, 1), Some(1));
        assert_eq!(step_history_index(Some(2), 3, 1), None);
        assert_eq!(step_history_index(None, 3, 1), None);
        // Empty history stays None.
        assert_eq!(step_history_index(None, 0, -1), None);
        // A history that shrank while browsing never yields an index past its end.
        assert_eq!(step_history_index(Some(5), 3, -1), Some(2));
        assert_eq!(step_history_index(Some(5), 3, 1), None);
    }

    #[test]
    fn a_shell_command_is_marked_from_its_first_character() {
        assert_eq!(shell_prefix("!"), Some(0..1));
        assert_eq!(shell_prefix(" !ls"), Some(1..2));
        assert_eq!(shell_prefix("!!ls !"), Some(0..2));
        assert_eq!(shell_prefix("done!"), None);
        assert_eq!(shell_prefix(""), None);
    }

    #[test]
    fn shell_commands_start_with_a_bang() {
        let parsed = |text| {
            parse_shell_command(text).map(|shell| (shell.command, shell.exclude_from_context))
        };
        assert_eq!(parsed("!git status"), Some(("git status", false)));
        assert_eq!(parsed(" !!  ls -la "), Some(("ls -la", true)));
        assert_eq!(parsed("!"), None);
        assert_eq!(parsed("!!   "), None);
        assert_eq!(parsed("a plain prompt!"), None);
    }

    #[test]
    fn the_output_of_a_running_command_keeps_its_end() {
        let mut bash = RunningBash {
            id: "1".into(),
            row: 0,
            output: String::new(),
        };
        for _ in 0..60_000 {
            bash.append("größe\n");
        }
        assert!(bash.output.len() <= 2 * RunningBash::KEPT_BYTES);
        assert!(bash.output.len() >= RunningBash::KEPT_BYTES - 4);
        assert!(bash.output.ends_with("größe\n"));
    }
}

//! Root view: side panels (projects and sessions, files, changes)
//! around the active chat.
//!
//! Every opened session owns its own pi process. Switching between them never
//! stops work; closing the app closes stdin of each process.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use futures::channel::oneshot;
use gpui::{
    AnyElement, AnyView, App, ClickEvent, Context, ElementId, Entity, FocusHandle, Focusable,
    FontWeight, KeyBinding, ModifiersChangedEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, Point, ScrollHandle, SharedString, StyleRefinement, Subscription, Task, Window,
    WindowControlArea, actions, anchored, deferred, div, point, px,
};
use serde_json::{Value, json};

use crate::chat::{ChatEvent, ChatStatus, ChatView, DetailsExpanded, TreePreviewHeight};
use crate::diff::{DiffEvent, DiffPanel};
use crate::dock::{DockSide, Docks, PanelKind};
use crate::drafts;
use crate::file_tree::{FilesEvent, FilesPanel};
use crate::file_view::FileView;
use crate::pi::{self, Installation};
use crate::pi_updates::{self, CheckReason};
use crate::platform;
use crate::plugins::{
    CommandContext, PluginEvent, PluginRegistry, PluginReply, PluginRequest, PluginSetting,
    RunPluginCommand, SettingKind,
};
use crate::sessions::{self, SessionSummary};
use crate::settings::{
    self, AutoUpdate, BuiltinTheme, FileTabsPlacement, Settings, ThemeChoice, ThemeMode,
};
use crate::setups::{self, PiSetup, SetupKey};
use crate::text_input::TextInput;
use crate::ui::AnimationTicker;
use crate::ui::pi_gui_theme;
use crate::ui::prelude::*;
use crate::updater::{self, AutoUpdater, UpdateStatus};

actions!(
    hub,
    [
        AddWorkspace,
        NewChat,
        CloseChat,
        ToggleDetails,
        CancelRename,
        OpenSettings,
        Minimize,
        Zoom,
        ToggleFullScreen,
        ToggleLeftDock,
        ToggleRightDock,
        ToggleFiles,
        ToggleChanges,
        ToggleTerminal,
        ReloadSessions,
        ReloadAllSessions,
        SearchSessions,
        CloseSessionSearch,
        ToggleSearchCase,
        ToggleSearchWord,
        ToggleSearchRegex,
        IncreaseTextSize,
        DecreaseTextSize,
        ResetTextSize,
        OpenCommandPalette,
        OpenQuickFile,
        ToggleMissionControl,
        PaletteUp,
        PaletteDown,
        PaletteConfirm,
        PaletteClose
    ]
);

mod login;
mod mission_control;
mod palette_view;
mod resources_page;
mod search;
mod setups_page;
mod worktree_ui;

pub(crate) use search::thousands;

/// ⌘1…⌘9: the n-th open session tab (1-based).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = hub, no_json)]
pub struct SelectSession {
    pub index: usize,
}

const KEY_CONTEXT: &str = "Hub";
const RENAME_CONTEXT: &str = "SessionRename";
const SETTINGS_FIELD_CONTEXT: &str = "SettingsField";
/// The "Wide" choice of the chat width setting, in pixels.
const WIDE_CONTENT_WIDTH: f32 = 1200.;
/// Height of the strip of open session tabs above the chat.
const TAB_BAR_HEIGHT: f32 = 34.;
/// The file pane's limits, in pixels. With nothing dragged it takes half the
/// room beside the docks; the main column keeps at least `MAIN_MIN_WIDTH`.
const FILE_PANE_MIN_WIDTH: f32 = 260.;
const FILE_PANE_MAX_WIDTH: f32 = 1200.;
const MAIN_MIN_WIDTH: f32 = 260.;
const SESSIONS_PER_WORKSPACE: usize = 20;
/// How long the first sessions wait for plugin manifests to be read.
const PLUGIN_LOAD_PATIENCE: std::time::Duration = std::time::Duration::from_secs(3);
/// Our own title bar replaces the native one (see `main.rs`). This is its
/// height at scale 1; it follows `ui_font_scale`, and the macOS traffic
/// lights are placed for it by `traffic_light_position`.
pub const TITLE_BAR_HEIGHT: f32 = 38.;
/// The frame of a traffic light is this tall.
const TRAFFIC_LIGHT_HEIGHT: f32 = 16.;
/// Height of the native title bar on macOS 11 and later. The traffic lights
/// live in it: gpui moves them and does not make it taller, and AppKit sends
/// no clicks to a view outside its parent, so they are never put below it.
const NATIVE_TITLE_BAR_HEIGHT: f32 = 28.;

/// Where the macOS traffic lights go in a window opened with these settings:
/// centered in our title bar, as far as the native title bar lets them.
/// That is (12, 11) at scale 1 and higher up in a smaller bar. In a bigger
/// one they stop 12 px down, just above scale 1, and stay near the top of
/// the bar from there on; centering them in it takes native code that makes
/// the system title bar taller, which this app does not have.
///
/// gpui 0.2.2 takes the position when the window is created and has no call
/// to change it. A scale changed while the app runs resizes the title bar at
/// once, and the lights move at the next start: until then they are up to
/// 5 px off (the whole range of this function).
pub fn traffic_light_position(settings: &Settings) -> Point<Pixels> {
    let centered = (settings.ui_px(TITLE_BAR_HEIGHT) - px(TRAFFIC_LIGHT_HEIGHT)) / 2.;
    let lowest = px(NATIVE_TITLE_BAR_HEIGHT - TRAFFIC_LIGHT_HEIGHT);
    point(px(12.), centered.round().min(lowest))
}
/// Room for the macOS traffic lights, as in Zed's `TRAFFIC_LIGHT_PADDING`.
const TRAFFIC_LIGHT_PADDING: f32 = 84.;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(
            &crate::keys::binding("cmd-o"),
            AddWorkspace,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-n"), NewChat, Some(KEY_CONTEXT)),
        // ⌘+ is ⌘= on most layouts; both work, as in Zed.
        KeyBinding::new(
            &crate::keys::binding("cmd-="),
            IncreaseTextSize,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-+"),
            IncreaseTextSize,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd--"),
            DecreaseTextSize,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-0"),
            ResetTextSize,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-w"), CloseChat, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-e"),
            ToggleDetails,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("escape", CancelRename, Some(RENAME_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-,"),
            OpenSettings,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-b"),
            ToggleLeftDock,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-r"),
            ToggleRightDock,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-r"),
            ReloadSessions,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-f"),
            SearchSessions,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-k"),
            OpenCommandPalette,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-p"),
            OpenQuickFile,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-o"),
            ToggleMissionControl,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new("ctrl-`", ToggleTerminal, Some(KEY_CONTEXT)),
        KeyBinding::new("up", PaletteUp, Some(crate::palette::PALETTE_CONTEXT)),
        KeyBinding::new("down", PaletteDown, Some(crate::palette::PALETTE_CONTEXT)),
        KeyBinding::new(
            "enter",
            PaletteConfirm,
            Some(crate::palette::PALETTE_CONTEXT),
        ),
        KeyBinding::new(
            "escape",
            PaletteClose,
            Some(crate::palette::PALETTE_CONTEXT),
        ),
        KeyBinding::new("escape", CloseSessionSearch, Some(search::SEARCH_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("alt-cmd-c"),
            ToggleSearchCase,
            Some(search::SEARCH_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("alt-cmd-w"),
            ToggleSearchWord,
            Some(search::SEARCH_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("alt-cmd-x"),
            ToggleSearchRegex,
            Some(search::SEARCH_CONTEXT),
        ),
    ]);
    #[cfg(target_os = "macos")]
    cx.bind_keys([
        KeyBinding::new("cmd-m", Minimize, Some(KEY_CONTEXT)),
        KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, Some(KEY_CONTEXT)),
    ]);
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([KeyBinding::new("f11", ToggleFullScreen, Some(KEY_CONTEXT))]);
    cx.bind_keys((1..=9).map(|index| {
        KeyBinding::new(
            &crate::keys::binding(&format!("cmd-{index}")),
            SelectSession { index },
            Some(KEY_CONTEXT),
        )
    }));
}

enum InstallationState {
    Checking,
    Ready(Installation),
    Failed(pi::CheckError),
}

/// The line with the pi version in the sidebar footer, for its hover button.
const PI_FOOTER_GROUP: &str = "pi-footer";

/// What a setup's pi is until its first check has run.
static CHECKING: InstallationState = InstallationState::Checking;

/// What the app knows about the pi of one setup (see `setups.rs`).
struct SetupState {
    installation: InstallationState,
    /// Available pi and extension updates (applied only on request).
    updates: pi_updates::Updates,
    update_check: pi_updates::CheckState,
    /// Plugins waiting for the check that is running.
    update_waiters: Vec<oneshot::Sender<()>>,
    _check_task: Task<()>,
    _updates_task: Task<()>,
}

impl SetupState {
    fn new() -> Self {
        Self {
            installation: InstallationState::Checking,
            updates: pi_updates::Updates::default(),
            update_check: pi_updates::CheckState::default(),
            update_waiters: Vec::new(),
            _check_task: Task::ready(()),
            _updates_task: Task::ready(()),
        }
    }
}

#[derive(PartialEq, Eq)]
enum SessionsState {
    NotLoaded,
    Loading,
    Loaded,
}

/// The tab on screen in the main area.
enum ShownTab {
    Settings,
    Search,
    MissionControl,
    File(PathBuf),
    Chat(Entity<ChatView>),
    None,
}

struct OpenFile {
    path: PathBuf,
    view: Entity<FileView>,
}

/// What a drag of a divider resizes: one of the docks or the file pane.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Resize {
    Dock(DockSide),
    FilePane,
}

/// One session line in the sidebar.
#[derive(Clone)]
struct SessionRow {
    id: ElementId,
    title: String,
    open_chat: Option<Entity<ChatView>>,
    workspace: PathBuf,
    file: Option<PathBuf>,
    /// "3h" for listed sessions.
    age: Option<String>,
    hidden: bool,
}

struct SessionMenu {
    row: SessionRow,
    position: Point<Pixels>,
}

struct Renaming {
    row: SessionRow,
    input: Entity<TextInput>,
}

impl Renaming {
    fn matches(&self, row: &SessionRow) -> bool {
        match (&self.row.file, &row.file) {
            (Some(left), Some(right)) => left == right,
            _ => self.row.open_chat.is_some() && self.row.open_chat == row.open_chat,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UpdatePopover {
    App,
    Pi,
    Extensions,
}

/// Text fields of the open Settings page (the other controls need no state).
struct SettingsPage {
    ui_font: Entity<TextInput>,
    code_font: Entity<TextInput>,
    /// Text and number fields of plugin settings, by settings.json key.
    plugin_fields: std::collections::HashMap<String, Entity<TextInput>>,
    /// The fields of each setup, by setup name and field.
    setup_fields: HashMap<String, Entity<TextInput>>,
    scroll: ScrollHandle,
}

struct OpenChat {
    view: Entity<ChatView>,
    _subscription: Subscription,
}

/// A project being dragged in the sidebar to reorder it; also its drag preview.
#[derive(Clone)]
struct DraggedWorkspace {
    path: PathBuf,
    name: SharedString,
    index: usize,
}

impl Render for DraggedWorkspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        h_flex()
            .gap(px(6.))
            .h(ui_px(26., cx))
            .px(px(8.))
            .rounded(px(5.))
            .bg(colors.elevated_surface_background)
            .border_1()
            .border_color(colors.border)
            .shadow_md()
            .child(
                Icon::new(IconName::Folder)
                    .size(IconSize::Small)
                    .color(Color::Muted),
            )
            .child(
                Label::new(self.name.clone())
                    .size(LabelSize::Small)
                    .weight(FontWeight::MEDIUM),
            )
    }
}

/// A session tab being dragged to reorder it; also its drag preview.
#[derive(Clone)]
struct DraggedTab {
    id: gpui::EntityId,
    title: SharedString,
    index: usize,
}

impl Render for DraggedTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        h_flex()
            .h(ui_px(26., cx))
            .max_w(px(220.))
            .px(px(10.))
            .rounded(px(5.))
            .bg(colors.elevated_surface_background)
            .border_1()
            .border_color(colors.border)
            .shadow_md()
            .child(
                Label::new(self.title.clone())
                    .size(LabelSize::Small)
                    .truncate(),
            )
    }
}

struct WorkspaceEntry {
    path: PathBuf,
    name: SharedString,
    expanded: bool,
    sessions: Vec<SessionSummary>,
    sessions_state: SessionsState,
    /// A listing is in flight; the previous list stays visible meanwhile.
    refreshing: bool,
    chats: Vec<OpenChat>,
    _load_task: Task<()>,
}

impl WorkspaceEntry {
    fn new(path: PathBuf, expanded: bool) -> Self {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        Self {
            path,
            name: name.into(),
            expanded,
            sessions: Vec::new(),
            sessions_state: SessionsState::NotLoaded,
            refreshing: false,
            chats: Vec::new(),
            _load_task: Task::ready(()),
        }
    }

    fn has_running_chat(&self, cx: &App) -> bool {
        self.chats
            .iter()
            .any(|chat| chat.view.read(cx).is_running())
    }
}

pub struct HubView {
    workspaces: Vec<WorkspaceEntry>,
    active_chat: Option<Entity<ChatView>>,
    /// The pi of each setup; the default setup has the key `None`.
    setups: HashMap<SetupKey, SetupState>,
    /// The project that was used last. While no session is in view, the
    /// footer and the main area show the pi of its setup.
    last_project: Option<PathBuf>,
    /// Message bar above the main area; the color picks its style.
    notice: Option<(String, Color)>,
    /// Session whose lease check is in flight; its row shows a spinner.
    opening_session: Option<PathBuf>,
    state_path: Option<PathBuf>,
    /// Workspace from the command line or an open link, and the session to
    /// open in it (a new one when absent), started once pi is verified.
    pending_open: Option<(PathBuf, Option<PathBuf>)>,
    focus_active_chat: bool,
    /// Mouse went down in the title bar; the next move starts a window drag.
    title_bar_drag_pending: bool,
    /// Hidden from the sidebar by the user (app state, pi's files untouched).
    hidden_sessions: HashSet<PathBuf>,
    /// Workspaces whose hidden sessions are shown for now.
    show_hidden: HashSet<PathBuf>,
    session_menu: Option<SessionMenu>,
    /// Linux has no menu bar: Settings, updates and Quit live in this menu,
    /// opened from the title bar. Holds where it opens.
    app_menu: Option<Point<Pixels>>,
    /// Session actions dropdown opened from the active session breadcrumb.
    chat_actions_menu: Option<Point<Pixels>>,
    /// Tracks whether the app window currently has OS focus (for notifications).
    window_active: bool,
    renaming: Option<Renaming>,
    /// Sessions being renamed through a short-lived pi process.
    renaming_sessions: HashSet<PathBuf>,
    /// ⌘ is held: the tabs show ⌘1…⌘9.
    command_held: bool,
    sidebar_scroll: ScrollHandle,
    /// The Settings tab, once opened: it stays in the tab bar, with its
    /// fields and scroll position, until it is closed.
    settings_page: Option<SettingsPage>,
    /// The Settings tab is the one on screen.
    settings_active: bool,
    /// Model providers on the Settings page (logging pi in), once opened.
    providers: Option<login::Providers>,
    /// `/login` asked for the providers; `Some(None)` without a provider.
    pending_login: Option<Option<String>>,
    /// Session search (⌘⇧F); kept when hidden, so it comes back as it was.
    search: Option<search::SearchPage>,
    /// The search page replaces the main area.
    search_open: bool,
    /// Mission Control overview (⌘⇧O) showing all running/waiting agents.
    mission_control: mission_control::MissionControlPage,
    mission_control_open: bool,
    /// Command Palette (⌘K) and Quick File Open (⌘P) floating overlay.
    palette: Option<crate::palette::CommandPalette>,
    /// Extensions, skills, MCP servers, and local model status shown in Settings.
    resources: resources_page::ResourcesState,
    /// Cached linked git worktree metadata per workspace path (loaded off-thread).
    worktree_cache: HashMap<PathBuf, Option<crate::worktree::WorktreeInfo>>,
    /// Worktree actions popover opened from the title-bar worktree badge.
    worktree_menu: Option<worktree_ui::WorktreeMenu>,
    /// Files opened from the Files panel; each keeps its tab until closed.
    file_tabs: Vec<OpenFile>,
    /// Files sit in the main tab bar or in a pane of their own.
    file_tabs_placement: FileTabsPlacement,
    /// Width the file pane was dragged to, in pixels; `None` splits the room
    /// beside the docks equally with the main column.
    file_pane_width: Option<f32>,
    /// The file tab on screen, if any.
    active_file: Option<PathBuf>,
    focus_active_file: bool,
    /// A session opened from search: scroll to this line once it is shown.
    pending_reveal: Option<(PathBuf, String)>,
    docks: Docks,
    diff_panel: Entity<DiffPanel>,
    files_panel: Entity<FilesPanel>,
    terminal_panel: Entity<crate::terminal::TerminalPanel>,
    /// Right-click menu of a side panel.
    panel_menu: Option<PanelMenu>,
    /// Right-click on a project: which setup it runs on.
    project_menu: Option<setups_page::ProjectMenu>,
    /// A divider is being dragged.
    resizing: Option<Resize>,
    /// The chat the panels last followed; they catch up in the next render.
    panels_follow: Option<gpui::EntityId>,
    /// Tab order set by dragging; open sessions missing here go last.
    tab_order: Vec<gpui::EntityId>,

    update_popover: Option<UpdatePopover>,
    update_popover_closed_at: Option<std::time::Instant>,
    /// What `pi update` is doing right now.
    pi_updating: Option<String>,
    /// The setup whose providers Settings shows and logs in to.
    providers_setup: SetupKey,
    /// `pi_setups` as the app last acted on it, to see what an edit changed.
    known_setups: Vec<PiSetup>,
    focus_handle: FocusHandle,
    plugins: Entity<PluginRegistry>,
    _plugin_subscriptions: Vec<Subscription>,
    _prompt_task: Task<()>,
    _open_task: Task<()>,
    /// The projects whose pi is checked before their open sessions get a
    /// fresh one.
    reloading: HashSet<PathBuf>,
    _save_task: Task<()>,
    animation: AnimationTicker,
}

impl HubView {
    pub fn new(
        initial_workspace: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // "theme": "system" follows the system light and dark mode.
        cx.observe_window_appearance(window, |_, window, cx| {
            settings::apply_theme_for(window.appearance(), cx)
        })
        .detach();
        // The page shows the current values; refresh fields not being edited.
        cx.observe_global::<Settings>(|this: &mut Self, cx| {
            if let Some(page) = &this.settings_page {
                let settings = Settings::get(cx).clone();
                for (key, input) in &page.plugin_fields {
                    let Some(setting) = this.plugins.read(cx).setting(key).cloned() else {
                        continue;
                    };
                    let value = setting.text(&setting.value(&settings));
                    input.update(cx, |input, cx| {
                        if input.text() != value {
                            input.set_text(value, cx);
                        }
                    });
                }
                for (input, value) in [
                    (page.ui_font.clone(), settings.ui_font_family),
                    (page.code_font.clone(), settings.buffer_font_family),
                ] {
                    input.update(cx, |input, cx| {
                        if input.text() != value {
                            input.set_text(value, cx);
                        }
                    });
                }
            }
            let placement = Settings::get(cx).file_tabs;
            if this.file_tabs_placement != placement {
                this.file_tabs_placement = placement;
                this.apply_file_tabs_placement(cx);
            }
            if Settings::get(cx).pi_setups != this.known_setups {
                this.setups_changed(cx);
            }
            this.ensure_setup_fields(cx);
            cx.notify();
        })
        .detach();
        // Installed or updated pi in a terminal? Coming back checks again.
        cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if !window.is_window_active() {
                return;
            }
            let failed: Vec<SetupKey> = this
                .setups
                .iter()
                .filter(|(_, setup)| matches!(setup.installation, InstallationState::Failed(_)))
                .map(|(key, _)| key.clone())
                .collect();
            for key in failed {
                this.check_setup(key, cx);
            }
        })
        .detach();
        let state_path = state_file_path();
        let expanded = state_path.as_deref().is_some_and(load_expand_details);
        cx.set_global(DetailsExpanded { expanded });
        cx.set_global(TreePreviewHeight(
            state_path.as_deref().and_then(load_tree_preview_height),
        ));
        // Set when a drag of the preview in a session tree ends.
        cx.observe_global::<TreePreviewHeight>(|this: &mut Self, cx| this.save(cx))
            .detach();
        // Another language: the fields that are open say so too.
        cx.observe_global::<crate::i18n::UserLanguages>(|this: &mut Self, cx| {
            if let Some(providers) = &this.providers {
                providers.filter.update(cx, |filter, cx| {
                    filter.set_placeholder(t!("login-filter-placeholder"), cx)
                });
            }
            if let Some(search) = &this.search {
                search.input.update(cx, |input, cx| {
                    input.set_placeholder(t!("search-placeholder"), cx)
                });
            }
            cx.notify();
        })
        .detach();
        let plugins = cx.new(|cx| PluginRegistry::new(KEY_CONTEXT, cx));
        let plugin_subscriptions = vec![
            cx.subscribe(&plugins, Self::on_plugin_event),
            // Plugin statuses live in the title bar.
            cx.observe(&plugins, |this, _, cx| {
                // Plugins load after the window opens; their fields may be new.
                this.ensure_plugin_fields(cx);
                cx.notify();
            }),
            // The update chip lives in the title bar; manual checks report here.
            cx.observe(&AutoUpdater::global(cx), |this, updater, cx| {
                let result = updater.update(cx, |updater, _| updater.take_manual_result());
                if let Some(result) = result {
                    let current = updater.read(cx).current_version();
                    this.notice = match result {
                        UpdateStatus::UpToDate | UpdateStatus::Idle => {
                            Some((t!("hub-up-to-date", version = current), Color::Default))
                        }
                        UpdateStatus::Available(version) => Some((
                            t!("hub-update-available", version = version),
                            Color::Default,
                        )),
                        UpdateStatus::Ready(version) => {
                            Some((t!("hub-update-ready", version = version), Color::Default))
                        }
                        UpdateStatus::Failed(error) => {
                            Some((t!("hub-update-failed", error = error), Color::Warning))
                        }
                        UpdateStatus::Checking | UpdateStatus::Downloading(_) => None,
                    };
                }
                cx.notify();
            }),
        ];
        let docks = state_path.as_deref().map(load_docks).unwrap_or_default();
        let file_pane_width = state_path.as_deref().and_then(load_file_pane_width);
        let diff_panel = cx.new(DiffPanel::new);
        cx.subscribe(
            &diff_panel,
            |this: &mut Self, _, event: &DiffEvent, cx| match event {
                DiffEvent::OpenFile { path, line } => {
                    this.open_file(path.clone(), cx);
                    if let Some(line) = *line
                        && let Some(tab) = this.file_tabs.iter().find(|tab| tab.path == *path)
                    {
                        tab.view.update(cx, |view, cx| view.go_to_line(line, cx));
                    }
                }
                DiffEvent::AskAgent(prompt) => {
                    if let Some(chat) = this.active_chat.clone() {
                        let prompt = prompt.clone();
                        chat.update(cx, |chat, cx| chat.send_or_queue_prompt(prompt, cx));
                        this.activate(chat, cx);
                    }
                }
                DiffEvent::Changed => {
                    this.refresh_files(cx);
                    this.refresh_visible_file_changes(cx);
                }
            },
        )
        .detach();
        let files_panel = cx.new(FilesPanel::new);
        let terminal_panel = cx.new(crate::terminal::TerminalPanel::new);
        cx.subscribe(
            &files_panel,
            |this: &mut Self, _, event: &FilesEvent, cx| match event {
                FilesEvent::InsertPath(path) => {
                    if let Some(chat) = this.active_chat.clone() {
                        let edit = PluginEvent::ComposerInsert {
                            text: format!("{path} "),
                            replace_last: false,
                            space_before: true,
                        };
                        chat.update(cx, |chat, cx| chat.apply_plugin_edit(&edit, cx));
                        // The session may wait behind a file tab: show the
                        // message the path went into.
                        this.activate(chat, cx);
                    }
                }
                FilesEvent::OpenFile(path) => this.open_file(path.clone(), cx),
            },
        )
        .detach();
        // Changes made in an editor show up when coming back to the app.
        cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            this.window_active = window.is_window_active();
            if this.window_active {
                this.refresh_visible_panels(cx);
            }
        })
        .detach();
        let mut this = Self {
            workspaces: Vec::new(),
            active_chat: None,
            setups: HashMap::new(),
            last_project: None,
            notice: None,
            opening_session: None,
            state_path,
            pending_open: None,
            focus_active_chat: false,
            title_bar_drag_pending: false,
            hidden_sessions: HashSet::new(),
            show_hidden: HashSet::new(),
            session_menu: None,
            app_menu: None,
            chat_actions_menu: None,
            window_active: window.is_window_active(),
            renaming: None,
            renaming_sessions: HashSet::new(),
            command_held: false,
            sidebar_scroll: ScrollHandle::new(),
            settings_page: None,
            settings_active: false,
            providers: None,
            pending_login: None,
            search: None,
            search_open: false,
            mission_control: mission_control::MissionControlPage::default(),
            mission_control_open: false,
            palette: None,
            resources: resources_page::ResourcesState::default(),
            worktree_cache: HashMap::new(),
            worktree_menu: None,
            file_tabs: Vec::new(),
            file_tabs_placement: Settings::get(cx).file_tabs,
            file_pane_width,
            active_file: None,
            focus_active_file: false,
            pending_reveal: None,
            docks,
            diff_panel,
            files_panel,
            terminal_panel,
            panel_menu: None,
            project_menu: None,
            resizing: None,
            panels_follow: None,
            tab_order: Vec::new(),

            update_popover: None,
            update_popover_closed_at: None,
            pi_updating: None,
            providers_setup: None,
            known_setups: Settings::get(cx).pi_setups.clone(),
            focus_handle: cx.focus_handle(),
            plugins,
            _plugin_subscriptions: plugin_subscriptions,
            _prompt_task: Task::ready(()),
            _open_task: Task::ready(()),
            reloading: HashSet::new(),
            _save_task: Task::ready(()),
            animation: AnimationTicker::default(),
        };

        // The state file is tiny; reading it before the first frame avoids an
        // empty flash. Project folders are not touched here: they may need a
        // macOS permission prompt, which must not block startup.
        for (path, expanded) in this
            .state_path
            .as_deref()
            .map(load_state)
            .unwrap_or_default()
        {
            this.workspaces.push(WorkspaceEntry::new(path, expanded));
        }
        this.hidden_sessions = this
            .state_path
            .as_deref()
            .map(load_hidden_sessions)
            .unwrap_or_default();
        if let Some(path) = initial_workspace {
            this.add_workspace(path.clone(), cx);
            this.pending_open = Some((path, None));
            this.save(cx);
        }
        this.publish_projects(cx);
        let expanded: Vec<PathBuf> = this
            .workspaces
            .iter()
            .filter(|entry| entry.expanded)
            .map(|entry| entry.path.clone())
            .collect();
        for path in expanded {
            this.load_sessions(&path, cx);
        }
        this.check_installation(cx);
        let updated_from =
            AutoUpdater::global(cx).update(cx, |updater, _| updater.take_updated_from());
        if let Some(previous) = updated_from {
            this.notice = Some((
                t!(
                    "hub-updated",
                    version = env!("CARGO_PKG_VERSION"),
                    previous = previous
                ),
                Color::Default,
            ));
        }
        this
    }

    fn restart_to_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let running = self
            .workspaces
            .iter()
            .filter(|entry| entry.has_running_chat(cx))
            .count();
        let updater = AutoUpdater::global(cx);
        if running == 0 {
            updater.update(cx, |updater, cx| updater.restart_to_update(cx));
            return;
        }
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &t!("hub-restart-question"),
            Some(&t!("hub-restart-about")),
            &[t!("hub-restart").as_str(), t!("hub-cancel").as_str()],
            cx,
        );
        cx.spawn(async move |_, cx| {
            if answer.await.ok() == Some(0) {
                updater
                    .update(cx, |updater, cx| updater.restart_to_update(cx))
                    .ok();
            }
        })
        .detach();
    }

    fn open_chats(&self) -> Vec<Entity<ChatView>> {
        self.workspaces
            .iter()
            .flat_map(|entry| entry.chats.iter().map(|chat| chat.view.clone()))
            .collect()
    }

    /// ⌘⇧R: every open session of the project in view gets a fresh pi, so
    /// an updated pi, extensions, skills and settings take effect without
    /// reopening each one. Other projects keep working.
    fn reload_sessions(&mut self, _: &ReloadSessions, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(project) = self.viewed_project(cx) {
            self.reload_project_sessions(Some(project), window, cx);
        }
    }

    /// The same for every project (File → Reload All Sessions).
    fn reload_all_sessions(
        &mut self,
        _: &ReloadAllSessions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reload_project_sessions(None, window, cx);
    }

    /// ⌘+ / ⌘− make the messages and the code in them a point bigger or
    /// smaller together, so code keeps its size next to the text; ⌘0 goes
    /// back to the default sizes. Saved in settings.json like the steppers
    /// on the Settings page. The interface size (`ui_font_scale`) stays.
    fn change_text_size(&mut self, step: Option<f32>, cx: &mut Context<Self>) {
        let current = Settings::get(cx);
        let defaults = Settings::default();
        let (text, code) = match step {
            Some(step) => (
                (current.agent_font_size + step)
                    .clamp(settings::MIN_FONT_SIZE, settings::MAX_FONT_SIZE),
                (current.buffer_font_size + step)
                    .clamp(settings::MIN_FONT_SIZE, settings::MAX_FONT_SIZE),
            ),
            None => (defaults.agent_font_size, defaults.buffer_font_size),
        };
        if text != current.agent_font_size {
            settings::set(cx, "agent_font_size", json!(text as u64));
        }
        if code != Settings::get(cx).buffer_font_size {
            settings::set(cx, "buffer_font_size", json!(code as u64));
        }
    }

    /// The open sessions of `project`, or of every project.
    fn chats_of(&self, project: Option<&Path>) -> Vec<Entity<ChatView>> {
        self.workspaces
            .iter()
            .filter(|entry| project.is_none_or(|project| entry.path == project))
            .flat_map(|entry| entry.chats.iter().map(|chat| chat.view.clone()))
            .collect()
    }

    /// Asks first when pi is working in a session that would be restarted.
    fn reload_project_sessions(
        &mut self,
        project: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let chats = self.chats_of(project.as_deref());
        let busy = match &project {
            Some(project) => self.reloading.contains(project),
            None => !self.reloading.is_empty(),
        };
        if chats.is_empty() || busy {
            return;
        }
        let running = chats
            .iter()
            .filter(|chat| chat.read(cx).is_running())
            .count();
        if running == 0 {
            self.restart_sessions(project, cx);
            return;
        }
        let question = t!("hub-reload-question", count = running);
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &question,
            Some(&t!("hub-restart-about")),
            &[t!("hub-reload").as_str(), t!("hub-cancel").as_str()],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await.ok() == Some(0) {
                this.update(cx, |this, cx| this.restart_sessions(project, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// Checks pi again (it may have been updated), then restarts the open
    /// sessions of `project`, or of every project, with it. Each setup is
    /// checked once.
    fn restart_sessions(&mut self, project: Option<PathBuf>, cx: &mut Context<Self>) {
        let projects = self
            .workspaces
            .iter()
            .filter(|entry| {
                project
                    .as_ref()
                    .is_none_or(|project| *project == entry.path)
            })
            .map(|entry| entry.path.clone())
            .collect();
        self.restart_projects(projects, true, cx);
    }

    /// The projects that run on the setup `key`.
    fn projects_on(&self, key: &SetupKey, cx: &App) -> Vec<PathBuf> {
        self.workspaces
            .iter()
            .filter(|entry| self.setup_key(&entry.path, cx) == *key)
            .map(|entry| entry.path.clone())
            .collect()
    }

    /// Restarts the open sessions of `projects` once their pi is checked.
    /// `announce` says how many restarted; callers with a message of their
    /// own pass false, so it is not replaced.
    fn restart_projects(&mut self, projects: Vec<PathBuf>, announce: bool, cx: &mut Context<Self>) {
        let mut by_setup: Vec<(SetupKey, Vec<PathBuf>)> = Vec::new();
        for entry in &self.workspaces {
            if entry.chats.is_empty() || !projects.contains(&entry.path) {
                continue;
            }
            let key = self.setup_key(&entry.path, cx);
            match by_setup.iter_mut().find(|(known, _)| *known == key) {
                Some((_, projects)) => projects.push(entry.path.clone()),
                None => by_setup.push((key, vec![entry.path.clone()])),
            }
        }
        for (key, projects) in by_setup {
            self.reloading.extend(projects.iter().cloned());
            let launch = Settings::get(cx).launch(&key);
            let check = cx.background_spawn(async move { pi::check_installation(&launch) });
            cx.spawn(async move |this, cx| {
                let result = check.await;
                this.update(cx, |this, cx| {
                    for project in &projects {
                        this.reloading.remove(project);
                    }
                    match result {
                        Ok(installation) => {
                            eprintln!(
                                "pi-gpui: reloading open sessions with pi {}",
                                installation.version
                            );
                            this.set_installation(
                                &key,
                                InstallationState::Ready(installation.clone()),
                                cx,
                            );
                            let chats: Vec<Entity<ChatView>> = projects
                                .iter()
                                .flat_map(|project| this.chats_of(Some(project)))
                                .collect();
                            for chat in &chats {
                                chat.update(cx, |chat, cx| chat.restart(installation.clone(), cx));
                            }
                            if announce {
                                this.notice =
                                    Some((t!("hub-reloaded", count = chats.len()), Color::Default));
                            }
                            this.check_pi_updates(&key, CheckReason::PiChanged, cx);
                        }
                        Err(error) => {
                            eprintln!("pi-gpui: {error}");
                            this.set_installation(&key, InstallationState::Failed(error), cx);
                        }
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    // The pi of each setup.

    /// `pi_setups` was edited, in Settings or in the file. Checks the pi of
    /// the setups that changed and moves the affected projects over: open
    /// sessions restart, unless pi is working in one of them.
    fn setups_changed(&mut self, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.known_setups, Settings::get(cx).pi_setups.clone());
        let new = self.known_setups.clone();
        let launch_in = |setups: &[PiSetup], key: &SetupKey| {
            setups::named(setups, key).map(|setup| setup.launch.clone())
        };

        // Setups that are new or run pi differently get checked; those
        // that are gone are forgotten.
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(new.iter().map(|setup| Some(setup.name.clone())));
        self.setups.retain(|key, _| keys.contains(key));
        for key in &keys {
            if !self.setups.contains_key(key) || launch_in(&old, key) != launch_in(&new, key) {
                self.check_setup(key.clone(), cx);
            }
        }
        // The providers are those of one agent directory: list them again
        // when it changed, but leave a login in progress alone otherwise.
        let providers_changed = !keys.contains(&self.providers_setup)
            || launch_in(&old, &self.providers_setup) != launch_in(&new, &self.providers_setup);
        if !keys.contains(&self.providers_setup) {
            self.providers_setup = None;
        }
        if providers_changed {
            self.providers = None;
            if self.settings_page.is_some() {
                self.ensure_providers(cx);
            }
        }

        // A project runs differently when it moved to another setup or its
        // setup changed.
        let runs = |setups: &[PiSetup], project: &Path| {
            setups::of_project(setups, project)
                .map(|setup| (setup.name.clone(), setup.launch.clone()))
        };
        let mut moved = Vec::new();
        let mut busy = Vec::new();
        for entry in &self.workspaces {
            if runs(&old, &entry.path) == runs(&new, &entry.path) || entry.chats.is_empty() {
                continue;
            }
            if entry.has_running_chat(cx) {
                busy.push(entry.name.to_string());
            } else {
                moved.push(entry.path.clone());
            }
        }
        if !moved.is_empty() {
            // The notice about busy projects stays.
            self.restart_projects(moved, busy.is_empty(), cx);
        }
        if !busy.is_empty() {
            self.notice = Some((
                t!("setups-reload-to-apply", projects = busy.join(", ")),
                Color::Warning,
            ));
        }
        // Sessions are listed from the folders of every setup.
        let listed: Vec<PathBuf> = self
            .workspaces
            .iter()
            .filter(|entry| entry.sessions_state != SessionsState::NotLoaded)
            .map(|entry| entry.path.clone())
            .collect();
        for path in listed {
            self.load_sessions(&path, cx);
        }
        cx.notify();
    }

    /// The setup `project` runs on: its name, or `None` for the default one.
    fn setup_key(&self, project: &Path, cx: &App) -> SetupKey {
        Settings::get(cx).setup_key(project)
    }

    /// The project in view: the one of the session in the main area, else
    /// the one that was used last.
    fn viewed_project(&self, cx: &App) -> Option<PathBuf> {
        self.active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf())
            .or_else(|| self.last_project.clone())
    }

    /// The setup the footer, the setup screen and the update buttons are
    /// about: that of the project in view.
    fn viewed_setup(&self, cx: &App) -> SetupKey {
        self.viewed_project(cx)
            .and_then(|project| self.setup_key(&project, cx))
    }

    fn installation_of(&self, key: &SetupKey) -> &InstallationState {
        self.setups
            .get(key)
            .map_or(&CHECKING, |setup| &setup.installation)
    }

    /// The pi of the setup in view.
    fn installation(&self, cx: &App) -> &InstallationState {
        self.installation_of(&self.viewed_setup(cx))
    }

    /// The updates found for the setup in view.
    fn pi_updates(&self, cx: &App) -> pi_updates::Updates {
        self.setups
            .get(&self.viewed_setup(cx))
            .map(|setup| setup.updates.clone())
            .unwrap_or_default()
    }

    fn set_installation(&mut self, key: &SetupKey, state: InstallationState, cx: &mut App) {
        self.setups
            .entry(key.clone())
            .or_insert_with(SetupState::new)
            .installation = state;
        // The app only updates itself to a release that supports every pi
        // in use, so the updater hears about the oldest one.
        let in_use = self.setups_in_use(cx);
        let oldest = self
            .setups
            .iter()
            .filter(|(key, _)| in_use.contains(key))
            .filter_map(|(_, setup)| match &setup.installation {
                InstallationState::Ready(installation) => Some(installation.version),
                _ => None,
            })
            .min();
        if let Some(version) = oldest {
            AutoUpdater::global(cx).update(cx, |updater, _| updater.set_pi_version(version));
        }
    }

    /// The setups that projects run on; the default one when there is no
    /// project yet.
    fn setups_in_use(&self, cx: &App) -> Vec<SetupKey> {
        let mut keys: Vec<SetupKey> = Vec::new();
        for entry in &self.workspaces {
            let key = self.setup_key(&entry.path, cx);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.is_empty() {
            keys.push(None);
        }
        keys
    }

    fn toggle_details(&mut self, _: &ToggleDetails, _: &mut Window, cx: &mut Context<Self>) {
        let expanded = !cx.global::<DetailsExpanded>().expanded;
        cx.set_global(DetailsExpanded { expanded });
        self.save(cx);
        cx.notify();
    }

    fn on_plugin_event(
        &mut self,
        _: Entity<PluginRegistry>,
        event: &PluginEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            PluginEvent::Notify { message, color } => {
                self.notice = Some((message.clone(), *color));
                cx.notify();
            }
            PluginEvent::Request(request) => self.handle_plugin_request(request.clone(), cx),
            PluginEvent::ComposerInsert { .. } | PluginEvent::ComposerSetText(_) => {
                match &self.active_chat {
                    Some(chat) => chat.update(cx, |chat, cx| chat.apply_plugin_edit(event, cx)),
                    None => {
                        self.notice =
                            Some((t!("hub-plugin-needs-session").to_string(), Color::Warning));
                        cx.notify();
                    }
                }
            }
        }
    }

    fn run_plugin_command(
        &mut self,
        action: &RunPluginCommand,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let context = match &self.active_chat {
            Some(chat) => {
                let chat = chat.read(cx);
                CommandContext {
                    workspace: Some(chat.workspace().to_path_buf()),
                    session: chat.session_file().map(Path::to_path_buf),
                }
            }
            None => CommandContext::default(),
        };
        self.plugins.update(cx, |registry, cx| {
            registry.run_command(&action.command, context, cx)
        });
    }

    /// Checks the pi of every setup: the default one and those of
    /// `pi_setups`. A setup that is gone from the settings is forgotten.
    fn check_installation(&mut self, cx: &mut Context<Self>) {
        let mut keys: Vec<SetupKey> = vec![None];
        keys.extend(
            Settings::get(cx)
                .pi_setups
                .iter()
                .map(|setup| Some(setup.name.clone())),
        );
        self.setups.retain(|key, _| keys.contains(key));
        for key in keys {
            self.check_setup(key, cx);
        }
    }

    /// Finds the pi of one setup and reads its version.
    fn check_setup(&mut self, key: SetupKey, cx: &mut Context<Self>) {
        let launch = Settings::get(cx).launch(&key);
        let check = cx.background_spawn(async move { pi::check_installation(&launch) });
        // Sessions start once plugins are known, so pi gets their extensions.
        // Reading a plugin folder can wait on a macOS permission prompt; do
        // not hold the sessions for that.
        let plugins_loaded = self.plugins.read(cx).loaded();
        let patience = cx.background_executor().timer(PLUGIN_LOAD_PATIENCE);
        let task = cx.spawn({
            let key = key.clone();
            async move |this, cx| {
                let result = check.await;
                futures::future::select(Box::pin(plugins_loaded), Box::pin(patience)).await;
                this.update(cx, |this, cx| {
                    match result {
                        Ok(installation) => {
                            eprintln!(
                                "pi-gpui: using pi {} from {}{}",
                                installation.version,
                                installation.executable.display(),
                                key.as_ref()
                                    .map(|name| format!(" for the setup {name}"))
                                    .unwrap_or_default()
                            );
                            this.set_installation(&key, InstallationState::Ready(installation), cx);
                            this.check_pi_updates(&key, CheckReason::PiChanged, cx);
                            // Settings asked this pi for its providers too early.
                            if this.providers_setup == key && this.providers.is_some() {
                                this.refresh_providers(cx);
                            }
                            // What was waiting for this pi to be known.
                            let waiting = this
                                .pending_open
                                .as_ref()
                                .is_some_and(|(path, _)| this.setup_key(path, cx) == key);
                            if waiting {
                                match this.pending_open.take() {
                                    Some((path, Some(session))) => {
                                        this.open_session(&path, session, cx)
                                    }
                                    Some((path, None)) => this.start_chat(&path, None, cx),
                                    None => {}
                                }
                            }
                        }
                        Err(error) => {
                            eprintln!("pi-gpui: {error}");
                            this.set_installation(&key, InstallationState::Failed(error), cx);
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
        });
        let setup = self.setups.entry(key).or_insert_with(SetupState::new);
        setup.installation = InstallationState::Checking;
        setup._check_task = task;
        cx.notify();
    }

    fn entry_mut(&mut self, workspace: &Path) -> Option<&mut WorkspaceEntry> {
        self.workspaces
            .iter_mut()
            .find(|entry| entry.path == workspace)
    }

    /// Handles a `pi-gpui://open` link (see `open_url.rs`): adds the project
    /// and opens the session, or a new one when the link names none.
    pub fn open_url(&mut self, url: &str, cx: &mut Context<Self>) {
        let request = crate::open_url::parse(url);
        let Some(workspace) = request
            .as_ref()
            .and_then(|request| platform::canonical(Path::new(&request.workspace)).ok())
            .filter(|path| path.is_dir())
        else {
            self.notice = Some((t!("hub-link-no-project", url = url), Color::Warning));
            cx.notify();
            return;
        };
        let session = request
            .and_then(|request| request.session)
            .map(PathBuf::from)
            .filter(|path| path.is_file());
        self.add_workspace(workspace.clone(), cx);
        self.save(cx);
        let key = self.setup_key(&workspace, cx);
        if matches!(self.installation_of(&key), InstallationState::Checking) {
            self.pending_open = Some((workspace, session));
            cx.notify();
            return;
        }
        match session {
            Some(session) => self.open_session(&workspace, session, cx),
            None => self.start_chat(&workspace, None, cx),
        }
    }

    fn add_workspace(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let path = platform::canonical(&path).unwrap_or(path);
        if let Some(entry) = self.entry_mut(&path) {
            entry.expanded = true;
        } else {
            self.workspaces
                .push(WorkspaceEntry::new(path.clone(), true));
        }
        self.load_sessions(&path, cx);
        self.inspect_worktree_async(path, cx);
    }

    fn prompt_add_workspace(&mut self, _: &AddWorkspace, _: &mut Window, cx: &mut Context<Self>) {
        // On macOS our own picker reuses one panel; gpui's builds a new one each
        // time and blocks the main thread while doing it.
        #[cfg(target_os = "macos")]
        let picker = platform::pick_folders(t!("hub-add"));
        #[cfg(not(target_os = "macos"))]
        let picker = {
            let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
                files: false,
                directories: true,
                multiple: true,
                prompt: Some(t!("hub-add").into()),
            });
            async move {
                match paths.await {
                    Ok(Ok(paths)) => Ok(paths),
                    Ok(Err(error)) => Err(error.to_string()),
                    Err(_) => Ok(None),
                }
            }
        };
        self._prompt_task = cx.spawn(async move |this, cx| {
            let selection = picker.await;
            this.update(cx, |this, cx| {
                match selection {
                    Ok(Some(paths)) => {
                        for path in paths {
                            this.add_workspace(path, cx);
                        }
                        this.save(cx);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        this.notice =
                            Some((t!("hub-picker-failed", error = error), Color::Warning));
                    }
                }
                cx.notify();
            })
            .ok();
        });
    }

    fn remove_workspace(&mut self, workspace: &Path, cx: &mut Context<Self>) {
        let Some(index) = self
            .workspaces
            .iter()
            .position(|entry| entry.path == workspace)
        else {
            return;
        };
        if self.workspaces[index].has_running_chat(cx) {
            self.notice = Some((
                t!(
                    "hub-project-still-running",
                    project = self.workspaces[index].name
                ),
                Color::Warning,
            ));
            cx.notify();
            return;
        }
        // Dropping the chats closes their pi processes. Session files stay untouched.
        let removed = self.workspaces.remove(index);
        for chat in &removed.chats {
            let handle = chat.view.read(cx).handle().to_string();
            self.plugins
                .update(cx, |registry, cx| registry.session_closed(&handle, cx));
            chat.view
                .update(cx, |chat, cx| chat.discard_unsent_session(cx));
        }
        if let Some(active) = &self.active_chat
            && removed.chats.iter().any(|chat| chat.view == *active)
        {
            self.active_chat = None;
        }
        self.save(cx);
        cx.notify();
    }

    /// Moves a project to `target`'s place in the sidebar, like Zed does for
    /// dragged worktrees.
    fn move_workspace(&mut self, workspace: &Path, target: usize, cx: &mut Context<Self>) {
        let Some(from) = self
            .workspaces
            .iter()
            .position(|entry| entry.path == workspace)
        else {
            return;
        };
        let target = target.min(self.workspaces.len() - 1);
        if from == target {
            return;
        }
        let entry = self.workspaces.remove(from);
        self.workspaces.insert(target, entry);
        self.save(cx);
        cx.notify();
    }

    fn toggle_workspace(&mut self, workspace: &Path, cx: &mut Context<Self>) {
        let Some(entry) = self.entry_mut(workspace) else {
            return;
        };
        entry.expanded = !entry.expanded;
        let needs_load = entry.expanded && entry.sessions_state == SessionsState::NotLoaded;
        if needs_load {
            self.load_sessions(workspace, cx);
        }
        self.save(cx);
        cx.notify();
    }

    fn load_sessions(&mut self, workspace: &Path, cx: &mut Context<Self>) {
        let path = workspace.to_path_buf();
        let listing = cx.background_spawn({
            let path = path.clone();
            async move { sessions::list_sessions(&path, SESSIONS_PER_WORKSPACE) }
        });
        let task = cx.spawn(async move |this, cx| {
            let summaries = listing.await;
            this.update(cx, |this, cx| {
                if let Some(entry) = this.entry_mut(&path) {
                    entry.sessions = summaries;
                    entry.sessions_state = SessionsState::Loaded;
                    entry.refreshing = false;
                    cx.notify();
                }
            })
            .ok();
        });
        if let Some(entry) = self.entry_mut(workspace) {
            if entry.sessions_state == SessionsState::NotLoaded {
                entry.sessions_state = SessionsState::Loading;
            }
            entry.refreshing = true;
            // Replacing the task cancels an older, possibly stale listing.
            entry._load_task = task;
        }
    }

    fn new_chat(&mut self, _: &NewChat, _: &mut Window, cx: &mut Context<Self>) {
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf())
            .or_else(|| self.workspaces.first().map(|entry| entry.path.clone()));
        match workspace {
            Some(workspace) => self.start_chat(&workspace, None, cx),
            None => {
                self.notice = Some((t!("hub-add-a-project-first"), Color::Warning));
                cx.notify();
            }
        }
    }

    /// Activates an already open chat for `session`, otherwise starts pi on it
    /// unless pi-gui currently holds the session.
    fn open_session(&mut self, workspace: &Path, session: PathBuf, cx: &mut Context<Self>) {
        let existing = self.entry_mut(workspace).and_then(|entry| {
            entry
                .chats
                .iter()
                .find(|chat| chat.view.read(cx).session_file() == Some(session.as_path()))
                .map(|chat| chat.view.clone())
        });
        if let Some(view) = existing {
            self.activate(view, cx);
            return;
        }

        self.opening_session = Some(session.clone());
        cx.notify();
        let workspace = workspace.to_path_buf();
        let lease = cx.background_spawn({
            let session = session.clone();
            async move { sessions::foreign_lease_holder(&session) }
        });
        self._open_task = cx.spawn(async move |this, cx| {
            let holder = lease.await;
            this.update(cx, |this, cx| {
                this.opening_session = None;
                match holder {
                    Some(holder) => {
                        this.notice =
                            Some((t!("hub-open-elsewhere", holder = holder), Color::Warning));
                        cx.notify();
                    }
                    None => this.start_chat(&workspace, Some(session), cx),
                }
            })
            .ok();
        });
    }

    fn start_chat(&mut self, workspace: &Path, session: Option<PathBuf>, cx: &mut Context<Self>) {
        self.start_chat_with(workspace, session, true, cx);
    }

    /// Starts pi on a session; `activate` shows it in the main area.
    fn start_chat_with(
        &mut self,
        workspace: &Path,
        session: Option<PathBuf>,
        activate: bool,
        cx: &mut Context<Self>,
    ) -> Option<Entity<ChatView>> {
        // The main area shows what is wrong with this project's pi, if
        // anything is.
        self.last_project = Some(workspace.to_path_buf());
        let key = self.setup_key(workspace, cx);
        let installation = match self.installation_of(&key) {
            InstallationState::Ready(installation) => installation.clone(),
            InstallationState::Checking => {
                self.notice = Some((t!("hub-pi-being-checked"), Color::Warning));
                cx.notify();
                return None;
            }
            InstallationState::Failed(_) => {
                if activate {
                    // A session of a project on another setup may be in
                    // view; the steps are about this project's pi.
                    self.active_chat = None;
                    self.settings_active = false;
                    self.search_open = false;
                    if self.file_tabs_placement == FileTabsPlacement::Tabs {
                        self.active_file = None;
                    }
                }
                self.notice = Some((t!("hub-pi-not-ready-steps"), Color::Warning));
                cx.notify();
                return None;
            }
        };
        let workspace_path = workspace.to_path_buf();
        let plugins = self.plugins.clone();
        let reveal = self
            .pending_reveal
            .take_if(|(file, _)| session.as_deref() == Some(file.as_path()))
            .map(|(_, line)| line);
        let is_new = session.is_none();
        let view = cx.new(|cx| ChatView::new(workspace_path, session, installation, plugins, cx));
        // Not into a session a plugin opens in the background: the user would
        // not see where the text went.
        if is_new && activate {
            view.update(cx, |view, cx| view.take_over_draft(cx));
        }
        if let Some(line) = reveal {
            view.update(cx, |view, cx| view.reveal_line(line, cx));
        }
        let subscription = cx.subscribe(&view, Self::on_chat_event);
        let entry = self.entry_mut(workspace)?;
        entry.expanded = true;
        entry.chats.push(OpenChat {
            view: view.clone(),
            _subscription: subscription,
        });
        self.report_session_state(&view, cx);
        if activate {
            self.activate(view.clone(), cx);
        } else {
            cx.notify();
        }
        Some(view)
    }

    /// Tells plugins that follow this session about its new summary.
    fn report_session_state(&mut self, chat: &Entity<ChatView>, cx: &mut Context<Self>) {
        let handle = chat.read(cx).handle().to_string();
        if !self.plugins.read(cx).wants_session_events(&handle) {
            return;
        }
        let info = self.session_info(chat, cx);
        self.plugins
            .update(cx, |registry, cx| registry.session_state(&handle, info, cx));
    }

    fn session_info(&self, chat: &Entity<ChatView>, cx: &App) -> Value {
        let mut info = chat.read(cx).info();
        info["active"] = json!(self.active_chat.as_ref() == Some(chat));
        info
    }

    fn chat_by_handle(&self, handle: &str, cx: &App) -> Option<Entity<ChatView>> {
        self.workspaces
            .iter()
            .flat_map(|entry| entry.chats.iter())
            .find(|chat| chat.view.read(cx).handle() == handle)
            .map(|chat| chat.view.clone())
    }

    /// `sessions.*` requests from plugins with the `sessions` permission.
    fn handle_plugin_request(&mut self, request: PluginRequest, cx: &mut Context<Self>) {
        let PluginRequest {
            reply,
            method,
            params,
        } = request;
        let plugins = self.plugins.clone();
        match method.as_str() {
            "sessions.list" => self.list_sessions_for_plugin(&params, reply, cx),
            "sessions.open" => self.open_session_for_plugin(&params, reply, cx),
            "sessions.rename" => self.rename_session_for_plugin(&params, reply, cx),
            "app.checkUpdates" => self.check_updates_for_plugin(reply, cx),
            "app.restart" => self.restart_app_for_plugin(&params, reply, cx),
            _ if method.starts_with("app.") => {
                reply.finish(&plugins, Err(format!("unknown method {method}")), cx)
            }
            _ => {
                let handle = params["session"].as_str().unwrap_or_default();
                let Some(chat) = self.chat_by_handle(handle, cx) else {
                    let error = format!("no open session \"{handle}\"; see sessions.list");
                    reply.finish(&plugins, Err(error), cx);
                    return;
                };
                match method.as_str() {
                    "sessions.get" => {
                        let info = self.session_info(&chat, cx);
                        reply.finish(&plugins, Ok(info), cx);
                    }
                    "sessions.focus" => {
                        self.activate(chat.clone(), cx);
                        let info = self.session_info(&chat, cx);
                        reply.finish(&plugins, Ok(info), cx);
                    }
                    "sessions.prompt" => {
                        chat.update(cx, |chat, cx| chat.plugin_prompt(&params, reply, cx))
                    }
                    "sessions.abort" => chat.update(cx, |chat, cx| chat.plugin_abort(reply, cx)),
                    "sessions.answer" => {
                        chat.update(cx, |chat, cx| chat.plugin_answer(&params, reply, cx))
                    }
                    "sessions.rpc" => {
                        chat.update(cx, |chat, cx| chat.plugin_rpc(&params, reply, cx))
                    }
                    "sessions.reload" => self.reload_session_for_plugin(chat, &params, reply, cx),
                    _ => reply.finish(&plugins, Err(format!("unknown method {method}")), cx),
                }
            }
        }
    }

    /// `sessions.rename`: an open session (by id or file) through its pi, a
    /// closed one through a short-lived pi, like renaming in the sidebar.
    fn rename_session_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let plugins = self.plugins.clone();
        let name = params["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            reply.finish(&plugins, Err("name is empty".into()), cx);
            return;
        }
        let file = params["file"]
            .as_str()
            .filter(|file| !file.is_empty())
            .map(PathBuf::from);
        let open = match (params["session"].as_str(), &file) {
            (Some(handle), _) if !handle.is_empty() => match self.chat_by_handle(handle, cx) {
                Some(chat) => Some(chat),
                None => {
                    let error = format!("no open session \"{handle}\"; see sessions.list");
                    reply.finish(&plugins, Err(error), cx);
                    return;
                }
            },
            (_, Some(file)) => self
                .open_chats()
                .into_iter()
                .find(|chat| chat.read(cx).session_file() == Some(file.as_path())),
            _ => {
                reply.finish(&plugins, Err("give a session id or a file".into()), cx);
                return;
            }
        };
        if let Some(chat) = open {
            let command = json!({ "type": "set_session_name", "name": name });
            chat.update(cx, |chat, cx| {
                chat.plugin_rpc(&json!({ "command": command }), reply, cx)
            });
            return;
        }
        let Some(file) = file.filter(|file| file.is_file()) else {
            reply.finish(&plugins, Err("no such session file".into()), cx);
            return;
        };
        // The project whose session folder holds the file.
        let workspace = params["workspace"].as_str().map(PathBuf::from).or_else(|| {
            let folder = file.parent()?;
            self.workspaces
                .iter()
                .find(|entry| {
                    sessions::session_directories(&entry.path)
                        .iter()
                        .any(|directory| directory == folder)
                })
                .map(|entry| entry.path.clone())
        });
        let Some(workspace) = workspace else {
            reply.finish(
                &plugins,
                Err("give the session's project as workspace".into()),
                cx,
            );
            return;
        };
        let key = self.setup_key(&workspace, cx);
        let InstallationState::Ready(installation) = self.installation_of(&key) else {
            reply.finish(&plugins, Err("pi is not ready yet".into()), cx);
            return;
        };
        let installation = installation.clone();
        self.renaming_sessions.insert(file.clone());
        cx.notify();
        let task = cx.background_spawn({
            let file = file.clone();
            let workspace = workspace.clone();
            async move {
                if let Some(holder) = sessions::foreign_lease_holder(&file) {
                    return Err(format!("the session is open in {holder}"));
                }
                pi::rename_session(installation, workspace, file, name).await
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.renaming_sessions.remove(&file);
                this.load_sessions(&workspace, cx);
                reply.finish(&this.plugins, result.map(|()| json!({})), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `sessions.reload`: a fresh pi for one session, like ⌘⇧R does for all.
    fn reload_session_for_plugin(
        &mut self,
        chat: Entity<ChatView>,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        if chat.read(cx).is_running() && params["force"].as_bool() != Some(true) {
            let error = "pi is working in this session; stop it first or pass force".to_string();
            reply.finish(&self.plugins, Err(error), cx);
            return;
        }
        let key = self.setup_key(chat.read(cx).workspace(), cx);
        let launch = Settings::get(cx).launch(&key);
        let check = cx.background_spawn(async move { pi::check_installation(&launch) });
        cx.spawn(async move |this, cx| {
            let result = check.await;
            this.update(cx, |this, cx| {
                let installation = match result {
                    Ok(installation) => installation,
                    Err(error) => {
                        let message = error.to_string();
                        this.set_installation(&key, InstallationState::Failed(error), cx);
                        reply.finish(&this.plugins, Err(message), cx);
                        cx.notify();
                        return;
                    }
                };
                this.set_installation(&key, InstallationState::Ready(installation.clone()), cx);
                chat.update(cx, |chat, cx| chat.restart(installation, cx));
                let info = this.session_info(&chat, cx);
                reply.finish(&this.plugins, Ok(info), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `app.checkUpdates`: checks the app (and stages a newer release, unless
    /// `auto_update` leaves that to the user) and pi with its packages, then
    /// answers with both.
    fn check_updates_for_plugin(&mut self, reply: PluginReply, cx: &mut Context<Self>) {
        let key = self.viewed_setup(cx);
        let pi_version = match self.installation_of(&key) {
            InstallationState::Ready(installation) => Some(installation.version),
            _ => None,
        };
        let (checked, pi_check) = oneshot::channel();
        if pi_version.is_some()
            && let Some(setup) = self.setups.get_mut(&key)
        {
            setup.update_waiters.push(checked);
            self.check_pi_updates(&key, CheckReason::Plugin, cx);
        }
        let updater = AutoUpdater::global(cx);
        let current = updater.read(cx).current_version();
        let app_check = updater.update(cx, |updater, cx| updater.check_and_wait(cx));
        cx.spawn(async move |this, cx| {
            // Without a pi, or once its setup is gone, there is no answer.
            pi_check.await.ok();
            let status = app_check.await.unwrap_or(UpdateStatus::Idle);
            this.update(cx, |this, cx| {
                let mut app = json!({ "version": current.to_string() });
                match status {
                    UpdateStatus::Available(version) => {
                        app["status"] = json!("available");
                        app["available"] = json!(version.to_string());
                    }
                    UpdateStatus::Ready(version) => {
                        app["status"] = json!("ready");
                        app["available"] = json!(version.to_string());
                    }
                    UpdateStatus::Failed(error) => {
                        app["status"] = json!("failed");
                        app["error"] = json!(error);
                    }
                    _ => app["status"] = json!("upToDate"),
                }
                let mut result = json!({ "app": app });
                if let Some(pi_version) = pi_version {
                    let updates = this
                        .setups
                        .get(&key)
                        .map(|setup| setup.updates.clone())
                        .unwrap_or_default();
                    result["pi"] = json!({
                        "version": pi_version.to_string(),
                        "available": updates.pi.map(|version| version.to_string()),
                    });
                    result["packages"] = updates
                        .packages
                        .iter()
                        .map(|package| {
                            json!({
                                "source": package.source,
                                "name": package.name,
                                "current": package.current,
                                "available": package.latest,
                            })
                        })
                        .collect();
                }
                reply.finish(&this.plugins, Ok(result), cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `app.restart`: quits and starts the app again, applying a downloaded
    /// update. Answers first, so the plugin can report it.
    fn restart_app_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let running = self
            .open_chats()
            .iter()
            .filter(|chat| chat.read(cx).is_running())
            .count();
        if running > 0 && params["force"].as_bool() != Some(true) {
            let error = format!(
                "pi is working in {running} session(s); running work would stop. Pass force to restart anyway"
            );
            reply.finish(&self.plugins, Err(error), cx);
            return;
        }
        let updater = AutoUpdater::global(cx);
        let update = match updater.read(cx).status() {
            UpdateStatus::Ready(version) => Some(version.to_string()),
            _ => None,
        };
        reply.finish(
            &self.plugins,
            Ok(json!({ "restarting": true, "update": update })),
            cx,
        );
        cx.spawn(async move |_, cx| {
            // Time for the answer to reach the plugin and its client.
            cx.background_executor()
                .timer(std::time::Duration::from_millis(800))
                .await;
            updater.update(cx, |updater, cx| updater.restart(cx)).ok();
        })
        .detach();
    }

    /// Projects in the sidebar with their recent sessions, and the open ones.
    fn list_sessions_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let limit = params["limit"].as_u64().unwrap_or(20).clamp(1, 200) as usize;
        let projects: Vec<PathBuf> = self
            .workspaces
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        let listing = cx.background_spawn(async move {
            projects
                .into_iter()
                .map(|path| {
                    let sessions = sessions::list_sessions(&path, limit);
                    (path, sessions)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let listed = listing.await;
            this.update(cx, |this, cx| {
                let open: Vec<Entity<ChatView>> = this
                    .workspaces
                    .iter()
                    .flat_map(|entry| entry.chats.iter().map(|chat| chat.view.clone()))
                    .collect();
                let projects: Vec<Value> = listed
                    .iter()
                    .map(|(path, summaries)| {
                        let name = this
                            .workspaces
                            .iter()
                            .find(|entry| entry.path == *path)
                            .map(|entry| entry.name.to_string());
                        let sessions: Vec<Value> = summaries
                            .iter()
                            .map(|summary| {
                                let handle = open
                                    .iter()
                                    .find(|chat| {
                                        chat.read(cx).session_file() == Some(summary.path.as_path())
                                    })
                                    .map(|chat| chat.read(cx).handle().to_string());
                                json!({
                                    "file": summary.path,
                                    "title": summary.title,
                                    "modified": summary
                                        .modified
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|age| age.as_millis() as u64)
                                        .unwrap_or_default(),
                                    "hidden": this.hidden_sessions.contains(&summary.path),
                                    "open": handle,
                                })
                            })
                            .collect();
                        json!({ "path": path, "name": name, "sessions": sessions })
                    })
                    .collect();
                let open: Vec<Value> = open
                    .iter()
                    .map(|chat| this.session_info(chat, cx))
                    .collect();
                let result = json!({ "projects": projects, "open": open });
                reply.finish(&this.plugins, Ok(result), cx);
            })
            .ok();
        })
        .detach();
    }

    /// Opens a session file (or a new session when `file` is absent) in a
    /// project, adding the project to the sidebar if needed.
    fn open_session_for_plugin(
        &mut self,
        params: &Value,
        reply: PluginReply,
        cx: &mut Context<Self>,
    ) {
        let plugins = self.plugins.clone();
        let focus = params["focus"].as_bool().unwrap_or(false);
        let file = params["file"]
            .as_str()
            .filter(|file| !file.is_empty())
            .map(PathBuf::from);
        if let Some(file) = &file
            && let Some(chat) = self
                .workspaces
                .iter()
                .flat_map(|entry| entry.chats.iter())
                .find(|chat| chat.view.read(cx).session_file() == Some(file.as_path()))
                .map(|chat| chat.view.clone())
        {
            if focus {
                self.activate(chat.clone(), cx);
            }
            let info = self.session_info(&chat, cx);
            reply.finish(&plugins, Ok(info), cx);
            return;
        }
        let Some(workspace) = params["workspace"]
            .as_str()
            .and_then(|path| platform::canonical(Path::new(path)).ok())
            .filter(|path| path.is_dir())
        else {
            reply.finish(
                &plugins,
                Err("workspace: give the path of an existing project folder".into()),
                cx,
            );
            return;
        };
        if self.entry_mut(&workspace).is_none() {
            self.add_workspace(workspace.clone(), cx);
            self.save(cx);
        }
        let Some(file) = file else {
            let result = self
                .start_chat_with(&workspace, None, focus, cx)
                .map(|chat| self.session_info(&chat, cx))
                .ok_or_else(|| "pi is not ready yet".to_string());
            reply.finish(&plugins, result, cx);
            return;
        };
        if !file.is_file() {
            let error = format!("no session file {}", file.display());
            reply.finish(&plugins, Err(error), cx);
            return;
        }
        let lease = cx.background_spawn({
            let file = file.clone();
            async move { sessions::foreign_lease_holder(&file) }
        });
        cx.spawn(async move |this, cx| {
            let holder = lease.await;
            this.update(cx, |this, cx| {
                let result = match holder {
                    Some(holder) => Err(format!("the session is open in {holder}")),
                    None => this
                        .start_chat_with(&workspace, Some(file), focus, cx)
                        .map(|chat| this.session_info(&chat, cx))
                        .ok_or_else(|| "pi is not ready yet".to_string()),
                };
                reply.finish(&plugins, result, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Whether the main area shows the Settings tab.
    fn showing_settings(&self) -> bool {
        self.settings_active && self.settings_page.is_some()
    }

    /// The tab on screen in the main area.
    fn shown_tab(&self) -> ShownTab {
        if self.showing_settings() {
            ShownTab::Settings
        } else if self.mission_control_open {
            ShownTab::MissionControl
        } else if self.search_open {
            ShownTab::Search
        } else if let Some(path) = self
            .active_file
            .as_ref()
            .filter(|_| self.file_tabs_placement == FileTabsPlacement::Tabs)
        {
            ShownTab::File(path.clone())
        } else if let Some(chat) = &self.active_chat {
            ShownTab::Chat(chat.clone())
        } else {
            ShownTab::None
        }
    }

    /// The file whose tab is on screen: the active one in the pane, whichever
    /// main tab is in front, or the file tab in the main tab bar.
    fn visible_file(&self) -> Option<PathBuf> {
        match self.file_tabs_placement {
            FileTabsPlacement::Pane => self.active_file.clone(),
            FileTabsPlacement::Tabs => match self.shown_tab() {
                ShownTab::File(path) => Some(path),
                _ => None,
            },
        }
    }

    /// Whether the file at `path` is the tab on screen, in the main tab bar
    /// or in the file pane.
    fn file_tab_active(&self, path: &Path) -> bool {
        self.visible_file().as_deref() == Some(path)
    }

    /// Moves the open files between the main tab bar and their own pane when
    /// the setting changes; open tabs and the active file stay.
    fn apply_file_tabs_placement(&mut self, cx: &mut Context<Self>) {
        match self.file_tabs_placement {
            FileTabsPlacement::Tabs => {
                // Settings or Search stays in front, so a switch made on the
                // Settings page keeps it open; the file tab waits behind it.
                if let Some(path) = self.active_file.clone()
                    && !self.showing_settings()
                    && !self.search_open
                    && !self.mission_control_open
                {
                    self.activate_file(path, cx);
                    return;
                }
            }
            FileTabsPlacement::Pane => {
                if self.active_file.is_none() {
                    self.active_file = self.file_tabs.first().map(|tab| tab.path.clone());
                }
                // The main area comes back to the chat, or the hub itself.
                self.focus_active_chat = true;
                self.focus_active_file = false;
            }
        }
        cx.notify();
    }

    fn activate(&mut self, view: Entity<ChatView>, cx: &mut Context<Self>) {
        self.settings_active = false;
        self.search_open = false;
        self.mission_control_open = false;
        if self.file_tabs_placement == FileTabsPlacement::Tabs {
            self.active_file = None;
        }
        self.active_chat = Some(view.clone());
        let workspace = view.read(cx).workspace().to_path_buf();
        self.inspect_worktree_async(workspace, cx);
        self.focus_active_chat = true;
        self.focus_active_file = false;
        self.notice = None;
        cx.notify();
    }

    fn open_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !self.file_tabs.iter().any(|tab| tab.path == path) {
            let view = cx.new(|cx| FileView::new(path.clone(), cx));
            self.file_tabs.push(OpenFile {
                path: path.clone(),
                view,
            });
        }
        self.activate_file(path, cx);
    }

    fn activate_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.file_tabs_placement == FileTabsPlacement::Tabs {
            self.settings_active = false;
            self.search_open = false;
            self.mission_control_open = false;
            self.notice = None;
        }
        self.active_file = Some(path);
        self.focus_active_file = true;
        self.focus_active_chat = false;
        cx.notify();
    }

    fn focus_file(&self, window: &mut Window, cx: &App) {
        match self
            .active_file
            .as_ref()
            .and_then(|path| self.file_tabs.iter().find(|tab| &tab.path == path))
        {
            Some(tab) => window.focus(&tab.view.read(cx).focus_handle(cx)),
            None => window.focus(&self.focus_handle),
        }
    }

    fn close_file_tab(&mut self, path: &Path, cx: &mut Context<Self>) {
        let Some(index) = self.file_tabs.iter().position(|tab| tab.path == path) else {
            return;
        };
        self.file_tabs.remove(index);
        if self.active_file.as_deref() == Some(path) {
            // The neighbour tab takes its place, then the session behind it.
            self.active_file = self
                .file_tabs
                .get(index)
                .or_else(|| self.file_tabs.last())
                .map(|tab| tab.path.clone());
            match self.file_tabs_placement {
                FileTabsPlacement::Tabs => {
                    if !self.showing_settings() && !self.search_open {
                        self.focus_active_chat = false;
                        if self.active_file.is_some() {
                            self.focus_active_file = true;
                        } else {
                            self.focus_active_chat = true;
                        }
                    }
                }
                FileTabsPlacement::Pane => {
                    self.focus_active_chat = false;
                    if self.active_file.is_some() {
                        self.focus_active_file = true;
                    } else {
                        // The pane is gone: the keyboard goes back to main.
                        self.focus_active_chat = true;
                    }
                }
            }
        }
        cx.notify();
    }

    fn on_chat_event(&mut self, chat: Entity<ChatView>, event: &ChatEvent, cx: &mut Context<Self>) {
        match event {
            ChatEvent::Changed => {
                self.report_session_state(&chat, cx);
                cx.notify();
            }
            ChatEvent::UsageChanged => {
                cx.notify();
            }
            ChatEvent::Login { provider } => {
                // The accounts of the agent folder this chat's pi uses.
                let key = self.setup_key(chat.read(cx).workspace(), cx);
                self.show_providers_of(key, cx);
                // Needs the window: done in the next render.
                self.pending_login = Some(provider.clone());
                cx.notify();
            }
            ChatEvent::OpenSession { workspace, file } => {
                let (workspace, file) = (workspace.clone(), file.clone());
                self.open_session(&workspace, file, cx);
            }
            ChatEvent::OpenFile { path, line } => {
                self.open_file(path.clone(), cx);
                if let Some(line) = *line
                    && let Some(tab) = self.file_tabs.iter().find(|tab| tab.path == *path)
                {
                    tab.view.update(cx, |view, cx| view.go_to_line(line, cx));
                }
            }
            ChatEvent::FileMissing(path) => {
                let file = crate::sessions::display_path(path);
                self.notice = Some((t!("link-file-not-found-long", file = file), Color::Warning));
                cx.notify();
            }
            ChatEvent::Notify { body } => {
                if !self.window_active && Settings::get(cx).notify_on_complete {
                    let chat_read = chat.read(cx);
                    let title = chat_read.title();
                    let body = body.clone();
                    cx.background_spawn(async move {
                        platform::send_notification(&title, &body);
                    })
                    .detach();
                }
            }
            ChatEvent::NewSession => {
                let workspace = chat.read(cx).workspace().to_path_buf();
                self.start_chat(&workspace, None, cx);
            }
            ChatEvent::Settled => {
                // The run is written to disk now; refresh titles and order.
                let workspace = chat.read(cx).workspace().to_path_buf();
                self.load_sessions(&workspace, cx);
                // The agent may have changed files.
                if self.diff_panel.read(cx).workspace() == Some(workspace.as_path()) {
                    self.refresh_diff(cx);
                }
                if self.files_panel.read(cx).workspace() == Some(workspace.as_path()) {
                    self.refresh_files(cx);
                }
                self.refresh_visible_file_changes(cx);
            }
        }
    }

    /// Tells session links in the transcripts which projects are in the sidebar.
    fn publish_projects(&self, cx: &mut Context<Self>) {
        let projects: Vec<PathBuf> = self
            .workspaces
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        if cx
            .try_global::<crate::session_links::KnownProjects>()
            .is_none_or(|known| known.0 != projects)
        {
            cx.set_global(crate::session_links::KnownProjects(projects));
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.publish_projects(cx);
        let Some(state_path) = self.state_path.clone() else {
            return;
        };
        let state = json!({
            "version": 1,
            "expandDetails": cx.global::<DetailsExpanded>().expanded,
            "treePreviewHeight": cx.global::<TreePreviewHeight>().0,
            "docks": self.docks.to_json(),
            "filePaneWidth": self.file_pane_width,
            "hiddenSessions": self.hidden_sessions.iter().collect::<Vec<_>>(),
            "workspaces": self.workspaces.iter().map(|entry| json!({
                "path": entry.path,
                "expanded": entry.expanded,
            })).collect::<Vec<_>>(),
        });
        let write = cx.background_spawn(async move { write_atomically(&state_path, &state) });
        self._save_task = cx.spawn(async move |this, cx| {
            if let Err(error) = write.await {
                eprintln!("pi-gpui: saving workspaces failed: {error}");
                this.update(cx, |this, cx| {
                    this.notice =
                        Some((t!("hub-projects-not-saved", error = error), Color::Warning));
                    cx.notify();
                })
                .ok();
            }
        });
    }

    /// Spinners in the sidebar. A running active chat already re-renders the
    /// hub (notifying a view also dirties its ancestors), so it does not count.
    fn sidebar_is_animating(&self, cx: &App) -> bool {
        self.setups
            .values()
            .any(|setup| matches!(setup.installation, InstallationState::Checking))
            || self.footer_work(cx).is_some()
            || !self.reloading.is_empty()
            || self.opening_session.is_some()
            || self.plugins.read(cx).has_busy_status()
            || self.workspaces.iter().any(|entry| {
                entry.refreshing
                    || entry.chats.iter().any(|chat| {
                        Some(&chat.view) != self.active_chat.as_ref()
                            && chat.view.read(cx).is_running()
                    })
            })
    }

    /// Projects and their sessions, in whichever dock holds them.
    fn render_sessions_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut workspaces = Vec::with_capacity(self.workspaces.len());
        for (index, entry) in self.workspaces.iter().enumerate() {
            workspaces.push(self.render_workspace(index, entry, cx));
        }
        let projects = div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .child(
                div()
                    .id("sidebar-scroll")
                    .track_scroll(&self.sidebar_scroll)
                    .size_full()
                    .when(
                        // Dim only when no project can work: the default
                        // pi is missing and no setup has its own.
                        matches!(self.installation_of(&None), InstallationState::Failed(_))
                            && !self.setups.values().any(|setup| {
                                matches!(setup.installation, InstallationState::Ready(_))
                            }),
                        |this| this.opacity(0.55),
                    )
                    .overflow_y_scroll()
                    .px(px(6.))
                    .pb(px(10.))
                    .children(workspaces),
            )
            .child(Scrollbar::new(
                "sidebar-scrollbar",
                self.sidebar_scroll.clone(),
            ));
        v_flex()
            .size_full()
            .child(projects)
            .child(self.render_installation_status(cx))
            .into_any_element()
    }

    /// Both docks are plain sidebars, flush with the window edges.
    fn render_dock(&self, side: DockSide, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dock = self.docks.dock(side);
        if !dock.is_shown() {
            return None;
        }
        let active = dock.active?;
        let colors = cx.theme().colors.clone();

        let content = match active {
            PanelKind::Sessions => self.render_sessions_panel(cx),
            PanelKind::Files => AnyView::from(self.files_panel.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
            PanelKind::Diff => AnyView::from(self.diff_panel.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
            PanelKind::Terminal => AnyView::from(self.terminal_panel.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
        };
        let body = v_flex()
            .size_full()
            .child(self.render_dock_header(side, cx))
            .child(v_flex().flex_1().min_h(px(0.)).child(content));
        let handle = div()
            .id(match side {
                DockSide::Left => "left-dock-resize",
                DockSide::Right => "right-dock-resize",
            })
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(5.))
            .map(|this| match side {
                DockSide::Left => this.right_0(),
                DockSide::Right => this.left_0(),
            })
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.resizing = Some(Resize::Dock(side));
                    cx.stop_propagation();
                }),
            );
        Some(
            div()
                .relative()
                .flex_none()
                .w(px(dock.width))
                .h_full()
                .bg(colors.panel_background)
                .border_color(colors.border_variant)
                .map(|this| match side {
                    DockSide::Left => this.border_r_1(),
                    DockSide::Right => this.border_l_1(),
                })
                .child(body)
                .child(handle)
                .into_any_element(),
        )
    }

    /// Tabs for the open sessions only, in sidebar order. Hidden while no
    /// session is open.
    fn render_tab_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = cx.theme().colors.clone();
        let mut tabs: Vec<AnyElement> = self
            .tab_chats()
            .into_iter()
            .enumerate()
            .map(|(index, (name, view))| self.render_tab(index + 1, &name, view, cx))
            .collect();
        let sessions = tabs.len();
        if self.file_tabs_placement == FileTabsPlacement::Tabs {
            let open_paths: Vec<PathBuf> =
                self.file_tabs.iter().map(|tab| tab.path.clone()).collect();
            for tab in &self.file_tabs {
                let title = file_tab_title(&tab.path, &open_paths);
                tabs.push(self.render_file_tab(&tab.path, title, cx));
            }
        }
        // Settings is a tab of its own, after the sessions.
        if self.settings_page.is_some() {
            tabs.push(self.render_settings_tab(cx));
        }
        if tabs.is_empty() {
            return None;
        }
        let close_all = (sessions > 1).then(|| {
            div()
                .flex_none()
                .h_full()
                .px(px(4.))
                .flex()
                .items_center()
                .border_r_1()
                .border_b_1()
                .border_color(colors.border_variant)
                .child(
                    IconButton::new("close-all-tabs", IconName::CloseAll)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::text(t!("hub-close-all-sessions")))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.confirm_close_all(window, cx);
                        })),
                )
        });
        Some(
            h_flex()
                .id("session-tabs")
                .flex_none()
                .w_full()
                .h(ui_px(TAB_BAR_HEIGHT, cx))
                .bg(colors.panel_background)
                .overflow_x_scroll()
                .children(close_all)
                .children(tabs)
                // Fills the rest of the strip and carries its bottom border.
                // Dropping a tab here moves it to the end.
                .child(
                    div()
                        .id("session-tabs-end")
                        .on_drop(cx.listener(|this, dragged: &DraggedTab, _, cx| {
                            this.move_tab(dragged.id, usize::MAX, cx);
                        }))
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .border_b_1()
                        .border_color(colors.border_variant),
                )
                .into_any_element(),
        )
    }

    /// A file opened from the Files panel: click to show it, middle click or
    /// its button closes it.
    fn render_file_tab(&self, path: &Path, title: String, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let is_active = self.file_tab_active(path);
        let group: SharedString = format!("file-tab:[]{}", path.display()).into();
        h_flex()
            .id(ElementId::Name(
                format!("file-tab:[]{}", path.display()).into(),
            ))
            .group(group.clone())
            .flex_none()
            .max_w(px(220.))
            .h_full()
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(6.))
            .border_r_1()
            .border_color(colors.border_variant)
            .cursor_pointer()
            .map(|this| {
                if is_active {
                    this.bg(colors.editor_background)
                } else {
                    this.border_b_1()
                        .hover(|style| style.bg(colors.ghost_element_hover))
                }
            })
            .tooltip(Tooltip::text(sessions::display_path(path)))
            .on_click(cx.listener({
                let path = path.to_path_buf();
                move |this, _, _, cx| this.activate_file(path.clone(), cx)
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener({
                    let path = path.to_path_buf();
                    move |this, _, _, cx| this.close_file_tab(&path, cx)
                }),
            )
            .child(
                Icon::new(IconName::File)
                    .size(IconSize::XSmall)
                    .color(Color::Muted),
            )
            .child(
                div().min_w(px(0.)).child(
                    Label::new(title)
                        .size(LabelSize::Small)
                        .color(if is_active {
                            Color::Default
                        } else {
                            Color::Muted
                        })
                        .truncate(),
                ),
            )
            .child(
                div()
                    .flex_none()
                    .when(!is_active, |this| {
                        this.opacity(0.)
                            .group_hover(group, |style| style.opacity(1.))
                    })
                    .child(
                        IconButton::new(
                            ElementId::Name(format!("file-tab-close:[]{}", path.display()).into()),
                            IconName::Close,
                        )
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::with_optional_keys(
                            t!("hub-close-file"),
                            is_active.then(|| "⌘W".into()),
                        ))
                        .on_click(cx.listener({
                            let path = path.to_path_buf();
                            move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_file_tab(&path, cx);
                            }
                        })),
                    ),
            )
            .into_any_element()
    }

    /// Width of the file pane, in pixels, for the given window width.
    fn file_pane_width(&self, viewport_width: f32) -> f32 {
        effective_file_pane_width(
            self.file_pane_width,
            viewport_width,
            self.shown_dock_width(DockSide::Left),
            self.shown_dock_width(DockSide::Right),
            MAIN_MIN_WIDTH,
            FILE_PANE_MIN_WIDTH,
            FILE_PANE_MAX_WIDTH,
        )
    }

    fn shown_dock_width(&self, side: DockSide) -> f32 {
        let dock = self.docks.dock(side);
        if dock.is_shown() { dock.width } else { 0. }
    }

    /// Files opened from the Files panel in a pane of their own, to the right
    /// of the main area.
    fn render_file_pane(&self, viewport_width: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.file_tabs_placement != FileTabsPlacement::Pane || self.file_tabs.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let open_paths: Vec<PathBuf> = self.file_tabs.iter().map(|tab| tab.path.clone()).collect();
        let tabs: Vec<AnyElement> = self
            .file_tabs
            .iter()
            .map(|tab| {
                let title = file_tab_title(&tab.path, &open_paths);
                self.render_file_tab(&tab.path, title, cx)
            })
            .collect();
        let body = self
            .active_file
            .as_ref()
            .and_then(|path| self.file_tabs.iter().find(|tab| &tab.path == path))
            .map_or_else(
                || div().into_any_element(),
                |tab| {
                    div()
                        .flex_1()
                        .min_h(px(0.))
                        .child(
                            AnyView::from(tab.view.clone())
                                .cached(StyleRefinement::default().size_full()),
                        )
                        .into_any_element()
                },
            );
        let handle = div()
            .id("file-pane-resize")
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(px(5.))
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.resizing = Some(Resize::FilePane);
                    cx.stop_propagation();
                }),
            );
        Some(
            div()
                .relative()
                .flex_none()
                .w(px(self.file_pane_width(viewport_width)))
                .h_full()
                .bg(colors.panel_background)
                .border_l_1()
                .border_color(colors.border_variant)
                .child(
                    v_flex()
                        .size_full()
                        .child(
                            h_flex()
                                .id("file-pane-tabs")
                                .flex_none()
                                .w_full()
                                .h(ui_px(TAB_BAR_HEIGHT, cx))
                                .bg(colors.panel_background)
                                .overflow_x_scroll()
                                .children(tabs)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .h_full()
                                        .border_b_1()
                                        .border_color(colors.border_variant),
                                ),
                        )
                        .child(body),
                )
                .child(handle)
                .into_any_element(),
        )
    }

    /// The Settings tab: like a session's, without a number or dragging.
    fn render_settings_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let is_active = self.showing_settings();
        let group = SharedString::new_static("settings-tab");
        h_flex()
            .id("settings-tab")
            .group(group.clone())
            .flex_none()
            .h_full()
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(6.))
            .border_r_1()
            .border_color(colors.border_variant)
            .cursor_pointer()
            .map(|this| {
                if is_active {
                    this.bg(colors.editor_background)
                } else {
                    this.border_b_1()
                        .hover(|style| style.bg(colors.ghost_element_hover))
                }
            })
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_settings(&OpenSettings, window, cx);
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| this.close_settings(cx)),
            )
            .child(
                Icon::new(IconName::Settings)
                    .size(IconSize::XSmall)
                    .color(Color::Muted),
            )
            .child(
                Label::new(t!("hub-settings"))
                    .size(LabelSize::Small)
                    .color(if is_active {
                        Color::Default
                    } else {
                        Color::Muted
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .when(!is_active, |this| {
                        this.opacity(0.)
                            .group_hover(group, |style| style.opacity(1.))
                    })
                    .child(
                        IconButton::new("settings-tab-close", IconName::Close)
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::with_optional_keys(
                                t!("hub-close-settings"),
                                is_active.then(|| "⌘W".into()),
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_settings(cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    /// Open sessions in tab order, with their project names.
    fn tab_chats(&self) -> Vec<(SharedString, Entity<ChatView>)> {
        let mut chats: Vec<_> = self
            .workspaces
            .iter()
            .flat_map(|entry| {
                entry
                    .chats
                    .iter()
                    .map(|chat| (entry.name.clone(), chat.view.clone()))
            })
            .collect();
        // Stable: sessions never dragged keep sidebar order at the end.
        chats.sort_by_key(|(_, view)| {
            self.tab_order
                .iter()
                .position(|id| *id == view.entity_id())
                .unwrap_or(usize::MAX)
        });
        chats
    }

    /// Moves a tab to `target`'s place (`usize::MAX`: the end).
    fn move_tab(&mut self, id: gpui::EntityId, target: usize, cx: &mut Context<Self>) {
        let mut order: Vec<_> = self
            .tab_chats()
            .iter()
            .map(|(_, view)| view.entity_id())
            .collect();
        let Some(from) = order.iter().position(|tab| *tab == id) else {
            return;
        };
        let target = target.min(order.len() - 1);
        if from == target {
            return;
        }
        let tab = order.remove(from);
        order.insert(target, tab);
        self.tab_order = order;
        cx.notify();
    }

    fn render_tab(
        &self,
        number: usize,
        workspace_name: &SharedString,
        view: Entity<ChatView>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let is_active = matches!(self.shown_tab(), ShownTab::Chat(chat) if chat == view);
        let chat = view.read(cx);
        let title = chat.title();
        let marker = match chat.status() {
            ChatStatus::Busy => Spinner::new()
                .size(IconSize::XSmall)
                .color(Color::Accent)
                .into_any_element(),
            ChatStatus::Stopped => Indicator::dot(Color::Error).into_any_element(),
            ChatStatus::Ready => Icon::new(IconName::Message)
                .size(IconSize::XSmall)
                .color(Color::Muted)
                .into_any_element(),
        };
        let id = view.entity_id();
        let group: SharedString = format!("session-tab:{id}").into();
        let tooltip = format!("{workspace_name} › {title}");
        let index = number - 1;
        let dragged = DraggedTab {
            id,
            title: title.clone().into(),
            index,
        };
        let drop_target = colors.text_accent.opacity(0.12);
        // While ⌘ is held, the shortcut takes the close button's place.
        let end = if self.command_held && number <= 9 {
            KeyHint::new(format!("⌘{number}")).into_any_element()
        } else {
            div()
                .flex_none()
                .when(!is_active, |this| {
                    this.opacity(0.)
                        .group_hover(group.clone(), |style| style.opacity(1.))
                })
                .child(
                    IconButton::new(ElementId::from(("session-tab-close", id)), IconName::Close)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::with_optional_keys(
                            t!("hub-close-session"),
                            is_active.then(|| "⌘W".into()),
                        ))
                        .on_click(cx.listener({
                            let view = view.clone();
                            move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.confirm_close(view.clone(), window, cx);
                            }
                        })),
                )
                .into_any_element()
        };
        h_flex()
            .id(ElementId::from(("session-tab", id)))
            .group(group.clone())
            .flex_none()
            .max_w(px(220.))
            .h_full()
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(6.))
            .border_r_1()
            .border_color(colors.border_variant)
            .cursor_pointer()
            .map(|this| {
                if is_active {
                    this.bg(colors.editor_background)
                } else {
                    this.border_b_1()
                        .hover(|style| style.bg(colors.ghost_element_hover))
                }
            })
            .tooltip(Tooltip::text(tooltip))
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            .drag_over::<DraggedTab>(move |style, dragged, _, _| {
                if dragged.index == index {
                    style
                } else {
                    style.bg(drop_target)
                }
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedTab, _, cx| {
                this.move_tab(dragged.id, index, cx);
            }))
            .on_click(cx.listener({
                let view = view.clone();
                move |this, _, _, cx| this.activate(view.clone(), cx)
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener({
                    let view = view.clone();
                    move |this, _, window, cx| this.confirm_close(view.clone(), window, cx)
                }),
            )
            .child(div().flex_none().child(marker))
            .child(
                div().min_w(px(0.)).child(
                    Label::new(title)
                        .size(LabelSize::Small)
                        .color(if is_active {
                            Color::Default
                        } else {
                            Color::Muted
                        })
                        .truncate(),
                ),
            )
            .child(end)
            .into_any_element()
    }

    /// A dock with one panel shows its title; with several, a tab per panel.
    /// Right-click a tab or the title to move the panel.
    fn render_dock_header(&self, side: DockSide, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let dock = self.docks.dock(side);
        let active = dock.active;
        let tabbed = dock.panels.len() > 1;
        let title =
            if tabbed {
                h_flex()
                    .gap(px(2.))
                    .children(dock.panels.iter().map(|&kind| {
                        let selected = active == Some(kind);
                        h_flex()
                            .id(ElementId::Name(format!("dock-tab:{kind:?}").into()))
                            .flex_none()
                            .h(ui_px(24., cx))
                            .px(px(6.))
                            .gap(px(5.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .when(selected, |this| this.bg(colors.ghost_element_selected))
                            .hover(|style| style.bg(colors.ghost_element_hover))
                            .when(!selected, |this| this.tooltip(Tooltip::text(kind.title())))
                            .on_click(cx.listener(move |this, _, _, cx| this.show_panel(kind, cx)))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.open_panel_menu(kind, event.position, cx);
                                }),
                            )
                            .child(Icon::new(kind.icon()).size(IconSize::Small).color(
                                if selected {
                                    Color::Default
                                } else {
                                    Color::Muted
                                },
                            ))
                            .when(selected, |this| {
                                this.child(
                                    Label::new(kind.title())
                                        .size(LabelSize::Small)
                                        .weight(FontWeight::MEDIUM),
                                )
                            })
                    }))
                    .into_any_element()
            } else {
                Label::new(active.map(PanelKind::title).unwrap_or_default())
                    .size(LabelSize::Small)
                    .color(Color::Muted)
                    .weight(FontWeight::MEDIUM)
                    .into_any_element()
            };
        let actions = (active == Some(PanelKind::Sessions)).then(|| {
            h_flex()
                .gap(px(2.))
                .child(
                    IconButton::new("search-sessions", IconName::Search)
                        .tooltip(Tooltip::with_keys(t!("hub-search-sessions"), "⌘⇧F"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_session_search(&SearchSessions, window, cx)
                        })),
                )
                .child(
                    IconButton::new("add-workspace", IconName::Plus)
                        .tooltip(Tooltip::with_keys(t!("hub-add-project"), "⌘O"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.prompt_add_workspace(&AddWorkspace, window, cx)
                        })),
                )
        });
        h_flex()
            .id(match side {
                DockSide::Left => "left-dock-header",
                DockSide::Right => "right-dock-header",
            })
            .flex_none()
            .h(ui_px(40., cx))
            .pl(px(if tabbed { 8. } else { 12. }))
            .pr(px(8.))
            .gap(px(4.))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if let Some(kind) = active {
                        this.open_panel_menu(kind, event.position, cx);
                    }
                }),
            )
            .child(div().flex_1().min_w(px(0.)).flex().child(title))
            .children(actions)
            .into_any_element()
    }

    fn open_panel_menu(
        &mut self,
        kind: PanelKind,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.panel_menu = Some(PanelMenu { kind, position });
        cx.notify();
    }

    fn render_panel_menu(&self, menu: &PanelMenu, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let kind = menu.kind;
        let target = self.docks.side_of(kind).other();
        let item = |id: &'static str, icon: IconName, label: String| {
            h_flex()
                .id(id)
                .h(ui_px(28., cx))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(Icon::new(icon).size(IconSize::XSmall).color(Color::Default))
                .child(Label::new(label).size(LabelSize::Small))
        };
        let move_item = match target {
            DockSide::Left => item(
                "menu-move-panel",
                IconName::PanelLeft,
                t!("hub-move-to-the-left"),
            ),
            DockSide::Right => item(
                "menu-move-panel",
                IconName::PanelRight,
                t!("hub-move-to-the-right"),
            ),
        }
        .on_click(cx.listener(move |this, _, _, cx| {
            this.panel_menu = None;
            this.move_panel(kind, target, cx);
        }));
        let hide = item("menu-hide-panel", IconName::Close, t!("hub-hide-panel")).on_click(
            cx.listener(move |this, _, _, cx| {
                this.panel_menu = None;
                let side = this.docks.side_of(kind);
                this.set_dock_open(side, false, cx);
            }),
        );
        deferred(
            anchored().position(menu.position).child(
                v_flex()
                    .id("panel-menu")
                    .w(px(180.))
                    .p(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.elevated_surface_background)
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.panel_menu = None;
                        cx.notify();
                    }))
                    .child(move_item)
                    .child(hide),
            ),
        )
        .with_priority(1)
        .into_any_element()
    }

    /// Session actions menu opened from the active chat's title breadcrumb.
    fn render_chat_actions_menu(
        &self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.active_chat.clone()?;
        let colors = cx.theme().colors.clone();
        let can_compact = chat.read(cx).can_compact_now();
        let can_clone = chat.read(cx).can_clone_now();
        let workspace = chat.read(cx).workspace().to_path_buf();
        let item = |id: &'static str,
                    icon: IconName,
                    label: String,
                    keys: Option<&'static str>,
                    enabled: bool,
                    cx: &App| {
            h_flex()
                .id(id)
                .h(ui_px(28., cx))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .when(enabled, |this| {
                    this.cursor_pointer()
                        .hover(|style| style.bg(colors.element_hover))
                })
                .when(!enabled, |this| this.opacity(0.45))
                .child(Icon::new(icon).size(IconSize::XSmall).color(if enabled {
                    Color::Default
                } else {
                    Color::Muted
                }))
                .child(
                    div()
                        .flex_1()
                        .child(Label::new(label).size(LabelSize::Small)),
                )
                .children(keys.map(KeyHint::new))
        };

        let rename = item(
            "chat-menu-rename",
            IconName::Pencil,
            t!("hub-rename"),
            None,
            true,
            cx,
        )
        .on_click(cx.listener({
            let chat = chat.clone();
            let workspace = workspace.clone();
            move |this, _, window, cx| {
                this.chat_actions_menu = None;
                let sidebar_visible = this.docks.dock(DockSide::Left).open
                    && this.docks.dock(DockSide::Left).active == Some(PanelKind::Sessions);
                let visible_row = sidebar_visible
                    .then(|| {
                        this.workspaces
                            .iter()
                            .find(|entry| entry.path == workspace && entry.expanded)
                            .and_then(|entry| {
                                this.session_rows(entry, cx)
                                    .into_iter()
                                    .find(|row| row.open_chat.as_ref() == Some(&chat))
                            })
                    })
                    .flatten();
                if let Some(row) = visible_row {
                    this.start_rename(row, window, cx);
                } else {
                    chat.update(cx, |chat, cx| chat.prefill_rename(window, cx));
                }
                cx.notify();
            }
        }));

        let compact = item(
            "chat-menu-compact",
            IconName::Compact,
            t!("chat-compact-context"),
            Some("⌘⇧C"),
            can_compact,
            cx,
        )
        .when(can_compact, |this| {
            this.on_click(cx.listener({
                let chat = chat.clone();
                move |this, _, _, cx| {
                    this.chat_actions_menu = None;
                    chat.update(cx, |chat, cx| chat.compact_now(cx));
                    cx.notify();
                }
            }))
        });

        let clone = item(
            "chat-menu-clone",
            IconName::Fork,
            t!("chat-menu-clone"),
            None,
            can_clone,
            cx,
        )
        .when(can_clone, |this| {
            this.on_click(cx.listener({
                let chat = chat.clone();
                move |this, _, window, cx| {
                    this.chat_actions_menu = None;
                    chat.update(cx, |chat, cx| chat.clone_session(window, cx));
                    cx.notify();
                }
            }))
        });

        let export = item(
            "chat-menu-export",
            IconName::File,
            t!("chat-menu-export-html"),
            None,
            true,
            cx,
        )
        .on_click(cx.listener({
            let chat = chat.clone();
            move |this, _, window, cx| {
                this.chat_actions_menu = None;
                chat.update(cx, |chat, cx| chat.export_html(window, cx));
                cx.notify();
            }
        }));

        let copy = item(
            "chat-menu-copy-last",
            IconName::Copy,
            t!("chat-menu-copy-last"),
            None,
            true,
            cx,
        )
        .on_click(cx.listener({
            let chat = chat.clone();
            move |this, _, window, cx| {
                this.chat_actions_menu = None;
                chat.update(cx, |chat, cx| chat.copy_last_answer(window, cx));
                cx.notify();
            }
        }));

        let info = item(
            "chat-menu-info",
            IconName::Info,
            t!("chat-menu-session-info"),
            None,
            true,
            cx,
        )
        .on_click(cx.listener({
            let chat = chat.clone();
            move |this, _, window, cx| {
                this.chat_actions_menu = None;
                chat.update(cx, |chat, cx| chat.show_session_stats(window, cx));
                cx.notify();
            }
        }));

        let new_session = item(
            "chat-menu-new",
            IconName::Plus,
            t!("hub-new-session"),
            Some("⌘N"),
            true,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.chat_actions_menu = None;
            this.start_chat(&workspace, None, cx);
        }));

        Some(
            deferred(
                anchored().position(position).child(
                    v_flex()
                        .id("chat-actions-menu")
                        .w(px(230.))
                        .p(px(4.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.elevated_surface_background)
                        .shadow_lg()
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.chat_actions_menu = None;
                            cx.notify();
                        }))
                        .child(rename)
                        .child(compact)
                        .child(clone)
                        .child(export)
                        .child(copy)
                        .child(info)
                        .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                        .child(new_session),
                ),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    /// What the macOS menu bar holds, for platforms without one.
    fn render_app_menu(&self, position: Point<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let item = |id: &'static str, label: String, keys: Option<&'static str>| {
            h_flex()
                .id(id)
                .h(ui_px(28., cx))
                .px(px(8.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.element_hover))
                .child(
                    div()
                        .flex_1()
                        .child(Label::new(label).size(LabelSize::Small)),
                )
                .children(keys.map(KeyHint::new))
        };
        let settings = item("app-menu-settings", t!("hub-settings"), Some("⌘,")).on_click(
            cx.listener(|this, _, window, cx| {
                this.app_menu = None;
                this.open_settings(&OpenSettings, window, cx);
            }),
        );
        let updates = item("app-menu-updates", t!("hub-check-for-updates"), None).on_click(
            cx.listener(|this, _, _, cx| {
                this.app_menu = None;
                AutoUpdater::global(cx).update(cx, |updater, cx| updater.check(true, cx));
                cx.notify();
            }),
        );
        let about = item("app-menu-about", t!("hub-about"), None).on_click(cx.listener(
            |this, _, _, cx| {
                this.app_menu = None;
                cx.open_url("https://github.com/bytesbay/pi-gpui");
                cx.notify();
            },
        ));
        let quit = item("app-menu-quit", t!("hub-quit"), Some("⌘Q")).on_click(|_, _, cx| cx.quit());
        deferred(
            anchored()
                .position(position)
                .anchor(gpui::Corner::TopRight)
                .child(
                    v_flex()
                        .id("app-menu")
                        .w(px(220.))
                        .p(px(4.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.elevated_surface_background)
                        .shadow_lg()
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.app_menu = None;
                            cx.notify();
                        }))
                        .child(settings)
                        .child(updates)
                        .child(about)
                        .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                        .child(quit),
                ),
        )
        .with_priority(1)
        .into_any_element()
    }

    fn move_panel(&mut self, kind: PanelKind, to: DockSide, cx: &mut Context<Self>) {
        self.docks.move_panel(kind, to);
        self.save(cx);
        self.refresh_visible_panels(cx);
        cx.notify();
    }

    fn set_dock_open(&mut self, side: DockSide, open: bool, cx: &mut Context<Self>) {
        let dock = self.docks.dock_mut(side);
        if dock.panels.is_empty() || dock.open == open {
            return;
        }
        dock.open = open;
        if open {
            self.refresh_visible_panels(cx);
        } else {
            // The keyboard may have been inside the closed panel.
            self.focus_active_chat = true;
        }
        self.save(cx);
        cx.notify();
    }

    fn toggle_left_dock(&mut self, _: &ToggleLeftDock, _: &mut Window, cx: &mut Context<Self>) {
        let open = !self.docks.left.open;
        self.set_dock_open(DockSide::Left, open, cx);
    }

    fn toggle_right_dock(&mut self, _: &ToggleRightDock, _: &mut Window, cx: &mut Context<Self>) {
        let open = !self.docks.right.open;
        self.set_dock_open(DockSide::Right, open, cx);
    }

    /// Shows the panel, or hides its dock when the panel is already showing.
    fn toggle_panel(&mut self, kind: PanelKind, cx: &mut Context<Self>) {
        if self.docks.is_visible(kind) {
            let side = self.docks.side_of(kind);
            self.set_dock_open(side, false, cx);
        } else {
            self.show_panel(kind, cx);
        }
    }

    fn toggle_files(&mut self, _: &ToggleFiles, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_panel(PanelKind::Files, cx);
    }

    fn toggle_changes(&mut self, _: &ToggleChanges, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_panel(PanelKind::Diff, cx);
    }

    fn toggle_terminal(&mut self, _: &ToggleTerminal, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_panel(PanelKind::Terminal, cx);
        if self.docks.is_visible(PanelKind::Terminal) {
            window.focus(&self.terminal_panel.read(cx).focus_handle(cx));
        }
    }

    fn show_panel(&mut self, kind: PanelKind, cx: &mut Context<Self>) {
        self.docks.show(kind);
        self.save(cx);
        match kind {
            PanelKind::Files => self.refresh_files(cx),
            PanelKind::Diff => self.refresh_diff(cx),
            PanelKind::Terminal => self.refresh_terminal(cx),
            PanelKind::Sessions => {}
        }
        cx.notify();
    }

    /// Follows the active session's project; reads the disk only while visible.
    fn refresh_files(&mut self, cx: &mut Context<Self>) {
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf());
        let visible = self.docks.is_visible(PanelKind::Files);
        self.files_panel.update(cx, |panel, cx| {
            panel.set_workspace(workspace, cx);
            if visible {
                panel.refresh(cx);
            }
        });
    }

    /// Follows the active session's project; reads git only while visible.
    fn refresh_diff(&mut self, cx: &mut Context<Self>) {
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf());
        let visible = self.docks.is_visible(PanelKind::Diff);
        self.diff_panel.update(cx, |panel, cx| {
            panel.set_workspace(workspace, cx);
            if visible {
                panel.refresh(cx);
            }
        });
    }

    fn refresh_terminal(&mut self, cx: &mut Context<Self>) {
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf());
        let visible = self.docks.is_visible(PanelKind::Terminal);
        self.terminal_panel.update(cx, |panel, cx| {
            panel.set_workspace(workspace, cx);
            if visible {
                panel.ensure_started(cx);
            }
        });
    }

    fn refresh_visible_panels(&mut self, cx: &mut Context<Self>) {
        self.refresh_files(cx);
        self.refresh_diff(cx);
        self.refresh_terminal(cx);
        self.refresh_visible_file_changes(cx);
    }

    /// Reloads the change marks of the file tab on screen.
    fn refresh_visible_file_changes(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.visible_file() else {
            return;
        };
        if let Some(tab) = self.file_tabs.iter().find(|tab| tab.path == path) {
            tab.view.update(cx, |view, cx| view.refresh_changes(cx));
        }
    }

    fn render_workspace(
        &self,
        index: usize,
        entry: &WorkspaceEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let path = entry.path.clone();
        // Keyed by path, not position, so hover and tooltip state follow a
        // project when it is dragged to another place.
        let workspace_id =
            |kind: &str| ElementId::Name(format!("{kind}:{}", entry.path.display()).into());
        let running = entry.has_running_chat(cx);
        let status: Option<AnyElement> = if entry.refreshing {
            Some(Spinner::new().size(IconSize::XSmall).into_any_element())
        } else if running {
            Some(Indicator::dot(Color::Accent).into_any_element())
        } else {
            None
        };
        let (chevron, folder) = if entry.expanded {
            (IconName::ChevronDown, IconName::FolderOpen)
        } else {
            (IconName::ChevronRight, IconName::Folder)
        };

        let new_chat_button = |id: &'static str, cx: &mut Context<Self>| {
            IconButton::new((id, index), IconName::Plus)
                .size(ButtonSize::Compact)
                .icon_size(IconSize::XSmall)
                .tooltip(Tooltip::with_keys(t!("hub-new-session"), "⌘N"))
                .on_click(cx.listener({
                    let path = path.clone();
                    move |this, _, _, cx| this.start_chat(&path, None, cx)
                }))
        };
        // Holding ⌘ (Ctrl on Windows and Linux) shows the new-session button
        // on every project, for one click without hovering each row first.
        let status = if self.command_held {
            Some(new_chat_button("new-chat-held", cx).into_any_element())
        } else {
            status
        };
        let reloading = self.reloading.contains(&path);
        let menu_open = self
            .project_menu
            .as_ref()
            .is_some_and(|menu| menu.project == path);
        let row_actions = h_flex()
            .gap(px(2.))
            // Reloading is per project: each one has its own pi.
            .when(!entry.chats.is_empty(), |this| {
                this.child(
                    IconButton::new(("reload-sessions", index), IconName::Refresh)
                        .size(ButtonSize::Compact)
                        .icon_size(IconSize::XSmall)
                        .loading(reloading)
                        .tooltip(Tooltip::with_keys(t!("hub-reload-project"), "⌘⇧R"))
                        .on_click(cx.listener({
                            let path = path.clone();
                            move |this, _, window, cx| {
                                this.reload_project_sessions(Some(path.clone()), window, cx)
                            }
                        })),
                )
            })
            .child(new_chat_button("new-chat", cx))
            .child(
                IconButton::new(("remove-workspace", index), IconName::Close)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .disabled(running)
                    .tooltip(Tooltip::text(if running {
                        t!("hub-remove-while-running")
                    } else {
                        t!("hub-remove-project")
                    }))
                    .on_click(cx.listener({
                        let path = path.clone();
                        move |this, _, _, cx| this.remove_workspace(&path, cx)
                    })),
            );

        let header = ListItem::new(workspace_id("workspace"))
            .start_slot(
                h_flex()
                    .gap(px(4.))
                    .child(
                        Icon::new(chevron)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(Icon::new(folder).size(IconSize::Small).color(Color::Muted)),
            )
            .child(
                Label::new(entry.name.clone())
                    .size(LabelSize::Small)
                    .weight(FontWeight::MEDIUM)
                    .truncate(),
            )
            .children(self.render_setup_tag(&path, cx))
            .when_some(status, |this, status| this.end_slot(status))
            // While ⌘ is held the row keeps only its new-session button, in
            // the same place: hovering must not swap it for "remove" under
            // the pointer.
            .when(!self.command_held, |this| this.end_hover_slot(row_actions))
            // The path would cover the project's menu.
            .when(!menu_open, |this| {
                this.tooltip(Tooltip::text(path.display().to_string()))
            })
            .on_click(cx.listener({
                let path = path.clone();
                move |this, _, _, cx| this.toggle_workspace(&path, cx)
            }));

        let mut rows = Vec::new();
        if entry.expanded {
            let all = self.session_rows(entry, cx);
            let hidden_count = all.iter().filter(|row| row.hidden).count();
            let show_hidden = self.show_hidden.contains(&entry.path);
            for row in all {
                if row.hidden && !show_hidden {
                    continue;
                }
                rows.push(self.render_session_row(row, cx));
            }
            if hidden_count > 0 {
                let label = if show_hidden {
                    t!("hub-hide-hidden-sessions")
                } else {
                    t!("hub-hidden-sessions", count = hidden_count)
                };
                rows.push(
                    ListItem::new(("show-hidden", index))
                        .indent_level(1)
                        .start_slot(
                            // As wide as the icon, like a session's marker.
                            div().w(ui_px(12., cx)).flex().justify_center().child(
                                Icon::new(if show_hidden {
                                    IconName::Eye
                                } else {
                                    IconName::EyeOff
                                })
                                .size(IconSize::XSmall)
                                .color(Color::Placeholder),
                            ),
                        )
                        .child(
                            Label::new(label)
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                        .on_click(cx.listener({
                            let path = path.clone();
                            move |this, _, _, cx| {
                                if !this.show_hidden.remove(&path) {
                                    this.show_hidden.insert(path.clone());
                                }
                                cx.notify();
                            }
                        }))
                        .into_any_element(),
                );
            }
            if rows.is_empty() {
                let placeholder = match entry.sessions_state {
                    SessionsState::Loaded => h_flex().child(
                        Label::new(t!("hub-no-sessions-yet"))
                            .size(LabelSize::Small)
                            .color(Color::Placeholder),
                    ),
                    SessionsState::Loading | SessionsState::NotLoaded => h_flex()
                        .gap(px(6.))
                        .child(Spinner::new().size(IconSize::XSmall))
                        .child(
                            LoadingLabel::new(t!("hub-loading-sessions")).size(LabelSize::Small),
                        ),
                };
                rows.push(
                    div()
                        .id(("sessions-placeholder", index))
                        .h(ui_px(26., cx))
                        // As far in as a session row, and 6 px more.
                        .pl(px(12.) + indent_step(Settings::get(cx)))
                        .flex()
                        .items_center()
                        .child(placeholder)
                        .into_any_element(),
                );
            }
        }

        let dragged = DraggedWorkspace {
            path: path.clone(),
            name: entry.name.clone(),
            index,
        };
        let header = div()
            .id(workspace_id("workspace-drag"))
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            // Right-click: which pi setup the project runs on.
            .on_mouse_down(
                MouseButton::Right,
                cx.listener({
                    let path = path.clone();
                    move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_project_menu(path.clone(), event.position, cx);
                    }
                }),
            )
            .child(header);

        let drop_target = cx.theme().colors.text_accent.opacity(0.12);
        v_flex()
            .id(workspace_id("workspace-block"))
            .mb(px(2.))
            .rounded(px(5.))
            .drag_over::<DraggedWorkspace>(move |style, dragged, _, _| {
                if dragged.index == index {
                    style
                } else {
                    style.bg(drop_target)
                }
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedWorkspace, _, cx| {
                this.move_workspace(&dragged.path, index, cx);
            }))
            .child(header)
            .children(rows)
            .into_any_element()
    }

    /// Session rows of a workspace in sidebar order: open chats that are not
    /// in the listing yet (new sessions), then the listing.
    fn session_rows(&self, entry: &WorkspaceEntry, cx: &App) -> Vec<SessionRow> {
        let mut rows = Vec::new();
        for chat in &entry.chats {
            let view = chat.view.read(cx);
            let listed = view
                .session_file()
                .is_some_and(|file| entry.sessions.iter().any(|summary| summary.path == file));
            if !listed {
                rows.push(SessionRow {
                    id: ElementId::from(("open-chat", chat.view.entity_id())),
                    title: view.title(),
                    open_chat: Some(chat.view.clone()),
                    workspace: entry.path.clone(),
                    file: view.session_file().map(Path::to_path_buf),
                    age: None,
                    hidden: false,
                });
            }
        }
        for summary in &entry.sessions {
            let open = entry
                .chats
                .iter()
                .find(|chat| chat.view.read(cx).session_file() == Some(summary.path.as_path()))
                .map(|chat| chat.view.clone());
            let title = open
                .as_ref()
                .map_or_else(|| summary.title.clone(), |view| view.read(cx).title());
            let is_active = open.is_some() && open == self.active_chat;
            rows.push(SessionRow {
                id: ElementId::Path(summary.path.as_path().into()),
                title,
                open_chat: open,
                workspace: entry.path.clone(),
                file: Some(summary.path.clone()),
                age: Some(sessions::relative_age(summary.modified)),
                // The session being worked on stays visible even if hidden.
                hidden: self.hidden_sessions.contains(&summary.path) && !is_active,
            });
        }
        rows
    }

    /// ⌘1…⌘9: switches to the n-th open session tab.
    fn select_session(&mut self, action: &SelectSession, _: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, view)) = self
            .tab_chats()
            .into_iter()
            .nth(action.index.saturating_sub(1))
        {
            self.activate(view, cx);
        }
    }

    fn render_session_row(&self, row: SessionRow, cx: &mut Context<Self>) -> AnyElement {
        let is_active = row
            .open_chat
            .as_ref()
            .is_some_and(|view| self.active_chat.as_ref() == Some(view));
        let is_running = row
            .open_chat
            .as_ref()
            .is_some_and(|view| view.read(cx).is_running());
        let is_busy = row.file.as_ref().is_some_and(|file| {
            self.opening_session.as_ref() == Some(file) || self.renaming_sessions.contains(file)
        });

        let marker = if is_running || is_busy {
            Spinner::new()
                .size(IconSize::XSmall)
                .color(if is_running {
                    Color::Accent
                } else {
                    Color::Muted
                })
                .into_any_element()
        } else if row.open_chat.is_some() {
            Indicator::dot(Color::Muted).into_any_element()
        } else {
            div().into_any_element()
        };

        let renaming = self
            .renaming
            .as_ref()
            .filter(|renaming| renaming.matches(&row))
            .map(|renaming| renaming.input.clone());

        let on_click = {
            let workspace = row.workspace.clone();
            let open_chat = row.open_chat.clone();
            let file = row.file.clone();
            cx.listener(
                move |this, _: &ClickEvent, _, cx| match (&open_chat, &file) {
                    (Some(view), _) => this.activate(view.clone(), cx),
                    (None, Some(file)) => this.open_session(&workspace, file.clone(), cx),
                    (None, None) => {}
                },
            )
        };

        let title: AnyElement =
            match renaming {
                Some(input) => div()
                    .flex_1()
                    .key_context(RENAME_CONTEXT)
                    .on_action(
                        cx.listener(|this, _: &crate::chat::Submit, _, cx| this.commit_rename(cx)),
                    )
                    .on_action(cx.listener(|this, _: &CancelRename, window, cx| {
                        this.cancel_rename(window, cx)
                    }))
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| this.commit_rename(cx)))
                    .child(input)
                    .into_any_element(),
                None => Label::new(row.title.clone())
                    .size(LabelSize::Small)
                    .color(if is_active {
                        Color::Default
                    } else if row.hidden {
                        Color::Placeholder
                    } else {
                        Color::Muted
                    })
                    .truncate()
                    .into_any_element(),
            };

        let menu_button = IconButton::new(
            ElementId::Name(format!("session-menu:{}", row.id).into()),
            IconName::Ellipsis,
        )
        .size(ButtonSize::Compact)
        .icon_size(IconSize::XSmall)
        .tooltip(Tooltip::text(t!("hub-more")))
        .on_click(cx.listener({
            let row = row.clone();
            move |this, _, window, cx| {
                this.session_menu = Some(SessionMenu {
                    row: row.clone(),
                    position: window.mouse_position(),
                });
                cx.notify();
            }
        }));
        let hide_button = row.file.clone().map(|file| {
            let hidden = self.hidden_sessions.contains(&file);
            IconButton::new(
                ElementId::Name(format!("session-hide:{}", row.id).into()),
                if hidden {
                    IconName::Eye
                } else {
                    IconName::EyeOff
                },
            )
            .size(ButtonSize::Compact)
            .icon_size(IconSize::XSmall)
            .tooltip(Tooltip::text(if hidden {
                t!("hub-show-hidden-toggle")
            } else {
                t!("hub-hide-toggle")
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_hidden(file.clone(), cx);
            }))
        });
        let close_button = row.open_chat.clone().map(|view| {
            IconButton::new(
                ElementId::Name(format!("session-close:{}", row.id).into()),
                IconName::Close,
            )
            .size(ButtonSize::Compact)
            .icon_size(IconSize::XSmall)
            .tooltip(Tooltip::with_optional_keys(
                t!("hub-close-session"),
                is_active.then(|| "⌘W".into()),
            ))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.confirm_close(view.clone(), window, cx);
            }))
        });
        // ⌘ held: one click moves the session to the Trash, no question asked.
        let quick_delete = (self.command_held && row.file.is_some() && !is_running).then(|| {
            let row = row.clone();
            IconButton::new(
                ElementId::Name(format!("session-delete:{}", row.id).into()),
                IconName::Trash,
            )
            .size(ButtonSize::Compact)
            .icon_size(IconSize::XSmall)
            .icon_color(Color::Error)
            .tooltip(Tooltip::text(t!("hub-move-to-trash")))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.delete_session(row.clone(), cx);
            }))
        });
        let hover_buttons = match quick_delete {
            Some(delete) => h_flex().child(delete),
            None => h_flex()
                .gap(px(2.))
                .children(hide_button)
                .child(menu_button)
                .children(close_button),
        };

        let item = ListItem::new(row.id.clone())
            .indent_level(1)
            .toggle_state(is_active)
            // The marker's column: as wide as the spinner it can hold.
            .start_slot(
                div()
                    .w(ui_px(12., cx))
                    .flex()
                    .justify_center()
                    .child(marker),
            )
            .child(title)
            .on_click(on_click);
        item.when_some(row.age.clone(), |item, age| {
            item.end_slot(
                Label::new(age)
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder),
            )
        })
        .end_hover_slot(hover_buttons)
        .into_any_element()
    }

    fn render_session_menu(&self, menu: &SessionMenu, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let row = menu.row.clone();
        let running = row
            .open_chat
            .as_ref()
            .is_some_and(|view| view.read(cx).is_running());
        let hidden = row
            .file
            .as_ref()
            .is_some_and(|file| self.hidden_sessions.contains(file));
        let item =
            |id: &'static str, icon: IconName, label: String, color: Color, enabled: bool| {
                h_flex()
                    .id(id)
                    .h(ui_px(28., cx))
                    .px(px(8.))
                    .gap(px(8.))
                    .rounded(px(5.))
                    .when(enabled, |this| {
                        this.cursor_pointer()
                            .hover(|style| style.bg(colors.element_hover))
                    })
                    .when(!enabled, |this| this.opacity(0.45))
                    .child(Icon::new(icon).size(IconSize::XSmall).color(color))
                    .child(Label::new(label).size(LabelSize::Small).color(color))
            };

        let rename = item(
            "menu-rename",
            IconName::Pencil,
            t!("hub-rename"),
            Color::Default,
            true,
        )
        .on_click(cx.listener({
            let row = row.clone();
            move |this, _, window, cx| {
                this.session_menu = None;
                this.start_rename(row.clone(), window, cx);
            }
        }));
        let has_file = row.file.is_some();
        let hide = item(
            "menu-hide",
            if hidden {
                IconName::Eye
            } else {
                IconName::EyeOff
            },
            if hidden {
                t!("hub-show-session")
            } else {
                t!("hub-hide-session")
            },
            Color::Default,
            has_file,
        )
        .on_click(cx.listener({
            let file = row.file.clone();
            move |this, _, _, cx| {
                this.session_menu = None;
                if let Some(file) = &file {
                    this.toggle_hidden(file.clone(), cx);
                }
            }
        }));
        let close = row.open_chat.clone().map(|view| {
            item(
                "menu-close",
                IconName::Close,
                t!("hub-close-session"),
                Color::Default,
                true,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.session_menu = None;
                this.confirm_close(view.clone(), window, cx);
            }))
        });
        let delete = item(
            "menu-delete",
            IconName::Trash,
            t!("hub-delete-menu"),
            Color::Error,
            has_file && !running,
        )
        .on_click(cx.listener({
            let row = row.clone();
            move |this, _, window, cx| {
                this.session_menu = None;
                this.confirm_delete(row.clone(), running, window, cx);
            }
        }));

        deferred(
            anchored().position(menu.position).child(
                v_flex()
                    .id("session-menu")
                    .w(px(190.))
                    .p(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.elevated_surface_background)
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.session_menu = None;
                        cx.notify();
                    }))
                    .child(rename)
                    .child(hide)
                    .children(close)
                    .child(div().my(px(4.)).h(px(1.)).bg(colors.border_variant))
                    .child(delete),
            ),
        )
        .with_priority(1)
        .into_any_element()
    }

    fn start_rename(&mut self, row: SessionRow, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| {
            let mut input = TextInput::single_line(t!("hub-session-name"), cx);
            input.set_text(row.title.clone(), cx);
            input
        });
        window.focus(&input.read(cx).focus_handle(cx));
        input.update(cx, |input, cx| input.select_all_text(cx));
        self.renaming = Some(Renaming { row, input });
        cx.notify();
    }

    fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.renaming.take().is_some() {
            self.focus_active_chat = true;
            window.refresh();
            cx.notify();
        }
    }

    /// Applies the name through pi: the open chat's process, or a short-lived
    /// pi process for a session that is not open.
    fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some(renaming) = self.renaming.take() else {
            return;
        };
        self.focus_active_chat = true;
        cx.notify();
        let name = renaming.input.read(cx).text().trim().to_string();
        let row = renaming.row;
        if name.is_empty() || name == row.title {
            return;
        }
        if let Some(view) = &row.open_chat {
            view.update(cx, |chat, _| chat.rename(&name));
            return;
        }
        let Some(file) = row.file.clone() else {
            return;
        };
        let key = self.setup_key(&row.workspace, cx);
        let InstallationState::Ready(installation) = self.installation_of(&key) else {
            self.notice = Some((t!("hub-pi-not-ready"), Color::Warning));
            return;
        };
        let installation = installation.clone();
        self.renaming_sessions.insert(file.clone());
        let workspace = row.workspace.clone();
        let task = cx.background_spawn({
            let file = file.clone();
            let workspace = workspace.clone();
            async move {
                if let Some(holder) = sessions::foreign_lease_holder(&file) {
                    return Err(t!("hub-rename-open-elsewhere", holder = holder));
                }
                pi::rename_session(installation, workspace, file, name).await
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.renaming_sessions.remove(&file);
                if let Err(error) = result {
                    this.notice = Some((t!("hub-could-not-rename", error = error), Color::Warning));
                }
                this.load_sessions(&workspace, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn toggle_hidden(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        if !self.hidden_sessions.remove(&file) {
            self.hidden_sessions.insert(file);
        }
        self.save(cx);
        cx.notify();
    }

    /// ⌘W: closes the tab on screen, a session or Settings; in the file pane
    /// the file tab that has the keyboard.
    fn close_active_chat(&mut self, _: &CloseChat, window: &mut Window, cx: &mut Context<Self>) {
        let pane_focused = self.file_tabs_placement == FileTabsPlacement::Pane
            && self
                .active_file
                .as_ref()
                .and_then(|path| self.file_tabs.iter().find(|tab| &tab.path == path))
                .is_some_and(|tab| {
                    tab.view
                        .read(cx)
                        .focus_handle(cx)
                        .contains_focused(window, cx)
                });
        if pane_focused {
            if let Some(path) = self.active_file.clone() {
                self.close_file_tab(&path, cx);
            }
            return;
        }
        match self.shown_tab() {
            ShownTab::Settings => self.close_settings(cx),
            ShownTab::MissionControl => {
                self.mission_control_open = false;
                cx.notify();
            }
            ShownTab::File(path) => self.close_file_tab(&path, cx),
            _ => {
                if let Some(view) = self.active_chat.clone() {
                    self.confirm_close(view, window, cx);
                }
            }
        }
    }

    /// Closes every open session, asking first while pi is working in any.
    fn confirm_close_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chats = self.open_chats();
        let running = chats
            .iter()
            .filter(|chat| chat.read(cx).is_running())
            .count();
        if running == 0 {
            for chat in &chats {
                self.close_chat(chat, cx);
            }
            return;
        }
        let question = t!("hub-close-all-question", count = running);
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &question,
            Some(&t!("hub-close-all-about")),
            &[t!("hub-close-all").as_str(), t!("hub-cancel").as_str()],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await.ok() != Some(0) {
                return;
            }
            this.update(cx, |this, cx| {
                for chat in &chats {
                    this.close_chat(chat, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Closes an open session, asking first while pi is working in it.
    fn confirm_close(
        &mut self,
        view: Entity<ChatView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !view.read(cx).is_running() {
            self.close_chat(&view, cx);
            return;
        }
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &t!(
                "hub-close-question",
                title = sessions::one_line(&view.read(cx).title(), 60)
            ),
            Some(&t!("hub-close-about")),
            &[t!("hub-close").as_str(), t!("hub-cancel").as_str()],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await.ok() != Some(0) {
                return;
            }
            this.update(cx, |this, cx| this.close_chat(&view, cx)).ok();
        })
        .detach();
    }

    /// Stops the session's pi (dropping the chat closes its stdin) and keeps
    /// the session file, so it can be opened again from the sidebar.
    fn close_chat(&mut self, view: &Entity<ChatView>, cx: &mut Context<Self>) {
        let Some(index) = self
            .workspaces
            .iter()
            .position(|entry| entry.chats.iter().any(|chat| &chat.view == view))
        else {
            return;
        };
        let entry = &mut self.workspaces[index];
        let position = entry.chats.iter().position(|chat| &chat.view == view);
        entry.chats.retain(|chat| &chat.view != view);
        let workspace = entry.path.clone();
        view.update(cx, |chat, cx| chat.discard_unsent_session(cx));
        if self.active_chat.as_ref() == Some(view) {
            // The neighbour in the same project takes its place, if any.
            let next = position.and_then(|position| {
                let chats = &self.workspaces[index].chats;
                chats
                    .get(position)
                    .or_else(|| chats.last())
                    .map(|chat| chat.view.clone())
            });
            // Closed from its tab while another tab is on screen: it stays,
            // and the neighbour waits behind it.
            let chat_shown = matches!(self.shown_tab(), ShownTab::Chat(_));
            match next {
                Some(next) if chat_shown => self.activate(next, cx),
                Some(next) => self.active_chat = Some(next),
                None => {
                    self.active_chat = None;
                    self.focus_active_chat = chat_shown;
                }
            }
        }
        // A session started here may have just been written; list it.
        self.load_sessions(&workspace, cx);
        cx.notify();
    }

    fn confirm_delete(
        &mut self,
        row: SessionRow,
        running: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if running || row.file.is_none() {
            return;
        }
        let answer = window.prompt(
            gpui::PromptLevel::Warning,
            &t!(
                "hub-delete-question",
                title = sessions::one_line(&row.title, 60)
            ),
            Some(&t!("hub-delete-about")),
            &[t!("hub-delete-confirm").as_str(), t!("hub-cancel").as_str()],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await.ok() != Some(0) {
                return;
            }
            this.update(cx, |this, cx| this.delete_session(row, cx))
                .ok();
        })
        .detach();
    }

    fn delete_session(&mut self, row: SessionRow, cx: &mut Context<Self>) {
        let Some(file) = row.file.clone() else {
            return;
        };
        if let Some(holder) = sessions::foreign_lease_holder(&file) {
            self.notice = Some((
                t!("hub-delete-open-elsewhere", holder = holder),
                Color::Warning,
            ));
            cx.notify();
            return;
        }
        // Close our pi process for it first (dropping the chat closes stdin).
        if let Some(view) = &row.open_chat {
            if self.active_chat.as_ref() == Some(view) {
                self.active_chat = None;
            }
            if let Some(entry) = self.entry_mut(&row.workspace) {
                entry.chats.retain(|chat| &chat.view != view);
            }
            view.update(cx, |chat, cx| chat.discard_unsent_session(cx));
        }
        match platform::move_to_trash(&file) {
            Ok(()) => {
                self.hidden_sessions.remove(&file);
                drafts::remove(&drafts::Owner::Session(file), cx);
                self.save(cx);
            }
            Err(error) => {
                self.notice = Some((t!("hub-could-not-delete", error = error), Color::Warning));
            }
        }
        self.load_sessions(&row.workspace, cx);
        cx.notify();
    }

    fn render_installation_status(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        let footer = v_flex()
            .flex_none()
            .gap(px(6.))
            .px(px(12.))
            .py(px(8.))
            .border_t_1()
            .border_color(colors.border_variant);
        // Which setup's pi this is, unless it is the default one. A line of
        // its own: next to the version and the update buttons it gets cut.
        let footer = footer.children(
            self.viewed_setup(cx)
                .map(|name| h_flex().child(setups_page::setup_tag(name, cx))),
        );
        let footer = footer.children(self.render_app_update(cx));
        match self.installation(cx) {
            InstallationState::Checking => footer.child(
                h_flex()
                    .gap(px(6.))
                    .child(Spinner::new().size(IconSize::XSmall))
                    .child(LoadingLabel::new(t!("setup-checking-pi")).size(LabelSize::Small)),
            ),
            InstallationState::Ready(installation) => {
                let untested = installation.is_untested();
                let buttons = self.render_update_buttons(cx);
                let check = self
                    .footer_work(cx)
                    .is_none()
                    .then(|| self.render_check_updates_button(cx));
                footer.child(
                    h_flex()
                        .group(PI_FOOTER_GROUP)
                        // What does not fit next to the version goes under it.
                        .flex_wrap()
                        .gap(px(6.))
                        .child(
                            h_flex()
                                // As high as the update buttons, which come and go.
                                .h(ui_px(20., cx))
                                .max_w_full()
                                .gap(px(6.))
                                .child(self.render_pi_version(installation, untested))
                                .children(check),
                        )
                        .child(h_flex().ml_auto().gap(px(6.)).children(buttons)),
                )
            }
            InstallationState::Failed(error) => {
                let (color, label) = match error {
                    pi::CheckError::NotFound => (Color::Error, t!("setup-chip-not-installed")),
                    pi::CheckError::VersionUnreadable { .. } => {
                        (Color::Error, t!("setup-chip-did-not-start"))
                    }
                    pi::CheckError::Unsupported { installation }
                        if installation.version < pi::MIN_PI =>
                    {
                        (
                            Color::Warning,
                            t!("setup-chip-update-needed", version = installation.version),
                        )
                    }
                    pi::CheckError::Unsupported { installation } => (
                        Color::Accent,
                        t!("setup-chip-not-supported", version = installation.version),
                    ),
                };
                footer.child(
                    h_flex()
                        .gap(px(6.))
                        .child(Indicator::dot(color))
                        .child(Label::new(label).size(LabelSize::Small).color(Color::Muted)),
                )
            }
        }
    }

    /// Shown instead of the main area while pi cannot be used: what is wrong
    /// and the exact next step, with commands ready to copy.
    fn render_pi_setup(&self, error: &pi::CheckError, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let (icon, icon_color, title, text): (IconName, Color, String, String) = match error {
            pi::CheckError::NotFound => (
                IconName::Terminal,
                Color::Muted,
                t!("setup-install-title"),
                t!("setup-install-about"),
            ),
            pi::CheckError::Unsupported { installation } if installation.version < pi::MIN_PI => (
                IconName::Warning,
                Color::Warning,
                t!("setup-update-title"),
                t!(
                    "setup-update-about",
                    version = installation.version,
                    needed = pi::MIN_PI
                ),
            ),
            pi::CheckError::Unsupported { installation } => (
                IconName::Refresh,
                Color::Accent,
                t!(
                    "setup-newer-title",
                    major = installation.version.major,
                    minor = installation.version.minor
                ),
                t!(
                    "setup-newer-about",
                    major = pi::MIN_PI.major,
                    installed = installation.version.major
                ),
            ),
            pi::CheckError::VersionUnreadable { .. } => (
                IconName::Warning,
                Color::Error,
                t!("setup-failed-title"),
                t!("setup-failed-about"),
            ),
        };

        let command = |id: &'static str, label: String, command: String| {
            let copy = command.clone();
            v_flex()
                .gap(px(6.))
                .child(
                    Label::new(label)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .child(
                    h_flex()
                        .gap(px(8.))
                        .pl(px(12.))
                        .pr(px(6.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border_variant)
                        .bg(colors.code_block_background)
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .font_family(
                                    crate::settings::Settings::get(cx)
                                        .buffer_font_family
                                        .clone(),
                                )
                                .text_size(ui_px(12.5, cx))
                                .text_color(colors.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(command),
                        )
                        .child(
                            Button::new(id, t!("setup-copy"))
                                .style(ButtonStyle::Filled)
                                .on_click(move |_, _, cx| {
                                    crate::platform::write_clipboard(cx, copy.clone())
                                }),
                        ),
                )
                .into_any_element()
        };
        let hint = |text: String| {
            Label::new(text)
                .size(LabelSize::Small)
                .color(Color::Placeholder)
                .into_any_element()
        };
        let check_again = Button::new("setup-check-again", t!("setup-check-again"))
            .icon(IconName::Refresh)
            .style(ButtonStyle::Tinted(TintColor::Accent))
            .on_click(cx.listener(|this, _, _, cx| this.check_installation(cx)));
        let auto_check = h_flex()
            .gap(px(6.))
            .child(
                Icon::new(IconName::Refresh)
                    .size(IconSize::XSmall)
                    .color(Color::Placeholder),
            )
            .child(hint(t!("setup-checks-on-return")));

        let mut body: Vec<AnyElement> = Vec::new();
        let mut actions = h_flex().gap(px(12.)).mt(px(8.));
        let details: Option<String>;
        match error {
            pi::CheckError::NotFound => {
                body.push(command(
                    "copy-installer",
                    t!("setup-installer"),
                    "curl -fsSL https://pi.dev/install.sh | sh".to_string(),
                ));
                body.push(command(
                    "copy-npm",
                    t!("setup-npm"),
                    "npm install -g --ignore-scripts @earendil-works/pi-coding-agent".to_string(),
                ));
                actions = actions.child(check_again).child(
                    Button::new("setup-docs", t!("setup-pi-documentation"))
                        .on_click(|_, _, cx| cx.open_url("https://pi.dev")),
                );
                details = Some(t!("setup-unusual-place").to_string());
            }
            pi::CheckError::Unsupported { installation } if installation.version < pi::MIN_PI => {
                body.push(command(
                    "copy-update",
                    t!("setup-run-in-a-terminal"),
                    "pi update".to_string(),
                ));
                body.push(hint(t!("setup-update-with-npm")));
                actions = actions.child(check_again);
                details = Some(t!(
                    "setup-found",
                    program = installation.executable.display()
                ));
            }
            pi::CheckError::Unsupported { installation } => {
                actions = actions
                    .child(
                        Button::new("setup-app-update", t!("setup-check-for-updates"))
                            .icon(IconName::Refresh)
                            .style(ButtonStyle::Tinted(TintColor::Accent))
                            .on_click(|_, _, cx| {
                                AutoUpdater::global(cx)
                                    .update(cx, |updater, cx| updater.check(true, cx))
                            }),
                    )
                    .child(
                        Button::new("setup-check-pi", t!("setup-check-pi-again"))
                            .on_click(cx.listener(|this, _, _, cx| this.check_installation(cx))),
                    );
                details = Some(t!(
                    "setup-found-version",
                    version = installation.version,
                    program = installation.executable.display()
                ));
            }
            pi::CheckError::VersionUnreadable {
                executable,
                details: error,
            } => {
                body.push(command("copy-error", t!("setup-error"), error.clone()));
                body.push(hint(t!("setup-needs-node")));
                actions = actions.child(check_again);
                details = Some(t!("setup-found", program = executable.display()));
            }
        }
        // A setup's pi is set in Settings, not installed anew.
        if self.viewed_setup(cx).is_some() {
            actions = actions.child(
                Button::new("setup-manage-setups", t!("setups-manage"))
                    .icon(IconName::Settings)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_settings(&OpenSettings, window, cx)
                    })),
            );
        }
        let shows_auto_check = !matches!(
            error,
            pi::CheckError::Unsupported { installation } if installation.version >= pi::MIN_PI
        );

        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .child(
                v_flex()
                    .w(px(520.))
                    .gap(px(14.))
                    .child(
                        div()
                            .size(ui_px(44., cx))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(12.))
                            .border_1()
                            .border_color(colors.border_variant)
                            .bg(colors.elevated_surface_background)
                            .child(Icon::new(icon).size(IconSize::Medium).color(icon_color)),
                    )
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(ui_px(20., cx))
                                    .line_height(ui_px(28., cx))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(Label::new(text).color(Color::Muted)),
                    )
                    .children(body)
                    .child(actions)
                    .when(shows_auto_check, |this| this.child(auto_check))
                    .when_some(details, |this, details| {
                        this.child(
                            div()
                                .pt(px(12.))
                                .border_t_1()
                                .border_color(colors.border_variant)
                                .child(hint(details)),
                        )
                    }),
            )
            .into_any_element()
    }

    fn open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        let settings = Settings::get(cx).clone();
        let text_field =
            |value: SharedString, placeholder: &'static str, cx: &mut Context<Self>| {
                cx.new(|cx| {
                    let mut input = TextInput::single_line(placeholder, cx);
                    input.set_text(value, cx);
                    input
                })
            };
        self.search_open = false;
        self.mission_control_open = false;
        self.settings_active = true;
        self.refresh_pi_resources(cx);
        if self.settings_page.is_none() {
            self.settings_page = Some(SettingsPage {
                ui_font: text_field(settings.ui_font_family.clone(), ".SystemUIFont", cx),
                code_font: text_field(settings.buffer_font_family.clone(), "JetBrains Mono NL", cx),
                plugin_fields: Default::default(),
                setup_fields: Default::default(),
                scroll: ScrollHandle::new(),
            });
            self.ensure_plugin_fields(cx);
            self.ensure_setup_fields(cx);
        }
        self.ensure_providers(cx);
        window.focus(&self.focus_handle);
        cx.notify();
    }

    /// A text field for every text or number plugin setting on the page.
    fn ensure_plugin_fields(&mut self, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let settings = Settings::get(cx).clone();
        let missing: Vec<PluginSetting> = self
            .plugins
            .read(cx)
            .settings_sections()
            .into_iter()
            .flat_map(|(_, settings)| settings)
            .filter(|setting| {
                matches!(
                    setting.kind,
                    SettingKind::Text { .. } | SettingKind::Number { .. }
                ) && !page.plugin_fields.contains_key(&setting.full_key())
            })
            .collect();
        let mut fields = Vec::new();
        for setting in missing {
            let value = setting.text(&setting.value(&settings));
            let input = cx.new(|cx| {
                let placeholder = match &setting.kind {
                    SettingKind::Text { placeholder, .. } => placeholder.clone(),
                    _ => SharedString::default(),
                };
                let mut input = TextInput::single_line(placeholder, cx);
                input.set_text(value, cx);
                if matches!(setting.kind, SettingKind::Text { secret: true, .. }) {
                    input.set_masked(true, cx);
                }
                input
            });
            fields.push((setting.full_key(), input));
        }
        if let Some(page) = &mut self.settings_page {
            page.plugin_fields.extend(fields);
        }
    }

    /// Saves a plugin text or number field when it is confirmed or loses
    /// focus; a value that does not fit goes back to the saved one.
    fn commit_plugin_field(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(input) = self
            .settings_page
            .as_ref()
            .and_then(|page| page.plugin_fields.get(key))
            .cloned()
        else {
            return;
        };
        let Some(setting) = self.plugins.read(cx).setting(key).cloned() else {
            return;
        };
        let current = setting.value(Settings::get(cx));
        let text = input.read(cx).text().to_string();
        match setting.parse_text(&text) {
            Some(value) if value != current => settings::set(cx, key, value),
            Some(_) => {}
            None => {
                let saved = setting.text(&current);
                input.update(cx, |input, cx| input.set_text(saved, cx));
                self.notice = Some((
                    t!(
                        "settings-does-not-fit",
                        text = text,
                        setting = setting.title
                    ),
                    Color::Warning,
                ));
                cx.notify();
            }
        }
    }

    /// Closes the Settings tab; the session behind it is on screen again.
    fn close_settings(&mut self, cx: &mut Context<Self>) {
        if self.settings_page.take().is_some() {
            let was_on_screen = std::mem::take(&mut self.settings_active);
            // Closed from its tab while a session is on screen: typing there
            // goes on undisturbed.
            if was_on_screen && !self.search_open {
                self.focus_active_chat = true;
            }
            cx.notify();
        }
    }

    /// Saves a font field when it is confirmed or loses focus.
    fn commit_font_field(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let Some(page) = &self.settings_page else {
            return;
        };
        let input = if key == "ui_font_family" {
            &page.ui_font
        } else {
            &page.code_font
        };
        let text = input.read(cx).text().trim().to_string();
        let current = match key {
            "ui_font_family" => Settings::get(cx).ui_font_family.to_string(),
            _ => Settings::get(cx).buffer_font_family.to_string(),
        };
        if !text.is_empty() && text != current {
            settings::set(cx, key, json!(text));
        }
    }

    /// Zed-style settings: each row explains a setting and changes it in
    /// place; the JSON file stays the source of truth and is one click away.
    fn render_settings_page(&self, page: &SettingsPage, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let current = Settings::get(cx).clone();
        let file = cx.global::<settings::SettingsFile>();
        let path = file.path.clone();
        let error = file.error.clone();

        let row = |title: SharedString, description: SharedString, control: AnyElement| {
            h_flex()
                .gap(px(24.))
                .py(px(12.))
                .border_b_1()
                .border_color(colors.border_variant)
                .child(
                    v_flex()
                        .flex_1()
                        // A wide control (many themes) must not squeeze the
                        // text into a column of single letters.
                        .min_w(px(160.))
                        .gap(px(2.))
                        .child(Label::new(title))
                        .child(
                            Label::new(description)
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                )
                .child(div().min_w(px(0.)).child(control))
                .into_any_element()
        };
        let group = |title: SharedString| {
            div().pt(px(24.)).pb(px(4.)).child(
                Label::new(title)
                    .size(LabelSize::Small)
                    .color(Color::Placeholder)
                    .weight(FontWeight::MEDIUM),
            )
        };

        // A segmented control, as in Zed's settings.
        let segmented =
            |key: &'static str, options: Vec<(Value, String, bool)>, cx: &mut Context<Self>| {
                h_flex()
                    .when(options.len() > 3, |this| this.flex_wrap().max_w(px(320.)))
                    .p(px(2.))
                    .gap(px(2.))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(colors.border_variant)
                    .bg(colors.element_background)
                    .children(options.into_iter().map(|(value, label, selected)| {
                        div()
                            .id(ElementId::Name(format!("{key}-{label}").into()))
                            .h(ui_px(24., cx))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .rounded(px(5.))
                            .border_1()
                            .cursor_pointer()
                            .when(selected, |this| {
                                this.bg(colors.elevated_surface_background)
                                    .border_color(colors.border)
                            })
                            .when(!selected, |this| {
                                this.border_color(gpui::transparent_black())
                                    .hover(|style| style.bg(colors.ghost_element_hover))
                            })
                            .on_click(cx.listener(move |_, _, _, cx| {
                                settings::set(cx, key, value.clone());
                            }))
                            .child(Label::new(label).size(LabelSize::Small).color(if selected {
                                Color::Default
                            } else {
                                Color::Muted
                            }))
                    }))
                    .into_any_element()
            };
        let user_themes = cx.global::<settings::UserThemes>();
        let (selected_builtin, selected_custom) =
            match ThemeChoice::from_setting(&current.theme, &user_themes.themes) {
                ThemeChoice::Builtin(theme) => (Some(theme), None),
                ThemeChoice::Custom(theme) => (None, Some(theme.name.clone())),
                ThemeChoice::Missing => (None, None),
            };
        let themes_directory = user_themes.directory.clone();
        let theme_names: Vec<SharedString> = user_themes
            .themes
            .iter()
            .map(|theme| theme.name.clone())
            .collect();
        let theme_problems: Vec<String> = user_themes
            .theme_error
            .iter()
            .cloned()
            .chain(
                user_themes
                    .errors
                    .iter()
                    .map(|error| t!("settings-theme-not-loaded", error = error)),
            )
            .collect();
        let builtin = selected_builtin.unwrap_or_default();
        let palette_control = segmented(
            "theme",
            {
                // Ayu, the default, comes first; the rest keep their order.
                let mut presets: Vec<_> = pi_gui_theme::presets().collect();
                presets.sort_by_key(|(preset, _)| *preset != "ayu");
                presets
                    .into_iter()
                    .map(|(preset, name)| {
                        let choice = BuiltinTheme { preset, ..builtin };
                        let selected = selected_builtin == Some(choice);
                        (json!(choice.setting()), name.to_string(), selected)
                    })
                    .collect()
            },
            cx,
        );
        let mode_control = segmented(
            "theme",
            ThemeMode::OPTIONS
                .into_iter()
                .map(|mode| {
                    let choice = BuiltinTheme { mode, ..builtin };
                    let selected = selected_builtin == Some(choice);
                    (json!(choice.setting()), mode.label(), selected)
                })
                .collect(),
            cx,
        );
        // A width typed into the file that is none of these selects nothing.
        let width_control = segmented(
            "content_max_width",
            vec![
                (
                    json!(settings::DEFAULT_CONTENT_WIDTH),
                    t!("settings-width-standard"),
                    current.content_max_width == Some(settings::DEFAULT_CONTENT_WIDTH),
                ),
                (
                    json!(WIDE_CONTENT_WIDTH),
                    t!("settings-width-wide"),
                    current.content_max_width == Some(WIDE_CONTENT_WIDTH),
                ),
                (
                    json!(settings::CONTENT_WIDTH_FULL),
                    t!("settings-width-full"),
                    current.content_max_width.is_none(),
                ),
            ],
            cx,
        );

        let scrollbar_control = segmented(
            "scrollbar",
            settings::ScrollbarShow::OPTIONS
                .into_iter()
                .map(|option| {
                    (
                        json!(option.setting()),
                        option.label(),
                        current.scrollbar == option,
                    )
                })
                .collect(),
            cx,
        );
        let mention_swatches: Vec<_> = settings::MentionColor::PRESETS
            .into_iter()
            .map(|option| (option, option.resolve(cx.theme())))
            .collect();
        let mention_color_control = h_flex()
            .flex_wrap()
            .max_w(px(320.))
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(7.))
            .border_1()
            .border_color(colors.border_variant)
            .bg(colors.element_background)
            .children(mention_swatches.into_iter().map(|(option, swatch)| {
                let selected = current.mention_color == option;
                let value = json!(option.setting());
                let label = option.label();
                h_flex()
                    .id(ElementId::Name(
                        format!("mention_color-{}", option.setting()).into(),
                    ))
                    .h(ui_px(24., cx))
                    .px(px(10.))
                    .gap(px(6.))
                    .rounded(px(5.))
                    .border_1()
                    .cursor_pointer()
                    .when(selected, |this| {
                        this.bg(colors.elevated_surface_background)
                            .border_color(colors.border)
                    })
                    .when(!selected, |this| {
                        this.border_color(gpui::transparent_black())
                            .hover(|style| style.bg(colors.ghost_element_hover))
                    })
                    .on_click(cx.listener(move |_, _, _, cx| {
                        settings::set(cx, "mention_color", value.clone());
                    }))
                    .child(div().size(ui_px(8., cx)).rounded_full().bg(swatch))
                    .child(Label::new(label).size(LabelSize::Small).color(if selected {
                        Color::Default
                    } else {
                        Color::Muted
                    }))
            }))
            .into_any_element();
        let file_tabs_control = segmented(
            "file_tabs",
            FileTabsPlacement::OPTIONS
                .into_iter()
                .map(|option| {
                    (
                        json!(option.setting()),
                        option.label(),
                        current.file_tabs == option,
                    )
                })
                .collect(),
            cx,
        );

        let auto_update_control = segmented(
            "auto_update",
            AutoUpdate::OPTIONS
                .into_iter()
                .map(|option| {
                    (
                        json!(option.setting()),
                        option.label(),
                        current.auto_update == option,
                    )
                })
                .collect(),
            cx,
        );

        let custom_chips = (!theme_names.is_empty()).then(|| {
            h_flex()
                .flex_wrap()
                .min_w(px(0.))
                .max_w(px(320.))
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(7.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .children(theme_names.into_iter().map(|name| {
                    let selected = selected_custom.as_ref() == Some(&name);
                    div()
                        .id(ElementId::Name(format!("user-theme-{name}").into()))
                        .h(ui_px(24., cx))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .rounded(px(5.))
                        .border_1()
                        .cursor_pointer()
                        .when(selected, |this| {
                            this.bg(colors.elevated_surface_background)
                                .border_color(colors.border)
                        })
                        .when(!selected, |this| {
                            this.border_color(gpui::transparent_black())
                                .hover(|style| style.bg(colors.ghost_element_hover))
                        })
                        .on_click({
                            let name = name.clone();
                            cx.listener(move |_, _, _, cx| {
                                settings::set(cx, "theme", json!(name.to_string()));
                            })
                        })
                        .child(Label::new(name).size(LabelSize::Small).color(if selected {
                            Color::Default
                        } else {
                            Color::Muted
                        }))
                }))
        });
        let custom_control = h_flex()
            .flex_wrap()
            .justify_end()
            .gap(px(6.))
            .children(custom_chips)
            .child(
                Button::new("new-theme", t!("settings-new-theme"))
                    .icon(IconName::Plus)
                    .on_click(
                        cx.listener(|this, _, _, cx| match settings::create_theme_file() {
                            Ok((path, name)) => {
                                settings::set(cx, "theme", json!(name));
                                open_in_editor(&path);
                            }
                            Err(error) => {
                                this.notice = Some((
                                    t!("settings-could-not-create-a-theme", error = error),
                                    Color::Warning,
                                ));
                                cx.notify();
                            }
                        }),
                    ),
            )
            .child(
                IconButton::new("open-themes-folder", IconName::FolderOpen)
                    .tooltip(Tooltip::text(t!("settings-open-the-themes-folder")))
                    .on_click(move |_, _, _| {
                        std::fs::create_dir_all(&themes_directory).ok();
                        platform::reveal_in_file_manager(&themes_directory);
                    }),
            )
            .into_any_element();
        // The language of the interface: what the system has, or one of the
        // catalogs.
        let languages = cx.global::<crate::i18n::UserLanguages>();
        let language_setting = current.language.clone();
        let follows_system = language_setting.eq_ignore_ascii_case(crate::i18n::SYSTEM);
        let language_options: Vec<(Value, String, bool)> = std::iter::once((
            json!(crate::i18n::SYSTEM),
            t!("settings-language-system"),
            follows_system,
        ))
        .chain(languages.available.iter().map(|language| {
            (
                json!(language.code),
                language.name.clone(),
                !follows_system && language.code.eq_ignore_ascii_case(&language_setting),
            )
        }))
        .collect();
        let language_problems = languages.problems.clone();
        let languages_directory = languages.directory.clone().unwrap_or_default();
        let languages_label = sessions::display_path(&languages_directory);
        let language_control = segmented("language", language_options, cx);
        let own_languages_control = h_flex()
            .gap(px(6.))
            .child(
                Button::new("new-language", t!("settings-new-language"))
                    .icon(IconName::Plus)
                    .on_click(cx.listener({
                        let directory = languages_directory.clone();
                        move |this, _, _, cx| match crate::i18n::create_language_file(&directory) {
                            Ok((path, code)) => {
                                settings::set(cx, "language", json!(code));
                                open_in_editor(&path);
                            }
                            Err(error) => {
                                this.notice = Some((
                                    t!("settings-could-not-create-a-language", error = error),
                                    Color::Warning,
                                ));
                                cx.notify();
                            }
                        }
                    })),
            )
            .child(
                IconButton::new("open-languages-folder", IconName::FolderOpen)
                    .tooltip(Tooltip::text(t!("settings-open-the-languages-folder")))
                    .on_click(move |_, _, _| {
                        std::fs::create_dir_all(&languages_directory).ok();
                        platform::reveal_in_file_manager(&languages_directory);
                    }),
            )
            .into_any_element();
        let language_banner = (!language_problems.is_empty()).then(|| {
            v_flex()
                .mt(px(8.))
                .gap(px(4.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(colors.warning_background)
                .children(language_problems.into_iter().map(|problem| {
                    h_flex()
                        .gap(px(8.))
                        .child(
                            Icon::new(IconName::Warning)
                                .size(IconSize::XSmall)
                                .color(Color::Warning),
                        )
                        .child(Label::new(problem).size(LabelSize::Small))
                }))
        });

        let themes_label = sessions::display_path(&settings::themes_directory());
        let theme_banner = (!theme_problems.is_empty()).then(|| {
            v_flex()
                .mt(px(8.))
                .gap(px(4.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(colors.warning_background)
                .children(theme_problems.into_iter().map(|problem| {
                    h_flex()
                        .gap(px(8.))
                        .child(
                            Icon::new(IconName::Warning)
                                .size(IconSize::XSmall)
                                .color(Color::Warning),
                        )
                        .child(Label::new(problem).size(LabelSize::Small))
                }))
        });

        // A value between a smaller and a larger button. Each button saves
        // the value it was given under `key`.
        let stepper = |key: &'static str,
                       label: String,
                       smaller: Value,
                       larger: Value,
                       cx: &App| {
            let save = |value: Value| {
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    settings::set(cx, key, value.clone());
                }
            };
            h_flex()
                .gap(px(4.))
                .child(
                    IconButton::new(
                        ElementId::Name(format!("{key}-down").into()),
                        IconName::Dash,
                    )
                    .tooltip(Tooltip::text(t!("settings-smaller")))
                    .on_click(save(smaller)),
                )
                .child(
                    div()
                        .w(ui_px(44., cx))
                        .flex()
                        .justify_center()
                        .child(Label::new(label)),
                )
                .child(
                    IconButton::new(ElementId::Name(format!("{key}-up").into()), IconName::Plus)
                        .tooltip(Tooltip::text(t!("settings-larger")))
                        .on_click(save(larger)),
                )
                .into_any_element()
        };
        // A text size, in whole pixels.
        let size_stepper = |key: &'static str, size: f32, cx: &App| {
            let step = |delta: f32| {
                let next = (size + delta).clamp(settings::MIN_FONT_SIZE, settings::MAX_FONT_SIZE);
                json!(next as u64)
            };
            stepper(key, format!("{} px", size as u64), step(-1.), step(1.), cx)
        };
        // The interface scale, in tenths.
        let scale_stepper = |scale: f32, cx: &App| {
            stepper(
                "ui_font_scale",
                settings::ui_scale_label(scale),
                json!(settings::step_ui_scale(scale, false)),
                json!(settings::step_ui_scale(scale, true)),
                cx,
            )
        };

        let field = |key: &'static str, input: &Entity<TextInput>, cx: &mut Context<Self>| {
            div()
                .w(px(220.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.editor_background)
                .key_context(SETTINGS_FIELD_CONTEXT)
                .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                    this.commit_font_field(key, cx)
                }))
                .on_mouse_down_out(
                    cx.listener(move |this, _, _, cx| this.commit_font_field(key, cx)),
                )
                .child(input.clone())
                .into_any_element()
        };

        // Each plugin with settings gets its own group after the app's own.
        let mut plugin_rows: Vec<AnyElement> = Vec::new();
        for (name, settings) in self.plugins.read(cx).settings_sections() {
            plugin_rows.push(group(name).into_any_element());
            for setting in settings {
                let control = self.render_plugin_setting(page, &setting, &current, cx);
                plugin_rows.push(row(
                    setting.title.clone(),
                    setting.description.clone().unwrap_or_default(),
                    control,
                ));
            }
        }

        let path_label = sessions::display_path(&path);
        let header = h_flex()
            .gap(px(12.))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(2.))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(ui_px(20., cx))
                                    .line_height(ui_px(28., cx))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(t!("settings-title")),
                            )
                            .child(
                                div()
                                    .px(px(6.))
                                    .py(px(2.))
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(colors.border_variant)
                                    .bg(colors.element_background)
                                    .child(
                                        Label::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Muted)
                                            .monospace(),
                                    ),
                            ),
                    )
                    .child(
                        Label::new(t!("settings-about", file = path_label))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    ),
            )
            .child(
                Button::new("open-settings-file", t!("settings-open-settings-json"))
                    .icon(IconName::File)
                    .style(ButtonStyle::Filled)
                    .on_click({
                        let path = path.clone();
                        move |_, _, _| open_in_editor(&path)
                    }),
            );

        let error_banner = error.map(|error| {
            h_flex()
                .mt(px(16.))
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .bg(colors.error_background)
                .child(
                    Icon::new(IconName::Warning)
                        .size(IconSize::XSmall)
                        .color(Color::Error),
                )
                .child(
                    Label::new(t!("settings-file-unreadable", error = error))
                        .size(LabelSize::Small),
                )
        });

        // The column itself scrolls: it has the page height, so its rows are
        // laid out at full size and the scroll range covers all of them. A
        // full-width parent that scrolls would measure the column ahead of
        // layout and come out short of the last rows.
        let scroll = page.scroll.clone();
        div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .justify_center()
            // Scrolling over the empty sides moves the column too.
            .on_scroll_wheel(move |event, window, _| {
                if scroll.bounds().contains(&event.position) {
                    return;
                }
                let delta = event.delta.pixel_delta(window.line_height()).y;
                let mut offset = scroll.offset();
                offset.y = (offset.y + delta).clamp(-scroll.max_offset().height, px(0.));
                scroll.set_offset(offset);
                window.refresh();
            })
            .child(
                v_flex()
                    .id("settings-page")
                    .track_scroll(&page.scroll)
                    .overflow_y_scroll()
                    .w_full()
                    .max_w(px(720.))
                    .px(px(32.))
                    .py(px(28.))
                    .child(header)
                    .children(error_banner)
                    .child(group(t!("setups-title").into()))
                    .children(self.render_setups(cx))
                    .child(group(t!("settings-model-providers").into()))
                    .children(self.render_providers_setup(cx))
                    .children(self.render_providers(cx))
                    .child(group(t!("settings-language").into()))
                    .child(row(
                        t!("settings-language").into(),
                        t!("settings-language-about").into(),
                        language_control,
                    ))
                    .child(row(
                        t!("settings-your-languages").into(),
                        t!("settings-your-languages-about", folder = languages_label).into(),
                        own_languages_control,
                    ))
                    .children(language_banner)
                    .child(group(t!("settings-appearance").into()))
                    .child(row(
                        t!("settings-theme-palette").into(),
                        t!("settings-theme-palette-about").into(),
                        palette_control,
                    ))
                    .child(row(
                        t!("settings-theme-mode").into(),
                        t!("settings-theme-mode-about").into(),
                        mode_control,
                    ))
                    .child(row(
                        t!("settings-your-themes").into(),
                        t!("settings-your-themes-about", folder = themes_label).into(),
                        custom_control,
                    ))
                    .children(theme_banner)
                    .child(row(
                        t!("settings-chat-width").into(),
                        match current.content_max_width {
                            Some(width) => t!("settings-chat-width-about", width = width),
                            None => t!("settings-chat-width-full-about"),
                        }
                        .into(),
                        width_control,
                    ))
                    .child(row(
                        t!("settings-scrollbar").into(),
                        t!("settings-scrollbar-about").into(),
                        scrollbar_control,
                    ))
                    .child(row(
                        t!("settings-file-tabs").into(),
                        t!("settings-file-tabs-about").into(),
                        file_tabs_control,
                    ))
                    .child(row(
                        t!("settings-mention-color").into(),
                        t!("settings-mention-color-about").into(),
                        mention_color_control,
                    ))
                    .child(group(t!("settings-fonts").into()))
                    .child(row(
                        t!("settings-interface-font").into(),
                        t!("settings-interface-font-about").into(),
                        field("ui_font_family", &page.ui_font, cx),
                    ))
                    .child(row(
                        t!("settings-interface-size").into(),
                        t!("settings-interface-size-about").into(),
                        scale_stepper(current.ui_font_scale, cx),
                    ))
                    .child(row(
                        t!("settings-message-size").into(),
                        t!("settings-message-size-about").into(),
                        size_stepper("agent_font_size", current.agent_font_size, cx),
                    ))
                    .child(row(
                        t!("settings-code-font").into(),
                        t!("settings-code-font-about").into(),
                        field("buffer_font_family", &page.code_font, cx),
                    ))
                    .child(row(
                        t!("settings-code-size").into(),
                        t!("settings-code-size-about").into(),
                        size_stepper("buffer_font_size", current.buffer_font_size, cx),
                    ))
                    .child(group(t!("settings-updates").into()))
                    .child(row(
                        t!("settings-auto-update").into(),
                        t!("settings-auto-update-about").into(),
                        auto_update_control,
                    ))
                    .child(group(t!("settings-behavior").into()))
                    .child(row(
                        t!("settings-notify-on-complete").into(),
                        t!("settings-notify-on-complete-about").into(),
                        self.render_setting_switch(
                            "notify_on_complete",
                            current.notify_on_complete,
                            cx,
                        ),
                    ))
                    .child(self.render_pi_resources_section(cx))
                    .children(plugin_rows),
            )
            .child(Scrollbar::new("settings-scrollbar", page.scroll.clone()))
            .into_any_element()
    }

    /// Boolean toggle switch for a top-level app setting.
    fn render_setting_switch(
        &self,
        key: &'static str,
        on: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let knob = ui_px(20., cx) - px(2. * (1. + 2.));
        div()
            .id(ElementId::Name(format!("app-setting:{key}").into()))
            .w(ui_px(34., cx))
            .h(ui_px(20., cx))
            .p(px(2.))
            .flex()
            .items_center()
            .when(on, |this| this.justify_end())
            .rounded_full()
            .border_1()
            .cursor_pointer()
            .map(|this| {
                if on {
                    this.bg(colors.text_accent).border_color(colors.text_accent)
                } else {
                    this.bg(colors.element_background)
                        .border_color(colors.border)
                }
            })
            .child(div().size(knob).rounded_full().bg(if on {
                colors.editor_background
            } else {
                colors.icon_muted
            }))
            .on_click(cx.listener(move |_, _, _, cx| {
                settings::set(cx, key, json!(!on));
            }))
            .into_any_element()
    }

    /// The control of one plugin setting: a switch, choices, or a field.
    fn render_plugin_setting(
        &self,
        page: &SettingsPage,
        setting: &PluginSetting,
        current: &Settings,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let key = setting.full_key();
        let value = setting.value(current);
        match &setting.kind {
            SettingKind::Boolean => {
                let on = value.as_bool().unwrap_or(false);
                // The switch sits beside scaled labels and scales as one
                // piece, width included. Its knob fills the track inside the
                // 1 px border and 2 px padding, which stay as they are.
                let knob = ui_px(20., cx) - px(2. * (1. + 2.));
                div()
                    .id(ElementId::Name(format!("plugin-setting:{key}").into()))
                    .w(ui_px(34., cx))
                    .h(ui_px(20., cx))
                    .p(px(2.))
                    .flex()
                    .items_center()
                    .when(on, |this| this.justify_end())
                    .rounded_full()
                    .border_1()
                    .cursor_pointer()
                    .map(|this| {
                        if on {
                            this.bg(colors.text_accent).border_color(colors.text_accent)
                        } else {
                            this.bg(colors.element_background)
                                .border_color(colors.border)
                        }
                    })
                    .child(div().size(knob).rounded_full().bg(if on {
                        colors.editor_background
                    } else {
                        colors.icon_muted
                    }))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        settings::set(cx, &key, json!(!on));
                    }))
                    .into_any_element()
            }
            SettingKind::Select(options) => h_flex()
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(7.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.element_background)
                .children(options.iter().enumerate().map(|(index, (option, label))| {
                    let selected = *option == value;
                    let key = key.clone();
                    let option = option.clone();
                    div()
                        .id(ElementId::Name(
                            format!("plugin-setting:{key}:{index}").into(),
                        ))
                        .h(ui_px(24., cx))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .rounded(px(5.))
                        .border_1()
                        .cursor_pointer()
                        .when(selected, |this| {
                            this.bg(colors.elevated_surface_background)
                                .border_color(colors.border)
                        })
                        .when(!selected, |this| {
                            this.border_color(gpui::transparent_black())
                                .hover(|style| style.bg(colors.ghost_element_hover))
                        })
                        .on_click(cx.listener(move |_, _, _, cx| {
                            settings::set(cx, &key, option.clone());
                        }))
                        .child(Label::new(label.clone()).size(LabelSize::Small).color(
                            if selected {
                                Color::Default
                            } else {
                                Color::Muted
                            },
                        ))
                }))
                .into_any_element(),
            SettingKind::Text { .. } | SettingKind::Number { .. } => {
                let Some(input) = page.plugin_fields.get(&key) else {
                    return div().into_any_element();
                };
                let width = if matches!(setting.kind, SettingKind::Number { .. }) {
                    px(100.)
                } else {
                    px(220.)
                };
                let submit_key = key.clone();
                div()
                    .w(width)
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.editor_background)
                    .key_context(SETTINGS_FIELD_CONTEXT)
                    .on_action(cx.listener(move |this, _: &crate::chat::Submit, _, cx| {
                        this.commit_plugin_field(&submit_key, cx)
                    }))
                    .on_mouse_down_out(
                        cx.listener(move |this, _, _, cx| this.commit_plugin_field(&key, cx)),
                    )
                    .child(input.clone())
                    .into_any_element()
            }
        }
    }

    /// Looks for updates of a setup's pi and packages in the background, one
    /// check at a time. A check the user asked for shows in the footer and
    /// says how it ended.
    fn check_pi_updates(&mut self, key: &SetupKey, reason: CheckReason, cx: &mut Context<Self>) {
        let InstallationState::Ready(installation) = self.installation_of(key) else {
            return;
        };
        let installation = installation.clone();
        let Some(setup) = self.setups.get_mut(key) else {
            return;
        };
        cx.notify();
        if !setup.update_check.request(reason) {
            return;
        }
        let check = cx.background_spawn(async move { pi_updates::check(&installation) });
        setup._updates_task = cx.spawn({
            let key = key.clone();
            async move |this, cx| {
                let check = check.await;
                this.update(cx, |this, cx| this.finish_update_check(&key, check, cx))
                    .ok();
            }
        });
    }

    fn finish_update_check(
        &mut self,
        key: &SetupKey,
        check: pi_updates::Check,
        cx: &mut Context<Self>,
    ) {
        let in_view = self.viewed_setup(cx) == *key;
        let Some(setup) = self.setups.get_mut(key) else {
            return;
        };
        let finished = setup.update_check.finish();
        if finished.again {
            let reason = if finished.asked {
                CheckReason::User
            } else {
                CheckReason::PiChanged
            };
            self.check_pi_updates(key, reason, cx);
        } else {
            let failure = setup.updates.apply(check);
            let up_to_date = setup.updates.is_empty();
            if let Some(error) = &failure {
                eprintln!("pi-gpui: could not check for pi updates: {error}");
            }
            if finished.asked {
                match failure {
                    Some(error) => {
                        self.notice =
                            Some((t!("piup-check-failed", error = error), Color::Warning));
                    }
                    None if in_view => {
                        // Updates show as buttons next to the pi version.
                        self.notice = up_to_date.then(|| (t!("piup-up-to-date"), Color::Default));
                    }
                    None => {}
                }
            }
        }
        // Unless another check follows, plugins get their answer.
        if let Some(setup) = self.setups.get_mut(key)
            && !setup.update_check.is_running()
        {
            for waiter in setup.update_waiters.drain(..) {
                waiter.send(()).ok();
            }
        }
        cx.notify();
    }

    /// What the footer is busy with: `pi update`, or a check for updates the
    /// user asked for.
    fn footer_work(&self, cx: &App) -> Option<String> {
        self.pi_updating.clone().or_else(|| {
            self.setups
                .get(&self.viewed_setup(cx))
                .is_some_and(|setup| setup.update_check.is_shown())
                .then(|| t!("piup-checking"))
        })
    }

    fn toggle_update_popover(&mut self, popover: UpdatePopover, cx: &mut Context<Self>) {
        if self.update_popover == Some(popover) {
            self.update_popover = None;
        } else if self
            .update_popover_closed_at
            .is_none_or(|closed| closed.elapsed() > std::time::Duration::from_millis(250))
        {
            self.update_popover = Some(popover);
        }
        cx.notify();
    }

    fn close_update_popover(&mut self, cx: &mut Context<Self>) {
        if self.update_popover.take().is_some() {
            self.update_popover_closed_at = Some(std::time::Instant::now());
            cx.notify();
        }
    }

    /// Runs `pi update <args>` for the setup in view and reports back. The
    /// idle open sessions of its projects restart on the update; those where
    /// pi is working keep what they started with until they are reloaded.
    fn run_pi_update(&mut self, label: String, args: Vec<String>, cx: &mut Context<Self>) {
        let key = self.viewed_setup(cx);
        let InstallationState::Ready(installation) = self.installation_of(&key) else {
            return;
        };
        let installation = installation.clone();
        if self.pi_updating.is_some() {
            return;
        }
        self.update_popover = None;
        self.pi_updating = Some(label.clone());
        let updates_pi = args.is_empty();
        let target = args.clone();
        let job = cx.background_spawn(async move {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            pi_updates::run(&installation, &args)
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                this.pi_updating = None;
                // Only the sessions of this setup run the pi that was updated.
                // Idle ones restart on it; where pi is working it is left be.
                let (mut idle, mut busy) = (Vec::new(), false);
                for entry in &this.workspaces {
                    if entry.chats.is_empty() || this.setup_key(&entry.path, cx) != key {
                        continue;
                    }
                    if entry.has_running_chat(cx) {
                        busy = true;
                    } else {
                        idle.push(entry.path.clone());
                    }
                }
                if result.is_err() {
                    idle.clear();
                }
                if let Some(updates) = this
                    .setups
                    .get_mut(&key)
                    .map(|setup| &mut setup.updates)
                    .filter(|_| result.is_ok())
                {
                    // Drop what was just updated right away; the re-check
                    // below takes a few seconds (npm, `pi list`).
                    match target.as_slice() {
                        [] => updates.pi = None,
                        [flag] if flag == "--extensions" => updates.packages.clear(),
                        sources => updates
                            .packages
                            .retain(|package| !sources.contains(&package.source)),
                    }
                }
                this.notice = Some(match result {
                    Ok(_) if busy => (t!("piup-done-reload", label = label), Color::Default),
                    Ok(_) if !idle.is_empty() => {
                        (t!("piup-done-reloaded", label = label), Color::Default)
                    }
                    Ok(_) => (t!("piup-done", label = label), Color::Default),
                    Err(error) => (
                        t!("piup-failed", label = label, error = error),
                        Color::Warning,
                    ),
                });
                if !idle.is_empty() {
                    // Checks this pi again and then looks for updates.
                    this.restart_projects(idle, false, cx);
                } else if updates_pi {
                    // The version gate runs again and then looks for updates.
                    this.check_setup(key, cx);
                } else {
                    this.check_pi_updates(&key, CheckReason::PiChanged, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn render_pi_version(&self, installation: &Installation, untested: bool) -> AnyElement {
        h_flex()
            .id("pi-version")
            .min_w(px(0.))
            .gap(px(6.))
            .child(Indicator::dot(if untested {
                Color::Warning
            } else {
                Color::Success
            }))
            .child(
                Label::new(if untested {
                    t!("piup-not-tested-chip", version = installation.version)
                } else {
                    format!("pi {}", installation.version)
                })
                .size(LabelSize::Small)
                .color(Color::Muted)
                .truncate(),
            )
            .when(untested, |this| {
                this.tooltip(Tooltip::text(t!(
                    "piup-not-tested-tooltip",
                    major = pi::TESTED_PI.major,
                    minor = pi::TESTED_PI.minor
                )))
            })
            .into_any_element()
    }

    /// Checks for updates again. Like the buttons of a row, it shows only
    /// while the pointer is over the line with the pi version.
    fn render_check_updates_button(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_none()
            .opacity(0.)
            .group_hover(PI_FOOTER_GROUP, |style| style.opacity(1.))
            .child(
                IconButton::new("check-pi-updates", IconName::Refresh)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("piup-check")))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let key = this.viewed_setup(cx);
                        this.check_pi_updates(&key, CheckReason::User, cx);
                    })),
            )
            .into_any_element()
    }

    /// Buttons next to the pi version: a pi update and package updates.
    fn render_update_buttons(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut buttons = Vec::new();
        if let Some(label) = self.footer_work(cx) {
            buttons.push(
                h_flex()
                    .gap(px(4.))
                    .child(Spinner::new().size(IconSize::XSmall))
                    .child(LoadingLabel::new(label).size(LabelSize::XSmall))
                    .into_any_element(),
            );
            return buttons;
        }
        if let Some(version) = self.pi_updates(cx).pi {
            let accent =
                pi_updates::compatibility(version) != pi_updates::PiCompatibility::NeedsAppUpdate;
            let element = self.update_chip(
                "pi-update",
                format!("pi {version}"),
                accent,
                UpdatePopover::Pi,
                cx,
            );
            buttons.push(self.with_update_popover(element, UpdatePopover::Pi, cx));
        }
        let count = self.pi_updates(cx).packages.len();
        if count > 0 {
            let text = t!("piup-extensions", count = count);
            let element = self.update_chip(
                "extension-updates",
                text,
                true,
                UpdatePopover::Extensions,
                cx,
            );
            buttons.push(self.with_update_popover(element, UpdatePopover::Extensions, cx));
        }
        buttons
    }

    /// A button that opens the popover of an update.
    fn update_chip(
        &self,
        id: &'static str,
        text: String,
        accent: bool,
        popover: UpdatePopover,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let colors = cx.theme().colors.clone();
        let open = self.update_popover == Some(popover);
        h_flex()
            .id(id)
            .h(ui_px(20., cx))
            .px(px(6.))
            .gap(px(3.))
            .rounded(px(5.))
            .border_1()
            .border_color(if accent {
                colors.text_accent.opacity(0.35)
            } else {
                colors.border_variant
            })
            .when(open, |this| this.bg(colors.ghost_element_selected))
            .hover(|style| style.bg(colors.ghost_element_hover))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_update_popover(popover, cx)))
            .child(
                Icon::new(IconName::ArrowUp)
                    .size(IconSize::XSmall)
                    .color(if accent { Color::Accent } else { Color::Muted }),
            )
            .child(Label::new(text).size(LabelSize::XSmall).color(if accent {
                Color::Accent
            } else {
                Color::Muted
            }))
    }

    /// A new version of the app that waits for the user to download it. On a
    /// line of its own: it shows without a working pi too, and next to the pi
    /// version it gets cut.
    fn render_app_update(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let UpdateStatus::Available(version) = *AutoUpdater::global(cx).read(cx).status() else {
            return None;
        };
        let chip = self.update_chip(
            "app-update",
            t!("appup-available", version = version),
            true,
            UpdatePopover::App,
            cx,
        );
        let chip = self.with_update_popover(chip, UpdatePopover::App, cx);
        Some(h_flex().child(chip).into_any_element())
    }

    fn render_app_update_popover(&self, cx: &mut Context<Self>) -> AnyElement {
        let updater = AutoUpdater::global(cx).read(cx);
        let UpdateStatus::Available(latest) = *updater.status() else {
            return div().into_any_element();
        };
        let current = updater.current_version();
        self.update_popover_frame(cx)
            .child(
                Label::new(t!("appup-title"))
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
            )
            .child(Label::new(format!("{current} → {latest}")).weight(FontWeight::MEDIUM))
            .child(
                Label::new(t!("appup-about"))
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        Button::new("download-app-update", t!("appup-download"))
                            .style(ButtonStyle::Tinted(TintColor::Accent))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.update_popover = None;
                                AutoUpdater::global(cx)
                                    .update(cx, |updater, cx| updater.download_available(cx));
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("app-update-changes", t!("appup-see-changes")).on_click(
                            move |_, _, cx| cx.open_url(&updater::release_notes_url(latest)),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn with_update_popover(
        &self,
        button: gpui::Stateful<gpui::Div>,
        popover: UpdatePopover,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = (self.update_popover == Some(popover)).then(|| match popover {
            UpdatePopover::App => self.render_app_update_popover(cx),
            UpdatePopover::Pi => self.render_pi_update_popover(cx),
            UpdatePopover::Extensions => self.render_extension_popover(cx),
        });
        div()
            .relative()
            .flex_none()
            .child(button)
            .when_some(content, |this, content| {
                this.child(
                    div().absolute().top_0().left_0().child(
                        deferred(
                            anchored()
                                .anchor(gpui::Corner::BottomLeft)
                                .snap_to_window_with_margin(px(8.))
                                .child(div().pb(px(6.)).child(content)),
                        )
                        .with_priority(1),
                    ),
                )
            })
            .into_any_element()
    }

    fn update_popover_frame(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let colors = cx.theme().colors.clone();
        v_flex()
            .id("update-popover")
            .w(px(320.))
            .p(px(12.))
            .gap(px(10.))
            .rounded(px(10.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_update_popover(cx)))
    }

    fn render_pi_update_popover(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(latest) = self.pi_updates(cx).pi else {
            return div().into_any_element();
        };
        let current = match self.installation(cx) {
            InstallationState::Ready(installation) => installation.version.to_string(),
            _ => "?".to_string(),
        };
        let (note, color, allowed) = match pi_updates::compatibility(latest) {
            pi_updates::PiCompatibility::Supported => (t!("piup-works"), Color::Success, true),
            pi_updates::PiCompatibility::Untested => (
                t!(
                    "piup-not-tested",
                    major = pi::TESTED_PI.major,
                    minor = pi::TESTED_PI.minor
                ),
                Color::Warning,
                true,
            ),
            pi_updates::PiCompatibility::NeedsAppUpdate => (
                t!(
                    "piup-too-new",
                    major = pi::MIN_PI.major,
                    latest = latest.major
                ),
                Color::Error,
                false,
            ),
        };
        self.update_popover_frame(cx)
            .child(
                Label::new(t!("piup-title"))
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
            )
            .child(Label::new(format!("{current} → {latest}")).weight(FontWeight::MEDIUM))
            .child(Label::new(note).size(LabelSize::Small).color(color))
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        Button::new("run-pi-update", t!("piup-update-pi"))
                            .style(ButtonStyle::Tinted(TintColor::Accent))
                            .disabled(!allowed)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.run_pi_update(
                                    t!("piup-updating-pi-to", latest = latest),
                                    Vec::new(),
                                    cx,
                                )
                            })),
                    )
                    .when(!allowed, |this| {
                        this.child(
                            Button::new("pi-update-app", t!("piup-check-for-app-updates"))
                                .on_click(|_, _, cx| {
                                    AutoUpdater::global(cx)
                                        .update(cx, |updater, cx| updater.check(true, cx))
                                }),
                        )
                    }),
            )
            .into_any_element()
    }

    fn render_extension_popover(&self, cx: &mut Context<Self>) -> AnyElement {
        let packages = self.pi_updates(cx).packages.clone();
        let rows: Vec<AnyElement> = packages
            .iter()
            .enumerate()
            .map(|(index, package)| {
                let source = package.source.clone();
                let label = t!("piup-updating-package", package = package.name);
                h_flex()
                    .gap(px(8.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Label::new(package.name.clone()).size(LabelSize::Small))
                            .child(
                                Label::new(format!("{} → {}", package.current, package.latest))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Muted),
                            ),
                    )
                    .child(
                        Button::new(
                            ElementId::Name(format!("update-extension-{index}").into()),
                            t!("piup-update"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_pi_update(label.clone(), vec![source.clone()], cx)
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let count = packages.len();
        self.update_popover_frame(cx)
            .child(
                Label::new(t!("piup-extension-updates"))
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
            )
            .children(rows)
            .when(count > 1, |this| {
                this.child(
                    h_flex().child(
                        Button::new(
                            "update-all-extensions",
                            t!("piup-update-all", count = count),
                        )
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_pi_update(
                                t!("piup-updating-extensions", count = count),
                                vec!["--extensions".to_string()],
                                cx,
                            )
                        })),
                    ),
                )
            })
            .into_any_element()
    }

    fn render_title_bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        let is_active = window.is_window_active();
        let text_color = if is_active {
            Color::Default
        } else {
            Color::Muted
        };

        let (breadcrumb, status) = match &self.active_chat {
            Some(chat) => {
                let chat = chat.read(cx);
                let workspace = chat.workspace();
                let workspace_name = workspace
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| workspace.display().to_string());
                let breadcrumb = h_flex()
                    .id("title-breadcrumb")
                    .gap(px(6.))
                    .min_w(px(0.))
                    .tooltip(Tooltip::text(sessions::display_path(workspace)))
                    .child(
                        Icon::new(IconName::Folder)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(
                        div().flex_none().child(
                            Label::new(workspace_name)
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                    )
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .size(IconSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .child(
                        h_flex()
                            .id("title-session-actions")
                            .min_w(px(0.))
                            .h(ui_px(24., cx))
                            .px(px(6.))
                            .gap(px(4.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .when(self.chat_actions_menu.is_some(), |this| {
                                this.bg(colors.ghost_element_selected)
                            })
                            .hover(|style| style.bg(colors.ghost_element_hover))
                            .tooltip(Tooltip::text(t!("titlebar-session-actions")))
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                window.prevent_default();
                            })
                            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                                if this.chat_actions_menu.is_some() {
                                    this.chat_actions_menu = None;
                                } else {
                                    let click = event.position();
                                    this.chat_actions_menu =
                                        Some(point(click.x, click.y + px(16.)));
                                }
                                cx.notify();
                            }))
                            .child(
                                div().min_w(px(0.)).child(
                                    Label::new(chat.title())
                                        .size(LabelSize::Small)
                                        .weight(FontWeight::MEDIUM)
                                        .color(text_color)
                                        .truncate(),
                                ),
                            )
                            .child(
                                Icon::new(IconName::ChevronDown)
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted),
                            ),
                    )
                    .into_any_element();
                let status = match chat.status() {
                    ChatStatus::Busy => h_flex()
                        .gap(px(6.))
                        .child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                        .child(LoadingLabel::new(t!("titlebar-working")).size(LabelSize::Small)),
                    ChatStatus::Ready => h_flex()
                        .gap(px(6.))
                        .child(Indicator::dot(Color::Success))
                        .child(
                            Label::new(t!("titlebar-ready"))
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                    ChatStatus::Stopped => h_flex()
                        .gap(px(6.))
                        .child(Indicator::dot(Color::Error))
                        .child(
                            Label::new(t!("titlebar-stopped"))
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                };
                (breadcrumb, Some(status))
            }
            None => (
                Label::new("Pi GPUI")
                    .size(LabelSize::Small)
                    .color(Color::Placeholder)
                    .into_any_element(),
                None,
            ),
        };
        let page_title = match self.shown_tab() {
            ShownTab::Settings => Some(t!("titlebar-settings")),
            ShownTab::Search => Some(t!("titlebar-search")),
            ShownTab::MissionControl => Some(t!("mission-title")),
            ShownTab::File(path) => Some(sessions::display_path(&path)),
            _ => None,
        };
        let file_shown = matches!(self.shown_tab(), ShownTab::File(_));
        let (breadcrumb, status) = if let Some(title) = page_title {
            (
                Label::new(title)
                    .size(LabelSize::Small)
                    .weight(FontWeight::MEDIUM)
                    .color(text_color)
                    .into_any_element(),
                None,
            )
        } else {
            (breadcrumb, status)
        };

        let plugin_statuses: Vec<AnyElement> = self
            .plugins
            .read(cx)
            .statuses()
            .iter()
            .map(|status| {
                let indicator = if status.busy {
                    Spinner::new()
                        .size(IconSize::XSmall)
                        .color(status.color)
                        .into_any_element()
                } else {
                    Indicator::dot(status.color).into_any_element()
                };
                let label = if status.busy {
                    LoadingLabel::new(status.text.clone())
                        .size(LabelSize::Small)
                        .color(status.color)
                        .into_any_element()
                } else {
                    Label::new(status.text.clone())
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .into_any_element()
                };
                h_flex()
                    .flex_none()
                    .gap(px(6.))
                    .child(indicator)
                    .child(label)
                    .into_any_element()
            })
            .collect();

        let corners = crate::window_frame::content_corners(window);
        h_flex()
            .id("title-bar")
            .flex_none()
            .w_full()
            .h(ui_px(TITLE_BAR_HEIGHT, cx))
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .bg(if is_active {
                colors.title_bar_background
            } else {
                colors.title_bar_inactive_background
            })
            .border_b_1()
            .border_color(colors.border_variant)
            // Windows moves the window from this hit-test area, as for a
            // native title bar; the buttons inside keep their clicks because
            // they take the mouse press before the system sees it. Occluding
            // stops the press from reaching the root container's `track_focus`,
            // whose `prevent_default` would otherwise cause gpui to swallow
            // `WM_NCLBUTTONDOWN` before Windows starts dragging. Only on
            // Windows: elsewhere a click here still moves focus to the hub,
            // and on Linux the frame's corner resize areas reach into the bar.
            .when(cfg!(target_os = "windows"), |this| this.occlude())
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, _| {
                    // A button in the title bar took the press; a little movement
                    // after it must not turn the click into a window drag.
                    this.title_bar_drag_pending =
                        event.click_count == 1 && !window.default_prevented();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.title_bar_drag_pending = false),
            )
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, window, _| {
                if std::mem::take(&mut this.title_bar_drag_pending) {
                    platform::start_window_drag(window);
                }
            }))
            // Double-click follows the user's macOS setting (zoom or minimize);
            // on Linux it maximizes, and a right click opens the window menu.
            // Windows does both itself on its drag area.
            .on_click(|event, window, _| {
                if event.click_count() >= 2 {
                    if cfg!(target_os = "macos") {
                        window.titlebar_double_click();
                    } else if !cfg!(target_os = "windows") {
                        window.zoom_window();
                    }
                }
            })
            .when(!cfg!(target_os = "macos"), |this| {
                this.on_mouse_down(MouseButton::Right, |event, window, _| {
                    window.show_window_menu(event.position)
                })
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    // The breadcrumb starts right after the traffic lights,
                    // which are hidden in full screen (and absent on Linux).
                    .pl(px(
                        if window.is_fullscreen() || !cfg!(target_os = "macos") {
                            12.
                        } else {
                            TRAFFIC_LIGHT_PADDING
                        },
                    ))
                    // The Windows caption buttons reach the window's corner.
                    .pr(px(if cfg!(target_os = "windows") { 0. } else { 10. }))
                    .gap(px(12.))
                    .children(self.render_dock_toggle(DockSide::Left, cx))
                    .child(div().flex_1().min_w(px(0.)).flex().child(breadcrumb))
                    .when_some(
                        (!file_shown)
                            .then_some(self.active_chat.as_ref())
                            .flatten()
                            .map(|chat| chat.read(cx).workspace().to_path_buf())
                            .and_then(|workspace| self.render_worktree_badge(&workspace, cx)),
                        |this, badge| this.child(badge),
                    )
                    .children(plugin_statuses)
                    .children(status)
                    .children(self.render_update_chip(cx))
                    .child({
                        let (running_count, waiting_count) = self.agent_activity_counts(cx);
                        let active = self.mission_control_open;
                        h_flex()
                            .id("titlebar-mission-control")
                            .h(ui_px(24., cx))
                            .px(px(6.))
                            .gap(px(5.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .when(active, |this| this.bg(colors.ghost_element_selected))
                            .hover(|style| style.bg(colors.ghost_element_hover))
                            .tooltip(Tooltip::with_keys(t!("mission-title"), "⌘⇧O"))
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                window.prevent_default();
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_mission_control(&ToggleMissionControl, window, cx)
                            }))
                            .map(|this| {
                                if waiting_count > 0 {
                                    this.child(Indicator::dot(Color::Warning)).child(
                                        Label::new(format!("{waiting_count}"))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Warning),
                                    )
                                } else if running_count > 0 {
                                    this.child(
                                        Spinner::new().size(IconSize::XSmall).color(Color::Accent),
                                    )
                                    .child(
                                        Label::new(format!("{running_count}"))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Accent),
                                    )
                                } else {
                                    this.child(
                                        Icon::new(IconName::Sparkle).size(IconSize::Small).color(
                                            if active { Color::Accent } else { Color::Muted },
                                        ),
                                    )
                                }
                            })
                    })
                    .child(
                        IconButton::new("command-palette", IconName::Search)
                            .tooltip(Tooltip::with_keys(t!("titlebar-command-palette"), "⌘K"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_palette(crate::palette::PaletteMode::Commands, window, cx)
                            })),
                    )
                    .when_some(
                        (!file_shown).then(|| self.active_chat.clone()).flatten(),
                        |this, chat| {
                            this.child(
                                IconButton::new("session-tree", IconName::ListTree)
                                    .tooltip(Tooltip::with_keys(t!("titlebar-session-tree"), "⌘⇧T"))
                                    .on_click(move |_, window, cx| {
                                        chat.update(cx, |chat, cx| chat.toggle_tree(window, cx))
                                    }),
                            )
                        },
                    )
                    .when(!file_shown, |this| {
                        this.child({
                            let expanded = cx.global::<DetailsExpanded>().expanded;
                            IconButton::new(
                                "toggle-details",
                                if expanded {
                                    IconName::Eye
                                } else {
                                    IconName::EyeOff
                                },
                            )
                            .tooltip(Tooltip::with_keys(
                                if expanded {
                                    t!("titlebar-collapse-step-details")
                                } else {
                                    t!("titlebar-expand-step-details")
                                },
                                "⌘⇧E",
                            ))
                            .on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.toggle_details(&ToggleDetails, window, cx)
                                },
                            ))
                        })
                    })
                    .children(self.render_dock_toggle(DockSide::Right, cx))
                    .when(!cfg!(target_os = "macos"), |this| {
                        this.child(
                            IconButton::new("app-menu", IconName::Ellipsis)
                                .toggle_state(self.app_menu.is_some())
                                .tooltip(Tooltip::text(t!("titlebar-settings-and-more")))
                                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                                    // Below the button, right edges roughly aligned.
                                    let click = event.position();
                                    this.app_menu =
                                        Some(point(click.x + px(14.), click.y + px(18.)));
                                    cx.notify();
                                })),
                        )
                    })
                    .children(render_window_controls(window, cx)),
            )
    }

    /// Title bar button for a dock, hidden while the dock holds no panels.
    fn render_dock_toggle(&self, side: DockSide, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dock = self.docks.dock(side);
        if dock.panels.is_empty() {
            return None;
        }
        let (id, icon, title, keys) = match side {
            DockSide::Left => (
                "toggle-left-dock",
                IconName::PanelLeft,
                t!("titlebar-left-panel"),
                "⌘B",
            ),
            DockSide::Right => (
                "toggle-right-dock",
                IconName::PanelRight,
                t!("titlebar-right-panel"),
                "⌘R",
            ),
        };
        Some(
            IconButton::new(id, icon)
                .toggle_state(dock.open)
                .tooltip(Tooltip::with_keys(title, keys))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let open = !this.docks.dock(side).open;
                    this.set_dock_open(side, open, cx);
                }))
                .into_any_element(),
        )
    }

    /// Zed-style: quiet while downloading, a button once the update is ready.
    fn render_update_chip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match AutoUpdater::global(cx).read(cx).status().clone() {
            UpdateStatus::Downloading(version) => Some(
                h_flex()
                    .flex_none()
                    .gap(px(6.))
                    .child(Spinner::new().size(IconSize::XSmall).color(Color::Muted))
                    .child(
                        Label::new(t!("titlebar-downloading", version = version))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                    .into_any_element(),
            ),
            UpdateStatus::Ready(version) => Some(
                Button::new("restart-to-update", t!("titlebar-restart-to-update"))
                    .icon(IconName::Refresh)
                    .style(ButtonStyle::Tinted(TintColor::Accent))
                    .tooltip(Tooltip::text(t!("titlebar-downloaded", version = version)))
                    .on_click(cx.listener(|this, _, window, cx| this.restart_to_update(window, cx)))
                    .into_any_element(),
            ),
            _ => None,
        }
    }

    /// Compact bottom status bar showing the active model and its live usage.
    fn render_status_bar(
        &self,
        corners: gpui::Corners<Pixels>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let active_chat = self.active_chat.clone();
        let snapshot = active_chat
            .as_ref()
            .and_then(|chat| chat.read(cx).usage_snapshot());

        let left: AnyElement = match (&active_chat, &snapshot) {
            (Some(chat), Some(usage)) => {
                let chat = chat.clone();
                h_flex()
                    .id("statusbar-model")
                    .min_w(px(0.))
                    .overflow_hidden()
                    .h(ui_px(18., cx))
                    .px(px(6.))
                    .gap(px(6.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|style| style.bg(colors.ghost_element_hover))
                    .tooltip(Tooltip::with_keys(t!("chat-change-model"), "⌘⇧M"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate(chat.clone(), cx);
                        chat.update(cx, |chat, cx| chat.open_model_picker_now(window, cx));
                    }))
                    .child(Indicator::dot(if usage.is_local {
                        Color::Success
                    } else {
                        Color::Accent
                    }))
                    .child(
                        div().min_w(px(0.)).child(
                            Label::new(usage.model_name.clone())
                                .size(LabelSize::XSmall)
                                .weight(FontWeight::MEDIUM)
                                .color(Color::Default)
                                .truncate(),
                        ),
                    )
                    .child(
                        Label::new(usage.provider.clone())
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .into_any_element()
            }
            _ => Label::new(format!("Pi GPUI v{}", env!("CARGO_PKG_VERSION")))
                .size(LabelSize::XSmall)
                .color(Color::Placeholder)
                .into_any_element(),
        };

        let right: Option<AnyElement> = active_chat.zip(snapshot).map(|(chat, usage)| {
            let mut items: Vec<AnyElement> = Vec::new();

            // Context window usage bar + percentage.
            if let Some(window_tokens) = usage.context_window {
                let fraction = usage.context_fraction.unwrap_or(0.);
                let near_compact = usage
                    .compact_at_fraction
                    .is_some_and(|at| fraction >= at - 0.05)
                    || fraction >= 0.9;
                let fill_color = if fraction >= 0.9 {
                    colors.error
                } else if near_compact {
                    colors.warning
                } else {
                    colors.text_accent
                };
                let bar_width = (fraction.clamp(0., 1.) * 36.)
                    .round()
                    .max(if fraction > 0. { 2. } else { 0. });
                let pct = format!("{:.0}", fraction * 100.);
                let detail = match usage.context_tokens {
                    Some(used) => format!(
                        "{} / {}",
                        ChatView::format_token_count(used),
                        ChatView::format_token_count(window_tokens)
                    ),
                    None => ChatView::format_token_count(window_tokens),
                };
                items.push(
                    h_flex()
                        .gap(px(5.))
                        .child(
                            div()
                                .w(px(36.))
                                .h(ui_px(4., cx))
                                .rounded_full()
                                .overflow_hidden()
                                .bg(colors.border)
                                .child(
                                    div()
                                        .h_full()
                                        .w(px(bar_width))
                                        .rounded_full()
                                        .bg(fill_color),
                                ),
                        )
                        .child(
                            Label::new(t!("status-usage-context", percent = pct))
                                .size(LabelSize::XSmall)
                                .color(if fraction >= 0.9 {
                                    Color::Error
                                } else if near_compact {
                                    Color::Warning
                                } else {
                                    Color::Muted
                                }),
                        )
                        .child(
                            Label::new(format!("({detail})"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                        .into_any_element(),
                );
            }

            // Plan / model quota usage (Unlimited for local models, live rate limits for subscriptions, cost for API).
            if usage.is_local {
                items.push(
                    h_flex()
                        .gap(px(4.))
                        .child(
                            Label::new(format!("∞ {}", t!("status-usage-unlimited")))
                                .size(LabelSize::XSmall)
                                .weight(FontWeight::MEDIUM)
                                .color(Color::Success),
                        )
                        .child(
                            Label::new(format!("· {}", t!("status-usage-local")))
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        )
                        .into_any_element(),
                );
            } else if !usage.limits.is_empty() {
                for limit in &usage.limits {
                    let frac = (limit.used_percent / 100.).clamp(0., 1.);
                    let bar_w = (frac * 28.).round().max(if frac > 0. { 2. } else { 0. });
                    let (bar_color, text_color) = if limit.used_percent >= 90. {
                        (colors.error, Color::Error)
                    } else if limit.used_percent >= 75. {
                        (colors.warning, Color::Warning)
                    } else {
                        (colors.text_accent, Color::Default)
                    };
                    let mut text = format!("{} {:.0}%", limit.label, limit.used_percent);
                    if let Some(resets) = &limit.resets_in {
                        text.push_str(&format!(" ({resets})"));
                    }
                    items.push(
                        h_flex()
                            .gap(px(5.))
                            .child(
                                div()
                                    .w(px(28.))
                                    .h(ui_px(4., cx))
                                    .rounded_full()
                                    .overflow_hidden()
                                    .bg(colors.border)
                                    .child(
                                        div().h_full().w(px(bar_w)).rounded_full().bg(bar_color),
                                    ),
                            )
                            .child(Label::new(text).size(LabelSize::XSmall).color(text_color))
                            .into_any_element(),
                    );
                }
            } else if usage.subscription {
                items.push(
                    Label::new(t!("chat-subscription"))
                        .size(LabelSize::XSmall)
                        .color(Color::Muted)
                        .into_any_element(),
                );
            } else {
                items.push(
                    Label::new(format!("${:.2}", usage.cost))
                        .size(LabelSize::XSmall)
                        .weight(FontWeight::MEDIUM)
                        .color(Color::Default)
                        .monospace()
                        .into_any_element(),
                );
            }

            if usage.session_tokens > 0 {
                items.push(
                    Label::new(t!(
                        "status-usage-tokens",
                        tokens = ChatView::format_token_count(usage.session_tokens)
                    ))
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder)
                    .into_any_element(),
                );
            }

            if let Some(speed) = usage.last_speed {
                items.push(
                    Label::new(speed)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder)
                        .into_any_element(),
                );
            }

            let mut row = h_flex()
                .id("statusbar-usage")
                .flex_none()
                .h(ui_px(18., cx))
                .px(px(6.))
                .gap(px(10.))
                .rounded(px(4.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.ghost_element_hover))
                .tooltip(Tooltip::text(t!("status-usage-tooltip")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.activate(chat.clone(), cx);
                    chat.update(cx, |chat, cx| chat.toggle_usage_popover(cx));
                }));
            for item in items {
                row = row.child(item);
            }
            row.into_any_element()
        });

        h_flex()
            .flex_none()
            .w_full()
            .min_w(px(0.))
            .overflow_hidden()
            .h(ui_px(24., cx))
            .px(px(8.))
            .gap(px(10.))
            .justify_between()
            .border_t_1()
            .border_color(colors.border_variant)
            .bg(colors.title_bar_background)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .child(left)
            .children(right)
            .into_any_element()
    }

    fn render_placeholder(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let no_workspaces = self.workspaces.is_empty();
        v_flex()
            .flex_1()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .child(
                Icon::new(if no_workspaces {
                    IconName::Folder
                } else {
                    IconName::Message
                })
                .size(IconSize::Large)
                .color(Color::Placeholder),
            )
            .child(
                Label::new(if no_workspaces {
                    t!("hub-empty-no-projects")
                } else {
                    t!("hub-empty-no-session")
                })
                .color(Color::Muted),
            )
            .child(if no_workspaces {
                h_flex()
                    .gap(px(8.))
                    .child(
                        Button::new("placeholder-add-workspace", t!("hub-add-project"))
                            .icon(IconName::Plus)
                            .style(ButtonStyle::Filled)
                            .size(ButtonSize::Medium)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.prompt_add_workspace(&AddWorkspace, window, cx)
                            })),
                    )
                    .child(KeyHint::new("⌘O"))
            } else {
                h_flex()
                    .gap(px(6.))
                    .child(
                        Label::new(t!("hub-new-session"))
                            .size(LabelSize::Small)
                            .color(Color::Placeholder),
                    )
                    .child(KeyHint::new("⌘N"))
            })
    }
}

impl Focusable for HubView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HubView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let corners = crate::window_frame::content_corners(window);
        let viewport_width = f32::from(window.viewport_size().width);
        if let Some(provider) = self.pending_login.take() {
            self.show_providers(provider, window, cx);
        }
        if std::mem::take(&mut self.focus_active_file) {
            self.focus_file(window, cx);
        }
        if std::mem::take(&mut self.focus_active_chat) {
            match self.shown_tab() {
                ShownTab::File(_) => self.focus_file(window, cx),
                ShownTab::Chat(_) => match &self.active_chat {
                    Some(chat) => window.focus(&chat.read(cx).composer_focus_handle(cx)),
                    // Keep hub shortcuts (⌘N, ⌘1…) working without a chat.
                    None => window.focus(&self.focus_handle),
                },
                ShownTab::Settings
                | ShownTab::Search
                | ShownTab::MissionControl
                | ShownTab::None => window.focus(&self.focus_handle),
            }
        }

        // Panels follow the active session, wherever it was switched.
        let active_id = self.active_chat.as_ref().map(|chat| chat.entity_id());
        if self.panels_follow != active_id {
            self.panels_follow = active_id;
            cx.defer_in(window, |this, _, cx| this.refresh_visible_panels(cx));
        }
        self.sync_palette_before_render(cx);
        let colors = cx.theme().colors.clone();
        self.animation
            .set_active(self.sidebar_is_animating(cx) || self.resources.loading, cx);

        let notice = self.notice.clone().map(|(message, color)| {
            let (icon, background, border) = match color {
                Color::Error => (IconName::Warning, colors.error_background, colors.error),
                Color::Warning => (IconName::Warning, colors.warning_background, colors.warning),
                _ => (IconName::Info, colors.info_background, colors.info),
            };
            h_flex()
                .flex_none()
                .gap(px(8.))
                .px(px(12.))
                .py(px(6.))
                .bg(background)
                .border_b_1()
                .border_color(border.opacity(0.3))
                .child(Icon::new(icon).size(IconSize::XSmall).color(color))
                .child(
                    div()
                        .flex_1()
                        // Wraps a long message, which would push the button
                        // out of the window.
                        .min_w(px(0.))
                        .child(Label::new(message).size(LabelSize::Small)),
                )
                .child(
                    IconButton::new("dismiss-notice", IconName::Close)
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("titlebar-dismiss")))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.notice = None;
                            cx.notify();
                        })),
                )
        });

        // Only the file tab on screen watches its file for changes.
        let visible_file = self.visible_file();
        for tab in &self.file_tabs {
            let shown = visible_file.as_deref() == Some(tab.path.as_path());
            tab.view.update(cx, |view, cx| view.set_shown(shown, cx));
        }

        // Cached: sidebar ticks and hub updates reuse the chat's last frame
        // unless the chat itself was notified.
        let main = match self.shown_tab() {
            ShownTab::Settings => match self.settings_page.as_ref() {
                Some(page) => self.render_settings_page(page, cx),
                None => self.render_placeholder(cx).into_any_element(),
            },
            ShownTab::Search => match self.render_search_page(cx) {
                Some(search_page) => search_page,
                None => self.render_placeholder(cx).into_any_element(),
            },
            ShownTab::MissionControl => self.render_mission_control_page(cx),
            ShownTab::File(path) => match self.file_tabs.iter().find(|tab| tab.path == path) {
                Some(tab) => div()
                    .flex_1()
                    .min_h(px(0.))
                    .child(
                        AnyView::from(tab.view.clone())
                            .cached(StyleRefinement::default().size_full()),
                    )
                    .into_any_element(),
                None => self.render_placeholder(cx).into_any_element(),
            },
            ShownTab::Chat(chat) => div()
                .flex_1()
                .min_h(px(0.))
                .child(AnyView::from(chat).cached(StyleRefinement::default().size_full()))
                .into_any_element(),
            ShownTab::None => match self.installation(cx) {
                InstallationState::Failed(error) => self.render_pi_setup(&error.clone(), cx),
                _ => self.render_placeholder(cx).into_any_element(),
            },
        };

        // Bottom status bar: displays the selected model and its live usage
        // (or "∞ Unlimited · Local" for local models).
        let status_bar = self.render_status_bar(corners, cx);

        let content =
            v_flex()
                .key_context(KEY_CONTEXT)
                .track_focus(&self.focus_handle)
                .on_action(cx.listener(Self::prompt_add_workspace))
                .on_action(cx.listener(Self::new_chat))
                .on_action(cx.listener(Self::close_active_chat))
                .on_action(cx.listener(Self::run_plugin_command))
                .on_action(cx.listener(Self::toggle_details))
                .on_action(cx.listener(Self::select_session))
                .on_action(cx.listener(Self::open_settings))
                .on_action(cx.listener(Self::open_session_search))
                .on_action(cx.listener(Self::open_command_palette))
                .on_action(cx.listener(Self::open_quick_file))
                .on_action(cx.listener(Self::toggle_mission_control))
                .on_action(cx.listener(Self::toggle_left_dock))
                .on_action(cx.listener(Self::toggle_right_dock))
                .on_action(cx.listener(Self::toggle_files))
                .on_action(cx.listener(Self::toggle_changes))
                .on_action(cx.listener(Self::toggle_terminal))
                .on_action(cx.listener(Self::reload_sessions))
                .on_action(cx.listener(Self::reload_all_sessions))
                .on_action(cx.listener(|this, _: &IncreaseTextSize, _, cx| {
                    this.change_text_size(Some(1.), cx)
                }))
                .on_action(cx.listener(|this, _: &DecreaseTextSize, _, cx| {
                    this.change_text_size(Some(-1.), cx)
                }))
                .on_action(
                    cx.listener(|this, _: &ResetTextSize, _, cx| this.change_text_size(None, cx)),
                )
                .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                    let Some(resizing) = this.resizing else {
                        return;
                    };
                    if event.pressed_button != Some(MouseButton::Left) {
                        this.resizing = None;
                        this.save(cx);
                        return;
                    }
                    let x = f32::from(event.position.x);
                    let viewport_width = f32::from(window.viewport_size().width);
                    match resizing {
                        Resize::Dock(side) => {
                            let width = match side {
                                DockSide::Left => x,
                                DockSide::Right => viewport_width - x,
                            };
                            this.docks.dock_mut(side).width =
                                width.clamp(side.min_width(), side.max_width());
                        }
                        Resize::FilePane => {
                            let left_width = this.shown_dock_width(DockSide::Left);
                            let right_width = this.shown_dock_width(DockSide::Right);
                            let dragged = viewport_width - x - right_width;
                            this.file_pane_width = Some(effective_file_pane_width(
                                Some(dragged),
                                viewport_width,
                                left_width,
                                right_width,
                                MAIN_MIN_WIDTH,
                                FILE_PANE_MIN_WIDTH,
                                FILE_PANE_MAX_WIDTH,
                            ));
                        }
                    }
                    cx.notify();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.resizing.take().is_some() {
                            this.save(cx);
                        }
                    }),
                )
                .on_action(|_: &Minimize, window, _| window.minimize_window())
                .on_action(|_: &Zoom, window, _| window.zoom_window())
                .on_action(|_: &ToggleFullScreen, window, _| window.toggle_fullscreen())
                .on_modifiers_changed(cx.listener(|this, event: &ModifiersChangedEvent, _, cx| {
                    // ⌘ on macOS, Ctrl elsewhere, and nothing else held.
                    let modifiers = &event.modifiers;
                    let other = if cfg!(target_os = "macos") {
                        modifiers.control
                    } else {
                        modifiers.platform
                    };
                    let held =
                        modifiers.secondary() && !modifiers.shift && !modifiers.alt && !other;
                    if held != this.command_held {
                        this.command_held = held;
                        cx.notify();
                    }
                }))
                .size_full()
                .font_family(crate::settings::Settings::get(cx).ui_font_family.clone())
                .bg(colors.editor_background)
                .rounded_tl(corners.top_left)
                .rounded_tr(corners.top_right)
                .rounded_bl(corners.bottom_left)
                .rounded_br(corners.bottom_right)
                .text_color(colors.text)
                .text_size(ui_px(14., cx))
                .line_height(ui_px(21., cx))
                .child(self.render_title_bar(window, cx))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h(px(0.))
                        .children(self.render_dock(DockSide::Left, cx))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .h_full()
                                .children(self.render_tab_bar(cx))
                                .children(notice)
                                .child(main),
                        )
                        .children(self.render_file_pane(viewport_width, cx))
                        .children(self.render_dock(DockSide::Right, cx)),
                )
                .child(status_bar)
                .children(
                    self.session_menu
                        .as_ref()
                        .map(|menu| self.render_session_menu(menu, cx)),
                )
                .children(
                    self.project_menu
                        .as_ref()
                        .map(|menu| self.render_project_menu(menu, cx)),
                )
                .children(
                    self.panel_menu
                        .as_ref()
                        .map(|menu| self.render_panel_menu(menu, cx)),
                )
                .children(
                    self.app_menu
                        .map(|position| self.render_app_menu(position, cx)),
                )
                .children(
                    self.chat_actions_menu
                        .and_then(|position| self.render_chat_actions_menu(position, cx)),
                )
                .children(
                    self.worktree_menu
                        .as_ref()
                        .map(|menu| self.render_worktree_menu(menu, cx)),
                )
                .children(self.render_command_palette(cx));
        crate::window_frame::decorate(content, window, cx)
    }
}

/// Minimize, maximize and close, when the app draws its own frame (Linux
/// without server-side decorations, and Windows, where gpui always hides the
/// native title bar). The window manager draws them otherwise.
fn render_window_controls(window: &Window, cx: &App) -> Option<AnyElement> {
    if cfg!(target_os = "windows") {
        return Some(render_caption_buttons(window, cx));
    }
    if !matches!(
        window.window_decorations(),
        gpui::Decorations::Client { .. }
    ) {
        return None;
    }
    let controls = window.window_controls();
    let maximized = window.is_maximized();
    Some(
        h_flex()
            .flex_none()
            .gap(px(4.))
            .ml(px(4.))
            .when(controls.minimize, |this| {
                this.child(
                    IconButton::new("window-minimize", IconName::Dash)
                        .tooltip(Tooltip::text(t!("titlebar-minimize")))
                        .on_click(|_, window, _| window.minimize_window()),
                )
            })
            .when(controls.maximize, |this| {
                this.child(
                    IconButton::new(
                        "window-maximize",
                        if maximized {
                            IconName::Restore
                        } else {
                            IconName::Maximize
                        },
                    )
                    .tooltip(Tooltip::text(if maximized {
                        t!("titlebar-restore")
                    } else {
                        t!("titlebar-maximize")
                    }))
                    .on_click(|_, window, _| window.zoom_window()),
                )
            })
            .child(
                IconButton::new("window-close", IconName::Close)
                    .tooltip(Tooltip::text(t!("titlebar-close")))
                    .on_click(|_, window, _| window.remove_window()),
            )
            .into_any_element(),
    )
}

/// The Windows caption buttons, done as in Zed: each one is a hit-test area
/// and has no click handler. The system then treats them as the buttons of a
/// native title bar: gpui minimizes, maximizes or restores and closes on the
/// press, and Windows 11 shows its snap layouts over the maximize button.
fn render_caption_buttons(window: &Window, cx: &App) -> AnyElement {
    let hover = cx.theme().colors.ghost_element_hover;
    // The red of the system's own close button.
    let close_hover: gpui::Hsla = gpui::rgb(0xe81123).into();
    let button = |id: &'static str, icon: IconName, area: WindowControlArea| {
        h_flex()
            .id(id)
            // Not part of the title bar's drag area underneath.
            .occlude()
            .w(px(40.))
            .h_full()
            .justify_center()
            .hover(move |style| {
                style.bg(if area == WindowControlArea::Close {
                    close_hover
                } else {
                    hover
                })
            })
            .window_control_area(area)
            .child(Icon::new(icon).size(IconSize::Small).color(Color::Muted))
    };
    h_flex()
        .flex_none()
        .h_full()
        .ml(px(4.))
        .child(button(
            "window-minimize",
            IconName::Dash,
            WindowControlArea::Min,
        ))
        .child(button(
            "window-maximize",
            if window.is_maximized() {
                IconName::Restore
            } else {
                IconName::Maximize
            },
            WindowControlArea::Max,
        ))
        .child(button(
            "window-close",
            IconName::Close,
            WindowControlArea::Close,
        ))
        .into_any_element()
}

struct PanelMenu {
    kind: PanelKind,
    position: Point<Pixels>,
}

fn load_docks(path: &Path) -> Docks {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .map(|state| Docks::from_json(&state["docks"]))
        .unwrap_or_default()
}

/// The width the file pane was dragged to, in pixels; `None` when it was
/// never dragged and splits the room beside the docks with the main column.
fn load_file_pane_width(path: &Path) -> Option<f32> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|state| state.get("filePaneWidth").and_then(parse_file_pane_width))
}

fn parse_file_pane_width(value: &Value) -> Option<f32> {
    let width = value.as_f64()? as f32;
    width
        .is_finite()
        .then(|| width.clamp(FILE_PANE_MIN_WIDTH, FILE_PANE_MAX_WIDTH))
}

/// Width of the file pane, in pixels: half the room beside the docks when
/// nothing was dragged, else the dragged width. The main column keeps at least
/// `main_min` while there is room for it.
fn effective_file_pane_width(
    saved: Option<f32>,
    viewport_width: f32,
    left_dock_width: f32,
    right_dock_width: f32,
    main_min: f32,
    pane_min: f32,
    pane_max: f32,
) -> f32 {
    let available = viewport_width - left_dock_width - right_dock_width;
    let room = (available - main_min).clamp(pane_min, pane_max);
    match saved {
        Some(width) => width.clamp(pane_min, room),
        None => (available / 2.).clamp(pane_min, room),
    }
}

/// `state.json` in the app data directory. App data lives apart from pi's own
/// files, as the principles require.
fn state_file_path() -> Option<PathBuf> {
    Some(sessions::app_data_directory()?.join("state.json"))
}

fn load_state(path: &Path) -> Vec<(PathBuf, bool)> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    let state: Value = match serde_json::from_slice(&bytes) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("pi-gpui: ignoring unreadable {}: {error}", path.display());
            return Vec::new();
        }
    };
    state["workspaces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|workspace| {
            // Versions up to 0.2.21 saved Windows paths as `\\?\C:\…`, which
            // never matched the folder pi keeps the project's sessions in.
            let path = platform::without_verbatim_prefix(Path::new(workspace["path"].as_str()?));
            Some((path, workspace["expanded"].as_bool().unwrap_or(true)))
        })
        .collect()
}

fn load_hidden_sessions(path: &Path) -> HashSet<PathBuf> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|state| {
            state["hiddenSessions"].as_array().map(|paths| {
                paths
                    .iter()
                    .filter_map(|path| path.as_str().map(PathBuf::from))
                    .collect()
            })
        })
        .unwrap_or_default()
}

/// Step details start collapsed unless the user expanded them last time.
fn load_expand_details(path: &Path) -> bool {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|state| state["expandDetails"].as_bool())
        .unwrap_or(false)
}

/// The height the preview in the session tree was dragged to, if it was.
fn load_tree_preview_height(path: &Path) -> Option<f32> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|state| state["treePreviewHeight"].as_f64())
        .filter(|height| height.is_finite() && *height > 0.)
        .map(|height| height as f32)
}

fn write_atomically(path: &Path, value: &Value) -> Result<(), String> {
    let directory = path.parent().ok_or("no parent folder")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    let contents = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    fs::rename(&temporary, path).map_err(|error| error.to_string())
}

/// The file name alone, or with the shortest parent that tells same-named
/// open files apart (`src/index.html`, `docs/index.html`).
fn file_tab_title(path: &Path, open: &[PathBuf]) -> String {
    let Some(name) = path.file_name() else {
        return path.display().to_string();
    };
    let same_name: Vec<&Path> = open
        .iter()
        .map(PathBuf::as_path)
        .filter(|other| other.file_name() == Some(name))
        .collect();
    if same_name.len() < 2 {
        return name.to_string_lossy().into_owned();
    }
    let components: Vec<_> = path.components().map(|part| part.as_os_str()).collect();
    for depth in 2..=components.len() {
        let suffix = &components[components.len() - depth..];
        let unique = same_name
            .iter()
            .all(|other| *other == path || !path_ends_with(other, suffix));
        if unique {
            return suffix.iter().collect::<PathBuf>().display().to_string();
        }
    }
    path.display().to_string()
}

fn path_ends_with(path: &Path, suffix: &[&std::ffi::OsStr]) -> bool {
    let components: Vec<_> = path.components().map(|part| part.as_os_str()).collect();
    components.len() >= suffix.len() && components[components.len() - suffix.len()..] == *suffix
}

pub(crate) use crate::platform::open_in_editor;

#[cfg(test)]
mod tests {
    use super::*;

    /// The traffic lights are where they always were at scale 1, centered
    /// in a smaller title bar, and inside the native title bar at every
    /// scale: in a bar too tall for that they stay 12 px down.
    #[test]
    fn traffic_lights_are_centered_while_the_native_title_bar_holds_them() {
        let at = |scale: f32| {
            traffic_light_position(&Settings {
                ui_font_scale: scale,
                ..Settings::default()
            })
        };
        assert_eq!(at(1.), point(px(12.), px(11.)));
        // A 30.4 px bar: 7 px above the lights and 7.4 px under them.
        assert_eq!(at(0.8), point(px(12.), px(7.)));
        assert_eq!(at(1.2), point(px(12.), px(12.)));
        assert_eq!(at(2.), point(px(12.), px(12.)));
        for tenth in 8..=20 {
            let scale = tenth as f32 / 10.;
            let top = at(scale).y;
            let bar = px(TITLE_BAR_HEIGHT * scale);
            assert!(top >= px(0.));
            assert!(top + px(TRAFFIC_LIGHT_HEIGHT) <= px(NATIVE_TITLE_BAR_HEIGHT));
            // Centered to the pixel, or as near to it as the native bar allows.
            let centered = (bar - px(TRAFFIC_LIGHT_HEIGHT)) / 2.;
            assert!(top <= centered + px(0.5));
            assert!(top == px(12.) || (top - centered).abs() <= px(0.5));
        }
    }

    #[test]
    fn file_pane_width_is_clamped_when_read() {
        assert_eq!(parse_file_pane_width(&json!(480.)), Some(480.));
        assert_eq!(
            parse_file_pane_width(&json!(10.)),
            Some(FILE_PANE_MIN_WIDTH)
        );
        assert_eq!(
            parse_file_pane_width(&json!(1e30)),
            Some(FILE_PANE_MAX_WIDTH)
        );
        assert_eq!(parse_file_pane_width(&json!(1e300)), None);
        assert_eq!(parse_file_pane_width(&json!("520")), None);
        assert_eq!(parse_file_pane_width(&json!(null)), None);
    }

    #[test]
    fn file_pane_splits_the_room_with_main_by_default() {
        let width = |saved, viewport, left, right| {
            effective_file_pane_width(
                saved,
                viewport,
                left,
                right,
                MAIN_MIN_WIDTH,
                FILE_PANE_MIN_WIDTH,
                FILE_PANE_MAX_WIDTH,
            )
        };
        // Left 272 + right 360 on 1264 leaves 632, split 316/316.
        assert_eq!(width(None, 1264., 272., 360.), 316.);
        // Both docks hidden.
        assert_eq!(width(None, 1240., 0., 0.), 620.);
        // Right dock hidden.
        assert_eq!(width(None, 1264., 272., 0.), 496.);
        // A dragged width is kept while the main column has its room.
        assert_eq!(width(Some(400.), 1400., 272., 360.), 400.);
        // The window shrinks below the dragged width: main keeps 260.
        assert_eq!(width(Some(500.), 1200., 272., 360.), 308.);
        // A dragged width wider than the room left for main is capped.
        assert_eq!(width(Some(1200.), 1264., 272., 360.), 372.);
        // The pane keeps its minimum.
        assert_eq!(width(Some(10.), 1264., 272., 360.), 260.);
        assert_eq!(width(None, 400., 272., 360.), 260.);
        // A very wide window caps the pane at its maximum.
        assert_eq!(width(None, 4000., 0., 0.), 1200.);
    }

    #[test]
    fn file_tab_titles_disambiguate_same_names() {
        // Titles use the system's path separator.
        let title = |text: &str| Path::new(text).components().collect::<PathBuf>();
        let check = |path: &PathBuf, open: &[PathBuf], expected: &str| {
            assert_eq!(
                file_tab_title(path, open),
                title(expected).display().to_string()
            );
        };
        let open = [
            PathBuf::from("/work/src/index.html"),
            PathBuf::from("/work/docs/index.html"),
            PathBuf::from("/work/README.md"),
        ];
        check(&open[2], &open, "README.md");
        check(&open[0], &open, "src/index.html");
        check(&open[1], &open, "docs/index.html");

        let deep = [
            PathBuf::from("/a/x/index.html"),
            PathBuf::from("/b/x/index.html"),
        ];
        check(&deep[0], &deep, "a/x/index.html");
        check(&deep[1], &deep, "b/x/index.html");

        let nested = [
            PathBuf::from("/x/index.html"),
            PathBuf::from("/a/x/index.html"),
        ];
        check(&nested[0], &nested, "/x/index.html");
        check(&nested[1], &nested, "a/x/index.html");
    }
}

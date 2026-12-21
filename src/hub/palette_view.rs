//! Command Palette (`Ctrl+K` / `⌘K`) and Quick File Open (`Ctrl+P` / `⌘P`) UI.

use gpui::{
    AnyElement, Context, ElementId, FontWeight, MouseButton, ScrollHandle, Window, deferred, div,
    px,
};

use super::*;
use crate::chat::Submit;
use crate::chat::mention;
use crate::palette::{
    CommandPalette, PALETTE_CONTEXT, PaletteAction, PaletteEntry, PaletteMode,
    effective_mode_and_query, rank_entries,
};

const MAX_PALETTE_RESULTS: usize = 60;

impl HubView {
    pub(super) fn open_command_palette(
        &mut self,
        _: &OpenCommandPalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_palette(PaletteMode::Commands, window, cx);
    }

    pub(super) fn open_quick_file(
        &mut self,
        _: &OpenQuickFile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_palette(PaletteMode::Files, window, cx);
    }

    pub(super) fn open_palette(
        &mut self,
        mode: PaletteMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.app_menu = None;
        self.chat_actions_menu = None;
        self.session_menu = None;
        self.panel_menu = None;
        self.project_menu = None;

        // Pressing the same shortcut while open toggles it closed.
        if self.palette.as_ref().is_some_and(|p| p.mode == mode) {
            self.close_palette(window, cx);
            return;
        }

        let placeholder = match mode {
            PaletteMode::Commands => t!("palette-commands-placeholder"),
            PaletteMode::Files => t!("palette-files-placeholder"),
        };
        let input = cx.new(|cx| {
            let mut input = TextInput::single_line(placeholder, cx);
            input.set_vertical_passthrough(true);
            input
        });
        let input_subscription = cx.observe(&input, |this, _, cx| {
            if let Some(palette) = &mut this.palette {
                palette.selected = 0;
                palette.scroll_to_selected = true;
            }
            cx.notify();
        });
        window.focus(&input.read(cx).focus_handle(cx));

        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf())
            .or_else(|| self.last_project.clone())
            .or_else(|| self.workspaces.first().map(|entry| entry.path.clone()));

        let files_task = match workspace.clone() {
            Some(workspace_dir) => {
                let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let guard = mention::CancelOnDrop(cancel.clone());
                let load = cx.background_spawn(async move {
                    mention::list_workspace_files(&workspace_dir, &cancel)
                        .into_iter()
                        .filter(|entry| !entry.is_dir)
                        .collect::<Vec<_>>()
                });
                cx.spawn(async move |this, cx| {
                    let _guard = guard;
                    let entries = load.await;
                    this.update(cx, |this, cx| {
                        if let Some(palette) = &mut this.palette {
                            palette.files = Some(entries);
                            cx.notify();
                        }
                    })
                    .ok();
                })
            }
            None => Task::ready(()),
        };

        let files = if workspace.is_none() {
            Some(Vec::new())
        } else {
            None
        };

        self.palette = Some(CommandPalette {
            mode,
            input,
            selected: 0,
            scroll: ScrollHandle::new(),
            scroll_to_selected: true,
            workspace,
            files,
            _files_task: files_task,
            _input_subscription: input_subscription,
        });
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.take().is_some() {
            if let Some(chat) = &self.active_chat
                && matches!(self.shown_tab(), ShownTab::Chat(_))
            {
                window.focus(&chat.read(cx).composer_focus_handle(cx));
            } else {
                window.focus(&self.focus_handle);
            }
            cx.notify();
        }
    }

    pub(super) fn palette_close(
        &mut self,
        _: &PaletteClose,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_palette(window, cx);
    }

    pub(super) fn palette_up(&mut self, _: &PaletteUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_palette_selection(-1, cx);
    }

    pub(super) fn palette_down(&mut self, _: &PaletteDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_palette_selection(1, cx);
    }

    fn move_palette_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.palette_matches(cx).len();
        if count == 0 {
            return;
        }
        if let Some(palette) = &mut self.palette {
            palette.selected =
                (palette.selected as isize + delta).rem_euclid(count as isize) as usize;
            palette.scroll_to_selected = true;
            cx.notify();
        }
    }

    pub(super) fn palette_confirm_submit(
        &mut self,
        _: &Submit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.confirm_palette_selection(window, cx);
    }

    pub(super) fn palette_confirm(
        &mut self,
        _: &PaletteConfirm,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.confirm_palette_selection(window, cx);
    }

    fn confirm_palette_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let matches = self.palette_matches(cx);
        let selected = self.palette.as_ref().map_or(0, |palette| palette.selected);
        let Some(entry) = matches.get(selected).cloned() else {
            return;
        };
        self.execute_palette_action(entry.action, window, cx);
    }

    fn palette_matches(&self, cx: &App) -> Vec<PaletteEntry> {
        let Some(palette) = &self.palette else {
            return Vec::new();
        };
        let raw = palette.input.read(cx).text();
        let (mode, query) = effective_mode_and_query(palette.mode, &raw);
        match mode {
            PaletteMode::Files => self.palette_file_entries(palette, query),
            PaletteMode::Commands => {
                let mut entries = self.palette_command_entries(cx);
                // When typing a query in Command mode, also include top matching workspace files.
                if !query.is_empty() {
                    let mut file_entries = self.palette_file_entries(palette, query);
                    file_entries.truncate(12);
                    entries.extend(file_entries);
                }
                let indices = rank_entries(&entries, query, MAX_PALETTE_RESULTS);
                indices.into_iter().map(|i| entries[i].clone()).collect()
            }
        }
    }

    fn palette_file_entries(&self, palette: &CommandPalette, query: &str) -> Vec<PaletteEntry> {
        let Some(workspace) = &palette.workspace else {
            return Vec::new();
        };
        let Some(files) = &palette.files else {
            return Vec::new();
        };
        mention::matching(files, query)
            .into_iter()
            .filter_map(|index| files.get(index))
            .map(|entry| {
                let full_path = workspace.join(entry.path.as_ref());
                PaletteEntry {
                    title: entry.name.to_string(),
                    subtitle: (!entry.parent.is_empty()).then(|| entry.parent.to_string()),
                    icon: IconName::File,
                    shortcut: None,
                    action: PaletteAction::OpenFile(full_path),
                    category_rank: 3,
                }
            })
            .collect()
    }

    fn palette_command_entries(&self, cx: &App) -> Vec<PaletteEntry> {
        let has_chat = self.active_chat.is_some();
        let can_compact = self
            .active_chat
            .as_ref()
            .is_some_and(|chat| chat.read(cx).can_compact_now());
        let can_clone = self
            .active_chat
            .as_ref()
            .is_some_and(|chat| chat.read(cx).can_clone_now());

        let mut entries = vec![
            PaletteEntry {
                title: t!("palette-cmd-quick-open"),
                subtitle: Some(t!("palette-group-files")),
                icon: IconName::File,
                shortcut: Some("⌘P"),
                action: PaletteAction::QuickOpenFiles,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("hub-new-session"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::Plus,
                shortcut: Some("⌘N"),
                action: PaletteAction::NewSession,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("mission-title"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::Sparkle,
                shortcut: Some("⌘⇧O"),
                action: PaletteAction::ToggleMissionControl,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("hub-search-sessions"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::Search,
                shortcut: Some("⌘⇧F"),
                action: PaletteAction::SearchSessions,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("hub-settings"),
                subtitle: Some(t!("palette-group-app")),
                icon: IconName::Settings,
                shortcut: Some("⌘,"),
                action: PaletteAction::OpenSettings,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("titlebar-left-panel"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::PanelLeft,
                shortcut: Some("⌘B"),
                action: PaletteAction::ToggleLeftDock,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("titlebar-right-panel"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::PanelRight,
                shortcut: Some("⌘R"),
                action: PaletteAction::ToggleRightDock,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("panel-changes"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::Diff,
                shortcut: None,
                action: PaletteAction::ShowPanel(PanelKind::Diff),
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("panel-files"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::Folder,
                shortcut: None,
                action: PaletteAction::ShowPanel(PanelKind::Files),
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("panel-terminal"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::Terminal,
                shortcut: Some("⌃`"),
                action: PaletteAction::ShowPanel(PanelKind::Terminal),
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("titlebar-expand-step-details"),
                subtitle: Some(t!("palette-group-view")),
                icon: IconName::Eye,
                shortcut: Some("⌘⇧E"),
                action: PaletteAction::ToggleDetails,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("hub-add-project"),
                subtitle: Some(t!("palette-group-app")),
                icon: IconName::FolderOpen,
                shortcut: Some("⌘O"),
                action: PaletteAction::AddWorkspace,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("worktree-new-session"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::Fork,
                shortcut: None,
                action: PaletteAction::NewWorktreeSession,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("hub-check-for-updates"),
                subtitle: Some(t!("palette-group-app")),
                icon: IconName::Refresh,
                shortcut: None,
                action: PaletteAction::CheckUpdates,
                category_rank: 0,
            },
            PaletteEntry {
                title: t!("palette-cmd-reload-sessions"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::Refresh,
                shortcut: Some("⌘⇧R"),
                action: PaletteAction::ReloadSessions,
                category_rank: 0,
            },
        ];

        if has_chat {
            entries.push(PaletteEntry {
                title: t!("titlebar-session-tree"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::ListTree,
                shortcut: Some("⌘⇧T"),
                action: PaletteAction::ToggleTree,
                category_rank: 0,
            });
            entries.push(PaletteEntry {
                title: t!("chat-shell-mode"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::Terminal,
                shortcut: None,
                action: PaletteAction::ToggleShellMode,
                category_rank: 0,
            });
            if can_compact {
                entries.push(PaletteEntry {
                    title: t!("chat-compact-context"),
                    subtitle: Some(t!("palette-group-session")),
                    icon: IconName::Compact,
                    shortcut: Some("⌘⇧C"),
                    action: PaletteAction::Compact,
                    category_rank: 0,
                });
            }
            if can_clone {
                entries.push(PaletteEntry {
                    title: t!("chat-menu-clone"),
                    subtitle: Some(t!("palette-group-session")),
                    icon: IconName::Fork,
                    shortcut: None,
                    action: PaletteAction::CloneSession,
                    category_rank: 0,
                });
            }
            entries.push(PaletteEntry {
                title: t!("chat-menu-export-html"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::File,
                shortcut: None,
                action: PaletteAction::ExportHtml,
                category_rank: 0,
            });
            entries.push(PaletteEntry {
                title: t!("chat-menu-copy-last"),
                subtitle: Some(t!("palette-group-session")),
                icon: IconName::Copy,
                shortcut: None,
                action: PaletteAction::CopyLastAnswer,
                category_rank: 0,
            });
        }

        // Open and recent sessions across sidebar projects.
        for workspace in &self.workspaces {
            let project_name = workspace
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| sessions::display_path(&workspace.path));
            for row in self.session_rows(workspace, cx).into_iter().take(12) {
                if row.hidden {
                    continue;
                }
                entries.push(PaletteEntry {
                    title: row.title,
                    subtitle: Some(project_name.clone()),
                    icon: IconName::Message,
                    shortcut: None,
                    action: PaletteAction::OpenSession {
                        workspace: row.workspace,
                        file: row.file,
                        open_chat_id: row.open_chat.map(|chat| chat.entity_id()),
                    },
                    category_rank: 1,
                });
            }
            entries.push(PaletteEntry {
                title: t!("palette-new-in-project", project = project_name),
                subtitle: Some(sessions::display_path(&workspace.path)),
                icon: IconName::Folder,
                shortcut: None,
                action: PaletteAction::StartSessionInWorkspace(workspace.path.clone()),
                category_rank: 2,
            });
        }

        entries
    }

    fn execute_palette_action(
        &mut self,
        action: PaletteAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.palette = None;
        match action {
            PaletteAction::QuickOpenFiles => {
                self.open_palette(PaletteMode::Files, window, cx);
                return;
            }
            PaletteAction::NewSession => self.new_chat(&NewChat, window, cx),
            PaletteAction::OpenSettings => self.open_settings(&OpenSettings, window, cx),
            PaletteAction::ToggleMissionControl => {
                self.toggle_mission_control(&ToggleMissionControl, window, cx)
            }
            PaletteAction::SearchSessions => self.open_session_search(&SearchSessions, window, cx),
            PaletteAction::ToggleLeftDock => self.toggle_left_dock(&ToggleLeftDock, window, cx),
            PaletteAction::ToggleRightDock => self.toggle_right_dock(&ToggleRightDock, window, cx),
            PaletteAction::ShowPanel(kind) => self.show_panel(kind, cx),
            PaletteAction::ToggleDetails => self.toggle_details(&ToggleDetails, window, cx),
            PaletteAction::ToggleTree => {
                if let Some(chat) = self.active_chat.clone() {
                    chat.update(cx, |chat, cx| chat.toggle_tree(window, cx));
                }
            }
            PaletteAction::Compact => {
                if let Some(chat) = self.active_chat.clone() {
                    chat.update(cx, |chat, cx| chat.compact_now(cx));
                }
            }
            PaletteAction::CloneSession => {
                if let Some(chat) = self.active_chat.clone() {
                    chat.update(cx, |chat, cx| chat.clone_session(window, cx));
                }
            }
            PaletteAction::ExportHtml => {
                if let Some(chat) = self.active_chat.clone() {
                    chat.update(cx, |chat, cx| chat.export_html(window, cx));
                }
            }
            PaletteAction::CopyLastAnswer => {
                if let Some(chat) = self.active_chat.clone() {
                    chat.update(cx, |chat, cx| chat.copy_last_answer(window, cx));
                }
            }
            PaletteAction::ToggleShellMode => {
                if let Some(chat) = self.active_chat.clone() {
                    chat.update(cx, |chat, cx| chat.toggle_shell_mode_now(window, cx));
                }
            }
            PaletteAction::AddWorkspace => self.prompt_add_workspace(&AddWorkspace, window, cx),
            PaletteAction::NewWorktreeSession => {
                let target = self
                    .active_chat
                    .as_ref()
                    .map(|chat| chat.read(cx).workspace().to_path_buf())
                    .or_else(|| self.last_project.clone())
                    .or_else(|| self.workspaces.first().map(|entry| entry.path.clone()));
                if let Some(workspace) = target {
                    self.create_worktree_session(workspace, cx);
                }
            }
            PaletteAction::ReloadSessions => self.reload_sessions(&ReloadSessions, window, cx),
            PaletteAction::CheckUpdates => {
                AutoUpdater::global(cx).update(cx, |updater, cx| updater.check(true, cx));
            }
            PaletteAction::OpenFile(path) => self.open_file(path, cx),
            PaletteAction::OpenSession {
                workspace,
                file,
                open_chat_id,
            } => {
                if let Some(id) = open_chat_id
                    && let Some(chat) = self
                        .workspaces
                        .iter()
                        .flat_map(|entry| entry.chats.iter())
                        .find(|chat| chat.view.entity_id() == id)
                        .map(|chat| chat.view.clone())
                {
                    self.activate(chat, cx);
                } else if let Some(file) = file {
                    self.open_session(&workspace, file, cx);
                } else {
                    self.start_chat(&workspace, None, cx);
                }
            }
            PaletteAction::StartSessionInWorkspace(workspace) => {
                self.start_chat(&workspace, None, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn sync_palette_before_render(&mut self, cx: &App) {
        let count = self.palette_matches(cx).len();
        if let Some(palette) = &mut self.palette {
            palette.selected = palette.selected.min(count.saturating_sub(1));
            if std::mem::take(&mut palette.scroll_to_selected) {
                palette.scroll.scroll_to_item(palette.selected);
            }
        }
    }

    pub(super) fn render_command_palette(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let palette = self.palette.as_ref()?;
        let scroll_handle = palette.scroll.clone();
        let mode = palette.mode;
        let input = palette.input.clone();
        let selected = palette.selected;
        let loading_files = palette.files.is_none();
        let has_workspace = palette.workspace.is_some();
        let raw_query = input.read(cx).text();
        let (effective_mode, _) = effective_mode_and_query(mode, &raw_query);

        let matches = self.palette_matches(cx);
        let selected = selected.min(matches.len().saturating_sub(1));

        let colors = cx.theme().colors.clone();
        let rows: Vec<AnyElement> = matches
            .into_iter()
            .enumerate()
            .map(|(index, entry)| {
                let is_selected = index == selected;
                let action = entry.action.clone();
                h_flex()
                    .id(ElementId::Name(format!("palette-row:{index}").into()))
                    .h(ui_px(32., cx))
                    .px(px(10.))
                    .gap(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(is_selected, |this| this.bg(colors.element_selected))
                    .hover(|style| style.bg(colors.element_hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.execute_palette_action(action.clone(), window, cx);
                    }))
                    .child(
                        Icon::new(entry.icon)
                            .size(IconSize::XSmall)
                            .color(if is_selected {
                                Color::Accent
                            } else {
                                Color::Muted
                            }),
                    )
                    .child(
                        div().flex_none().max_w(px(300.)).child(
                            Label::new(entry.title)
                                .size(LabelSize::Small)
                                .weight(if is_selected {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .truncate(),
                        ),
                    )
                    .map(|this| match entry.subtitle {
                        Some(subtitle) => this.child(
                            div().flex_1().min_w(px(0.)).child(
                                Label::new(subtitle)
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder)
                                    .truncate(),
                            ),
                        ),
                        None => this.child(div().flex_1()),
                    })
                    .children(entry.shortcut.map(KeyHint::new))
                    .into_any_element()
            })
            .collect();

        let body: AnyElement = if rows.is_empty() {
            let message = if effective_mode == PaletteMode::Files && !has_workspace {
                t!("palette-no-project")
            } else if effective_mode == PaletteMode::Files && loading_files {
                t!("palette-indexing-files")
            } else {
                t!("palette-no-matches")
            };
            div()
                .py(px(24.))
                .flex()
                .justify_center()
                .child(
                    Label::new(message)
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
                .into_any_element()
        } else {
            div()
                .relative()
                .max_h(px(340.))
                .child(
                    div()
                        .id("palette-list")
                        .track_scroll(&scroll_handle)
                        .max_h(px(340.))
                        .overflow_y_scroll()
                        .p(px(4.))
                        .children(rows),
                )
                .child(Scrollbar::new("palette-scrollbar", scroll_handle))
                .into_any_element()
        };

        let mode_chip = |id: &'static str, label: String, target: PaletteMode| {
            let active = effective_mode == target;
            div()
                .id(id)
                .px(px(7.))
                .py(px(2.))
                .rounded(px(4.))
                .cursor_pointer()
                .when(active, |this| this.bg(colors.element_selected))
                .hover(|style| style.bg(colors.element_hover))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(palette) = &mut this.palette {
                        palette.mode = target;
                        palette.selected = 0;
                        let placeholder = match target {
                            PaletteMode::Commands => t!("palette-commands-placeholder"),
                            PaletteMode::Files => t!("palette-files-placeholder"),
                        };
                        palette.input.update(cx, |input, cx| {
                            input.set_placeholder(placeholder, cx);
                            input.clear(cx);
                        });
                        window.focus(&palette.input.read(cx).focus_handle(cx));
                        cx.notify();
                    }
                }))
                .child(Label::new(label).size(LabelSize::XSmall).color(if active {
                    Color::Default
                } else {
                    Color::Muted
                }))
        };

        Some(
            deferred(
                div()
                    .id("palette-backdrop")
                    .absolute()
                    .inset_0()
                    .flex()
                    .justify_center()
                    .items_start()
                    .pt(px(72.))
                    .bg(gpui::black().opacity(0.28))
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| this.close_palette(window, cx)),
                    )
                    .child(
                        v_flex()
                            .id("palette-modal")
                            .key_context(PALETTE_CONTEXT)
                            .w(px(560.))
                            .max_w(px(640.))
                            .rounded(px(10.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.elevated_surface_background)
                            .shadow_lg()
                            .overflow_hidden()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_action(cx.listener(Self::palette_up))
                            .on_action(cx.listener(Self::palette_down))
                            .on_action(cx.listener(Self::palette_confirm))
                            .on_action(cx.listener(Self::palette_confirm_submit))
                            .on_action(cx.listener(Self::palette_close))
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .px(px(10.))
                                    .py(px(6.))
                                    .border_b_1()
                                    .border_color(colors.border_variant)
                                    .child(
                                        Icon::new(if effective_mode == PaletteMode::Files {
                                            IconName::File
                                        } else {
                                            IconName::Search
                                        })
                                        .size(IconSize::Small)
                                        .color(Color::Accent),
                                    )
                                    .child(div().flex_1().min_w(px(0.)).child(input))
                                    .child(mode_chip(
                                        "palette-tab-commands",
                                        t!("palette-tab-commands"),
                                        PaletteMode::Commands,
                                    ))
                                    .child(mode_chip(
                                        "palette-tab-files",
                                        t!("palette-tab-files"),
                                        PaletteMode::Files,
                                    )),
                            )
                            .child(body)
                            .child(
                                h_flex()
                                    .gap(px(12.))
                                    .px(px(10.))
                                    .py(px(5.))
                                    .border_t_1()
                                    .border_color(colors.border_variant)
                                    .bg(colors.panel_background)
                                    .child(
                                        Label::new(t!("palette-footer-hint"))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Placeholder),
                                    ),
                            ),
                    ),
            )
            .with_priority(2)
            .into_any_element(),
        )
    }
}

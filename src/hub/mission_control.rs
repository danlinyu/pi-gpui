//! Mission Control overview: live status across all open and recent sessions
//! in every project, highlighting agents that are running or waiting for input.

use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    AnyElement, Context, ElementId, Entity, FontWeight, MouseButton, ScrollHandle, div, px,
};

use super::*;
use crate::chat::{ChatStatus, ChatView};

pub(super) struct MissionControlPage {
    pub scroll: ScrollHandle,
}

impl Default for MissionControlPage {
    fn default() -> Self {
        Self {
            scroll: ScrollHandle::new(),
        }
    }
}

struct OpenAgentCard {
    workspace: PathBuf,
    project_name: String,
    chat: Entity<ChatView>,
    title: String,
    model: String,
    status: ChatStatus,
    waiting: bool,
    running: bool,
    activity: Option<String>,
    elapsed: Option<Duration>,
    queued: usize,
    active: bool,
}

impl HubView {
    pub(super) fn toggle_mission_control(
        &mut self,
        _: &ToggleMissionControl,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mission_control_open = !self.mission_control_open;
        if self.mission_control_open {
            self.settings_active = false;
            self.search_open = false;
            if self.file_tabs_placement == FileTabsPlacement::Tabs {
                self.active_file = None;
            }
        }
        cx.notify();
    }

    /// Counts `(running, waiting)` across all open sessions for the title-bar pill.
    pub(super) fn agent_activity_counts(&self, cx: &App) -> (usize, usize) {
        let mut running = 0;
        let mut waiting = 0;
        for workspace in &self.workspaces {
            for open in &workspace.chats {
                let chat = open.view.read(cx);
                if chat.is_waiting_for_input() {
                    waiting += 1;
                } else if chat.is_running() {
                    running += 1;
                }
            }
        }
        (running, waiting)
    }

    pub(super) fn render_mission_control_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let mut cards = Vec::new();
        for workspace in &self.workspaces {
            let project_name = workspace
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| sessions::display_path(&workspace.path));
            for open in &workspace.chats {
                let view = open.view.read(cx);
                cards.push(OpenAgentCard {
                    workspace: workspace.path.clone(),
                    project_name: project_name.clone(),
                    chat: open.view.clone(),
                    title: view.title(),
                    model: view.model_label(),
                    status: view.status(),
                    waiting: view.is_waiting_for_input(),
                    running: view.is_running(),
                    activity: view.current_activity(),
                    elapsed: view.run_elapsed(),
                    queued: view.queued_count(),
                    active: self.active_chat.as_ref() == Some(&open.view),
                });
            }
        }

        // Priority: Waiting for input -> Running -> Ready -> Stopped.
        cards.sort_by_key(|card| {
            if card.waiting {
                0
            } else if card.running {
                1
            } else if card.status == ChatStatus::Ready {
                2
            } else {
                3
            }
        });

        let waiting_count = cards.iter().filter(|c| c.waiting).count();
        let running_count = cards.iter().filter(|c| c.running && !c.waiting).count();
        let ready_count = cards
            .iter()
            .filter(|c| !c.running && !c.waiting && c.status == ChatStatus::Ready)
            .count();

        let stat_pill = |label: String, color: Color| {
            h_flex()
                .gap(px(6.))
                .px(px(10.))
                .py(px(5.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.panel_background)
                .child(Indicator::dot(color))
                .child(Label::new(label).size(LabelSize::Small).color(color))
        };

        let header = h_flex()
            .gap(px(12.))
            .items_center()
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(ui_px(20., cx))
                            .line_height(ui_px(28., cx))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("mission-title")),
                    )
                    .child(
                        Label::new(t!("mission-subtitle"))
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    ),
            )
            .child(
                Button::new("mission-new-session", t!("hub-new-session"))
                    .icon(IconName::Plus)
                    .style(ButtonStyle::Filled)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.mission_control_open = false;
                        this.new_chat(&NewChat, window, cx);
                    })),
            );

        let stats = h_flex()
            .flex_wrap()
            .gap(px(8.))
            .child(stat_pill(
                t!("mission-stat-running", count = running_count),
                if running_count > 0 {
                    Color::Accent
                } else {
                    Color::Muted
                },
            ))
            .child(stat_pill(
                t!("mission-stat-waiting", count = waiting_count),
                if waiting_count > 0 {
                    Color::Warning
                } else {
                    Color::Muted
                },
            ))
            .child(stat_pill(
                t!("mission-stat-ready", count = ready_count),
                Color::Success,
            ))
            .child(stat_pill(
                t!("mission-stat-projects", count = self.workspaces.len()),
                Color::Muted,
            ));

        let open_cards: Vec<AnyElement> =
            cards
                .into_iter()
                .enumerate()
                .map(|(ix, card)| {
                    let chat_click = card.chat.clone();
                    let chat_stop = card.chat.clone();
                    let border_color = if card.waiting {
                        colors.warning.opacity(0.6)
                    } else if card.running {
                        colors.text_accent.opacity(0.45)
                    } else if card.active {
                        colors.border_focused
                    } else {
                        colors.border_variant
                    };
                    let status_badge: AnyElement = if card.waiting {
                        h_flex()
                            .gap(px(5.))
                            .child(Indicator::dot(Color::Warning))
                            .child(
                                Label::new(t!("mission-status-waiting"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Warning),
                            )
                            .into_any_element()
                    } else if card.running {
                        let mut text = card.activity.unwrap_or_else(|| t!("titlebar-working"));
                        if let Some(elapsed) = card.elapsed {
                            text.push_str(&format!(" · {}", format_elapsed(elapsed)));
                        }
                        h_flex()
                            .gap(px(5.))
                            .child(Spinner::new().size(IconSize::XSmall).color(Color::Accent))
                            .child(
                                Label::new(text)
                                    .size(LabelSize::XSmall)
                                    .color(Color::Accent),
                            )
                            .into_any_element()
                    } else if card.status == ChatStatus::Stopped {
                        h_flex()
                            .gap(px(5.))
                            .child(Indicator::dot(Color::Error))
                            .child(
                                Label::new(t!("titlebar-stopped"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Error),
                            )
                            .into_any_element()
                    } else {
                        h_flex()
                            .gap(px(5.))
                            .child(Indicator::dot(Color::Success))
                            .child(
                                Label::new(t!("titlebar-ready"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Muted),
                            )
                            .into_any_element()
                    };

                    v_flex()
                        .id(ElementId::Name(format!("mission-card:{ix}").into()))
                        .gap(px(6.))
                        .p(px(12.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(border_color)
                        .bg(colors.panel_background)
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.element_hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.mission_control_open = false;
                            this.activate(chat_click.clone(), cx);
                        }))
                        .child(
                            h_flex()
                                .gap(px(8.))
                                .child(
                                    Icon::new(IconName::Folder)
                                        .size(IconSize::XSmall)
                                        .color(Color::Muted),
                                )
                                .child(
                                    Label::new(card.project_name)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Muted),
                                )
                                .child(div().flex_1())
                                .child(status_badge)
                                .when(card.running, |this| {
                                    this.child(
                                        div()
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            })
                                            .child(
                                                IconButton::new(
                                                    ElementId::Name(
                                                        format!("mission-stop:{ix}").into(),
                                                    ),
                                                    IconName::Stop,
                                                )
                                                .size(ButtonSize::Compact)
                                                .icon_size(IconSize::XSmall)
                                                .style(ButtonStyle::Tinted(TintColor::Error))
                                                .tooltip(Tooltip::text(t!("chat-stop")))
                                                .on_click(move |_, _, cx| {
                                                    chat_stop
                                                        .update(cx, |chat, cx| chat.stop_now(cx));
                                                }),
                                            ),
                                    )
                                }),
                        )
                        .child(
                            Label::new(card.title)
                                .size(LabelSize::Default)
                                .weight(FontWeight::MEDIUM)
                                .truncate(),
                        )
                        .child(
                            h_flex()
                                .gap(px(10.))
                                .child(
                                    Label::new(card.model)
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder)
                                        .monospace(),
                                )
                                .when(card.queued > 0, |this| {
                                    this.child(
                                        Label::new(t!("chat-queued-header", count = card.queued))
                                            .size(LabelSize::XSmall)
                                            .color(Color::Accent),
                                    )
                                })
                                .child(div().flex_1())
                                .child(
                                    Label::new(sessions::display_path(&card.workspace))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder)
                                        .truncate(),
                                ),
                        )
                        .into_any_element()
                })
                .collect();

        // Recent saved sessions across all projects (excluding already-open ones).
        let mut recent_rows = Vec::new();
        for workspace in &self.workspaces {
            let project_name = workspace
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| sessions::display_path(&workspace.path));
            for summary in workspace.sessions.iter().take(4) {
                if self.hidden_sessions.contains(&summary.path) {
                    continue;
                }
                let already_open = workspace
                    .chats
                    .iter()
                    .any(|chat| chat.view.read(cx).session_file() == Some(summary.path.as_path()));
                if already_open {
                    continue;
                }
                recent_rows.push((
                    summary.modified,
                    workspace.path.clone(),
                    project_name.clone(),
                    summary.path.clone(),
                    summary.title.clone(),
                    sessions::relative_age(summary.modified),
                ));
            }
        }
        recent_rows.sort_by(|a, b| b.0.cmp(&a.0));
        recent_rows.truncate(12);

        let recent_elements: Vec<AnyElement> = recent_rows
            .into_iter()
            .enumerate()
            .map(|(ix, (_, workspace, project_name, file, title, age))| {
                h_flex()
                    .id(ElementId::Name(format!("mission-recent:{ix}").into()))
                    .h(ui_px(30., cx))
                    .px(px(10.))
                    .gap(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|style| style.bg(colors.element_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.mission_control_open = false;
                        this.open_session(&workspace, file.clone(), cx);
                    }))
                    .child(
                        Icon::new(IconName::Message)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Label::new(title).size(LabelSize::Small).truncate()),
                    )
                    .child(
                        Label::new(project_name)
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(
                        Label::new(age)
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder),
                    )
                    .into_any_element()
            })
            .collect();

        let scroll = self.mission_control.scroll.clone();
        div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .child(
                div()
                    .id("mission-control-scroll")
                    .track_scroll(&scroll)
                    .size_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .justify_center()
                            .px(px(32.))
                            .py(px(24.))
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(px(860.))
                                    .gap(px(16.))
                                    .child(header)
                                    .child(stats)
                                    .child(
                                        v_flex()
                                            .gap(px(8.))
                                            .child(
                                                Label::new(t!("mission-active-sessions"))
                                                    .size(LabelSize::Small)
                                                    .weight(FontWeight::SEMIBOLD),
                                            )
                                            .when(open_cards.is_empty(), |this| {
                                                this.child(
                                                    div()
                                                        .p(px(16.))
                                                        .rounded(px(8.))
                                                        .border_1()
                                                        .border_color(colors.border_variant)
                                                        .bg(colors.panel_background)
                                                        .child(
                                                            Label::new(t!(
                                                                "mission-no-open-sessions"
                                                            ))
                                                            .size(LabelSize::Small)
                                                            .color(Color::Placeholder),
                                                        ),
                                                )
                                            })
                                            .children(open_cards),
                                    )
                                    .when(!recent_elements.is_empty(), |this| {
                                        this.child(
                                            v_flex()
                                                .gap(px(4.))
                                                .child(
                                                    Label::new(t!("mission-recent-sessions"))
                                                        .size(LabelSize::Small)
                                                        .weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(
                                                    v_flex()
                                                        .p(px(4.))
                                                        .rounded(px(8.))
                                                        .border_1()
                                                        .border_color(colors.border_variant)
                                                        .bg(colors.panel_background)
                                                        .children(recent_elements),
                                                ),
                                        )
                                    }),
                            ),
                    ),
            )
            .child(Scrollbar::new("mission-control-scrollbar", scroll))
            .into_any_element()
    }
}

fn format_elapsed(duration: Duration) -> String {
    let secs = duration.as_secs();
    if secs < 60 {
        format!("{secs}s")
    } else {
        format!("{}m {:02}s", secs / 60, secs % 60)
    }
}

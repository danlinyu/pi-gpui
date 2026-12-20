//! Settings section for inspecting pi extensions, skills, prompt templates,
//! MCP servers, and local/custom model providers with live localhost status.

use gpui::{AnyElement, Context, ElementId, FontWeight, div, px};

use super::*;
use crate::pi_config::{self, EndpointStatus, PiResources, ResourceScope};

pub(super) struct ResourcesState {
    pub data: Option<PiResources>,
    pub loading: bool,
    pub _task: Task<()>,
}

impl Default for ResourcesState {
    fn default() -> Self {
        Self {
            data: None,
            loading: false,
            _task: Task::ready(()),
        }
    }
}

impl HubView {
    pub(super) fn refresh_pi_resources(&mut self, cx: &mut Context<Self>) {
        if self.resources.loading {
            return;
        }
        let workspace = self
            .active_chat
            .as_ref()
            .map(|chat| chat.read(cx).workspace().to_path_buf())
            .or_else(|| self.last_project.clone());
        let key = workspace
            .as_deref()
            .map(|ws| self.setup_key(ws, cx))
            .unwrap_or(None);
        let installation = match self.installation_of(&key) {
            InstallationState::Ready(install) => Some(install.clone()),
            _ => None,
        };
        self.resources.loading = true;
        let load = cx.background_spawn(async move {
            pi_config::load(installation.as_ref(), workspace.as_deref())
        });
        self.resources._task = cx.spawn(async move |this, cx| {
            let data = load.await;
            this.update(cx, |this, cx| {
                this.resources.loading = false;
                this.resources.data = Some(data);
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    pub(super) fn render_pi_resources_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let loading = self.resources.loading;
        let data = self.resources.data.as_ref();

        let agent_dir = data
            .map(|d| d.agent_dir.clone())
            .or_else(|| crate::pi::Launch::default().agent_directory())
            .unwrap_or_default();
        let models_path = agent_dir.join("models.json");
        let mcp_path = agent_dir.join("mcp.json");

        let card = || {
            v_flex()
                .gap(px(6.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border_variant)
                .bg(colors.panel_background)
        };

        let header = h_flex()
            .pt(px(28.))
            .pb(px(6.))
            .gap(px(8.))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(2.))
                    .child(
                        Label::new(t!("resources-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        Label::new(t!(
                            "resources-about",
                            folder = sessions::display_path(&agent_dir)
                        ))
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                    ),
            )
            .child(
                Button::new("resources-open-models", "models.json")
                    .icon(IconName::File)
                    .size(ButtonSize::Compact)
                    .on_click(cx.listener({
                        let path = models_path.clone();
                        move |this, _, _, cx| {
                            if path.exists() {
                                this.open_file(path.clone(), cx);
                            } else {
                                open_in_editor(&path);
                            }
                        }
                    })),
            )
            .child(
                Button::new("resources-open-mcp", "mcp.json")
                    .icon(IconName::File)
                    .size(ButtonSize::Compact)
                    .on_click(cx.listener({
                        let path = mcp_path.clone();
                        move |this, _, _, cx| {
                            if path.exists() {
                                this.open_file(path.clone(), cx);
                            } else {
                                open_in_editor(&path);
                            }
                        }
                    })),
            )
            .child(
                IconButton::new("resources-open-folder", IconName::FolderOpen)
                    .size(ButtonSize::Compact)
                    .tooltip(Tooltip::text(t!("resources-open-agent-dir")))
                    .on_click({
                        let dir = agent_dir.clone();
                        move |_, _, _| platform::reveal_in_file_manager(&dir)
                    }),
            )
            .child(
                IconButton::new("resources-refresh", IconName::Refresh)
                    .size(ButtonSize::Compact)
                    .loading(loading)
                    .tooltip(Tooltip::text(t!("changes-refresh")))
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_pi_resources(cx))),
            );

        let body: AnyElement = match data {
            None => h_flex()
                .py(px(16.))
                .gap(px(8.))
                .child(Spinner::new().size(IconSize::Small).color(Color::Muted))
                .child(LoadingLabel::new(t!("resources-loading")).size(LabelSize::Small))
                .into_any_element(),
            Some(resources) => {
                // 1. Custom & Local Models
                let providers_card = card()
                    .child(
                        Label::new(t!("resources-models-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM),
                    )
                    .when(resources.custom_providers.is_empty(), |this| {
                        this.child(
                            Label::new(t!("resources-models-empty"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                    })
                    .children(resources.custom_providers.iter().map(|provider| {
                        let (dot_color, status_text) = match &provider.status {
                            EndpointStatus::Online {
                                latency_ms,
                                served_models: Some(count),
                            } => (
                                Color::Success,
                                t!(
                                    "resources-endpoint-online-models",
                                    ms = latency_ms,
                                    count = count
                                ),
                            ),
                            EndpointStatus::Online {
                                latency_ms,
                                served_models: None,
                            } => (
                                Color::Success,
                                t!("resources-endpoint-online", ms = latency_ms),
                            ),
                            EndpointStatus::Offline => {
                                (Color::Error, t!("resources-endpoint-offline"))
                            }
                            EndpointStatus::Remote => {
                                (Color::Muted, t!("resources-endpoint-remote"))
                            }
                        };
                        v_flex()
                            .gap(px(4.))
                            .p(px(8.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(colors.border_variant)
                            .bg(colors.editor_background)
                            .child(
                                h_flex()
                                    .gap(px(8.))
                                    .child(
                                        Label::new(provider.name.clone())
                                            .size(LabelSize::Small)
                                            .weight(FontWeight::MEDIUM),
                                    )
                                    .when_some(provider.base_url.clone(), |this, url| {
                                        this.child(
                                            div().flex_1().min_w(px(0.)).child(
                                                Label::new(url)
                                                    .size(LabelSize::XSmall)
                                                    .color(Color::Placeholder)
                                                    .monospace()
                                                    .truncate(),
                                            ),
                                        )
                                    })
                                    .when(provider.base_url.is_none(), |this| {
                                        this.child(div().flex_1())
                                    })
                                    .child(
                                        h_flex()
                                            .flex_none()
                                            .gap(px(5.))
                                            .child(Indicator::dot(dot_color))
                                            .child(
                                                Label::new(status_text)
                                                    .size(LabelSize::XSmall)
                                                    .color(dot_color),
                                            ),
                                    ),
                            )
                            .children(provider.models.iter().map(|model| {
                                let mut meta = Vec::new();
                                if let Some(ctx) = model.context_window {
                                    meta.push(format!("{} ctx", pi_config::format_context(ctx)));
                                }
                                if let Some(max) = model.max_tokens {
                                    meta.push(format!("{} out", pi_config::format_context(max)));
                                }
                                if model.reasoning {
                                    meta.push("reasoning".to_string());
                                }
                                if model.vision {
                                    meta.push("vision".to_string());
                                }
                                h_flex()
                                    .gap(px(8.))
                                    .pl(px(8.))
                                    .child(
                                        div().flex_1().min_w(px(0.)).child(
                                            Label::new(model.name.clone())
                                                .size(LabelSize::XSmall)
                                                .color(Color::Default)
                                                .truncate(),
                                        ),
                                    )
                                    .when(!meta.is_empty(), |this| {
                                        this.child(
                                            Label::new(meta.join(" · "))
                                                .size(LabelSize::XSmall)
                                                .color(Color::Muted)
                                                .monospace(),
                                        )
                                    })
                            }))
                    }));

                // 2. Skills & Prompt Templates
                let scope_label = |scope: ResourceScope| match scope {
                    ResourceScope::Global => t!("resources-scope-global"),
                    ResourceScope::Project => t!("resources-scope-project"),
                };
                let skills_card = card()
                    .child(
                        Label::new(t!("resources-skills-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM),
                    )
                    .when(
                        resources.skills.is_empty() && resources.prompts.is_empty(),
                        |this| {
                            this.child(
                                Label::new(t!("resources-skills-empty"))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            )
                        },
                    )
                    .children(resources.skills.iter().enumerate().map(|(ix, skill)| {
                        let path = skill.path.clone();
                        h_flex()
                            .id(ElementId::Name(format!("res-skill:{ix}").into()))
                            .gap(px(8.))
                            .px(px(6.))
                            .py(px(4.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(|style| style.bg(colors.element_hover))
                            .tooltip(Tooltip::text(sessions::display_path(&path)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_file(path.clone(), cx);
                            }))
                            .child(
                                Icon::new(IconName::Sparkle)
                                    .size(IconSize::XSmall)
                                    .color(Color::Accent),
                            )
                            .child(
                                Label::new(format!("/skill:{}", skill.name))
                                    .size(LabelSize::XSmall)
                                    .weight(FontWeight::MEDIUM)
                                    .monospace(),
                            )
                            .when_some(skill.description.clone(), |this, desc| {
                                this.child(
                                    div().flex_1().min_w(px(0.)).child(
                                        Label::new(desc)
                                            .size(LabelSize::XSmall)
                                            .color(Color::Muted)
                                            .truncate(),
                                    ),
                                )
                            })
                            .when(skill.description.is_none(), |this| {
                                this.child(div().flex_1())
                            })
                            .child(
                                Label::new(scope_label(skill.scope))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            )
                    }))
                    .children(resources.prompts.iter().enumerate().map(|(ix, prompt)| {
                        let path = prompt.path.clone();
                        h_flex()
                            .id(ElementId::Name(format!("res-prompt:{ix}").into()))
                            .gap(px(8.))
                            .px(px(6.))
                            .py(px(4.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(|style| style.bg(colors.element_hover))
                            .tooltip(Tooltip::text(sessions::display_path(&path)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_file(path.clone(), cx);
                            }))
                            .child(
                                Icon::new(IconName::Message)
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted),
                            )
                            .child(
                                Label::new(format!("/{}", prompt.name))
                                    .size(LabelSize::XSmall)
                                    .weight(FontWeight::MEDIUM)
                                    .monospace(),
                            )
                            .when_some(prompt.description.clone(), |this, desc| {
                                this.child(
                                    div().flex_1().min_w(px(0.)).child(
                                        Label::new(desc)
                                            .size(LabelSize::XSmall)
                                            .color(Color::Muted)
                                            .truncate(),
                                    ),
                                )
                            })
                            .when(prompt.description.is_none(), |this| {
                                this.child(div().flex_1())
                            })
                            .child(
                                Label::new(scope_label(prompt.scope))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            )
                    }));

                // 3. MCP Servers
                let mcp_card = card()
                    .child(
                        Label::new(t!("resources-mcp-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM),
                    )
                    .when(resources.mcp_servers.is_empty(), |this| {
                        this.child(
                            Label::new(t!("resources-mcp-empty"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                    })
                    .children(resources.mcp_servers.iter().map(|server| {
                        let status_color = match server.status.as_deref() {
                            Some("connected" | "ready" | "ok") => Color::Success,
                            Some("error" | "failed" | "disconnected") => Color::Error,
                            _ => Color::Muted,
                        };
                        let status_text = match (&server.status, server.tool_count) {
                            (Some(s), Some(n)) => format!("{s} · {n} tools"),
                            (Some(s), None) => s.clone(),
                            (None, _) => server.transport.clone(),
                        };
                        h_flex()
                            .gap(px(8.))
                            .px(px(6.))
                            .py(px(4.))
                            .rounded(px(5.))
                            .bg(colors.editor_background)
                            .child(
                                Icon::new(IconName::Tool)
                                    .size(IconSize::XSmall)
                                    .color(status_color),
                            )
                            .child(
                                Label::new(server.name.clone())
                                    .size(LabelSize::XSmall)
                                    .weight(FontWeight::MEDIUM),
                            )
                            .child(
                                div().flex_1().min_w(px(0.)).child(
                                    Label::new(server.target.clone())
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder)
                                        .monospace()
                                        .truncate(),
                                ),
                            )
                            .child(
                                Label::new(status_text)
                                    .size(LabelSize::XSmall)
                                    .color(status_color),
                            )
                            .child(
                                Label::new(scope_label(server.scope))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            )
                    }));

                // 4. Extensions & Packages
                let ext_card = card()
                    .child(
                        Label::new(t!("resources-extensions-title"))
                            .size(LabelSize::Small)
                            .weight(FontWeight::MEDIUM),
                    )
                    .when(resources.extensions.is_empty(), |this| {
                        this.child(
                            Label::new(t!("resources-extensions-empty"))
                                .size(LabelSize::XSmall)
                                .color(Color::Placeholder),
                        )
                    })
                    .children(resources.extensions.iter().enumerate().map(|(ix, ext)| {
                        let path = ext.path.clone();
                        h_flex()
                            .id(ElementId::Name(format!("res-ext:{ix}").into()))
                            .gap(px(8.))
                            .px(px(6.))
                            .py(px(4.))
                            .rounded(px(5.))
                            .when(path.is_some(), |this| {
                                this.cursor_pointer()
                                    .hover(|style| style.bg(colors.element_hover))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(p) = &path {
                                            if p.is_file() {
                                                this.open_file(p.clone(), cx);
                                            } else {
                                                platform::reveal_in_file_manager(p);
                                            }
                                        }
                                    }))
                            })
                            .child(
                                Icon::new(IconName::Tool)
                                    .size(IconSize::XSmall)
                                    .color(Color::Muted),
                            )
                            .child(
                                Label::new(ext.name.clone())
                                    .size(LabelSize::XSmall)
                                    .weight(FontWeight::MEDIUM),
                            )
                            .when_some(ext.version.clone(), |this, ver| {
                                this.child(
                                    Label::new(format!("v{ver}"))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Muted)
                                        .monospace(),
                                )
                            })
                            .child(div().flex_1())
                            .child(
                                Label::new(scope_label(ext.scope))
                                    .size(LabelSize::XSmall)
                                    .color(Color::Placeholder),
                            )
                    }));

                v_flex()
                    .gap(px(10.))
                    .child(providers_card)
                    .child(skills_card)
                    .child(mcp_card)
                    .child(ext_card)
                    .into_any_element()
            }
        };

        v_flex()
            .w_full()
            .gap(px(8.))
            .child(header)
            .child(body)
            .into_any_element()
    }
}

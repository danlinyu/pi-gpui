//! The panel of a machine: one button in its row in the sidebar opens it.
//! What pi does there, how the system is doing, and the updates of pi and its
//! extensions, which had a button each before.

use std::time::Duration;

use gpui::{AnyElement, Context, FontWeight, SharedString, Task, div, px};
use serde_json::{Value, json};

use super::{HubView, InstallationState, Reload, UpdatePopover};
use crate::file_view::format_size;
use crate::machine::{self, Link};
use crate::pi::CheckError;
use crate::pi_updates::CheckReason;
use crate::settings::Settings;
use crate::setups::SetupKey;
use crate::ui::prelude::*;

/// While the panel is open.
const REFRESH: Duration = Duration::from_secs(5);

/// What the open panel knows about its machine.
pub(super) struct MachinePanel {
    host: String,
    /// The answer to `machine.status`; `None` until it comes.
    system: Option<Result<Value, String>>,
    pis: Option<PiCount>,
    _refresh: Task<()>,
}

/// The pi processes there, by what they do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PiCount {
    working: usize,
    asking: usize,
    idle: usize,
}

impl PiCount {
    /// From the answer to `pi.list`.
    fn of(answer: &Value) -> Self {
        let mut count = Self::default();
        for pi in answer["pis"].as_array().into_iter().flatten() {
            if !pi["ended"].is_null() {
                continue;
            }
            // One that asks is still running, but it waits for the person.
            if pi["questions"].as_u64() > Some(0) {
                count.asking += 1;
            } else if pi["running"] == true {
                count.working += 1;
            } else {
                count.idle += 1;
            }
        }
        count
    }
}

impl HubView {
    /// Reads the state of the machine now and every few seconds until the
    /// panel closes.
    pub(super) fn load_machine_panel(&mut self, key: &SetupKey, cx: &mut Context<Self>) {
        let Some(host) = Settings::get(cx).launch(key).host else {
            return;
        };
        let refresh = cx.spawn({
            let host = host.clone();
            async move |this, cx| {
                loop {
                    let asked = host.clone();
                    let (system, pis) = cx
                        .background_spawn(async move {
                            let machine = machine::get(&asked);
                            (
                                machine.request("machine.status", json!({})),
                                machine.request("pi.list", json!({})),
                            )
                        })
                        .await;
                    let shown = this.update(cx, |this, cx| {
                        let Some(panel) = &mut this.machine_panel else {
                            return false;
                        };
                        panel.system = Some(system.map_err(|error| {
                            // A helper that still works for an older app.
                            if error.code == "unknown_method" {
                                t!("machine-panel-old-helper")
                            } else {
                                error.to_string()
                            }
                        }));
                        if let Ok(pis) = pis {
                            panel.pis = Some(PiCount::of(&pis));
                        }
                        cx.notify();
                        true
                    });
                    if !matches!(shown, Ok(true)) {
                        return;
                    }
                    cx.background_executor().timer(REFRESH).await;
                }
            }
        });
        self.machine_panel = Some(MachinePanel {
            host,
            system: None,
            pis: None,
            _refresh: refresh,
        });
    }

    /// The one button in the row of a machine: the version of its pi, then
    /// how many updates there are for pi and its extensions.
    pub(super) fn render_machine_button(
        &self,
        key: &SetupKey,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let found = self.updates_of(key);
        let count = found.packages.len() + usize::from(found.pi.is_some());
        let updates = count > 0;
        let busy = self.update_work(key).is_some()
            || matches!(self.installation_of(key), InstallationState::Checking);
        let (text, color) = match self.installation_of(key) {
            InstallationState::Ready(installation) => {
                (format!("pi {}", installation.version), Color::Muted)
            }
            InstallationState::Failed(CheckError::Unsupported { installation }) => {
                (format!("pi {}", installation.version), Color::Warning)
            }
            InstallationState::Failed(CheckError::NotFound | CheckError::NotFoundThere { .. }) => {
                (t!("remote-no-pi"), Color::Warning)
            }
            InstallationState::Failed(_) => ("pi".to_string(), Color::Warning),
            InstallationState::Checking => ("pi".to_string(), Color::Placeholder),
        };
        let popover = UpdatePopover::Machine(key.clone());
        let open = self.update_popover.as_ref() == Some(&popover);
        let button = h_flex()
            .id(gpui::ElementId::Name(
                format!("machine-panel:{}", key.clone().unwrap_or_default()).into(),
            ))
            .h(ui_px(20., cx))
            .px(px(6.))
            .gap(px(4.))
            .rounded(px(5.))
            .border_1()
            .border_color(if updates {
                colors.text_accent.opacity(0.35)
            } else {
                colors.border_variant
            })
            .when(open, |this| this.bg(colors.ghost_element_selected))
            .hover(|style| style.bg(colors.ghost_element_hover))
            .cursor_pointer()
            .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                window.prevent_default()
            })
            .on_click(cx.listener({
                let (key, popover) = (key.clone(), popover.clone());
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_update_popover(popover.clone(), cx);
                    if this.update_popover.as_ref() == Some(&popover) {
                        this.load_machine_panel(&key, cx);
                    }
                }
            }))
            .child(Label::new(text).size(LabelSize::XSmall).color(color))
            .when(busy, |this| {
                this.child(Spinner::new().size(IconSize::XSmall))
            })
            .when(updates && !busy, |this| {
                this.child(
                    h_flex()
                        .child(
                            Icon::new(IconName::ArrowUp)
                                .size(IconSize::XSmall)
                                .color(Color::Accent),
                        )
                        .child(
                            Label::new(count.to_string())
                                .size(LabelSize::XSmall)
                                .color(Color::Accent),
                        ),
                )
            })
            .when(!open, |this| {
                this.tooltip(Tooltip::text(t!("machine-panel-open")))
            });
        self.with_update_popover(button, popover, cx)
    }

    pub(super) fn render_machine_panel(
        &self,
        key: &SetupKey,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let host = Settings::get(cx).launch(key).host.unwrap_or_default();
        let panel = self
            .machine_panel
            .as_ref()
            .filter(|panel| panel.host == host);
        let connected = machine::get(&host).link() == Link::Connected;
        let name = key.clone().unwrap_or_default();
        let header = h_flex()
            .gap(px(8.))
            .child(
                Icon::new(IconName::Server)
                    .size(IconSize::Small)
                    .color(Color::Muted),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Label::new(name.clone()).weight(FontWeight::MEDIUM))
                    .when(!name.eq_ignore_ascii_case(&host), |this| {
                        this.child(
                            Label::new(host.clone())
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        )
                    }),
            )
            .child(Indicator::dot(if connected {
                Color::Success
            } else {
                Color::Warning
            }));

        let pis = panel.and_then(|panel| panel.pis).unwrap_or_default();
        let counts = [
            (t!("machine-panel-working"), pis.working, Color::Success),
            (t!("machine-panel-asking"), pis.asking, Color::Warning),
            (t!("machine-panel-idle"), pis.idle, Color::Muted),
        ];
        let sessions =
            h_flex()
                .gap(px(8.))
                .children(counts.into_iter().map(|(label, count, color)| {
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            Label::new(count.to_string())
                                .weight(FontWeight::MEDIUM)
                                .color(if count == 0 {
                                    Color::Placeholder
                                } else {
                                    color
                                }),
                        )
                        .child(
                            Label::new(label)
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        )
                }));

        let system: Vec<AnyElement> =
            match panel.and_then(|panel| panel.system.as_ref()) {
                None => vec![
                    LoadingLabel::new(t!("piup-checking"))
                        .size(LabelSize::Small)
                        .into_any_element(),
                ],
                Some(Err(error)) => vec![
                    Label::new(error.clone())
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .into_any_element(),
                ],
                Some(Ok(status)) => system_rows(status)
                    .into_iter()
                    .map(|(label, value, warn)| {
                        h_flex()
                            .gap(px(12.))
                            .child(div().flex_1().min_w(px(0.)).child(
                                Label::new(label).size(LabelSize::Small).color(Color::Muted),
                            ))
                            .child(Label::new(value).size(LabelSize::Small).color(if warn {
                                Color::Warning
                            } else {
                                Color::Default
                            }))
                            .into_any_element()
                    })
                    .collect(),
            };

        let line = || div().h(px(1.)).bg(cx.theme().colors.border_variant);
        let lines = [line(), line(), line()];
        let [first, second, third] = lines;
        self.update_popover_frame(cx)
            .child(header)
            .child(first)
            .child(sessions)
            .child(second)
            .child(v_flex().gap(px(4.)).children(system))
            .child(third)
            .children(self.render_machine_updates(key, cx))
            .into_any_element()
    }

    /// pi and its extensions there: what is installed and what is new.
    fn render_machine_updates(&self, key: &SetupKey, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut elements = Vec::new();
        let working = self.update_work(key);
        let updates = self.updates_of(key);
        match self.installation_of(key) {
            InstallationState::Failed(error) => elements.push(
                Label::new(error.to_string())
                    .size(LabelSize::Small)
                    .color(Color::Warning)
                    .into_any_element(),
            ),
            InstallationState::Checking => {}
            InstallationState::Ready(installation) => {
                if let Some(label) = working.clone() {
                    elements.push(
                        h_flex()
                            .gap(px(6.))
                            .child(Spinner::new().size(IconSize::XSmall))
                            .child(LoadingLabel::new(label).size(LabelSize::Small))
                            .into_any_element(),
                    );
                } else if updates.pi.is_some() {
                    elements.extend(self.pi_update_body(key, cx));
                } else {
                    elements.push(
                        Label::new(format!("pi {}", installation.version))
                            .size(LabelSize::Small)
                            .into_any_element(),
                    );
                }
                if working.is_none() && !updates.packages.is_empty() {
                    elements.push(
                        Label::new(t!("piup-extension-updates"))
                            .size(LabelSize::Small)
                            .color(Color::Placeholder)
                            .into_any_element(),
                    );
                    elements.extend(self.extension_update_rows(key, cx));
                }
            }
        }
        if working.is_none() {
            let (check, reload) = (key.clone(), key.clone());
            elements.push(
                h_flex()
                    .gap(px(8.))
                    .child(
                        Button::new("machine-check", t!("machine-panel-check"))
                            .style(ButtonStyle::Outlined)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.check_pi_updates(&check, CheckReason::User, cx)
                            })),
                    )
                    .child(
                        Button::new("machine-reload", t!("machine-panel-reload"))
                            .style(ButtonStyle::Outlined)
                            .tooltip(Tooltip::text(t!("remote-reload")))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.close_update_popover(cx);
                                this.reload(Reload::Setup(reload.clone()), window, cx)
                            })),
                    )
                    .into_any_element(),
            );
        }
        elements
    }
}

/// Label, value and whether it needs attention. A value the machine did not
/// tell has no row.
fn system_rows(status: &Value) -> Vec<(SharedString, String, bool)> {
    let mut rows: Vec<(SharedString, String, bool)> = Vec::new();
    if let Some(system) = status["system"].as_str() {
        // As the downloads are called.
        let arch = match status["arch"].as_str().unwrap_or_default() {
            "aarch64" => "arm64",
            arch => arch,
        };
        rows.push((
            t!("machine-panel-system").into(),
            format!("{system} · {arch}"),
            false,
        ));
    }
    if let Some(seconds) = status["uptime"].as_u64() {
        rows.push((t!("machine-panel-uptime").into(), uptime(seconds), false));
    }
    if let (Some(load), Some(cores)) = (status["load"].as_f64(), status["cores"].as_u64()) {
        rows.push((
            t!("machine-panel-load").into(),
            t!(
                "machine-panel-load-of",
                load = format!("{load:.1}"),
                cores = cores
            ),
            load > cores as f64,
        ));
    }
    if let (Some(used), Some(total)) = (
        status["memory_used"].as_u64(),
        status["memory_total"].as_u64(),
    ) {
        rows.push((
            t!("machine-panel-memory").into(),
            t!(
                "machine-panel-of",
                part = format_size(used),
                total = format_size(total)
            ),
            used as f64 > total as f64 * 0.9,
        ));
    }
    if let (Some(free), Some(total)) = (status["disk_free"].as_u64(), status["disk_total"].as_u64())
    {
        rows.push((
            t!("machine-panel-disk-free").into(),
            t!(
                "machine-panel-of",
                part = format_size(free),
                total = format_size(total)
            ),
            (free as f64) < total as f64 * 0.1,
        ));
    }
    rows
}

/// The two largest units: `3 d 4 h`, `4 h 5 min`, `5 min`.
fn uptime(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    if days > 0 {
        t!("machine-panel-days", days = days, hours = hours)
    } else if hours > 0 {
        t!("machine-panel-hours", hours = hours, minutes = minutes)
    } else {
        t!("machine-panel-minutes", minutes = minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pis_are_counted_by_what_they_do() {
        let answer = json!({ "pis": [
            { "running": true, "questions": 0, "ended": null },
            { "running": true, "questions": 1, "ended": null },
            { "running": false, "questions": 0, "ended": null },
            { "running": false, "questions": 0, "ended": { "reason": "exited" } },
        ]});
        let expected = PiCount {
            working: 1,
            asking: 1,
            idle: 1,
        };
        assert_eq!(PiCount::of(&answer), expected);
        assert_eq!(PiCount::of(&Value::Null), PiCount::default());
    }

    #[test]
    fn values_a_machine_does_not_tell_have_no_row() {
        assert!(system_rows(&Value::Null).is_empty());
        let full = json!({
            "system": "macOS 26.6", "arch": "aarch64", "uptime": 90_000, "load": 12.5, "cores": 10,
            "memory_used": 8, "memory_total": 16, "disk_free": 1, "disk_total": 100,
        });
        let attention: Vec<bool> = system_rows(&full).iter().map(|row| row.2).collect();
        // More work than cores, and a nearly full disk.
        assert_eq!(attention, [false, false, true, false, true]);
        assert_eq!(system_rows(&json!({ "load": 1.0, "uptime": 5 })).len(), 1);
    }
}

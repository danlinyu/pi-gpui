//! The bar at the bottom of the window: the model of the session on screen,
//! how full its context is, and the limits of the plan or the cost.

use gpui::{AnyElement, Context, Corners, FontWeight, Hsla, Pixels, div, px};

use super::HubView;
use crate::chat::{ToggleModelPicker, UsageSnapshot};
use crate::settings::{Settings, StatusBar};
use crate::ui::prelude::*;

impl HubView {
    /// `None` when it is switched off or no session is open.
    pub(super) fn render_status_bar(
        &self,
        corners: Corners<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.active_chat.clone()?;
        if Settings::get(cx).status_bar == StatusBar::Hide {
            return None;
        }
        let colors = cx.theme().colors.clone();
        let bar = h_flex()
            .flex_none()
            .w_full()
            .h(ui_px(24., cx))
            .px(px(6.))
            .gap(px(10.))
            .justify_between()
            .border_t_1()
            .border_color(colors.border_variant)
            .bg(colors.title_bar_background)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right);
        // Empty until pi says which model it uses, so nothing jumps then.
        let Some(usage) = chat.read(cx).usage_snapshot() else {
            return Some(bar.into_any_element());
        };

        let button = |id: &'static str| {
            h_flex()
                .id(id)
                .h(ui_px(18., cx))
                .px(px(6.))
                .rounded(px(4.))
                .cursor_pointer()
                .hover(|style| style.bg(colors.ghost_element_hover))
        };
        let model = button("status-bar-model")
            .min_w(px(0.))
            .gap(px(6.))
            .tooltip(Tooltip::with_keys(t!("chat-change-model"), "⌘⇧M"))
            .on_click(cx.listener({
                let chat = chat.clone();
                move |this, _, window, cx| {
                    this.activate(chat.clone(), cx);
                    chat.update(cx, |chat, cx| {
                        chat.toggle_model_picker(&ToggleModelPicker, window, cx)
                    });
                }
            }))
            .child(
                div().min_w(px(0.)).child(
                    Label::new(usage.model.clone())
                        .size(LabelSize::XSmall)
                        .weight(FontWeight::MEDIUM)
                        .truncate(),
                ),
            )
            .child(
                Label::new(usage.provider.clone())
                    .size(LabelSize::XSmall)
                    .color(Color::Placeholder),
            );
        let details = button("status-bar-usage")
            .flex_none()
            .gap(px(12.))
            .tooltip(Tooltip::text(t!("status-usage-tooltip")))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.activate(chat.clone(), cx);
                chat.update(cx, |chat, cx| chat.toggle_usage(cx));
            }))
            .children(self.render_usage(&usage, cx));
        Some(bar.child(model).child(details).into_any_element())
    }

    fn render_usage(&self, usage: &UsageSnapshot, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = cx.theme().colors.clone();
        let track = colors.border;
        let meter = |fraction: f32, fill: Hsla, text: String, color: Color| {
            const WIDTH: f32 = 32.;
            h_flex()
                .gap(px(5.))
                .child(
                    div()
                        .w(px(WIDTH))
                        .h(ui_px(4., cx))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(track)
                        .child(
                            div()
                                .h_full()
                                .w(px(fraction.clamp(0., 1.) * WIDTH))
                                .rounded_full()
                                .bg(fill),
                        ),
                )
                .child(Label::new(text).size(LabelSize::XSmall).color(color))
                .into_any_element()
        };
        let mut items = Vec::new();
        if let Some(used) = usage.context {
            let (fill, color) = if usage.context_is_short {
                (colors.warning, Color::Warning)
            } else {
                (colors.text_accent, Color::Muted)
            };
            let percent = format!("{:.0}", used * 100.);
            let text = t!("status-usage-context", percent = percent);
            items.push(meter(used, fill, text, color));
        }
        for (name, percent) in &usage.limits {
            let (fill, color) = match *percent {
                90.0.. => (colors.error, Color::Error),
                75.0.. => (colors.warning, Color::Warning),
                _ => (colors.text_accent, Color::Muted),
            };
            let text = format!("{name} {percent:.0}%");
            items.push(meter(percent / 100., fill, text, color));
        }
        // What it costs, unless the limits say it better.
        let cost = if usage.cost > 0. && !usage.subscription {
            Some(format!("${:.2}", usage.cost))
        } else if usage.is_local {
            Some(t!("status-usage-local"))
        } else if usage.subscription && usage.limits.is_empty() {
            Some(t!("chat-subscription"))
        } else {
            None
        };
        items.extend(cost.map(|text| {
            Label::new(text)
                .size(LabelSize::XSmall)
                .color(Color::Muted)
                .into_any_element()
        }));
        items
    }
}

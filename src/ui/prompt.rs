//! Confirmation dialogs (`window.prompt`) drawn inside the window on Linux.
//!
//! Linux has no native prompt, so gpui falls back to its own
//! `FallbackPromptRenderer`: a fixed 288 px column with `overflow_hidden`
//! and no theme colors, which cuts off a long message such as the delete
//! question with a session title in it. This renderer wraps the text in a
//! themed card instead. macOS (an `NSAlert` sheet) and Windows (a task
//! dialog) keep their native prompts, so it is only installed on Linux, the
//! same split Zed's `ui_prompt` makes.

use gpui::{
    App, Context, Decorations, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    KeyBinding, Pixels, PromptButton, PromptHandle, PromptResponse, Render, SharedString, Window,
    actions, div, prelude::*, px,
};

use super::theme::ActiveTheme as _;
use super::{Button, ButtonSize, ButtonStyle, Color, Label, LabelSize, TintColor, v_flex};
use crate::window_frame;

actions!(prompt, [Confirm, Cancel, SelectNext, SelectPrevious]);

const PROMPT_CONTEXT: &str = "Prompt";

/// The widest the dialog grows before it wraps. gpui wraps text once a width
/// is known, so bounding the column is what turns the clip into a wrap.
/// 380 px matches the widest popup in the app (the model picker).
const MAX_WIDTH: Pixels = px(380.);

struct PromptOverlay {
    message: SharedString,
    detail: Option<SharedString>,
    actions: Vec<PromptButton>,
    /// The button Enter answers; Tab and the arrows move it.
    active: usize,
    focus: FocusHandle,
}

impl PromptOverlay {
    fn new(
        message: &str,
        detail: Option<&str>,
        actions: &[PromptButton],
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| Self {
            message: SharedString::from(message.to_string()),
            detail: detail
                .filter(|detail| !detail.is_empty())
                .map(|detail| SharedString::from(detail.to_string())),
            actions: actions.to_vec(),
            active: 0,
            focus: cx.focus_handle(),
        })
    }

    fn confirm(&mut self, _: &Confirm, _: &mut Window, cx: &mut Context<Self>) {
        if self.active < self.actions.len() {
            cx.emit(PromptResponse(self.active));
        }
    }

    fn cancel(&mut self, _: &Cancel, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = cancel_index(&self.actions) {
            cx.emit(PromptResponse(index));
        }
    }

    fn select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        if !self.actions.is_empty() {
            self.active = (self.active + 1) % self.actions.len();
            cx.notify();
        }
    }

    fn select_previous(&mut self, _: &SelectPrevious, _: &mut Window, cx: &mut Context<Self>) {
        if !self.actions.is_empty() {
            self.active = self.active.checked_sub(1).unwrap_or(self.actions.len() - 1);
            cx.notify();
        }
    }
}

/// The button Esc answers. gpui marks a button as cancel only when its label
/// is the English "Cancel", so in other languages it is the last one: the
/// app's prompts all put Cancel last.
fn cancel_index(actions: &[PromptButton]) -> Option<usize> {
    actions
        .iter()
        .position(|action| matches!(action, PromptButton::Cancel(_)))
        .or(actions.len().checked_sub(1))
}

impl EventEmitter<PromptResponse> for PromptOverlay {}

impl Focusable for PromptOverlay {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PromptOverlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();

        // A block container, as in gpui's own fallback: in a flex column
        // the card is sized before its text wraps, so the wrapped lines push
        // the buttons out past its bottom edge.
        let card = div()
            .key_context(PROMPT_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::confirm))
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .w_full()
            .max_w(MAX_WIDTH)
            .p(px(16.))
            .rounded(px(10.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .cursor_default()
            .child(
                div()
                    .mb(px(12.))
                    .child(Label::new(self.message.clone()).weight(FontWeight::MEDIUM)),
            )
            .when_some(self.detail.clone(), |this, detail| {
                this.child(
                    div().mb(px(12.)).child(
                        Label::new(detail)
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    ),
                )
            })
            .child(
                v_flex()
                    .gap(px(6.))
                    .children(self.actions.iter().enumerate().map(|(index, action)| {
                        Button::new(("prompt-action", index), action.label().clone())
                            .full_width()
                            .size(ButtonSize::Medium)
                            .style(if index == self.active {
                                ButtonStyle::Tinted(TintColor::Accent)
                            } else {
                                ButtonStyle::Outlined
                            })
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.emit(PromptResponse(index));
                            }))
                    })),
            );

        // With client-side decorations (Linux) the window has a transparent
        // shadow margin around a rounded frame; the scrim covers only the
        // frame's inside, like the content, so it does not darken the desktop.
        let inset = window.client_inset().unwrap_or(px(0.));
        let tiling = match window.window_decorations() {
            Decorations::Client { tiling } => Some(tiling),
            Decorations::Server => None,
        };
        let edge = |tiled: bool| {
            if tiling.is_some() && !tiled {
                inset + px(1.)
            } else {
                px(0.)
            }
        };
        let tiling = tiling.unwrap_or_default();
        let corners = window_frame::content_corners(window);

        div().size_full().child(
            div()
                .absolute()
                .top(edge(tiling.top))
                .bottom(edge(tiling.bottom))
                .left(edge(tiling.left))
                .right(edge(tiling.right))
                .rounded_tl(corners.top_left)
                .rounded_tr(corners.top_right)
                .rounded_bl(corners.bottom_left)
                .rounded_br(corners.bottom_right)
                .flex()
                .items_center()
                .justify_center()
                .p(px(16.))
                .bg(gpui::black().opacity(0.45))
                // Clicks, hovers and scrolls must not reach the window below:
                // a click there could replace this prompt and drop its answer.
                .occlude()
                .child(card),
        )
    }
}

/// Draws every `window.prompt` of the app with [`PromptOverlay`]. Linux only;
/// see the module comment.
pub fn install(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", Confirm, Some(PROMPT_CONTEXT)),
        KeyBinding::new("escape", Cancel, Some(PROMPT_CONTEXT)),
        KeyBinding::new("tab", SelectNext, Some(PROMPT_CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(PROMPT_CONTEXT)),
        KeyBinding::new("shift-tab", SelectPrevious, Some(PROMPT_CONTEXT)),
        KeyBinding::new("up", SelectPrevious, Some(PROMPT_CONTEXT)),
    ]);
    cx.set_prompt_builder(
        |_level, message, detail, actions, handle: PromptHandle, window, cx| {
            let view = PromptOverlay::new(message, detail, actions, cx);
            handle.with_view(view, window, cx)
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_index_prefers_the_cancel_button() {
        let actions: Vec<PromptButton> = ["Cancel", "Delete"].map(PromptButton::from).to_vec();
        assert_eq!(cancel_index(&actions), Some(0));
    }

    #[test]
    fn cancel_index_falls_back_to_the_last_button() {
        // A translated "Cancel" is an ordinary button for gpui.
        let actions: Vec<PromptButton> = ["Löschen", "Abbrechen"].map(PromptButton::from).to_vec();
        assert_eq!(cancel_index(&actions), Some(1));
        assert_eq!(cancel_index(&[]), None);
    }
}

//! The slash command and `@` mention menus above the composer, and the session tree overlay.

use gpui::{ClickEvent, Hsla, Pixels, Point, relative};

use super::tree::{Gutter, NodeKind, TreeLine};
use super::*;

const TREE_LINE_HEIGHT: f32 = 26.;
/// One column of the branch drawing at scale 1, and where its line stands
/// in it: under the middle of the 14 px dot column of the line it branches
/// from. The dot follows `ui_font_scale`, so both follow it too.
const TREE_GUTTER_WIDTH: f32 = 16.;
const TREE_GUTTER_LINE: f32 = 7.;

impl ChatView {
    pub(super) fn render_slash_menu(
        &self,
        matches: &[usize],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let highlighted = self.slash_highlight.min(matches.len().saturating_sub(1));
        // Enter runs a command at the start of the message; a skill named
        // later is only put into the text.
        let in_text = self
            .slash_typed(cx)
            .is_some_and(|(range, _)| range.start > 0);
        let rows = matches.iter().enumerate().map(|(position, &index)| {
            let command = &self.slash_commands[index];
            let active = position == highlighted;
            h_flex()
                .id(("slash-command", index))
                .h(ui_px(30., cx))
                .px(px(10.))
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .when(active, |this| this.bg(colors.element_active))
                .hover(|style| style.bg(colors.element_hover))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.accept_slash(index, true, window, cx)
                }))
                .child(
                    h_flex()
                        .flex_none()
                        .gap(px(4.))
                        .child(
                            Label::new(format!("/{}", command.name))
                                .size(LabelSize::Small)
                                .weight(FontWeight::MEDIUM),
                        )
                        .when_some(command.arguments.clone(), |this, arguments| {
                            this.child(
                                Label::new(arguments.hint)
                                    .size(LabelSize::Small)
                                    .color(Color::Placeholder),
                            )
                        }),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(command.description.clone())
                            .size(LabelSize::Small)
                            .color(Color::Muted)
                            .truncate(),
                    ),
                )
                .when_some(command.keys, |this, keys| this.child(KeyHint::new(keys)))
                .child(
                    Label::new(command.source.label())
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
        });

        v_flex()
            .absolute()
            .left_0()
            .right_0()
            .bottom_full()
            .mb(px(6.))
            .occlude()
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .overflow_hidden()
            .child(
                div()
                    .id("slash-commands")
                    .max_h(px(280.))
                    .overflow_y_scroll()
                    .track_scroll(&self.slash_scroll)
                    .p(px(4.))
                    .children(rows),
            )
            .child(
                h_flex()
                    .gap(px(12.))
                    .px(px(12.))
                    .py(px(6.))
                    .border_t_1()
                    .border_color(colors.border_variant)
                    .child(hint("↑↓", t!("chat-select")))
                    .when(!in_text, |this| {
                        this.child(hint("Tab", t!("chat-complete")))
                            .child(hint("Enter", t!("chat-run")))
                    })
                    .when(in_text, |this| {
                        this.child(hint("Enter", t!("chat-add-the-skill")))
                    })
                    .child(hint("Esc", t!("chat-close"))),
            )
            .into_any_element()
    }

    pub(super) fn render_mention_menu(
        &self,
        matches: &[usize],
        loading: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let entries = match &self.mention_state {
            mention::IndexState::Loaded { entries, .. } => entries.as_slice(),
            _ => &[],
        };
        let highlighted = self.mention_highlight.min(matches.len().saturating_sub(1));
        let highlighted_is_dir = matches
            .get(highlighted)
            .and_then(|&index| entries.get(index))
            .is_some_and(|entry| entry.is_dir);

        let body: AnyElement = if matches.is_empty() && loading {
            h_flex()
                .h(ui_px(34., cx))
                .px(px(12.))
                .gap(px(8.))
                .child(Spinner::new().size(IconSize::XSmall).color(Color::Muted))
                .child(
                    Label::new(t!("chat-loading-files"))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                )
                .into_any_element()
        } else {
            let rows = matches.iter().enumerate().filter_map(|(position, &index)| {
                let entry = entries.get(index)?;
                let active = position == highlighted;
                let icon = if entry.is_dir {
                    IconName::Folder
                } else {
                    IconName::File
                };
                Some(
                    h_flex()
                        .id(("mention-entry", index))
                        .h(ui_px(30., cx))
                        .px(px(10.))
                        .gap(px(8.))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .when(active, |this| this.bg(colors.element_active))
                        .hover(|style| style.bg(colors.element_hover))
                        .on_click(cx.listener(move |this, _, _, cx| this.accept_mention(index, cx)))
                        .child(Icon::new(icon).size(IconSize::XSmall).color(Color::Muted))
                        .child(
                            div().flex_none().child(
                                Label::new(entry.name.clone())
                                    .size(LabelSize::Small)
                                    .weight(FontWeight::MEDIUM),
                            ),
                        )
                        .when(!entry.parent.is_empty(), |this| {
                            this.child(
                                div().flex_1().min_w(px(0.)).child(
                                    Label::new(entry.parent.clone())
                                        .size(LabelSize::Small)
                                        .color(Color::Muted)
                                        .truncate(),
                                ),
                            )
                        }),
                )
            });
            div()
                .id("mention-entries")
                .max_h(px(280.))
                .overflow_y_scroll()
                .track_scroll(&self.mention_scroll)
                .p(px(4.))
                .children(rows)
                .into_any_element()
        };

        v_flex()
            .absolute()
            .left_0()
            .right_0()
            .bottom_full()
            .mb(px(6.))
            .occlude()
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .overflow_hidden()
            .child(body)
            .child(
                h_flex()
                    .gap(px(12.))
                    .px(px(12.))
                    .py(px(6.))
                    .border_t_1()
                    .border_color(colors.border_variant)
                    .when(!matches.is_empty(), |this| {
                        this.child(hint("↑↓", t!("chat-select")))
                            .child(hint("Tab", t!("chat-complete")))
                            .child(hint(
                                "Enter",
                                if highlighted_is_dir {
                                    t!("chat-complete")
                                } else {
                                    t!("chat-add-the-file")
                                },
                            ))
                    })
                    .child(hint("Esc", t!("chat-close"))),
            )
            .into_any_element()
    }

    pub(super) fn render_tree(&self, view: &TreeView, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let body = match &view.lines {
            None => h_flex()
                .flex_1()
                .justify_center()
                .py(px(40.))
                .gap(px(8.))
                .child(Spinner::new().size(IconSize::Small).color(Color::Muted))
                .child(
                    LoadingLabel::new(t!("chat-loading-the-session-tree")).size(LabelSize::Small),
                )
                .into_any_element(),
            Some(lines) if lines.is_empty() => h_flex()
                .flex_1()
                .justify_center()
                .py(px(40.))
                .child(
                    Label::new(t!("chat-tree-empty"))
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
                .into_any_element(),
            Some(lines) => div()
                .id("tree-lines")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .track_scroll(&view.scroll)
                .p(px(6.))
                .children(lines.iter().enumerate().map(|(index, line)| {
                    self.render_tree_line(index, line, index == view.selected, cx)
                }))
                .into_any_element(),
        };

        let lines = view.lines.as_deref().unwrap_or_default();
        let branch_points = lines
            .iter()
            .filter(|line| line.gutter.last() == Some(&Gutter::Corner))
            .count();
        let subtitle = t!(
            "chat-tree-summary",
            entries = lines.len(),
            branches = branch_points
        );
        let selected = lines.get(view.selected);
        let preview = selected.map(|line| {
            let (title, text) = match line.kind {
                NodeKind::User => (t!("chat-your-message"), sessions::typed_text(&line.text)),
                NodeKind::Assistant => (t!("chat-answer"), line.text.clone()),
                NodeKind::Compaction => (t!("chat-compaction-summary"), line.text.clone()),
                NodeKind::BranchSummary => (t!("chat-branch-summary"), line.text.clone()),
            };
            let text = v_flex()
                .id("tree-preview")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&view.preview_scroll)
                .gap(px(4.))
                .px(px(16.))
                .py(px(10.))
                .child(
                    Label::new(title)
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .child(
                    div()
                        .text_size(ui_px(13., cx))
                        .line_height(ui_px(19., cx))
                        .text_color(colors.text)
                        .child(truncate_chars(&text, 3_000)),
                );
            // The top edge is a handle: drag it to give the preview more or
            // less of the tree. It lights up under the pointer and while held.
            let dragging = view.preview_drag.is_some();
            let handle = div()
                .id("tree-preview-resize")
                .absolute()
                .top(px(-3.))
                .left_0()
                .right_0()
                .h(px(7.))
                .cursor_row_resize()
                .child(
                    div()
                        .mt(px(3.))
                        .h(px(1.))
                        .when(dragging, |this| this.bg(colors.text_accent)),
                )
                .hover(|style| style.bg(colors.text_accent.opacity(0.25)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                        this.start_tree_preview_drag(event.position.y, cx);
                        cx.stop_propagation();
                    }),
                );
            div()
                .relative()
                .flex_none()
                .min_h(px(0.))
                .border_t_1()
                .border_color(colors.border_variant)
                // Until it is dragged: as tall as its text, up to a third.
                .map(|this| match view.preview_height {
                    Some(height) => this.h(px(height)).max_h(relative(0.8)),
                    None => this.max_h(relative(0.34)).flex().flex_col(),
                })
                .child(text)
                .child(handle)
        });
        let can_fork = selected.is_some_and(|line| line.kind == NodeKind::User);

        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black().opacity(0.45))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_tree(window, cx)),
            )
            // The preview's resize handle starts a drag; it is followed here,
            // over the whole chat, so the pointer may leave the tree.
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                this.drag_tree_preview(
                    event.position.y,
                    event.pressed_button == Some(MouseButton::Left),
                    cx,
                );
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                    this.drag_tree_preview(event.position.y, false, cx);
                }),
            )
            .child(
                v_flex()
                    .key_context(TREE_CONTEXT)
                    .track_focus(&view.focus)
                    .w(px(760.))
                    .max_w(relative(0.92))
                    .h(relative(0.82))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.elevated_surface_background)
                    .shadow_lg()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .flex_none()
                            .gap(px(8.))
                            .px(px(16.))
                            .py(px(10.))
                            .border_b_1()
                            .border_color(colors.border_variant)
                            .child(
                                Icon::new(IconName::ListTree)
                                    .size(IconSize::Small)
                                    .color(Color::Muted),
                            )
                            .child(Label::new(t!("chat-session-tree")).weight(FontWeight::MEDIUM))
                            .child(
                                Label::new(subtitle)
                                    .size(LabelSize::Small)
                                    .color(Color::Placeholder),
                            )
                            .child(div().flex_1())
                            .child(KeyHint::new("⌘⇧T")),
                    )
                    .child(body)
                    .children(preview)
                    .child(
                        h_flex()
                            .flex_none()
                            .flex_wrap()
                            .gap_x(px(14.))
                            .gap_y(px(4.))
                            .px(px(16.))
                            .py(px(8.))
                            .border_t_1()
                            .border_color(colors.border_variant)
                            .child(hint("↑↓", t!("chat-move")))
                            .child(hint("←→", t!("chat-branches")))
                            .child(hint("Enter", t!("chat-go-here")))
                            .child(hint("⌥Enter", t!("chat-go-here-summarize")))
                            .when(can_fork, |this| {
                                this.child(hint("⌘Enter", t!("chat-fork-into-a-new-session")))
                            })
                            .child(hint("Esc", t!("chat-close"))),
                    ),
            )
            .into_any_element()
    }

    fn render_tree_line(
        &self,
        index: usize,
        line: &TreeLine,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let connector = colors.border;
        let kind_color = match line.kind {
            NodeKind::User => colors.text_accent,
            NodeKind::Assistant => colors.text_muted,
            NodeKind::Compaction | NodeKind::BranchSummary => colors.warning,
        };
        // The dots mark scaled text and scale with it, like icons.
        let dot = if line.current {
            div()
                .size(ui_px(10., cx))
                .rounded_full()
                .border_2()
                .border_color(colors.text_accent)
                .bg(colors.elevated_surface_background)
        } else if line.active {
            div().size(ui_px(8., cx)).rounded_full().bg(kind_color)
        } else {
            div()
                .size(ui_px(8., cx))
                .rounded_full()
                .border_1()
                .border_color(kind_color)
        };
        let text = match line.kind {
            NodeKind::User => sessions::one_line(&sessions::typed_text(&line.text), 200),
            NodeKind::Assistant => sessions::one_line(&line.text, 200),
            NodeKind::Compaction => t!("chat-context-compacted"),
            NodeKind::BranchSummary => {
                t!(
                    "chat-branch-summary-of",
                    text = sessions::one_line(&line.text, 160)
                )
            }
        };
        let text_color = match (line.active, line.kind) {
            (false, _) => Color::Placeholder,
            (true, NodeKind::User) => Color::Default,
            (true, _) => Color::Muted,
        };

        h_flex()
            .id(("tree-line", index))
            .h(ui_px(TREE_LINE_HEIGHT, cx))
            .px(px(6.))
            .rounded(px(5.))
            .cursor_pointer()
            .when(selected, |this| this.bg(colors.element_active))
            .hover(|style| style.bg(colors.element_hover))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.select_tree_line(index, cx);
                if event.click_count() >= 2 {
                    this.navigate_to_selected(false, window, cx);
                }
            }))
            .children(
                line.gutter
                    .iter()
                    .map(|cell| gutter_cell(*cell, connector, cx)),
            )
            .child(
                div()
                    // The dot's column.
                    .w(ui_px(14., cx))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child(dot),
            )
            .child(div().w(px(6.)).flex_none())
            .when(line.kind == NodeKind::User, |this| {
                this.child(
                    div().flex_none().mr(px(6.)).child(
                        Label::new(t!("chat-tree-you"))
                            .size(LabelSize::XSmall)
                            .color(if line.active {
                                Color::Accent
                            } else {
                                Color::Placeholder
                            }),
                    ),
                )
            })
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(text)
                        .size(LabelSize::Small)
                        .color(text_color)
                        .truncate(),
                ),
            )
            .when_some(line.label.clone(), |this, label| {
                this.child(
                    div()
                        .flex_none()
                        .ml(px(6.))
                        .px(px(6.))
                        .rounded(px(4.))
                        .bg(colors.element_background)
                        .child(
                            Label::new(label)
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        ),
                )
            })
            .when(line.current, |this| {
                this.child(
                    div()
                        .flex_none()
                        .ml(px(6.))
                        .px(px(6.))
                        .rounded(px(4.))
                        .bg(colors.info_background)
                        .child(
                            Label::new(t!("chat-tree-current"))
                                .size(LabelSize::XSmall)
                                .color(Color::Accent),
                        ),
                )
            })
            .into_any_element()
    }
}

/// One column of the branch drawing: `│`, `├─`, `└─` or empty, as tall as
/// the tree line it belongs to. All of it is at the interface scale, like
/// the dots the lines join; the lines stay 1 px thick.
fn gutter_cell(cell: Gutter, color: Hsla, cx: &App) -> AnyElement {
    let line_height = ui_px(TREE_LINE_HEIGHT, cx);
    let middle = line_height / 2.;
    let line = ui_px(TREE_GUTTER_LINE, cx);
    let vertical = |height: Pixels| {
        div()
            .absolute()
            .left(line)
            .top_0()
            .w(px(1.))
            .h(height)
            .bg(color)
    };
    let horizontal = || {
        div()
            .absolute()
            .left(line)
            .top(middle)
            .w(ui_px(TREE_GUTTER_WIDTH - TREE_GUTTER_LINE, cx))
            .h(px(1.))
            .bg(color)
    };
    let container = div()
        .relative()
        .flex_none()
        .w(ui_px(TREE_GUTTER_WIDTH, cx))
        .h(line_height);
    match cell {
        Gutter::Blank => container,
        Gutter::Pipe => container.child(vertical(line_height)),
        Gutter::Tee => container.child(vertical(line_height)).child(horizontal()),
        Gutter::Corner => container.child(vertical(middle)).child(horizontal()),
    }
    .into_any_element()
}

fn hint(keys: &'static str, label: String) -> AnyElement {
    h_flex()
        .gap(px(4.))
        .child(KeyHint::new(keys))
        .child(
            Label::new(label)
                .size(LabelSize::XSmall)
                .color(Color::Placeholder),
        )
        .into_any_element()
}

impl ChatView {
    /// A small ring filled to the share of the context window in use; a click
    /// opens the usage popover.
    pub(super) fn render_usage_ring(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let stats = self.usage_stats.as_ref()?;
        let colors = cx.theme().colors.clone();
        let fraction = stats.context_fraction().unwrap_or(0.);
        let fill = if self.context_is_short(fraction) {
            colors.warning
        } else {
            colors.text_muted
        };
        let track = colors.border;
        let ring = gpui::canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let center = bounds.center();
                let radius = bounds.size.width.min(bounds.size.height) / 2. - px(1.5);
                let point_at = |turn: f32| {
                    let angle = turn * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    gpui::point(
                        center.x + radius * angle.cos(),
                        center.y + radius * angle.sin(),
                    )
                };
                let arc = |from: f32, to: f32| -> Vec<Point<Pixels>> {
                    let steps = ((to - from) * 48.).ceil().max(1.) as usize;
                    (0..=steps)
                        .map(|step| point_at(from + (to - from) * step as f32 / steps as f32))
                        .collect()
                };
                let mut background = gpui::PathBuilder::stroke(px(2.));
                background.add_polygon(&arc(0., 1.), true);
                if let Ok(path) = background.build() {
                    window.paint_path(path, track);
                }
                if fraction > 0.005 {
                    let mut progress = gpui::PathBuilder::stroke(px(2.));
                    progress.add_polygon(&arc(0., fraction), false);
                    if let Ok(path) = progress.build() {
                        window.paint_path(path, fill);
                    }
                }
            },
        )
        .size(ui_px(14., cx));

        // As tall as the model chip next to it.
        let button = h_flex()
            .id("usage-ring")
            .size(ui_px(22., cx))
            .justify_center()
            .rounded(px(5.))
            .cursor_pointer()
            .when(self.usage_open, |this| {
                this.bg(colors.ghost_element_selected)
            })
            .hover(|style| style.bg(colors.ghost_element_hover))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_usage(cx)))
            .when(!self.usage_open, |this| {
                this.tooltip(Tooltip::text(match stats.context_fraction() {
                    Some(fraction) => t!(
                        "chat-context-used",
                        percent = format!("{:.0}", fraction * 100.)
                    ),
                    None => t!("chat-context-usage"),
                }))
            })
            .child(ring);

        let popover = self
            .usage_open
            .then(|| self.render_usage_popover(window, cx));
        Some(
            div()
                .relative()
                .flex_none()
                .child(button)
                .when_some(popover, |this, popover| {
                    this.child(
                        div().absolute().top_0().left_0().child(
                            deferred(
                                anchored()
                                    .anchor(Corner::BottomLeft)
                                    .snap_to_window_with_margin(px(8.))
                                    .child(div().pb(px(6.)).child(popover)),
                            )
                            .with_priority(1),
                        ),
                    )
                })
                .into_any_element(),
        )
    }

    /// Where pi compacts, as a share of the window.
    pub(super) fn compact_at_fraction(&self) -> Option<f32> {
        let window = self.usage_stats.as_ref()?.context_window?;
        let reserve = self.compaction_reserve?;
        (window > reserve).then(|| (window - reserve) as f32 / window as f32)
    }

    pub(super) fn context_is_short(&self, used: f32) -> bool {
        used >= 0.9
            || self
                .compact_at_fraction()
                .is_some_and(|at| used >= at - 0.05)
    }

    fn render_usage_popover(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let stats = self.usage_stats.clone().unwrap_or_default();
        let extra = self.usage_extra.clone().unwrap_or_default();
        let now = usage::now_ms();

        let title = |text: String| {
            Label::new(text)
                .size(LabelSize::Small)
                .color(Color::Placeholder)
                .into_any_element()
        };
        let row = |label: String, value: String| {
            h_flex()
                .justify_between()
                .gap(px(16.))
                .child(Label::new(label).size(LabelSize::Small).color(Color::Muted))
                .child(Label::new(value).size(LabelSize::Small).color(Color::Muted))
                .into_any_element()
        };
        let section = |children: Vec<AnyElement>| v_flex().gap(px(4.)).children(children);
        let divider = || div().h(px(1.)).bg(colors.border_variant);

        let mut sections: Vec<AnyElement> = Vec::new();

        // Context window.
        let headline = match (stats.context_tokens, stats.context_window) {
            (Some(tokens), Some(window)) => t!(
                "chat-context-used-of",
                percent = format!("{:.0}", stats.context_fraction().unwrap_or(0.) * 100.),
                tokens = format_tokens(tokens),
                window = format_tokens(window)
            ),
            (None, Some(window)) => t!("chat-context-known-later", window = format_tokens(window)),
            _ => t!("chat-unknown-for-this-model"),
        };
        let compaction = match self.compact_at_fraction() {
            Some(at) => t!(
                "chat-compacts-automatically-at",
                percent = format!("{:.0}", at * 100.)
            ),
            None if self.compaction_reserve.is_none() && stats.context_window.is_some() => {
                t!("chat-automatic-compaction-is-off")
            }
            None => String::new(),
        };
        sections.push(
            section(vec![
                title(t!("chat-context-window")),
                Label::new(headline)
                    .weight(FontWeight::MEDIUM)
                    .into_any_element(),
            ])
            .when(!compaction.is_empty(), |this| {
                this.child(
                    Label::new(compaction)
                        .size(LabelSize::Small)
                        .color(Color::Placeholder),
                )
            })
            .into_any_element(),
        );

        // Prompt cache.
        let mut cache_rows = Vec::new();
        if let Some(fraction) = extra
            .last_turn
            .as_ref()
            .and_then(usage::Turn::cached_fraction)
        {
            cache_rows.push(row(
                t!("chat-last-turn"),
                t!(
                    "chat-cache-share",
                    percent = format!("{:.0}", fraction * 100.)
                ),
            ));
        }
        if let Some(left) = extra.cache_left(now) {
            cache_rows.push(row(
                t!("chat-expires-in"),
                if left.is_zero() {
                    t!("chat-cache-expired")
                } else {
                    usage::format_countdown(left)
                },
            ));
        }
        if !cache_rows.is_empty() {
            let mut children = vec![title(t!("chat-prompt-cache"))];
            children.extend(cache_rows);
            sections.push(section(children).into_any_element());
        }

        // Plan limits.
        let limits = self.plan_limits();
        if !limits.is_empty() {
            let mut children = vec![title(t!("chat-plan-limits"))];
            for limit in limits {
                let resets = limit
                    .resets_at
                    .map(|at| {
                        t!(
                            "chat-resets-in",
                            time = usage::format_until(std::time::Duration::from_millis(
                                at.saturating_sub(now)
                            ))
                        )
                    })
                    .unwrap_or_default();
                children.push(row(
                    t!(
                        "chat-limit-used",
                        percent = format!("{:.0}", limit.used_percent),
                        limit = limit.name()
                    ),
                    resets,
                ));
            }
            sections.push(section(children).into_any_element());
        }

        // What extensions add.
        for added in self.usage_sections.values() {
            let mut children = vec![title(added.title.clone())];
            children.extend(added.rows.iter().map(|(label, value)| {
                h_flex()
                    .items_start()
                    .justify_between()
                    .gap(px(16.))
                    .child(
                        div().flex_none().max_w(relative(0.6)).child(
                            Label::new(label.clone())
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                    )
                    .child(
                        div().min_w(px(0.)).text_right().child(
                            Label::new(value.clone())
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                    )
                    .into_any_element()
            }));
            sections.push(section(children).into_any_element());
        }

        // The last answer written while the session is open.
        if let Some(speed) = self.last_speed {
            sections.push(
                section(vec![
                    title(t!("chat-last-answer")),
                    row(t!("chat-speed"), speed.label()),
                    row(t!("chat-written"), speed.detail()),
                ])
                .into_any_element(),
            );
        }

        // This session.
        sections.push(
            section(vec![
                title(t!("chat-this-session")),
                row(
                    t!("chat-input-output"),
                    format!(
                        "{} / {}",
                        format_tokens(stats.input),
                        format_tokens(stats.output)
                    ),
                ),
                row(
                    t!("chat-cache-read-write"),
                    format!(
                        "{} / {}",
                        format_tokens(stats.cache_read),
                        format_tokens(stats.cache_write)
                    ),
                ),
                row(
                    t!("chat-cost"),
                    if self.is_local_model() {
                        t!("status-usage-unlimited-local")
                    } else if extra.subscription {
                        t!("chat-subscription")
                    } else {
                        format!("${:.2}", stats.cost)
                    },
                ),
            ])
            .into_any_element(),
        );

        let mut body = v_flex().gap(px(12.));
        for (index, section) in sections.into_iter().enumerate() {
            if index > 0 {
                body = body.child(divider());
            }
            body = body.child(section);
        }

        v_flex()
            .id("usage-popover")
            .w(ui_px(300., cx))
            // Extensions can add more than a small window has room for.
            .max_h(window.viewport_size().height - px(24.))
            .overflow_y_scroll()
            .p(px(14.))
            .rounded(px(10.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .shadow_lg()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_usage(cx)))
            .child(body)
            .into_any_element()
    }
}

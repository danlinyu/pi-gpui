//! Find in the session (⌘F): a bar over the transcript that marks the text
//! in every message and steps through the matches.
//!
//! The rows are virtualized, so only laid-out rows know where their matches
//! are. Each [`SelectableText`] reports its matches to the shared
//! [`TextSelection`] while it is laid out. Stepping uses those when the next
//! match is already laid out; otherwise it scrolls to the next row whose text
//! contains the query and picks the match once that row has been drawn.

use crate::selectable::{FoundMatch, find_matches};

use super::*;

pub(super) const FIND_CONTEXT: &str = "FindInSession";
/// Frames to wait for a row scrolled to before giving up on it.
const MAX_WAIT_FRAMES: u8 = 6;

pub(super) struct FindBar {
    input: Entity<TextInput>,
    /// Rows whose text has the query, for the "no matches" note.
    any_match: bool,
    /// A step waiting for its row to be drawn.
    pending: Option<Pending>,
    /// Rows the list laid out in the last frame (`render_row`).
    pub(super) drawn: Vec<usize>,
    _input_subscription: Subscription,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Next,
    Previous,
}

struct Pending {
    step: Step,
    row: usize,
    /// Rows tried on the way, so a query whose matches are all hidden
    /// (in folded output) stops after one round.
    tried: usize,
    /// Frames drawn since the scroll. The row's matches are known from the
    /// second render on, when the frame with the row has been laid out.
    frames: u8,
}

impl ChatView {
    pub(super) fn open_find(
        &mut self,
        _: &FindInSession,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.find.is_none() {
            let input = cx.new(|cx| TextInput::single_line(t!("find-placeholder"), cx));
            let subscription = cx.observe(&input, |this, _, cx| this.find_query_changed(cx));
            self.find = Some(FindBar {
                input,
                any_match: false,
                pending: None,
                drawn: Vec::new(),
                _input_subscription: subscription,
            });
        }
        if let Some(bar) = &self.find {
            let input = bar.input.clone();
            // As in Zed: the selected text, when it is on one line.
            let seed = self.selection.read(cx).find_seed();
            input.update(cx, |input, cx| {
                if let Some(seed) = seed {
                    input.set_text(seed, cx);
                }
                input.select_all_text(cx);
            });
            window.focus(&input.read(cx).focus_handle(cx));
        }
        cx.notify();
    }

    pub(super) fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.take().is_some() {
            self.selection
                .update(cx, |selection, cx| selection.set_find(None, cx));
            window.focus(&self.composer.read(cx).focus_handle(cx));
            cx.notify();
        }
    }

    fn find_query_changed(&mut self, cx: &mut Context<Self>) {
        let Some(bar) = &mut self.find else {
            return;
        };
        let query = bar.input.read(cx).text().to_string();
        let needle: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
        if self.selection.read(cx).find_needle().unwrap_or_default() == needle.as_slice() {
            return;
        }
        bar.pending = None;
        self.selection
            .update(cx, |selection, cx| selection.set_find(Some(&query), cx));
        // The newest match first: a chat is read from the bottom.
        self.find_step(Step::Previous, cx);
        cx.notify();
    }

    /// Rows whose text contains the query, oldest first.
    fn rows_with_matches(&self, cx: &App) -> Vec<usize> {
        let Some(needle) = self.selection.read(cx).find_needle() else {
            return Vec::new();
        };
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                row_texts(row)
                    .iter()
                    .any(|text| !find_matches(text, needle).is_empty())
            })
            .map(|(index, _)| index)
            .collect()
    }

    pub(super) fn find_step(&mut self, step: Step, cx: &mut Context<Self>) {
        let rows = self.rows_with_matches(cx);
        let Some(bar) = &mut self.find else {
            return;
        };
        bar.pending = None;
        bar.any_match = !rows.is_empty();
        if rows.is_empty() {
            self.selection
                .update(cx, |selection, cx| selection.set_current_match(None, cx));
            return;
        }
        let found = sorted_matches(self.selection.read(cx).found());
        let current = self.selection.read(cx).current_match().cloned();
        let Some((key, start)) = current else {
            let row = match step {
                Step::Next => rows[0],
                Step::Previous => rows[rows.len() - 1],
            };
            return self.find_go_to_row(step, row, 0, cx);
        };
        let current_row = row_of(&key).unwrap_or(0);
        if let Some(position) = found
            .iter()
            .position(|found| found.key == key && found.start == start)
        {
            let neighbor = match step {
                Step::Next => found.get(position + 1),
                Step::Previous => position.checked_sub(1).and_then(|index| found.get(index)),
            };
            if let Some(neighbor) = neighbor {
                return self.find_select(neighbor.clone(), cx);
            }
        }
        // The last match laid out, or scrolled away from: the next row.
        let row = next_row(&rows, current_row, step);
        self.find_go_to_row(step, row, 0, cx);
    }

    /// Scrolls to `row` and picks its first (or last) match once drawn.
    fn find_go_to_row(&mut self, step: Step, row: usize, tried: usize, cx: &mut Context<Self>) {
        let Some(bar) = &mut self.find else {
            return;
        };
        bar.pending = Some(Pending {
            step,
            row,
            tried,
            frames: 0,
        });
        self.list_state.scroll_to_reveal_item(row);
        cx.notify();
    }

    fn find_select(&mut self, found: FoundMatch, cx: &mut Context<Self>) {
        self.selection.update(cx, |selection, cx| {
            selection.set_current_match(Some((found.key.clone(), found.start)), cx)
        });
        // Into view, a third from the top, when it is not already well inside.
        let viewport = self.list_state.viewport_bounds();
        let margin = px(40.);
        let top = found.bounds.top();
        if top < viewport.top() + margin || found.bounds.bottom() > viewport.bottom() - margin {
            self.list_state
                .scroll_by(top - (viewport.top() + viewport.size.height / 3.));
        }
        cx.notify();
    }

    /// At the start of a render: finishes a step whose row was drawn in the
    /// last frame, then lets the blocks report their matches again.
    pub(super) fn find_before_render(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(bar) = &mut self.find else {
            return;
        };
        if let Some(pending) = &mut bar.pending {
            pending.frames += 1;
            if pending.frames < 2 {
                window.request_animation_frame();
            } else {
                let (step, row, tried, frames) =
                    (pending.step, pending.row, pending.tried, pending.frames);
                let found = sorted_matches(self.selection.read(cx).found());
                let in_row: Vec<&FoundMatch> = found
                    .iter()
                    .filter(|found| row_of(&found.key) == Some(row))
                    .collect();
                let pick = match step {
                    Step::Next => in_row.first(),
                    Step::Previous => in_row.last(),
                };
                if let Some(pick) = pick {
                    let pick = (*pick).clone();
                    bar.pending = None;
                    self.find_select(pick, cx);
                } else if !bar.drawn.contains(&row) && frames < MAX_WAIT_FRAMES {
                    // Not laid out yet.
                    self.list_state.scroll_to_reveal_item(row);
                    window.request_animation_frame();
                } else {
                    // Drawn, but its matches are hidden (folded output): the next row.
                    bar.pending = None;
                    let rows = self.rows_with_matches(cx);
                    if tried + 1 < rows.len() {
                        let next = next_row(&rows, row, step);
                        self.find_go_to_row(step, next, tried + 1, cx);
                        window.request_animation_frame();
                    } else if let Some(bar) = &mut self.find {
                        // Every match is in folded output or a title.
                        bar.any_match = false;
                    }
                }
            }
        }
        if let Some(bar) = &mut self.find {
            bar.drawn.clear();
        }
        self.selection
            .update(cx, |selection, _| selection.start_frame());
    }

    pub(super) fn render_find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let bar = self.find.as_ref()?;
        let colors = cx.theme().colors.clone();
        let empty = bar.input.read(cx).text().is_empty();
        let none = !empty && !bar.any_match;
        Some(
            h_flex()
                .key_context(FIND_CONTEXT)
                .on_action(
                    cx.listener(|this, _: &CloseFind, window, cx| this.close_find(window, cx)),
                )
                .on_action(cx.listener(|this, _: &Submit, _, cx| this.find_step(Step::Next, cx)))
                .on_action(cx.listener(|this, _: &FindNext, _, cx| this.find_step(Step::Next, cx)))
                .on_action(cx.listener(|this, _: &text_input::Newline, _, cx| {
                    this.find_step(Step::Previous, cx)
                }))
                .on_action(
                    cx.listener(|this, _: &FindPrevious, _, cx| this.find_step(Step::Previous, cx)),
                )
                .absolute()
                .top(px(8.))
                .right(px(16.))
                .w(px(340.))
                .gap(px(2.))
                .pl(px(10.))
                .pr(px(4.))
                .py(px(3.))
                .rounded(px(6.))
                .border_1()
                .border_color(colors.border)
                .bg(colors.elevated_surface_background)
                .shadow_md()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Icon::new(IconName::Search)
                        .size(IconSize::Small)
                        .color(Color::Muted),
                )
                .child(div().flex_1().min_w(px(0.)).child(bar.input.clone()))
                .when(none, |this| {
                    this.child(
                        Label::new(t!("find-no-matches"))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    )
                })
                .child(
                    IconButton::new("find-previous", IconName::ArrowUp)
                        .icon_size(IconSize::Small)
                        .disabled(!bar.any_match)
                        .tooltip(Tooltip::with_keys(t!("find-previous"), "⇧⏎"))
                        .on_click(cx.listener(|this, _, _, cx| this.find_step(Step::Previous, cx))),
                )
                .child(
                    IconButton::new("find-next", IconName::ArrowDown)
                        .icon_size(IconSize::Small)
                        .disabled(!bar.any_match)
                        .tooltip(Tooltip::with_keys(t!("find-next"), "⏎"))
                        .on_click(cx.listener(|this, _, _, cx| this.find_step(Step::Next, cx))),
                )
                .child(
                    IconButton::new("find-close", IconName::Close)
                        .icon_size(IconSize::Small)
                        .tooltip(Tooltip::with_keys(t!("find-close"), "esc"))
                        .on_click(cx.listener(|this, _, window, cx| this.close_find(window, cx))),
                )
                .into_any_element(),
        )
    }
}

/// The texts of a row that can be shown, searched for the query.
fn row_texts(row: &Row) -> Vec<&str> {
    match row {
        Row::User { text, .. } => vec![text.as_ref()],
        Row::Assistant {
            text,
            thinking,
            error,
            ..
        } => {
            let mut texts = vec![text.as_str()];
            texts.extend(thinking.iter().map(String::as_str));
            texts.extend(error.as_deref());
            texts
        }
        Row::Tool {
            name,
            detail,
            call,
            output,
            ..
        } => vec![
            name.as_str(),
            detail.as_str(),
            call.preview.as_ref(),
            output.as_str(),
        ],
        Row::Notice { text, .. } => vec![text.as_str()],
        Row::Summary { summary, .. } => vec![summary.as_str()],
        Row::Dialog(_) => Vec::new(),
    }
}

/// The row a block belongs to: its key starts with the row index (`12:md:0`).
fn row_of(key: &str) -> Option<usize> {
    key.split(':').next()?.parse().ok()
}

/// Matches in reading order: by row, then top to bottom, left to right.
/// Blocks outside the transcript (keys without a row) are left out.
fn sorted_matches(found: &[FoundMatch]) -> Vec<FoundMatch> {
    let mut sorted: Vec<FoundMatch> = found
        .iter()
        .filter(|found| row_of(&found.key).is_some())
        .cloned()
        .collect();
    sorted.sort_by(|a, b| {
        (row_of(&a.key), a.bounds.top(), a.bounds.left())
            .partial_cmp(&(row_of(&b.key), b.bounds.top(), b.bounds.left()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    sorted.dedup_by(|a, b| a.key == b.key && a.start == b.start);
    sorted
}

/// The next row with a match after (or before) `from`, wrapping around.
fn next_row(rows: &[usize], from: usize, step: Step) -> usize {
    match step {
        Step::Next => rows
            .iter()
            .copied()
            .find(|&row| row > from)
            .unwrap_or(rows[0]),
        Step::Previous => rows
            .iter()
            .rev()
            .copied()
            .find(|&row| row < from)
            .unwrap_or(rows[rows.len() - 1]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_wrap_around_the_rows_with_matches() {
        let rows = [2, 5, 9];
        assert_eq!(next_row(&rows, 2, Step::Next), 5);
        assert_eq!(next_row(&rows, 9, Step::Next), 2);
        assert_eq!(next_row(&rows, 2, Step::Previous), 9);
        assert_eq!(next_row(&rows, 6, Step::Previous), 5);
        assert_eq!(row_of("12:md:0.1"), Some(12));
        assert_eq!(row_of("log:3"), None);
    }
}

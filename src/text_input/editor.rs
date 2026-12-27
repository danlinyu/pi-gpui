//! The text field as a small code editor: it fills its place, has line
//! numbers, syntax colors and the buffer font, and wraps only when asked to.

use std::ops::Range;

use gpui::{Hsla, KeyBinding, UnderlineStyle, actions};

use super::*;

actions!(
    text_editor,
    [Indent, Outdent, IndentedNewline, PageUp, PageDown]
);

/// Beside `KEY_CONTEXT`, so the keys of every text field work here too.
const CONTEXT: &str = "FileEditor";
/// Columns a tab takes, as in the read-only view.
const TAB_WIDTH: usize = 4;
const TAB: &str = "    ";

pub(super) const PADDING: f32 = 14.;
pub(super) const GUTTER_GAP: f32 = 10.;

/// After the keys of the other text fields: Enter sends or confirms there.
pub fn bind_keys(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("enter", IndentedNewline, context),
        KeyBinding::new("shift-enter", IndentedNewline, context),
        KeyBinding::new("tab", Indent, context),
        KeyBinding::new("shift-tab", Outdent, context),
        KeyBinding::new("pageup", PageUp, context),
        KeyBinding::new("pagedown", PageDown, context),
    ]);
}

pub(super) struct Editor {
    spans: Vec<(Range<usize>, Hsla)>,
    pub(super) wrap: bool,
}

impl TextInput {
    pub fn editor(text: SharedString, wrap: bool, cx: &mut Context<Self>) -> Self {
        Self {
            more_context: CONTEXT.into(),
            editor: Some(Editor {
                spans: Vec::new(),
                wrap,
            }),
            content: text,
            ..Self::new("", cx)
        }
    }

    pub fn set_wrap(&mut self, wrap: bool, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.wrap = wrap;
            self.scroll_to_cursor = true;
            cx.notify();
        }
    }

    /// Syntax colors, sorted and without overlaps. They may be a moment
    /// behind the text.
    pub fn set_spans(&mut self, spans: Vec<(Range<usize>, Hsla)>, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.spans = spans;
            cx.notify();
        }
    }

    /// After a change of the text: the colors stay on their words until new
    /// ones are ready. Lines that are colored as before also keep their
    /// layout; without this every letter typed would lay out the whole file.
    pub(super) fn move_spans(&mut self, old: &str) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let moved = follow_change(old, &self.content);
        for (range, _) in &mut editor.spans {
            *range = moved(range.start)..moved(range.end);
        }
        editor.spans.retain(|(range, _)| range.start < range.end);
    }

    /// The file changed on disk: its new text, with the cursor and the scroll
    /// position where they were. Can be undone.
    pub fn reload(&mut self, text: SharedString, cx: &mut Context<Self>) {
        let (line, column) = self.line_and_column(self.cursor_offset());
        self.record_undo(EditKind::Other);
        let old = std::mem::replace(&mut self.content, text);
        self.move_spans(&old);
        self.marked_range = None;
        self.goal_x = None;
        let start = line_start(&self.content, line);
        let length = self.content[start..].find('\n');
        let end = length.map_or(self.content.len(), |length| start + length);
        let offset = (start + column).min(end);
        self.select_range(offset..offset, false);
        self.scroll_to_cursor = false;
        cx.notify();
    }

    /// Puts the cursor at the start of a line, counted from 1.
    pub fn go_to_line(&mut self, line: u32, cx: &mut Context<Self>) {
        let offset = line_start(&self.content, (line.max(1) - 1) as usize);
        self.move_to(offset, cx);
    }

    pub fn scroll_handle(&self) -> ScrollHandle {
        self.scroll_handle.clone()
    }

    fn line_and_column(&self, offset: usize) -> (usize, usize) {
        let before = &self.content[..offset];
        let start = before.rfind('\n').map_or(0, |newline| newline + 1);
        (before.matches('\n').count(), offset - start)
    }

    pub(super) fn indented_newline(
        &mut self,
        _: &IndentedNewline,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_ime_composing_or_just_committed() {
            return;
        }
        let start = self.selected_range.start;
        let line = self.content[..start].rfind('\n').map_or(0, |at| at + 1);
        let before = &self.content[line..start];
        let indent = &before[..before.len() - before.trim_start_matches([' ', '\t']).len()];
        let text = format!("\n{indent}");
        self.edit(self.selected_range.clone(), &text, cx);
    }

    pub(super) fn indent(&mut self, _: &Indent, _: &mut Window, cx: &mut Context<Self>) {
        let selection = self.selected_range.clone();
        let unit = indent_unit(&self.content);
        if !self.content[selection.clone()].contains('\n') {
            // With spaces up to the next stop, like Zed.
            let (_, column) = self.line_and_column(selection.start);
            let text = match unit.as_str() {
                "\t" => unit,
                spaces => " ".repeat(spaces.len() - column % spaces.len()),
            };
            self.edit(selection, &text, cx);
            return;
        }
        self.change_lines(cx, |line| match line.is_empty() {
            true => String::new(),
            false => format!("{unit}{line}"),
        });
    }

    pub(super) fn outdent(&mut self, _: &Outdent, _: &mut Window, cx: &mut Context<Self>) {
        let width = match indent_unit(&self.content).as_str() {
            "\t" => TAB_WIDTH,
            spaces => spaces.len(),
        };
        self.change_lines(cx, |line| {
            if let Some(rest) = line.strip_prefix('\t') {
                return rest.to_string();
            }
            let spaces = line.len() - line.trim_start_matches(' ').len();
            line[spaces.min(width)..].to_string()
        });
    }

    /// Changes the start of every selected line. The selection stays on the
    /// same text.
    fn change_lines(&mut self, cx: &mut Context<Self>, change: impl Fn(&str) -> String) {
        let selection = self.selected_range.clone();
        let reversed = self.selection_reversed;
        let start = self.content[..selection.start]
            .rfind('\n')
            .map_or(0, |at| at + 1);
        // A selection that ends at the start of a line does not touch it.
        let last = match selection.end > selection.start
            && self.content[..selection.end].ends_with('\n')
        {
            true => selection.end - 1,
            false => selection.end,
        };
        let end = self.content[last..]
            .find('\n')
            .map_or(self.content.len(), |at| last + at);
        let old = self.content[start..end].to_string();
        let lines: Vec<String> = old.split('\n').map(change).collect();
        let new = lines.join("\n");
        if new == old {
            return;
        }
        let first = lines[0].len() as isize - old.split('\n').next().unwrap_or("").len() as isize;
        let total = new.len() as isize - old.len() as isize;
        let moved = |offset: usize, by: isize| offset.saturating_add_signed(by).max(start);
        let selected = moved(selection.start, first)..moved(selection.end, total);
        self.edit(start..end, &new, cx);
        self.select_range(selected.start..selected.end.max(selected.start), reversed);
        cx.notify();
    }

    fn edit(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Self>) {
        self.record_undo(EditKind::Other);
        self.replace(range, text);
        self.goal_x = None;
        cx.notify();
    }

    pub(super) fn page_up(&mut self, _: &PageUp, _: &mut Window, cx: &mut Context<Self>) {
        self.move_page(-1., 0, cx);
    }

    pub(super) fn page_down(&mut self, _: &PageDown, _: &mut Window, cx: &mut Context<Self>) {
        self.move_page(1., self.content.len(), cx);
    }

    fn move_page(&mut self, direction: f32, last: usize, cx: &mut Context<Self>) {
        let Some(line_height) = self.last_layout.as_ref().map(|layout| layout.line_height) else {
            return;
        };
        let page = (self.scroll_handle.bounds().size.height / line_height - 1.).floor();
        let target = self.vertical_target(direction * page.max(1.));
        let goal_x = self.goal_x;
        self.move_to(target.unwrap_or(last), cx);
        self.goal_x = goal_x;
    }

    /// The text as it is drawn, with spaces for tabs, and its colors.
    pub(super) fn editor_text(
        &self,
        editor: &Editor,
        run: TextRun,
    ) -> (SharedString, Vec<TextRun>) {
        let tabs = Tabs::of(&self.content);
        let text = match tabs.0.is_empty() {
            true => self.content.clone(),
            false => self.content.replace('\t', TAB).into(),
        };
        let mut runs = Vec::new();
        let mut position = 0;
        let mut push = |end: usize, color: Option<Hsla>, underline: bool| {
            // The colors may be older than the text.
            let mut end = end.min(text.len());
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            if end > position {
                let color = color.unwrap_or(run.color);
                runs.push(TextRun {
                    len: end - position,
                    color,
                    underline: underline.then_some(UnderlineStyle {
                        color: Some(color),
                        thickness: px(1.),
                        wavy: false,
                    }),
                    ..run.clone()
                });
                position = end;
            }
        };
        if let Some(marked) = &self.marked_range {
            push(tabs.shown(marked.start), None, false);
            push(tabs.shown(marked.end), None, true);
        } else {
            for (range, color) in &editor.spans {
                push(tabs.shown(range.start), None, false);
                push(tabs.shown(range.end), Some(*color), false);
            }
        }
        push(text.len(), None, false);
        (text, runs)
    }
}

/// Where the tabs of a text are. They are drawn as spaces, so offsets in the
/// text and in what is drawn differ.
#[derive(Clone, Debug, Default)]
pub(super) struct Tabs(Vec<usize>);

impl Tabs {
    pub(super) fn of(text: &str) -> Self {
        Self(text.match_indices('\t').map(|(at, _)| at).collect())
    }

    /// Text offset → offset in what is drawn.
    pub(super) fn shown(&self, offset: usize) -> usize {
        offset + self.0.partition_point(|tab| *tab < offset) * (TAB_WIDTH - 1)
    }

    /// Offset in what is drawn → text offset; the nearer side of a tab.
    pub(super) fn real(&self, shown: usize) -> usize {
        let starts = self.0.iter().enumerate();
        let before = starts
            .map(|(index, tab)| tab + index * (TAB_WIDTH - 1))
            .take_while(|start| *start < shown)
            .count();
        let Some(last) = before.checked_sub(1) else {
            return shown;
        };
        let inside = shown - (self.0[last] + last * (TAB_WIDTH - 1));
        if inside < TAB_WIDTH {
            self.0[last] + usize::from(inside >= TAB_WIDTH / 2)
        } else {
            shown - before * (TAB_WIDTH - 1)
        }
    }
}

/// Where an offset of the old text is in the new one, when one place changed.
fn follow_change(old: &str, new: &str) -> impl Fn(usize) -> usize + use<> {
    let same = |(a, b): &(u8, u8)| a == b;
    let start = old.bytes().zip(new.bytes()).take_while(same).count();
    let rest = old.len().min(new.len()) - start;
    let ends = old.bytes().rev().zip(new.bytes().rev());
    let tail = ends.take(rest).take_while(same).count();
    let (old_end, new_end) = (old.len() - tail, new.len() - tail);
    move |at| match at {
        _ if at >= old_end => at - old_end + new_end,
        _ if at <= start => at,
        _ => new_end,
    }
}

/// Where a line starts, counted from 0; the last one when there are fewer.
fn line_start(text: &str, line: usize) -> usize {
    let mut starts = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1));
    starts
        .nth(line)
        .unwrap_or_else(|| text.rfind('\n').map_or(0, |at| at + 1))
}

/// What the file indents with: a tab, or the spaces of its first indented
/// line. Four spaces when nothing is indented.
fn indent_unit(text: &str) -> String {
    for line in text.lines() {
        if line.starts_with('\t') {
            return "\t".to_string();
        }
        let spaces = line.len() - line.trim_start_matches(' ').len();
        // One space is usually the middle of a comment.
        if spaces > 1 && spaces < line.len() {
            return " ".repeat(match spaces {
                2 | 3 | 4 | 8 => spaces,
                _ if spaces % 4 == 0 => 4,
                _ => 2,
            });
        }
    }
    TAB.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_map_both_ways() {
        let text = "\ta\t\tb";
        let tabs = Tabs::of(text);
        let shown = text.replace('\t', TAB);
        for offset in 0..=text.len() {
            let there = tabs.shown(offset);
            assert_eq!(shown[there..], text[offset..].replace('\t', TAB));
            assert_eq!(tabs.real(there), offset);
        }
        // A click on a tab goes to its nearer side.
        assert_eq!((tabs.real(1), tabs.real(3)), (0, 1));
        assert_eq!(Tabs::of("plain").real(3), 3);
    }

    #[test]
    fn colors_stay_on_their_words() {
        let moved = |old: &str, new: &str, word: Range<usize>| {
            let follow = follow_change(old, new);
            new[follow(word.start)..follow(word.end)].to_string()
        };
        assert_eq!(moved("let a = 1;", "let abc = 1;", 0..3), "let");
        assert_eq!(moved("let a = 1;", "let abc = 1;", 8..9), "1");
        assert_eq!(moved("let a = 1;", "let abc = 1;", 4..5), "abc");
        assert_eq!(moved("let abc = 1;", "let  = 1;", 4..7), "");
        assert_eq!(moved("let abc = 1;", "let = 1;", 10..11), "1");
        assert_eq!(moved("aa bb", "aaa bb", 3..5), "bb");
        assert_eq!(moved("same", "same", 1..3), "am");
    }

    #[test]
    fn the_indentation_is_that_of_the_file() {
        assert_eq!(indent_unit("fn a() {\n    b\n}"), "    ");
        assert_eq!(indent_unit("a:\n  b: 1\n    c: 2"), "  ");
        assert_eq!(indent_unit("all:\n\tgcc"), "\t");
        assert_eq!(indent_unit("/*\n * text\n */\n  x"), "  ");
        assert_eq!(indent_unit("plain"), "    ");
    }

    #[test]
    fn lines_start_where_they_start() {
        assert_eq!(line_start("a\nbc\n", 0), 0);
        assert_eq!(line_start("a\nbc\n", 1), 2);
        assert_eq!(line_start("a\nbc\n", 2), 5);
        assert_eq!(line_start("a\nbc", 9), 2);
    }
}

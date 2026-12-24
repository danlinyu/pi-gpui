//! Markdown for assistant answers, styled after Zed's agent panel
//! (`MarkdownStyle::themed(MarkdownFont::Agent)` and the default renderer in
//! Zed's `markdown` crate). The source is parsed once per change into a small
//! tree; every text block renders as one selectable text element.

mod clipboard;

use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, FontWeight, GlobalElementId, Hsla,
    LayoutId, MouseButton, Pixels, ScrollHandle, SharedString, TextRun, Window, anchored, deferred,
    div, px,
};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::selectable::{SelectableText, SelectionGroup, SpanStyle, TextSelection};
use crate::settings::Settings;
use crate::ui::prelude::*;

/// Text plus styled byte ranges (sorted, not overlapping).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inline {
    pub text: String,
    pub spans: Vec<(Range<usize>, SpanStyle)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// `tight`: text of a tight list item, which has no paragraph around it.
    Paragraph {
        inline: Inline,
        tight: bool,
    },
    Heading {
        level: u8,
        inline: Inline,
    },
    Code {
        language: Option<String>,
        text: String,
    },
    Rule,
    Quote(Vec<Node>),
    /// `start` is the first number of an ordered list.
    List {
        start: Option<u64>,
        items: Vec<Item>,
    },
    /// Rows of cells; the first row is the header when `header` is set.
    Table {
        rows: Vec<Vec<Inline>>,
        header: bool,
    },
    /// A paragraph that holds only an image: `inline` is its alt text as a
    /// link to `source`. `local` is set by [`resolve_images`] for a picture
    /// that can be shown; otherwise the paragraph renders as text.
    Image {
        inline: Inline,
        source: String,
        local: Option<PathBuf>,
    },
}

struct ImageCandidate {
    path: String,
    alt: String,
    closed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    /// `Some` for task list items: whether the box is checked.
    pub task: Option<bool>,
    pub children: Vec<Node>,
}

const PARSER_OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

/// A parsed message and the plain text of its blocks, one line break after
/// each, which a selection across the blocks indexes into.
#[derive(Clone)]
pub struct Document {
    nodes: Rc<[Node]>,
    pub text: SharedString,
}

impl Document {
    pub fn new(source: &str) -> Self {
        let (nodes, text) = build(source);
        Self {
            nodes: nodes.into(),
            text: text.into(),
        }
    }
}

pub fn parse(source: &str) -> Vec<Node> {
    build(source).0
}

fn build(source: &str) -> (Vec<Node>, String) {
    let mut builder = Builder {
        stack: vec![Frame::Root(Vec::new())],
        ..Builder::default()
    };
    for event in Parser::new_ext(source, PARSER_OPTIONS) {
        builder.event(event);
    }
    builder.finish()
}

/// Sets `local` on every standalone image that `resolve` finds a picture for.
pub fn resolve_images(nodes: &mut [Node], resolve: &mut impl FnMut(&str) -> Option<PathBuf>) {
    for node in nodes {
        match node {
            Node::Image { source, local, .. } => *local = resolve(source),
            Node::Quote(children) => resolve_images(children, resolve),
            Node::List { items, .. } => {
                for item in items {
                    resolve_images(&mut item.children, resolve);
                }
            }
            _ => {}
        }
    }
}

enum Frame {
    Root(Vec<Node>),
    Quote(Vec<Node>),
    List(Option<u64>, Vec<Item>),
    Item(Item),
}

enum Open {
    Paragraph { tight: bool },
    Heading(u8),
    Code(Option<String>),
}

#[derive(Default)]
struct Builder {
    stack: Vec<Frame>,
    inline: Inline,
    open: Option<Open>,
    bold: usize,
    italic: usize,
    strike: usize,
    links: Vec<(usize, SharedString)>,
    text: String,
    table: Option<(Vec<Vec<Inline>>, bool)>,
    image: Option<ImageCandidate>,
}

impl Builder {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => self.push_text(&text, false),
            Event::Code(text) | Event::InlineMath(text) | Event::DisplayMath(text) => {
                self.push_text(&text, true)
            }
            Event::Html(text) | Event::InlineHtml(text) => self.push_text(&text, false),
            Event::FootnoteReference(name) => self.push_text(&format!("[{name}]"), false),
            // Like Zed's agent panel: a single newline in an answer is a line break.
            Event::SoftBreak | Event::HardBreak => self.push_text("\n", false),
            Event::Rule => {
                self.flush();
                self.push_node(Node::Rule);
            }
            Event::TaskListMarker(checked) => {
                if let Some(Frame::Item(item)) = self.stack.last_mut() {
                    item.task = Some(checked);
                }
            }
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => {
                self.flush();
                self.image = None;
                self.open = Some(Open::Paragraph { tight: false });
            }
            Tag::Heading { level, .. } => {
                self.flush();
                self.open = Some(Open::Heading(heading_level(level)));
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                let language = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .map(str::to_string)
                        .filter(|language| !language.is_empty()),
                    CodeBlockKind::Indented => None,
                };
                self.open = Some(Open::Code(language));
            }
            Tag::HtmlBlock => {
                self.flush();
                self.open = Some(Open::Code(None));
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.stack.push(Frame::Quote(Vec::new()));
            }
            Tag::List(start) => {
                self.flush();
                self.stack.push(Frame::List(start, Vec::new()));
            }
            Tag::Item => {
                self.flush();
                self.stack.push(Frame::Item(Item::default()));
            }
            Tag::Table(_) => {
                self.flush();
                self.table = Some((Vec::new(), false));
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some((rows, _)) = &mut self.table {
                    rows.push(Vec::new());
                }
            }
            Tag::TableCell => self.inline = Inline::default(),
            Tag::Emphasis => self.italic += 1,
            Tag::Strong => self.bold += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Link { dest_url, .. } => self
                .links
                .push((self.inline.text.len(), dest_url.to_string().into())),
            Tag::Image { dest_url, .. } => {
                if matches!(self.open, Some(Open::Paragraph { .. }))
                    && self.inline.text.is_empty()
                    && self.inline.spans.is_empty()
                    && self.image.is_none()
                    && self.links.is_empty()
                    && self.bold == 0
                    && self.italic == 0
                    && self.strike == 0
                {
                    self.image = Some(ImageCandidate {
                        path: dest_url.to_string(),
                        alt: String::new(),
                        closed: false,
                    });
                }
                self.links
                    .push((self.inline.text.len(), dest_url.to_string().into()))
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::HtmlBlock => {
                self.flush()
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                if let Some(Frame::Quote(children)) = self.stack.pop() {
                    self.push_node(Node::Quote(children));
                }
            }
            TagEnd::List(_) => {
                self.flush();
                if let Some(Frame::List(start, items)) = self.stack.pop() {
                    self.push_node(Node::List { start, items });
                }
            }
            TagEnd::Item => {
                self.flush();
                if let Some(Frame::Item(item)) = self.stack.pop()
                    && let Some(Frame::List(_, items)) = self.stack.last_mut()
                {
                    items.push(item);
                }
            }
            TagEnd::TableHead => {
                if let Some((_, header)) = &mut self.table {
                    *header = true;
                }
            }
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.inline);
                if let Some((rows, _)) = &mut self.table
                    && let Some(row) = rows.last_mut()
                {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                if let Some((rows, header)) = self.table.take() {
                    self.push_node(Node::Table { rows, header });
                }
            }
            TagEnd::Emphasis => self.italic = self.italic.saturating_sub(1),
            TagEnd::Strong => self.bold = self.bold.saturating_sub(1),
            TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
            TagEnd::Link => {
                self.links.pop();
            }
            TagEnd::Image => {
                if let Some(image) = self.image.as_mut()
                    && !image.closed
                {
                    image.alt = self.inline.text.clone();
                    image.closed = true;
                }
                self.links.pop();
            }
            _ => {}
        }
    }

    fn push_text(&mut self, text: &str, code: bool) {
        if text.is_empty() {
            return;
        }
        if self.image.as_ref().is_some_and(|image| image.closed) {
            self.image = None;
        }
        if self.open.is_none() && self.table.is_none() {
            // Tight list items have text without a paragraph around it.
            self.open = Some(Open::Paragraph { tight: true });
        }
        let style = if matches!(self.open, Some(Open::Code(_))) {
            SpanStyle::default()
        } else {
            SpanStyle {
                bold: self.bold > 0,
                italic: self.italic > 0,
                code,
                strike: self.strike > 0,
                color: None,
                background: None,
                link: self.links.last().cloned(),
                mention: None,
            }
        };
        let start = self.inline.text.len();
        self.inline.text.push_str(text);
        let end = self.inline.text.len();
        if style == SpanStyle::default() {
            return;
        }
        match self.inline.spans.last_mut() {
            Some((range, last)) if range.end == start && *last == style => range.end = end,
            _ => self.inline.spans.push((start..end, style)),
        }
    }

    /// Ends the open text block, if any.
    fn flush(&mut self) {
        let Some(open) = self.open.take() else {
            return;
        };
        let inline = std::mem::take(&mut self.inline);
        let image = self.image.take();
        let node = match open {
            Open::Paragraph { tight } => match image {
                Some(image) if image.closed && inline.text == image.alt => Node::Image {
                    inline,
                    source: image.path,
                    local: None,
                },
                _ => Node::Paragraph { inline, tight },
            },
            Open::Heading(level) => Node::Heading { level, inline },
            Open::Code(language) => Node::Code {
                language,
                text: inline.text.trim_end_matches('\n').to_string(),
            },
        };
        self.push_node(node);
    }

    fn push_node(&mut self, node: Node) {
        // One separator per selectable element, in the order it will render.
        match &node {
            Node::Paragraph { inline, .. }
            | Node::Heading { inline, .. }
            | Node::Image { inline, .. } => {
                self.text.push_str(&inline.text);
                self.text.push('\n');
            }
            Node::Code { text, .. } => {
                self.text.push_str(text);
                self.text.push('\n');
            }
            Node::Table { rows, .. } => {
                let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
                for row in rows {
                    for column in 0..columns {
                        if let Some(cell) = row.get(column) {
                            self.text.push_str(&cell.text);
                        }
                        self.text.push('\n');
                    }
                }
            }
            Node::Rule | Node::Quote(_) | Node::List { .. } => {}
        }
        match self.stack.last_mut() {
            Some(Frame::Root(children) | Frame::Quote(children)) => children.push(node),
            Some(Frame::Item(item)) => item.children.push(node),
            // Lists hold items only; anything else is malformed and dropped.
            Some(Frame::List(..)) | None => {}
        }
    }

    /// Closes whatever is still open: a streaming answer often ends mid-block.
    fn finish(mut self) -> (Vec<Node>, String) {
        self.flush();
        if let Some((rows, header)) = self.table.take() {
            self.push_node(Node::Table { rows, header });
        }
        while self.stack.len() > 1 {
            match self.stack.pop() {
                Some(Frame::Quote(children)) => self.push_node(Node::Quote(children)),
                Some(Frame::List(start, items)) => self.push_node(Node::List { start, items }),
                Some(Frame::Item(item)) => {
                    if let Some(Frame::List(_, items)) = self.stack.last_mut() {
                        items.push(item);
                    }
                }
                _ => {}
            }
        }
        let nodes = match self.stack.pop() {
            Some(Frame::Root(children)) => children,
            _ => Vec::new(),
        };
        (nodes, self.text)
    }
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

// Spacing from Zed's agent markdown style. Text sizes come from the
// settings (`agent_font_size`, `buffer_font_*`), with Zed's proportions.
const PARAGRAPH_SPACING: f32 = 8.;

/// Renders parsed markdown. `key` must be unique and stable per message: it
/// identifies text blocks for selection and element ids.
pub fn render(
    key: &str,
    document: Document,
    selection: &Entity<TextSelection>,
    window: &mut Window,
    cx: &App,
) -> AnyElement {
    let Document { nodes, text } = document;
    let group = Rc::new(SelectionGroup::new(key, text));
    let renderer = Renderer::new(selection, Some(group.clone()), cx);
    let last = nodes.len().saturating_sub(1);
    let body = v_flex()
        .w_full()
        .text_size(px(renderer.sizes.body))
        .line_height(px(renderer.sizes.body_line))
        .children(nodes.iter().enumerate().map(|(index, node)| {
            // The message row has its own spacing: drop the outer margins.
            let edge = Edges {
                first: index == 0,
                last: index == last,
            };
            renderer.node(&format!("{key}:{index}"), node, edge, window)
        }));
    let selection = selection.clone();
    let state = selection.read(cx);
    let menu = state.markdown_menu().and_then(|position| {
        let range = state.markdown_range(&group)?;
        let colors = &cx.theme().colors;
        let dismiss = selection.clone();
        let copy = selection.clone();
        // Looks like the other context menus in the app.
        let item = h_flex()
            .id("copy-markdown")
            .h(ui_px(28., cx))
            .px(px(8.))
            .gap(px(8.))
            .rounded(px(5.))
            .cursor_pointer()
            .hover(|style| style.bg(colors.element_hover))
            .child(
                Icon::new(IconName::Copy)
                    .size(IconSize::XSmall)
                    .color(Color::Default),
            )
            .child(Label::new(t!("chat-copy-as-markdown")).size(LabelSize::Small))
            .on_click(move |_, _, cx| {
                if let Some(markdown) = clipboard::selected_markdown(&nodes, range.clone()) {
                    crate::platform::write_clipboard(cx, markdown);
                }
                copy.update(cx, |selection, cx| {
                    selection.dismiss_markdown_menu(cx);
                });
            });
        Some(
            deferred(
                anchored().position(position).child(
                    v_flex()
                        .id("markdown-selection-menu")
                        .p(px(4.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.elevated_surface_background)
                        .shadow_lg()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_mouse_down_out(move |_, _, cx| {
                            dismiss.update(cx, |selection, cx| {
                                selection.dismiss_markdown_menu(cx);
                            });
                        })
                        .child(item),
                ),
            )
            .with_priority(1),
        )
    });
    body.on_mouse_down(MouseButton::Right, move |event, _, cx| {
        if let Some(range) = selection.read(cx).markdown_range(&group)
            && let Some(offset) = group.offset_for_position(event.position)
            && (range.start..=range.end).contains(&offset)
        {
            selection.update(cx, |selection, cx| {
                selection.show_markdown_menu(event.position, cx)
            });
            cx.stop_propagation();
        }
    })
    .children(menu)
    .into_any_element()
}

/// Renders `nodes[index]` alone, as a row of a virtualized document, with the
/// same element ids and margins it has in [`render`].
pub fn render_node(
    key: &str,
    nodes: &[Node],
    index: usize,
    selection: &Entity<TextSelection>,
    window: &mut Window,
    cx: &App,
) -> AnyElement {
    let Some(node) = nodes.get(index) else {
        return div().into_any_element();
    };
    // A row of a virtualized document: selection stays within one block.
    let renderer = Renderer::new(selection, None, cx);
    let edge = Edges {
        first: index == 0,
        last: index + 1 == nodes.len(),
    };
    div()
        .w_full()
        .text_size(px(renderer.sizes.body))
        .line_height(px(renderer.sizes.body_line))
        .child(renderer.node(&format!("{key}:{index}"), node, edge, window))
        .into_any_element()
}

#[derive(Clone, Copy, Default)]
struct Edges {
    first: bool,
    last: bool,
}

/// Font sizes and line heights of rendered markdown, in pixels: the "Message
/// size" and "Code size" settings and nothing else. The interface scale
/// (`ui_font_scale`) has no part in them, so the text is given to
/// `SelectableText` as exact sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TextSizes {
    body: f32,
    body_line: f32,
    code: f32,
    code_line: f32,
}

impl TextSizes {
    fn new(settings: &Settings) -> Self {
        Self {
            body: settings.agent_font_size,
            body_line: settings.agent_line_height(),
            code: settings.buffer_font_size,
            code_line: settings.buffer_line_height(),
        }
    }

    /// Font size and line height of a heading of `level` 1 to 6: Zed's agent
    /// heading sizes, 1.15, 1.1, 1.05, 1, 0.95 and 0.875 of the body.
    fn heading(&self, level: u8) -> (f32, f32) {
        let factor = [1.15, 1.1, 1.05, 1., 0.95, 0.875][usize::from(level.max(1) - 1).min(5)];
        let size = self.body * factor;
        (size, self.body_line.max(size * 1.3))
    }
}

struct Renderer<'a> {
    selection: &'a Entity<TextSelection>,
    /// Lets a selection span the blocks of one message.
    group: Option<Rc<SelectionGroup>>,
    cx: &'a App,
    sizes: TextSizes,
    code_font: SharedString,
}

impl<'a> Renderer<'a> {
    fn new(
        selection: &'a Entity<TextSelection>,
        group: Option<Rc<SelectionGroup>>,
        cx: &'a App,
    ) -> Self {
        let settings = Settings::get(cx);
        Self {
            selection,
            group,
            cx,
            sizes: TextSizes::new(settings),
            code_font: settings.buffer_font_family.clone(),
        }
    }
}

impl Renderer<'_> {
    fn text(&self, key: String, inline: &Inline) -> SelectableText {
        SelectableText::new(key, inline.text.clone(), self.selection)
            .spans(inline.spans.clone())
            .text_size(px(self.sizes.body), px(self.sizes.body_line))
    }

    fn in_group(&self, text: SelectableText) -> SelectableText {
        match &self.group {
            Some(group) => text.in_group(group),
            None => text,
        }
    }

    fn children(&self, key: &str, nodes: &[Node], window: &mut Window) -> Vec<AnyElement> {
        nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                self.node(&format!("{key}.{index}"), node, Edges::default(), window)
            })
            .collect()
    }

    fn node(&self, key: &str, node: &Node, edges: Edges, window: &mut Window) -> AnyElement {
        let colors = &self.cx.theme().colors;
        let top = |margin: f32| if edges.first { px(0.) } else { px(margin) };
        let bottom = |margin: f32| if edges.last { px(0.) } else { px(margin) };
        match node {
            Node::Paragraph { inline, tight } => div()
                .when(!tight, |this| this.mb(bottom(PARAGRAPH_SPACING)))
                .child(self.in_group(self.text(key.to_string(), inline)))
                .into_any_element(),
            Node::Heading { level, inline } => {
                let (size, line_height) = self.sizes.heading(*level);
                div()
                    .mt(top(if *level == 1 { 16. } else { 24. }))
                    .mb(bottom(8.))
                    .child(
                        self.in_group(self.text(key.to_string(), inline))
                            .text_size(px(size), px(line_height)),
                    )
                    .into_any_element()
            }
            Node::Code { language, text } => self.code_block(key, text, language.as_deref(), edges),
            Node::Rule => div()
                .mt(top(PARAGRAPH_SPACING))
                .mb(bottom(PARAGRAPH_SPACING))
                .border_b_1()
                .border_color(colors.border)
                .into_any_element(),
            Node::Quote(children) => div()
                .pl(px(16.))
                .mb(bottom(PARAGRAPH_SPACING))
                .border_l_4()
                .border_color(colors.border)
                .children(self.children(key, children, window))
                .into_any_element(),
            Node::List { start, items } => div()
                .pl(px(10.))
                .children(items.iter().enumerate().map(|(index, item)| {
                    let item_key = format!("{key}.{index}");
                    let bullet = match (item.task, start) {
                        (Some(checked), _) => self.checkbox(checked),
                        (None, Some(start)) => div()
                            .child(format!("{}.", start + index as u64))
                            .into_any_element(),
                        (None, None) => div().child("•").into_any_element(),
                    };
                    h_flex()
                        .items_start()
                        .gap(px(4.))
                        .mb(px(4.))
                        .child(bullet)
                        .child(div().flex_1().min_w(px(0.)).children(self.children(
                            &item_key,
                            &item.children,
                            window,
                        )))
                }))
                .into_any_element(),
            Node::Table { rows, header } => self.table(key, rows, *header, edges, window),
            Node::Image { inline, local, .. } => match local {
                Some(local) => div()
                    .mt(top(PARAGRAPH_SPACING))
                    .mb(bottom(PARAGRAPH_SPACING))
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(
                        gpui::img(local.clone())
                            .max_w_full()
                            .max_h(px(480.))
                            .object_fit(gpui::ObjectFit::Contain)
                            .rounded(px(6.)),
                    )
                    .into_any_element(),
                // Not a picture shown here: the alt text links to it, as in
                // answers.
                None => div()
                    .mb(bottom(PARAGRAPH_SPACING))
                    .child(self.in_group(self.text(key.to_string(), inline)))
                    .into_any_element(),
            },
        }
    }

    /// Zed's default code block: editor background, thin border, horizontal
    /// scrolling, and a copy button that appears on hover.
    fn code_block(
        &self,
        key: &str,
        text: &str,
        language: Option<&str>,
        edges: Edges,
    ) -> AnyElement {
        let colors = &self.cx.theme().colors;
        let spans: Vec<(Range<usize>, SpanStyle)> = if crate::highlight::is_diff_language(language)
        {
            crate::highlight::highlight_diff(text, colors)
                .iter()
                .map(|(range, color, background)| {
                    (
                        range.clone(),
                        SpanStyle {
                            color: Some(*color),
                            background: *background,
                            ..SpanStyle::default()
                        },
                    )
                })
                .collect()
        } else {
            crate::highlight::highlight(text, language, &colors.syntax)
                .map(|highlights| {
                    highlights
                        .iter()
                        .map(|(range, color)| {
                            (
                                range.clone(),
                                SpanStyle {
                                    color: Some(*color),
                                    ..SpanStyle::default()
                                },
                            )
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let code = text.to_string();
        let group = SharedString::from(format!("{key}:code"));
        let mut scroller = div()
            .id(ElementId::Name(format!("{key}:scroll").into()))
            .flex()
            .overflow_x_scroll()
            .child(
                self.in_group(SelectableText::new(
                    key.to_string(),
                    text.to_string(),
                    self.selection,
                ))
                .spans(spans)
                .text_size(px(self.sizes.code), px(self.sizes.code_line))
                .font_family(self.code_font.clone())
                .no_wrap(),
            );
        // Vertical wheel scrolling must keep moving the transcript.
        scroller.style().restrict_scroll_to_axis = Some(true);

        div()
            .group(group.clone())
            .relative()
            .w_full()
            .mt(if edges.first { px(0.) } else { px(8.) })
            .mb(if edges.last { px(0.) } else { px(12.) })
            .p(px(8.))
            .rounded(px(8.))
            .border_1()
            .border_color(colors.border_variant)
            .bg(colors.code_block_background)
            .child(scroller)
            .child(
                h_flex()
                    .absolute()
                    .top(px(4.))
                    .right(px(4.))
                    .bg(colors.elevated_surface_background)
                    .rounded(px(4.))
                    .opacity(0.)
                    .group_hover(group, |style| style.opacity(1.))
                    .child(
                        IconButton::new(
                            ElementId::Name(format!("{key}:copy").into()),
                            IconName::Copy,
                        )
                        .icon_size(IconSize::XSmall)
                        .tooltip(Tooltip::text(t!("chat-copy-code")))
                        .on_click(move |_, _, cx| {
                            crate::platform::write_clipboard(cx, code.clone())
                        }),
                    ),
            )
            .into_any_element()
    }

    /// Zed's visualization-only checkbox: a 16 px box in a 20 px slot,
    /// centered on the first text line. Part of the message, so like its
    /// text it does not follow the interface scale: the check mark is drawn
    /// at a fixed size instead of as a scaled `Icon`.
    fn checkbox(&self, checked: bool) -> AnyElement {
        let colors = &self.cx.theme().colors;
        div()
            .h(px(self.sizes.body_line))
            .flex()
            .items_center()
            .child(
                div()
                    .size(px(16.))
                    .m(px(2.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.element_background)
                    .when(checked, |this| {
                        this.child(
                            gpui::svg()
                                .path(IconName::Check.path())
                                .flex_none()
                                .size(px(12.))
                                .text_color(Color::Accent.icon(self.cx)),
                        )
                    }),
            )
            .into_any_element()
    }

    /// Zed's markdown table (1 px borders, title bar colored header, striped
    /// rows) with a browser's column widths: columns are as wide as their
    /// content while the table fits, and wrap their text when it does not.
    /// Only a table whose columns cannot get any narrower scrolls sideways.
    fn table(
        &self,
        key: &str,
        rows: &[Vec<Inline>],
        header: bool,
        edges: Edges,
        window: &mut Window,
    ) -> AnyElement {
        let colors = &self.cx.theme().colors;
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let cell_text = |row_index: usize, column: usize, cell: &Inline| {
            self.text(format!("{key}.{row_index}.{column}"), cell)
                .wrap_when_wider()
                .when(header && row_index == 0, |this| {
                    this.weight(FontWeight::SEMIBOLD)
                })
        };
        // Per column: the width of its widest cell, and its longest word.
        let mut natural = vec![px(0.); columns];
        let mut longest_word = vec![""; columns];
        for (row_index, row) in rows.iter().enumerate() {
            for (column, cell) in row.iter().enumerate() {
                natural[column] = natural[column]
                    .max(cell_text(row_index, column, cell).natural_width(window, self.cx));
                for word in cell.text.split_whitespace() {
                    if word.len() > longest_word[column].len() {
                        longest_word[column] = word;
                    }
                }
            }
        }
        // Padding and the left border, plus a pixel so that rounding never
        // wraps a cell that fits.
        let chrome = px(CELL_PADDING * 2. + 1. + 1.);
        let widths: Vec<(Pixels, Pixels)> = (0..columns)
            .map(|column| {
                // In the wider of the two fonts a cell can use.
                let word = text_width(longest_word[column], None, self.sizes.body, window).max(
                    text_width(
                        longest_word[column],
                        Some(&self.code_font),
                        self.sizes.body,
                        window,
                    ),
                );
                let natural = natural[column].ceil();
                (
                    natural + chrome,
                    narrowest_column(natural, word, self.sizes.body) + chrome,
                )
            })
            .collect();
        // The table's own width and its lower limit, borders included. They
        // are set rather than left to the layout, which would take the widest
        // single row for the table's width instead of the sum of the columns.
        let (table_width, narrowest_table) = widths
            .iter()
            .fold((px(2.), px(2.)), |(width, limit), (natural, narrowest)| {
                (width + *natural, limit + *narrowest)
            });
        let border = colors.border;
        let header_background = colors.title_bar_background;
        let stripe = colors.panel_background;

        let table = v_flex()
            .w(table_width)
            .flex_shrink()
            .min_w(narrowest_table)
            .border_1()
            .border_color(border)
            .rounded(px(2.))
            .overflow_hidden()
            .children(rows.iter().enumerate().map(|(row_index, row)| {
                let is_header = header && row_index == 0;
                let background: Option<Hsla> = if is_header {
                    Some(header_background)
                } else if row_index % 2 == 1 {
                    Some(stripe)
                } else {
                    None
                };
                let mut row_element = h_flex();
                // Cells fill the row height so their borders line up.
                row_element.style().align_items = Some(gpui::AlignItems::Stretch);
                row_element
                    .when_some(background, |this, background| this.bg(background))
                    .when(row_index > 0, |this| this.border_t_1().border_color(border))
                    .children((0..columns).map(|column| {
                        let cell = row.get(column).cloned().unwrap_or_default();
                        let (natural, narrowest) = widths[column];
                        // Every row shrinks its cells by the same rule, so
                        // the columns line up without measuring the table.
                        v_flex()
                            .flex_basis(natural)
                            .flex_shrink()
                            .min_w(narrowest)
                            .px(px(CELL_PADDING))
                            .py(px(2.))
                            .when(column > 0, |this| this.border_l_1().border_color(border))
                            .child(self.in_group(cell_text(row_index, column, &cell)))
                    }))
            }));

        div()
            .mb(if edges.last { px(0.) } else { px(8.) })
            .child(HorizontalScroll::new(
                ElementId::Name(format!("{key}:table").into()),
                table,
                colors.text.opacity(0.3),
            ))
            .into_any_element()
    }
}

const CELL_PADDING: f32 = 4.;

/// How narrow a table column may get before the table scrolls instead: its
/// longest word still fits, within limits that keep a column readable and a
/// long path or URL from holding the whole table wide.
fn narrowest_column(natural: Pixels, longest_word: Pixels, font_size: f32) -> Pixels {
    let floor = px(font_size * 5.);
    let cap = px(font_size * 16.);
    natural.min(longest_word.min(cap).max(floor))
}

/// A box that scrolls its content sideways and shows a thumb under it while
/// the content is wider than the box, so cut-off content is never a guess.
struct HorizontalScroll {
    id: ElementId,
    content: Option<AnyElement>,
    thumb: Hsla,
}

impl HorizontalScroll {
    fn new(id: ElementId, content: impl IntoElement, thumb: Hsla) -> Self {
        Self {
            id,
            content: Some(content.into_any_element()),
            thumb,
        }
    }
}

impl IntoElement for HorizontalScroll {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for HorizontalScroll {
    type RequestLayoutState = (AnyElement, ScrollHandle);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let handle = match id {
            Some(id) => window.with_element_state::<ScrollHandle, _>(id, |handle, _| {
                let handle = handle.unwrap_or_default();
                (handle.clone(), handle)
            }),
            None => ScrollHandle::new(),
        };
        let mut scroller = div()
            .id("scroller")
            .flex()
            .overflow_x_scroll()
            .track_scroll(&handle)
            .children(self.content.take());
        // Vertical wheel scrolling must keep moving the transcript.
        scroller.style().restrict_scroll_to_axis = Some(true);
        let mut scroller = scroller.into_any_element();
        let layout_id = scroller.request_layout(window, cx);
        (layout_id, (scroller, handle))
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        (scroller, _): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        scroller.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        (scroller, handle): &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        scroller.paint(window, cx);
        let hidden = handle.max_offset().width;
        if hidden < px(1.) {
            return;
        }
        // In the gap under the box, which every caller leaves.
        let visible = bounds.size.width;
        let thumb = (visible * (visible / (visible + hidden))).max(px(24.));
        let progress = (-handle.offset().x / hidden).clamp(0., 1.);
        window.paint_quad(
            gpui::fill(
                Bounds::new(
                    gpui::point(
                        bounds.left() + (visible - thumb) * progress,
                        bounds.bottom() + px(2.),
                    ),
                    gpui::size(thumb, px(3.)),
                ),
                self.thumb,
            )
            .corner_radii(px(1.5)),
        );
    }
}

/// Unwrapped width of the widest line of `text` in semibold, in the body
/// font or in `family`.
fn text_width(text: &str, family: Option<&SharedString>, size: f32, window: &mut Window) -> Pixels {
    let mut font = window.text_style().font();
    font.weight = FontWeight::SEMIBOLD;
    if let Some(family) = family {
        font.family = family.clone();
    }
    text.split('\n')
        .map(|line| {
            let run = TextRun {
                len: line.len(),
                font: font.clone(),
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(SharedString::from(line.to_string()), px(size), &[run], None)
                .width
        })
        .fold(px(0.), Pixels::max)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// "Message size" and "Code size" alone decide how big a message is: the
    /// interface scale changes none of its sizes.
    #[test]
    fn message_and_code_sizes_ignore_the_interface_scale() {
        let at = |scale: f32| {
            TextSizes::new(&Settings {
                ui_font_scale: scale,
                agent_font_size: 15.,
                buffer_font_size: 13.,
                ..Settings::default()
            })
        };
        let sizes = at(1.);
        assert_eq!(
            sizes,
            TextSizes {
                body: 15.,
                body_line: 23.,
                code: 13.,
                code_line: 21.,
            }
        );
        for scale in [0.8, 1.2, 2.] {
            assert_eq!(at(scale), sizes);
            for level in 1..=6 {
                assert_eq!(at(scale).heading(level), sizes.heading(level));
            }
        }
        // Headings are sized from the message text.
        assert_eq!(sizes.heading(1), (15. * 1.15, 23.));
        assert_eq!(sizes.heading(4), (15., 23.));
    }

    fn text_of(node: &Node) -> &str {
        match node {
            Node::Paragraph { inline, .. } | Node::Heading { inline, .. } => &inline.text,
            Node::Code { text, .. } => text,
            _ => "",
        }
    }

    #[test]
    fn inline_styles_become_spans() {
        let nodes = parse("Use **bold**, *it*, `code` and [a link](https://x.dev).");
        let Node::Paragraph { inline, tight } = &nodes[0] else {
            panic!("expected a paragraph, got {:?}", nodes[0]);
        };
        assert!(!tight);
        assert_eq!(inline.text, "Use bold, it, code and a link.");
        let styled: Vec<&str> = inline
            .spans
            .iter()
            .map(|(range, _)| &inline.text[range.clone()])
            .collect();
        assert_eq!(styled, ["bold", "it", "code", "a link"]);
        assert!(inline.spans[0].1.bold);
        assert!(inline.spans[2].1.code);
        assert_eq!(
            inline.spans[3].1.link.as_ref().map(|(_, url)| url.as_ref()),
            Some("https://x.dev")
        );
    }

    #[test]
    fn document_offsets_follow_rendered_blocks() {
        let doc =
            Document::new("# Title\n\n> - one\n> - two\n\n```rs\ncode\n```\n\n|a|b|\n|-|-|\n|x||");
        assert_eq!(doc.text.as_ref(), "Title\none\ntwo\ncode\na\nb\nx\n\n");
        let doc = Document::new("![A cat](cat.png)\n\nText");
        assert_eq!(doc.text.as_ref(), "A cat\nText\n");
    }

    #[test]
    fn blocks_keep_structure() {
        let source = "# Title\n\nText\nmore.\n\n- one\n- [x] two\n  1. nested\n\n```rust\nfn main() {}\n```\n\n> quoted\n\n---\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
        let nodes = parse(source);
        assert!(matches!(nodes[0], Node::Heading { level: 1, .. }));
        // Soft breaks are line breaks, as in Zed's agent panel.
        assert_eq!(text_of(&nodes[1]), "Text\nmore.");
        let Node::List { start: None, items } = &nodes[2] else {
            panic!("expected a bullet list, got {:?}", nodes[2]);
        };
        assert_eq!(items.len(), 2);
        assert!(matches!(
            &items[0].children[0],
            Node::Paragraph { tight: true, .. }
        ));
        assert_eq!(items[1].task, Some(true));
        assert!(matches!(
            &items[1].children[1],
            Node::List { start: Some(1), .. }
        ));
        assert_eq!(text_of(&nodes[3]), "fn main() {}");
        assert!(matches!(&nodes[4], Node::Quote(children) if text_of(&children[0]) == "quoted"));
        assert_eq!(nodes[5], Node::Rule);
        let Node::Table { rows, header } = &nodes[6] else {
            panic!("expected a table, got {:?}", nodes[6]);
        };
        assert!(header);
        assert_eq!(rows[1][1].text, "2");
    }

    #[test]
    fn table_columns_keep_their_longest_word_within_limits() {
        // Short content is never squeezed.
        assert_eq!(narrowest_column(px(40.), px(40.), 14.), px(40.));
        // A sentence may wrap down to its longest word, but not below 5 em.
        assert_eq!(narrowest_column(px(900.), px(120.), 14.), px(120.));
        assert_eq!(narrowest_column(px(900.), px(20.), 14.), px(70.));
        // A long URL does not hold its column wide.
        assert_eq!(narrowest_column(px(900.), px(600.), 14.), px(224.));
    }

    #[test]
    fn standalone_image_is_its_own_node() {
        let mut nodes = parse("![A cat](cat.png)\n\n> ![A dog](dog.png)");
        let Node::Image {
            inline,
            source,
            local,
        } = &nodes[0]
        else {
            panic!("expected an image, got {:?}", nodes[0]);
        };
        assert_eq!(inline.text, "A cat");
        assert_eq!(
            inline.spans[0]
                .1
                .link
                .as_ref()
                .map(|(_, link)| link.as_ref()),
            Some("cat.png")
        );
        assert_eq!(source, "cat.png");
        assert_eq!(*local, None);

        resolve_images(&mut nodes, &mut |source| {
            (source == "dog.png").then(|| PathBuf::from("/pictures/dog.png"))
        });
        assert!(matches!(&nodes[0], Node::Image { local: None, .. }));
        let Node::Quote(children) = &nodes[1] else {
            panic!("expected a quote, got {:?}", nodes[1]);
        };
        assert!(matches!(
            &children[0],
            Node::Image { local: Some(local), .. } if local == Path::new("/pictures/dog.png")
        ));
    }

    #[test]
    fn inline_image_stays_part_of_its_paragraph() {
        let nodes = parse("Look ![A cat](cat.png) here.");
        let Node::Paragraph { inline, .. } = &nodes[0] else {
            panic!("expected a paragraph, got {:?}", nodes[0]);
        };
        assert_eq!(inline.text, "Look A cat here.");
        assert_eq!(inline.spans.len(), 1);
        assert_eq!(
            inline.spans[0]
                .1
                .link
                .as_ref()
                .map(|(_, link)| link.as_ref()),
            Some("cat.png")
        );
        assert_eq!(&inline.text[inline.spans[0].0.clone()], "A cat");
    }

    #[test]
    fn unfinished_streaming_markdown_still_parses() {
        let nodes = parse("Intro\n\n- item\n  ```py\n  print(1)");
        let Node::List { items, .. } = &nodes[1] else {
            panic!("expected a list, got {:?}", nodes[1]);
        };
        assert_eq!(text_of(&items[0].children[1]), "print(1)");
    }
}

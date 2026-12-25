//! Read-only text that can be selected with the mouse and copied: messages,
//! thoughts and tool output in the transcript. Plain GPUI text cannot be
//! selected, so this element shapes and paints its text itself.
//!
//! A selection lives inside one message, thought, or other text group. It is
//! stored in a shared [`TextSelection`] entity rather than in the element, so
//! it survives the virtualized list re-creating rows while scrolling.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    App, AvailableSpace, Bounds, Context, CursorStyle, DispatchPhase, ElementId, Entity,
    EventEmitter, FocusHandle, FontStyle, FontWeight, GlobalElementId, Hitbox, HitboxBehavior,
    Hsla, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels,
    Point, SharedString, StrikethroughStyle, Style, TextAlign, TextRun, UnderlineStyle, Window,
    fill, point, prelude::*, px, relative, size,
};

use crate::settings::Settings;
use crate::text_input::{TextLayout, paragraph_range_at, word_range_at};
use crate::ui::{ActiveTheme as _, Color, LabelSize};

/// Inline formatting for a byte range of a [`SelectableText`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpanStyle {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub strike: bool,
    /// Syntax highlighting color.
    pub color: Option<Hsla>,
    /// Optional line/span background tint (e.g. diff additions and removals).
    pub background: Option<Hsla>,
    /// Opened on a plain click (one that selects nothing).
    /// Label start and destination. Adjacent links may have the same URL.
    pub link: Option<(usize, SharedString)>,
    /// An `@file` mention, reported as [`SelectionEvent::OpenMention`] on a
    /// plain click. A field of its own, so no link in a message can pose as one.
    pub mention: Option<SharedString>,
}

/// The text and hit-test geometry of one Markdown message in this frame.
/// Each child owns a byte offset into the same plain text.
pub(crate) struct SelectionGroup {
    key: SharedString,
    text: SharedString,
    offset: Cell<usize>,
    blocks: RefCell<Vec<GroupBlock>>,
}

struct GroupBlock {
    start: usize,
    len: usize,
    bounds: Bounds<Pixels>,
    layout: Rc<TextLayout>,
}

impl SelectionGroup {
    pub(crate) fn new(key: &str, text: SharedString) -> Self {
        Self {
            key: key.to_string().into(),
            text,
            offset: Cell::new(0),
            blocks: RefCell::default(),
        }
    }

    fn append(&self, text: &str) -> usize {
        let start = self.offset.get();
        debug_assert_eq!(self.text.get(start..start + text.len()), Some(text));
        self.offset.set(start + text.len() + 1);
        start
    }

    pub(crate) fn offset_for_position(&self, position: Point<Pixels>) -> Option<usize> {
        let blocks = self.blocks.borrow();
        // Vertical distance takes priority for indented lists and code blocks.
        // Horizontal distance breaks ties between cells in the same table row.
        let block = blocks.iter().min_by_key(|block| {
            let bounds = block.bounds;
            (
                (bounds.top() - position.y)
                    .max(position.y - bounds.bottom())
                    .max(px(0.)),
                position.y >= bounds.bottom(),
                (bounds.left() - position.x)
                    .max(position.x - bounds.right())
                    .max(px(0.)),
            )
        })?;
        let local = if position.y < block.bounds.top() {
            0
        } else if position.y >= block.bounds.top() + block.layout.height {
            block.len
        } else {
            block
                .layout
                .offset_for_position(position - block.bounds.origin)
        };
        Some(block.start + local)
    }
}

/// Raised for the owning view by a click in the text.
pub enum SelectionEvent {
    /// An `@file` mention was clicked.
    OpenMention(SharedString),
}

pub struct TextSelection {
    /// The element that started the drag and still owns its mouse events.
    block: Option<SharedString>,
    /// Keep the selected document, not its transient layout geometry.
    group: Option<SharedString>,
    markdown_menu: Option<Point<Pixels>>,
    text: SharedString,
    anchor: usize,
    head: usize,
    dragging: bool,
    /// Receives keyboard focus on selection, so Copy reaches the owning view.
    copy_focus: FocusHandle,
    /// Relative file links resolve against this folder (the session's project).
    link_base: Option<PathBuf>,
    /// Find in the session (⌘F): what to mark in every block.
    find: Option<Find>,
    /// The matches blocks laid out since the owner last called
    /// [`TextSelection::start_frame`], with where they were drawn.
    found: Vec<FoundMatch>,
}

/// Text to mark, lowercased, and the match that is selected.
struct Find {
    needle: Vec<char>,
    current: Option<(SharedString, usize)>,
}

/// One match of the find text in a block, as it was laid out.
#[derive(Clone, Debug)]
pub struct FoundMatch {
    pub key: SharedString,
    pub start: usize,
    /// Its first line, in window coordinates.
    pub bounds: Bounds<Pixels>,
}

impl EventEmitter<SelectionEvent> for TextSelection {}

impl TextSelection {
    pub fn new(copy_focus: FocusHandle) -> Self {
        Self {
            block: None,
            group: None,
            markdown_menu: None,
            text: SharedString::default(),
            anchor: 0,
            head: 0,
            dragging: false,
            copy_focus,
            link_base: None,
            find: None,
            found: Vec::new(),
        }
    }

    /// Marks `text` (any case) in every block; `None` or empty stops.
    pub fn set_find(&mut self, text: Option<&str>, cx: &mut Context<Self>) {
        let needle: Vec<char> = text
            .unwrap_or_default()
            .chars()
            .flat_map(char::to_lowercase)
            .collect();
        self.find = (!needle.is_empty()).then_some(Find {
            needle,
            current: None,
        });
        self.found.clear();
        cx.notify();
    }

    /// The selected match: a block and where the match starts in it.
    pub fn set_current_match(
        &mut self,
        current: Option<(SharedString, usize)>,
        cx: &mut Context<Self>,
    ) {
        if let Some(find) = &mut self.find
            && find.current != current
        {
            find.current = current;
            cx.notify();
        }
    }

    /// The text being found, lowercased, as characters.
    pub fn find_needle(&self) -> Option<&[char]> {
        self.find.as_ref().map(|find| find.needle.as_slice())
    }

    pub fn current_match(&self) -> Option<&(SharedString, usize)> {
        self.find.as_ref()?.current.as_ref()
    }

    /// Matches laid out in the last frame.
    pub fn found(&self) -> &[FoundMatch] {
        &self.found
    }

    /// Called by the owning view as it renders: the blocks about to be laid
    /// out report their matches again.
    pub fn start_frame(&mut self) {
        self.found.clear();
    }

    pub fn with_link_base(mut self, base: PathBuf) -> Self {
        self.link_base = Some(base);
        self
    }

    pub fn selected_text(&self) -> Option<String> {
        self.block.as_ref()?;
        let range = self.range();
        if range.is_empty() {
            return None;
        }
        self.text.get(range).map(str::to_string)
    }

    /// The selected text when it is on one line, to start a find with (as
    /// Zed does).
    pub fn find_seed(&self) -> Option<String> {
        self.selected_text().filter(|text| !text.contains('\n'))
    }

    /// Where the selected text starts: its block and the offset in it. A
    /// click alone selects nothing.
    pub fn selection_start(&self) -> Option<(&SharedString, usize)> {
        let range = self.range();
        if range.is_empty() {
            return None;
        }
        Some((self.block.as_ref()?, range.start))
    }

    pub(crate) fn group_key(&self) -> Option<&str> {
        self.group.as_ref().map(|key| key.as_ref())
    }

    pub(crate) fn validate_document(&mut self, text: &str, cx: &mut Context<Self>) {
        if !preserves_prefix(&self.text, text, self.range().end) {
            self.clear(cx);
        }
    }

    pub(crate) fn markdown_range(&self, group: &SelectionGroup) -> Option<Range<usize>> {
        let key = self.group.as_ref()?;
        let range = self.range();
        (*key == group.key && !range.is_empty()).then_some(range)
    }

    pub(crate) fn markdown_menu(&self) -> Option<Point<Pixels>> {
        self.markdown_menu
    }

    pub(crate) fn show_markdown_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.markdown_menu = Some(position);
        cx.notify();
    }

    pub(crate) fn dismiss_markdown_menu(&mut self, cx: &mut Context<Self>) -> bool {
        if self.markdown_menu.take().is_some() {
            cx.notify();
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if self.block.take().is_some() {
            self.group = None;
            self.text = SharedString::default();
            self.markdown_menu = None;
            self.dragging = false;
            cx.notify();
        }
    }

    fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    fn range_in(&self, element: &SelectableText) -> Option<Range<usize>> {
        match (&self.group, &element.group) {
            (Some(key), Some((group, start))) if *key == group.key => {
                Some(range_in_block(self.range(), *start, element.text.len()))
            }
            (None, None) if self.block.as_ref() == Some(&element.key) => Some(self.range()),
            _ => None,
        }
    }

    fn begin(
        &mut self,
        element: SharedString,
        text: SharedString,
        group: Option<&(Rc<SelectionGroup>, usize)>,
        offset: usize,
        clicks: usize,
    ) {
        let range = match clicks {
            2 => word_range_at(&text, offset),
            3.. => paragraph_range_at(&text, offset),
            _ => offset..offset,
        };
        let start = group.map_or(0, |(_, start)| *start);
        self.block = Some(element);
        self.group = group.map(|(group, _)| group.key.clone());
        self.markdown_menu = None;
        self.text = group.map_or(text, |(group, _)| group.text.clone());
        self.anchor = start + range.start;
        self.head = start + range.end;
        self.dragging = clicks == 1;
    }
}

// A streaming edit before the selection can shift it onto identical text.
fn preserves_prefix(previous: &str, current: &str, end: usize) -> bool {
    previous
        .get(..end)
        .is_some_and(|prefix| current.starts_with(prefix))
}

pub(crate) fn range_in_block(range: Range<usize>, start: usize, len: usize) -> Range<usize> {
    range.start.saturating_sub(start).min(len)..range.end.saturating_sub(start).min(len)
}

/// Where the font size and line height of a [`SelectableText`] come from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum TextSize {
    /// What the parent element set. Final: whoever set it decided whether it
    /// follows the interface scale (a message's text does not).
    #[default]
    Inherited,
    /// An interface size by name: follows `ui_font_scale`, like a `Label`.
    Label(LabelSize),
    /// Exact pixels from the caller. Final: this is how message and code
    /// text keep the sizes of their own settings at every interface scale.
    Exact {
        font_size: Pixels,
        line_height: Pixels,
    },
}

impl TextSize {
    /// Font size and line height in pixels; `inherited` is the parent's.
    fn resolve(self, inherited: (Pixels, Pixels), settings: &Settings) -> (Pixels, Pixels) {
        match self {
            TextSize::Inherited => inherited,
            TextSize::Label(size) => size.scaled(settings),
            TextSize::Exact {
                font_size,
                line_height,
            } => (font_size, line_height),
        }
    }
}

pub struct SelectableText {
    key: SharedString,
    text: SharedString,
    selection: Entity<TextSelection>,
    group: Option<(Rc<SelectionGroup>, usize)>,
    color: Option<Color>,
    size: TextSize,
    weight: Option<FontWeight>,
    italic: bool,
    monospace: bool,
    font_family: Option<SharedString>,
    /// Lay out on one line per hard line break and report the natural width.
    no_wrap: bool,
    /// Wrap only text whose shaped lines are wider than the element.
    wrap_when_wider: bool,
    spans: Rc<[(Range<usize>, SpanStyle)]>,
}

impl SelectableText {
    /// `key` identifies the block across frames (e.g. `"12:text"`).
    pub fn new(
        key: impl Into<SharedString>,
        text: impl Into<SharedString>,
        selection: &Entity<TextSelection>,
    ) -> Self {
        Self {
            key: key.into(),
            text: text.into(),
            selection: selection.clone(),
            group: None,
            color: None,
            size: TextSize::default(),
            weight: None,
            italic: false,
            monospace: false,
            font_family: None,
            no_wrap: false,
            wrap_when_wider: false,
            spans: Rc::from([]),
        }
    }

    pub(crate) fn in_group(mut self, group: &Rc<SelectionGroup>) -> Self {
        let start = group.append(&self.text);
        self.group = Some((group.clone(), start));
        self
    }

    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    pub fn no_wrap(mut self) -> Self {
        self.no_wrap = true;
        self
    }

    /// For an element sized to its text (a table cell): gpui wraps by adding
    /// up single characters, which can come out a little wider than the
    /// shaped line and would wrap text that fits exactly.
    pub fn wrap_when_wider(mut self) -> Self {
        self.wrap_when_wider = true;
        self
    }

    /// Sorted, non-overlapping styled ranges.
    pub fn spans(mut self, spans: Vec<(Range<usize>, SpanStyle)>) -> Self {
        self.spans = spans.into();
        self
    }

    /// An exact font size and line height, used as they are: the interface
    /// scale is not applied. For text sized by a setting of its own, such as
    /// messages and code; interface text takes [`Self::size`].
    pub fn text_size(mut self, font_size: Pixels, line_height: Pixels) -> Self {
        self.size = TextSize::Exact {
            font_size,
            line_height,
        };
        self
    }

    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// An interface text size, which follows `ui_font_scale`.
    pub fn size(mut self, size: LabelSize) -> Self {
        self.size = TextSize::Label(size);
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn monospace(mut self) -> Self {
        self.monospace = true;
        self
    }

    /// Runs, font size and line height derived from the inherited text style.
    fn text_params(&self, window: &Window, cx: &App) -> (Vec<TextRun>, Pixels, Pixels) {
        let mut style = window.text_style();
        let settings = Settings::get(cx);
        let code_font = settings.buffer_font_family.clone();
        if self.monospace {
            style.font_family = code_font.clone();
        }
        if let Some(family) = &self.font_family {
            style.font_family = family.clone();
        }
        if self.italic {
            style.font_style = FontStyle::Italic;
        }
        if let Some(weight) = self.weight {
            style.font_weight = weight;
        }
        let inherited = (
            style.font_size.to_pixels(window.rem_size()),
            window.line_height(),
        );
        let (font_size, line_height) = self.size.resolve(inherited, settings);
        let base = TextRun {
            len: 0,
            font: style.font(),
            color: self.color.map_or(style.color, |color| color.text(cx)),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let colors = &cx.theme().colors;
        let mut runs = Vec::with_capacity(self.spans.len() * 2 + 1);
        let mut position = 0;
        let len = self.text.len();
        for (range, span) in self.spans.iter() {
            let range = range.start.clamp(position, len)..range.end.clamp(position, len);
            if range.start > position {
                runs.push(TextRun {
                    len: range.start - position,
                    ..base.clone()
                });
            }
            if range.is_empty() {
                continue;
            }
            let mut run = TextRun {
                len: range.len(),
                ..base.clone()
            };
            // Inline styles follow Zed's agent markdown style.
            if let Some(color) = span.color {
                run.color = color;
            }
            if let Some(background) = span.background {
                run.background_color = Some(background);
            }
            if span.bold {
                run.font.weight = FontWeight::BOLD;
                run.color = colors.text;
            }
            if span.italic {
                run.font.style = FontStyle::Italic;
            }
            if span.code {
                run.font.family = code_font.clone();
                run.background_color = Some(colors.text.opacity(0.08));
            }
            if span.strike {
                run.strikethrough = Some(StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(run.color),
                });
            }
            if span.link.is_some() {
                run.color = colors.text_accent;
                run.background_color = Some(colors.text.opacity(0.025));
                run.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(colors.text_accent.opacity(0.5)),
                    wavy: false,
                });
            }
            runs.push(run);
            position = range.end;
        }
        if position < len || runs.is_empty() {
            runs.push(TextRun {
                len: len - position,
                ..base
            });
        }
        (runs, font_size, line_height)
    }

    /// Width of the text on one line per hard line break, with its styles.
    pub fn natural_width(&self, window: &mut Window, cx: &App) -> Pixels {
        let (runs, font_size, line_height) = self.text_params(window, cx);
        window
            .text_system()
            .shape_text(self.text.clone(), font_size, &runs, None, None)
            .map(|lines| {
                lines
                    .iter()
                    .map(|line| line.size(line_height).width)
                    .fold(px(0.), Pixels::max)
            })
            .unwrap_or_default()
    }

    fn shape(&self, width: Option<Pixels>, window: &mut Window, cx: &App) -> Option<TextLayout> {
        let (runs, font_size, line_height) = self.text_params(window, cx);
        let lines = shape_lines(
            &self.text,
            font_size,
            &runs,
            width,
            self.wrap_when_wider,
            window,
        );
        Some(TextLayout::new(lines?, line_height))
    }
}

/// Shapes `text` wrapped at `width`. With `wrap_when_wider`, text whose
/// shaped lines fit the width stays unwrapped.
fn shape_lines(
    text: &SharedString,
    font_size: Pixels,
    runs: &[TextRun],
    width: Option<Pixels>,
    wrap_when_wider: bool,
    window: &mut Window,
) -> Option<Vec<gpui::WrappedLine>> {
    let text_system = window.text_system();
    if wrap_when_wider && let Some(width) = width {
        let unwrapped = text_system
            .shape_text(text.clone(), font_size, runs, None, None)
            .ok()?;
        if unwrapped
            .iter()
            .all(|line| line.unwrapped_layout.width <= width + px(0.5))
        {
            return Some(unwrapped.into_vec());
        }
    }
    text_system
        .shape_text(text.clone(), font_size, runs, width, None)
        .ok()
        .map(|lines| lines.into_vec())
}

impl IntoElement for SelectableText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

/// What a plain click on a span opens.
#[derive(Clone)]
enum ClickTarget {
    Link(SharedString),
    Mention(SharedString),
}

pub struct PrepaintState {
    layout: Option<Rc<TextLayout>>,
    hitbox: Hitbox,
    selections: Vec<PaintQuad>,
    /// Find matches, painted under the text.
    marks: Vec<PaintQuad>,
}

impl Element for SelectableText {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let (runs, font_size, line_height) = self.text_params(window, cx);
        let text = self.text.clone();
        let no_wrap = self.no_wrap;
        let wrap_when_wider = self.wrap_when_wider;
        let mut style = Style::default();
        if no_wrap {
            // Natural width; a scrolling parent shows what does not fit.
            style.flex_shrink = 0.;
        } else {
            style.size.width = relative(1.).into();
            if wrap_when_wider {
                // Let short table cells own the blank space under their text.
                style.flex_grow = 1.;
            }
        }
        let layout_id =
            window.request_measured_layout(style, move |known, available, window, _cx| {
                let width = if no_wrap {
                    None
                } else {
                    known.width.or(match available.width {
                        AvailableSpace::Definite(width) => Some(width),
                        _ => None,
                    })
                };
                let lines = shape_lines(&text, font_size, &runs, width, wrap_when_wider, window)
                    .unwrap_or_default();
                let height = lines
                    .iter()
                    .map(|line| line.size(line_height).height)
                    .fold(px(0.), |total, height| total + height)
                    .max(line_height);
                let width = width.unwrap_or_else(|| {
                    lines
                        .iter()
                        .map(|line| line.size(line_height).width)
                        .fold(px(0.), Pixels::max)
                });
                size(width, height)
            });
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let wrap_width = (!self.no_wrap).then_some(bounds.size.width);
        let layout = self.shape(wrap_width, window, cx).map(Rc::new);
        // Dragging uses the full cell, but clicks must not follow a link below its label.
        let mut text_bounds = bounds;
        if let Some(layout) = &layout {
            text_bounds.size.height = bounds.size.height.min(layout.height);
        }
        let hitbox = window.insert_hitbox(text_bounds, HitboxBehavior::Normal);
        let mut selections = Vec::new();
        if let (Some(layout), Some(range)) = (&layout, self.selection.read(cx).range_in(self)) {
            let range = range.start.min(self.text.len())..range.end.min(self.text.len());
            let color = cx.theme().colors.info.opacity(0.3);
            for rect in range_rects(&self.text, layout, range, bounds) {
                selections.push(fill(rect, color));
            }
        }
        let mut found = Vec::new();
        let mut marks = Vec::new();
        if let Some(layout) = &layout
            && let Some(find) = &self.selection.read(cx).find
        {
            let warning = cx.theme().colors.warning;
            for range in find_matches(&self.text, &find.needle) {
                let current = find
                    .current
                    .as_ref()
                    .is_some_and(|(key, start)| *key == self.key && *start == range.start);
                let color = warning.opacity(if current { 0.6 } else { 0.25 });
                let rects = range_rects(&self.text, layout, range.clone(), bounds);
                if let Some(first) = rects.first() {
                    found.push(FoundMatch {
                        key: self.key.clone(),
                        start: range.start,
                        bounds: *first,
                    });
                }
                for rect in rects {
                    found_quads_push(&mut marks, rect, color, current, warning);
                }
            }
        }
        if !found.is_empty() {
            self.selection
                .update(cx, |selection, _| selection.found.extend(found));
        }
        PrepaintState {
            layout,
            hitbox,
            selections,
            marks,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(layout) = prepaint.layout.clone() else {
            window.set_cursor_style(CursorStyle::IBeam, &prepaint.hitbox);
            return;
        };
        let origin = bounds.origin;
        let targets: Rc<[(Range<usize>, ClickTarget)]> = self
            .spans
            .iter()
            .filter_map(|(range, span)| {
                let target = match (&span.mention, &span.link) {
                    (Some(mention), _) => ClickTarget::Mention(mention.clone()),
                    (None, Some((_, url))) => ClickTarget::Link(url.clone()),
                    (None, None) => return None,
                };
                Some((range.clone(), target))
            })
            .collect();
        let has_targets = !targets.is_empty();
        let target_at = {
            let layout = layout.clone();
            move |position: Point<Pixels>| {
                let offset = layout.character_at_position(position - origin)?;
                targets
                    .iter()
                    .find(|(range, _)| range.contains(&offset))
                    .map(|(_, target)| target.clone())
            }
        };
        // A hand over links, as in Zed, but not while selecting across them.
        let selecting = {
            let selection = self.selection.read(cx);
            selection.dragging && !selection.range().is_empty()
        };
        let over_target = has_targets
            && !selecting
            && prepaint.hitbox.is_hovered(window)
            && target_at(window.mouse_position()).is_some();
        window.set_cursor_style(
            if over_target {
                CursorStyle::PointingHand
            } else {
                CursorStyle::IBeam
            },
            &prepaint.hitbox,
        );
        if let Some((group, start)) = &self.group {
            group.blocks.borrow_mut().push(GroupBlock {
                start: *start,
                len: self.text.len(),
                bounds,
                layout: layout.clone(),
            });
        }
        for mark in prepaint.marks.drain(..) {
            window.paint_quad(mark);
        }
        for (line, top) in layout.lines.iter().zip(&layout.line_tops) {
            if !self.spans.is_empty() {
                line.paint_background(
                    bounds.origin + point(px(0.), *top),
                    layout.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
            }
            if let Err(error) = line.paint(
                bounds.origin + point(px(0.), *top),
                layout.line_height,
                TextAlign::Left,
                None,
                window,
                cx,
            ) {
                eprintln!("pi-gpui: failed to paint text: {error}");
            }
        }

        // Over the text, so code backgrounds do not hide it.
        for selection in prepaint.selections.drain(..) {
            window.paint_quad(selection);
        }

        let hitbox = prepaint.hitbox.clone();
        let selection = self.selection.clone();
        let key = self.key.clone();
        let text = self.text.clone();
        window.on_mouse_event({
            let layout = layout.clone();
            let selection = selection.clone();
            let key = key.clone();
            let group = self.group.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                if hitbox.is_hovered(window) {
                    let offset = layout.offset_for_position(event.position - origin);
                    let focus = selection.update(cx, |selection, cx| {
                        selection.begin(
                            key.clone(),
                            text.clone(),
                            group.as_ref(),
                            offset,
                            event.click_count,
                        );
                        cx.notify();
                        selection.copy_focus.clone()
                    });
                    window.focus(&focus);
                } else {
                    // A click elsewhere ends this block's selection. If the click
                    // started a selection in another block, that block owns it now.
                    selection.update(cx, |selection, cx| {
                        if selection.block.as_ref() == Some(&key) {
                            selection.clear(cx);
                        }
                    });
                }
            }
        });
        window.on_mouse_event({
            let layout = layout.clone();
            let selection = selection.clone();
            let key = key.clone();
            let group = self.group.clone();
            move |event: &MouseMoveEvent, phase, _window, cx| {
                if phase != DispatchPhase::Bubble || event.pressed_button != Some(MouseButton::Left)
                {
                    return;
                }
                let dragging_here = {
                    let selection = selection.read(cx);
                    selection.dragging && selection.block.as_ref() == Some(&key)
                };
                if dragging_here {
                    let offset = match &group {
                        Some((group, _)) => {
                            let Some(offset) = group.offset_for_position(event.position) else {
                                return;
                            };
                            offset
                        }
                        None => layout.offset_for_position(event.position - origin),
                    };
                    selection.update(cx, |selection, cx| {
                        if selection.head != offset {
                            selection.head = offset;
                            if let Some((group, _)) = &group {
                                selection.text = group.text.clone();
                            }
                            cx.notify();
                        }
                    });
                }
            }
        });
        if has_targets {
            window.on_mouse_event({
                let hitbox = prepaint.hitbox.clone();
                let selection = selection.clone();
                let target_at = target_at.clone();
                move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble || event.pressed_button.is_some() {
                        return;
                    }
                    let over = hitbox.is_hovered(window) && target_at(event.position).is_some();
                    if over != over_target {
                        selection.update(cx, |_, cx| cx.notify());
                    }
                }
            });
        }
        let hitbox = prepaint.hitbox.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            let clicked = selection.update(cx, |selection, _| {
                let owned = selection.block.as_ref() == Some(&key);
                let clicked = owned && selection.dragging && selection.range().is_empty();
                if owned {
                    selection.dragging = false;
                }
                clicked
            });
            // A click that selected nothing follows a link under the pointer.
            if clicked && has_targets && hitbox.is_hovered(window) {
                match target_at(event.position) {
                    Some(ClickTarget::Link(url)) => {
                        let base = selection.read(cx).link_base.clone();
                        match file_elsewhere(&url, base.as_deref()) {
                            Some(mention) => selection.update(cx, |_, cx| {
                                cx.emit(SelectionEvent::OpenMention(mention));
                            }),
                            None => open_link(&url, base.as_deref(), cx),
                        }
                    }
                    Some(ClickTarget::Mention(mention)) => selection.update(cx, |_, cx| {
                        cx.emit(SelectionEvent::OpenMention(mention));
                    }),
                    None => {}
                }
            }
        });
    }
}

/// The rectangles, one per line, that cover `range` of a laid-out text.
fn range_rects(
    text: &str,
    layout: &TextLayout,
    range: Range<usize>,
    bounds: Bounds<Pixels>,
) -> Vec<Bounds<Pixels>> {
    let mut rects = Vec::new();
    if range.is_empty() {
        return rects;
    }
    let mut start = layout.position_for_offset(range.start);
    let end = layout.position_for_offset(range.end);
    let line_height = layout.line_height;
    // An offset at a soft wrap is reported at the end of the line above;
    // the range itself starts on the next line.
    if let Some(first) = text.get(range.start..).and_then(|rest| rest.chars().next()) {
        let after = layout.position_for_offset(range.start + first.len_utf8());
        if after.y > start.y {
            start = point(px(0.), after.y);
        }
    }
    let mut row_top = start.y;
    while row_top <= end.y {
        let left = if row_top == start.y { start.x } else { px(0.) };
        let right = if row_top == end.y {
            end.x
        } else {
            bounds.size.width
        };
        if right > left {
            rects.push(Bounds::from_corners(
                bounds.origin + point(left, row_top),
                bounds.origin + point(right, row_top + line_height),
            ));
        }
        row_top += line_height;
    }
    rects
}

/// A found match: filled, and the selected one also outlined.
fn found_quads_push(
    quads: &mut Vec<PaintQuad>,
    rect: Bounds<Pixels>,
    color: Hsla,
    current: bool,
    border: Hsla,
) {
    let mut quad = fill(rect, color);
    if current {
        quad = quad.border_widths(px(1.)).border_color(border);
    }
    quads.push(quad);
}

/// Where `needle` (lowercased characters) occurs in `text`, ignoring case,
/// as byte ranges of `text` that do not overlap.
pub fn find_matches(text: &str, needle: &[char]) -> Vec<Range<usize>> {
    let mut matches = Vec::new();
    if needle.is_empty() {
        return matches;
    }
    let mut from = 0;
    for (start, _) in text.char_indices() {
        if start < from {
            continue;
        }
        let mut wanted = needle.iter();
        let mut end = None;
        'chars: for (offset, char) in text[start..].char_indices() {
            for lower in char.to_lowercase() {
                match wanted.next() {
                    Some(&want) if want == lower => {}
                    Some(_) => break 'chars,
                    None => break 'chars,
                }
            }
            if wanted.len() == 0 {
                end = Some(start + offset + char.len_utf8());
                break;
            }
        }
        if let Some(end) = end {
            matches.push(start..end);
            from = end;
        }
    }
    matches
}

/// Opens a link from an answer. Web and mail links go to the browser. Anything
/// else is a file: `file://` URLs, absolute paths, `~/...` and paths relative
/// to the project, optionally with a `#anchor` or a `:line` suffix. macOS
/// cannot open a bare path as a URL (error -50), so files open with the
/// system's default app.
pub fn open_link(link: &str, base: Option<&Path>, cx: &App) {
    let link = link.trim();
    let scheme = link
        .split_once(':')
        .map(|(scheme, _)| scheme.to_ascii_lowercase());
    match scheme.as_deref() {
        Some("http" | "https" | "mailto") => return cx.open_url(link),
        Some("file") => {}
        // Other schemes (`vscode:`, `zed:`...) but not Windows-like `C:` or `src/a.rs:12`.
        Some(scheme)
            if scheme.len() > 1
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
                && !link.contains(' ')
                && link[scheme.len() + 1..].starts_with("//") =>
        {
            return cx.open_url(link);
        }
        _ => {}
    }
    if base.is_some_and(crate::remote_path::is_remote) {
        return;
    }
    match resolve_file_link(link, base) {
        Some(path) => cx.open_with_system(&path),
        None => eprintln!("pi-gpui: link target not found: {link}"),
    }
}

/// A link to a file in an answer of a pi on another machine, as a mention:
/// it opens in the app like one. Never as a file of this computer.
fn file_elsewhere(link: &str, base: Option<&Path>) -> Option<SharedString> {
    if !base.is_some_and(crate::remote_path::is_remote) {
        return None;
    }
    let link = link.trim();
    let link = link.strip_prefix("file://").unwrap_or(link);
    if link.contains("://") || link.starts_with("mailto:") {
        return None;
    }
    let path = percent_decode(link.split('#').next().unwrap_or(link));
    Some(format!("@\"{path}\"").into())
}

fn resolve_file_link(link: &str, base: Option<&Path>) -> Option<PathBuf> {
    let raw = link.strip_prefix("file://").unwrap_or(link);
    let raw = raw.split('#').next().unwrap_or(raw);
    let decoded = percent_decode(raw);
    let mut candidates = vec![decoded.clone()];
    // `src/main.rs:12` or `src/main.rs:12:5`.
    let mut trimmed = decoded.as_str();
    for _ in 0..2 {
        match trimmed.rsplit_once(':') {
            Some((head, tail)) if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) => {
                trimmed = head;
                candidates.push(trimmed.to_string());
            }
            _ => break,
        }
    }
    candidates.into_iter().find_map(|candidate| {
        let path = if let Some(rest) = candidate.strip_prefix("~/") {
            crate::sessions::home_directory()?.join(rest)
        } else if Path::new(&candidate).is_absolute() {
            PathBuf::from(&candidate)
        } else {
            base?.join(&candidate)
        };
        path.exists().then_some(path)
    })
}

/// `%20` and friends; invalid sequences stay as they are.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && let Some(byte) = text
                .get(index + 1..index + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(byte);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Message and code text reach a block as exact or inherited pixels and
    /// must look the same at every interface scale; a named size is
    /// interface text and is scaled, once.
    #[test]
    fn only_a_named_size_follows_the_interface_scale() {
        let at = |scale: f32| Settings {
            ui_font_scale: scale,
            ..Settings::default()
        };
        let message = (px(14.), px(21.));
        let code = TextSize::Exact {
            font_size: px(12.),
            line_height: px(19.),
        };
        for scale in [0.8, 1., 1.2, 2.] {
            let settings = at(scale);
            // A message of your own inherits the chat's text size.
            assert_eq!(TextSize::Inherited.resolve(message, &settings), message);
            assert_eq!(code.resolve(message, &settings), (px(12.), px(19.)));
        }
        let small = TextSize::Label(LabelSize::Small);
        assert_eq!(small.resolve(message, &at(1.)), (px(12.), px(17.)));
        assert_eq!(small.resolve(message, &at(2.)), (px(24.), px(34.)));
    }

    #[test]
    fn selection_across_blocks_keeps_partial_ends_and_whole_middle() {
        let group =
            SelectionGroup::new("message", "До списка\nпункт\nlet x = 1;\nx += 1;\n".into());
        let intro = "До списка";
        let item = "пункт";
        let code = "let x = 1;\nx += 1;";
        let intro_start = group.append(intro);
        let item_start = group.append(item);
        let code_start = group.append(code);
        let range = intro_start + "До ".len()..code_start + "let x".len();

        assert_eq!(&group.text[range.clone()], "списка\nпункт\nlet x");
        assert_eq!(
            range_in_block(range.clone(), intro_start, intro.len()),
            "До ".len()..intro.len()
        );
        assert_eq!(
            range_in_block(range.clone(), item_start, item.len()),
            0..item.len()
        );
        assert_eq!(
            range_in_block(range, code_start, code.len()),
            0.."let x".len()
        );
    }

    #[test]
    fn streaming_keeps_appends_but_invalidates_shifted_selection() {
        let previous = "[x]\nabcdef\n";
        assert!(preserves_prefix(previous, "[x]\nabcdef more\n", 7));
        assert!(!preserves_prefix(previous, "x\nabcdef\n", 7));
        assert!(!preserves_prefix(previous, "x\nabcdef\n", 10));
        assert!(!preserves_prefix("[x][id] xxxxx x", "x xxxxx x", 9));
    }

    #[test]
    fn dragging_below_short_cell_stays_in_its_column() {
        let group = SelectionGroup::new("message", "left\nright\n".into());
        for (text, x, height) in [("left", 0., 10.), ("right", 100., 30.)] {
            group.blocks.borrow_mut().push(GroupBlock {
                start: group.append(text),
                len: text.len(),
                bounds: Bounds::new(point(px(x), px(0.)), size(px(100.), px(30.))),
                layout: Rc::new(TextLayout::new(Vec::new(), px(height))),
            });
        }
        assert_eq!(group.offset_for_position(point(px(20.), px(20.))), Some(4));
        assert_eq!(group.offset_for_position(point(px(120.), px(20.))), Some(5));
    }

    #[test]
    fn dragging_between_blocks_snaps_to_the_nearest_text_edge() {
        let group = SelectionGroup::new("message", "first\nsecond\n".into());
        let layout = Rc::new(TextLayout::new(Vec::new(), px(10.)));
        for (text, x, y) in [("first", 0., 0.), ("second", 20., 20.)] {
            group.blocks.borrow_mut().push(GroupBlock {
                start: group.append(text),
                len: text.len(),
                bounds: Bounds::new(point(px(x), px(y)), size(px(100.), px(10.))),
                layout: layout.clone(),
            });
        }

        assert_eq!(group.offset_for_position(point(px(1.), px(13.))), Some(5));
        assert_eq!(group.offset_for_position(point(px(1.), px(18.))), Some(6));
        assert_eq!(group.offset_for_position(point(px(1.), px(40.))), Some(12));
    }

    #[test]
    fn find_ignores_case_and_keeps_byte_ranges() {
        let needle =
            |text: &str| -> Vec<char> { text.chars().flat_map(char::to_lowercase).collect() };
        assert_eq!(
            find_matches("Foo foo FOO", &needle("foo")),
            [0..3, 4..7, 8..11]
        );
        assert_eq!(find_matches("aaaa", &needle("aa")), [0..2, 2..4]);
        assert_eq!(
            find_matches("Привет, ПРИВЕТ", &needle("привет")),
            [0..12, 14..26]
        );
        assert_eq!(
            find_matches("Straße", &needle("SSE")),
            Vec::<Range<usize>>::new()
        );
        assert_eq!(find_matches("abc", &needle("")), Vec::<Range<usize>>::new());
        assert_eq!(
            find_matches("ab", &needle("abc")),
            Vec::<Range<usize>>::new()
        );
    }

    #[test]
    fn file_links_resolve_like_paths() {
        let root = std::env::temp_dir().join(format!("pi-gpui-links-{}", std::process::id()));
        std::fs::create_dir_all(root.join("docs")).expect("dir");
        let file = root.join("docs/my cv.pdf");
        std::fs::write(&file, b"x").expect("file");

        assert_eq!(
            resolve_file_link("docs/my cv.pdf", Some(&root)),
            Some(file.clone())
        );
        assert_eq!(
            resolve_file_link("docs/my%20cv.pdf", Some(&root)),
            Some(file.clone())
        );
        let absolute = format!("file://{}", file.display()).replace(' ', "%20");
        assert_eq!(resolve_file_link(&absolute, None), Some(file.clone()));
        assert_eq!(
            resolve_file_link(&format!("{}:12", file.display()), None),
            Some(file.clone())
        );
        assert_eq!(
            resolve_file_link("docs/my cv.pdf#page=2", Some(&root)),
            Some(file)
        );
        assert_eq!(resolve_file_link("docs/missing.pdf", Some(&root)), None);

        std::fs::remove_dir_all(&root).ok();
    }
}

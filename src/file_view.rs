//! A read-only file tab: the file read in the background, shown as text with
//! syntax highlighting in a virtualized list, or as Markdown or an image.
//! SVG files also preview as an image, rendered from their source.

use std::io::{Cursor, Read as _};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use gpui::{
    AnyElement, App, Asset as _, Context, Entity, FocusHandle, Focusable, Hsla, KeyBinding,
    ListAlignment, ListOffset, ListState, Pixels, ScrollHandle, SharedString, Subscription, Task,
    TextRun, Window, actions, div, list, point, px,
};

use crate::hub::thousands;
use crate::markdown;
use crate::selectable::{SelectableText, SpanStyle, TextSelection};
use crate::ui::prelude::*;
use crate::ui::{AnimationTicker, SyntaxColors};

actions!(file_view, [CopySelection]);

const KEY_CONTEXT: &str = "FileView";
/// Larger files are not read into memory for the text view.
const MAX_TEXT_BYTES: u64 = 2 * 1024 * 1024;
/// Larger images are not decoded.
const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
/// A wider or taller picture does not fit a texture of gpui's atlas, and
/// decoding it would only take memory.
const MAX_PICTURE_SIDE: f32 = 16_384.;
/// gpui renders an SVG at twice its size (`SMOOTH_SVG_SCALE_FACTOR`).
const SVG_SCALE: f32 = 2.;
/// A longer line is shown as several rows, so a minified file lays out only
/// the rows on screen instead of one huge line.
const MAX_ROW_BYTES: usize = 2_000;
/// How often the file of the tab on screen is looked for changes on disk.
const WATCH_INTERVAL: Duration = Duration::from_secs(2);
/// Left and right padding of a text row.
const ROW_PADDING: f32 = 14.;
/// Space between the line numbers and the text.
const GUTTER_GAP: f32 = 10.;
/// Extra room beside the widest row when lines scroll sideways.
const UNWRAPPED_WIDTH_SLACK: f32 = 24.;

pub fn bind_keys(cx: &mut gpui::App) {
    cx.bind_keys([KeyBinding::new(
        &crate::keys::binding("cmd-c"),
        CopySelection,
        Some(KEY_CONTEXT),
    )]);
}

/// The size of a picture: its pixels for a raster image, or the size an SVG
/// declares at 1x (not the 2x gpui renders it at).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dimensions {
    width: f32,
    height: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Preview {
    Text(String),
    Binary,
    TooLarge {
        bytes: u64,
    },
    Failed(String),
    Image {
        frame: Arc<gpui::RenderImage>,
        dimensions: Dimensions,
    },
    ImageTooLarge,
    ImageFailed(String),
}

/// Text split into the rows of the list, with the syntax colors of each row
/// and the logical line the row starts.
#[derive(Default)]
struct TextRows {
    rows: Vec<SharedString>,
    spans: Vec<Vec<(Range<usize>, SpanStyle)>>,
    /// The 1-based logical line of the row, `None` on a continuation row of a
    /// line split for being longer than `MAX_ROW_BYTES`.
    line_numbers: Vec<Option<u32>>,
    line_count: usize,
    /// The row with the most monospace cells and its cell count, for the
    /// width of the text when lines do not wrap.
    widest_row: usize,
    widest_cells: usize,
}

impl TextRows {
    /// Splits and highlights `text`; slow for large files, so it runs in the
    /// background.
    fn new(text: &str, language: Option<&str>, colors: &SyntaxColors) -> Self {
        let (ranges, line_numbers) = row_ranges(text);
        let line_count = line_numbers.iter().flatten().count();
        let (widest_row, widest_cells) = ranges
            .iter()
            .map(|range| display_cells(&text[range.clone()]))
            .enumerate()
            .max_by_key(|&(_, cells)| cells)
            .unwrap_or((0, 0));
        let spans = match crate::highlight::highlight_uncached(text, language, colors) {
            Some(highlights) => row_spans(&ranges, &highlights)
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|(range, color)| {
                            (
                                range,
                                SpanStyle {
                                    color: Some(color),
                                    ..SpanStyle::default()
                                },
                            )
                        })
                        .collect()
                })
                .collect(),
            None => vec![Vec::new(); ranges.len()],
        };
        let rows = ranges
            .into_iter()
            .map(|range| SharedString::from(text[range].to_string()))
            .collect();
        Self {
            rows,
            spans,
            widest_row,
            widest_cells,
            line_numbers,
            line_count,
        }
    }
}

/// The line endings a text uses: LF, CRLF, or both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineEndings {
    Lf,
    CrLf,
    Mixed,
}

/// What the footer says about a text file, computed in the background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TextStats {
    lines: usize,
    /// Unicode scalar values, line endings included.
    characters: usize,
    endings: Option<LineEndings>,
}

impl TextStats {
    fn new(text: &str) -> Self {
        Self {
            lines: logical_lines(text),
            characters: text.chars().count(),
            endings: line_endings(text),
        }
    }
}

/// What tells whether a file changed on disk: its modification time and size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileStamp {
    modified: Option<SystemTime>,
    length: u64,
}

impl FileStamp {
    fn read(path: &Path) -> Option<Self> {
        let metadata = std::fs::metadata(path).ok()?;
        Some(Self {
            modified: metadata.modified().ok(),
            length: metadata.len(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
enum State {
    Loading,
    Text,
    Binary,
    TooLarge {
        bytes: u64,
    },
    Failed(String),
    Image {
        frame: Arc<gpui::RenderImage>,
        dimensions: Dimensions,
    },
    ImageTooLarge,
    ImageFailed(String),
}

pub struct FileView {
    path: PathBuf,
    state: State,
    text: SharedString,
    text_rows: TextRows,
    stats: Option<TextStats>,
    list: ListState,
    selection: Entity<TextSelection>,
    focus_handle: FocusHandle,
    generation: u64,
    /// Monotonic id of the newest file read; older reads are ignored.
    load_id: u64,
    /// A read is in flight: the watch waits for it instead of starting another.
    reading: bool,
    stamp: Option<FileStamp>,
    /// The tab is on screen; only then is the file watched.
    shown: bool,
    preview: bool,
    wrap: bool,
    /// Sideways scrolling of the text while lines do not wrap.
    h_scroll: ScrollHandle,
    /// Widths measured in the buffer font, kept until the text or the font changes.
    text_widths: Option<(TextWidthsKey, TextWidths)>,
    markdown_nodes: Vec<markdown::Node>,
    /// The Markdown preview: one row per top-level block.
    markdown_list: ListState,
    animation: AnimationTicker,
    _load: Task<()>,
    _highlight: Task<()>,
    _svg: Task<()>,
    _markdown: Task<()>,
    _watch: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl FileView {
    pub fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let link_base = path.parent().unwrap_or(Path::new("")).to_path_buf();
        let selection =
            cx.new(|_| TextSelection::new(focus_handle.clone()).with_link_base(link_base));
        let subscriptions = vec![
            cx.observe(&selection, |_, _, cx| cx.notify()),
            cx.observe_global::<crate::ui::Theme>(|this, cx| {
                this.rehighlight(cx);
                cx.notify();
            }),
            cx.observe_global::<crate::settings::Settings>(|_, cx| cx.notify()),
            cx.on_release(|this, cx| {
                if let State::Image { frame, .. } = &this.state {
                    let frame = frame.clone();
                    cx.drop_image(frame, None);
                }
            }),
        ];
        let preview = is_svg(&path);
        let mut this = Self {
            path,
            state: State::Loading,
            text: SharedString::default(),
            text_rows: TextRows::default(),
            stats: None,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            selection,
            focus_handle,
            generation: 0,
            load_id: 0,
            reading: false,
            stamp: None,
            shown: false,
            preview,
            wrap: true,
            h_scroll: ScrollHandle::new(),
            text_widths: None,
            markdown_nodes: Vec::new(),
            markdown_list: ListState::new(0, ListAlignment::Top, px(400.)),
            animation: AnimationTicker::default(),
            _load: Task::ready(()),
            _highlight: Task::ready(()),
            _svg: Task::ready(()),
            _markdown: Task::ready(()),
            _watch: Task::ready(()),
            _subscriptions: subscriptions,
        };
        this.request_read(true, cx);
        this
    }

    fn request_read(&mut self, show_loading: bool, cx: &mut Context<Self>) {
        self.load_id += 1;
        let load_id = self.load_id;
        self.reading = true;
        if show_loading {
            self.state = State::Loading;
        }
        let path = self.path.clone();
        let colors = cx.theme().colors.syntax;
        let load = cx.background_spawn(async move {
            let (stamp, preview) = read_with_stamp(&path);
            let (text_rows, stats) = match &preview {
                Preview::Text(text) => (
                    TextRows::new(text, language(&path), &colors),
                    Some(TextStats::new(text)),
                ),
                _ => (TextRows::default(), None),
            };
            (stamp, preview, text_rows, stats)
        });
        self._load = cx.spawn(async move |this, cx| {
            let (stamp, preview, text_rows, stats) = load.await;
            this.update(cx, |this, cx| {
                if !read_is_current(load_id, this.load_id) {
                    return;
                }
                this.reading = false;
                this.stamp = stamp;
                this.apply(preview, text_rows, stats, cx);
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    /// The hub calls this as the tab comes on screen or leaves it. The file is
    /// looked at right away and then every few seconds while on screen, so
    /// hidden tabs never wake the app.
    pub fn set_shown(&mut self, shown: bool, cx: &mut Context<Self>) {
        if self.shown == shown {
            return;
        }
        self.shown = shown;
        self._watch = if shown {
            self.watch(cx)
        } else {
            Task::ready(())
        };
    }

    fn watch(&self, cx: &mut Context<Self>) -> Task<()> {
        let path = self.path.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let check = cx.background_spawn({
                    let path = path.clone();
                    async move { FileStamp::read(&path) }
                });
                let stamp = check.await;
                let watched = this.update(cx, |this, cx| {
                    if !this.reading && stamp != this.stamp {
                        this.request_read(false, cx);
                    }
                });
                if watched.is_err() {
                    return;
                }
                cx.background_executor().timer(WATCH_INTERVAL).await;
            }
        })
    }

    fn apply(
        &mut self,
        preview: Preview,
        text_rows: TextRows,
        stats: Option<TextStats>,
        cx: &mut Context<Self>,
    ) {
        let scroll = self.list.logical_scroll_top();
        let previous_image = match &self.state {
            State::Image { frame, .. } => Some(frame.clone()),
            _ => None,
        };
        self.stats = stats;
        self.generation += 1;
        self._svg = Task::ready(());
        self._markdown = Task::ready(());
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        match preview {
            Preview::Text(text) => {
                self.text = SharedString::from(text);
                self.text_rows = text_rows;
                self.state = State::Text;
                self.list.reset(self.text_rows.rows.len());
                self.list.scroll_to(scroll);
                if self.preview && is_svg(&self.path) && !self.text_rows.rows.is_empty() {
                    self.render_svg(cx);
                } else if self.preview && is_markdown(&self.path) {
                    self.render_markdown(cx);
                }
            }
            Preview::Binary => {
                self.text = SharedString::default();
                self.text_rows = TextRows::default();
                self.state = State::Binary;
                self.list.reset(0);
            }
            Preview::TooLarge { bytes } => {
                self.text = SharedString::default();
                self.text_rows = TextRows::default();
                self.state = State::TooLarge { bytes };
                self.list.reset(0);
            }
            Preview::Failed(error) => {
                self.text = SharedString::default();
                self.text_rows = TextRows::default();
                self.state = State::Failed(error);
                self.list.reset(0);
            }
            Preview::Image { frame, dimensions } => {
                self.text = SharedString::default();
                self.text_rows = TextRows::default();
                self.state = State::Image { frame, dimensions };
                self.list.reset(0);
            }
            Preview::ImageTooLarge => {
                self.text = SharedString::default();
                self.text_rows = TextRows::default();
                self.state = State::ImageTooLarge;
                self.list.reset(0);
            }
            Preview::ImageFailed(error) => {
                self.text = SharedString::default();
                self.text_rows = TextRows::default();
                self.state = State::ImageFailed(error);
                self.list.reset(0);
            }
        }
        if let Some(frame) = previous_image {
            cx.drop_image(frame, None);
        }
    }

    /// Parses the Markdown and finds its pictures in the background; the
    /// loading view shows meanwhile.
    fn render_markdown(&mut self, cx: &mut Context<Self>) {
        let generation = self.generation;
        self.state = State::Loading;
        let text = self.text.clone();
        let base = self.path.parent().unwrap_or(Path::new("")).to_path_buf();
        self._markdown = cx.spawn(async move |this, cx| {
            let nodes = cx
                .background_spawn(async move {
                    let mut nodes = markdown::parse(text.as_ref());
                    markdown::resolve_images(&mut nodes, &mut |source| {
                        local_picture(&base, source)
                    });
                    nodes
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                // A reload keeps the place in the document.
                let scroll = this.markdown_list.logical_scroll_top();
                this.markdown_list.reset(nodes.len());
                this.markdown_list.scroll_to(scroll);
                this.markdown_nodes = nodes;
                this.state = State::Text;
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    /// Renders the SVG source in the background and shows the picture, or the
    /// error that stopped it; the source stays in `self.text` for Source view.
    fn render_svg(&mut self, cx: &mut Context<Self>) {
        let generation = self.generation;
        self.state = State::Loading;
        let source = self.text.clone();
        // GPUI's own image loader renders SVG with usvg at 2x and converts to
        // the BGRA texture format, with the right scale factor.
        let load = gpui::ImageAssetLoader::load(gpui::Resource::from(self.path.clone()), cx);
        self._svg = cx.spawn(async move |this, cx| {
            let state = cx
                .background_spawn(async move {
                    match svg_size(source.as_bytes()) {
                        Ok((width, height)) if !picture_fits(width, height) => State::ImageTooLarge,
                        Ok((width, height)) => match load.await {
                            Ok(frame) => State::Image {
                                frame,
                                // The SVG declares its size at 1x; svg_size is at gpui's 2x.
                                dimensions: Dimensions {
                                    width: width / SVG_SCALE,
                                    height: height / SVG_SCALE,
                                },
                            },
                            Err(error) => State::ImageFailed(error.to_string()),
                        },
                        Err(error) => State::ImageFailed(error),
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.state = state;
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    fn set_wrap(&mut self, wrap: bool, cx: &mut Context<Self>) {
        if self.wrap == wrap {
            return;
        }
        self.wrap = wrap;
        let top = self.list.logical_scroll_top();
        self.h_scroll.set_offset(point(px(0.), px(0.)));
        self.list.reset(self.text_rows.rows.len());
        self.list.scroll_to(ListOffset {
            item_ix: top.item_ix,
            offset_in_item: px(0.),
        });
        cx.notify();
    }

    /// The width of the line numbers and of the widest row in the buffer font.
    fn text_widths(&mut self, window: &Window, cx: &App) -> TextWidths {
        let settings = crate::settings::Settings::get(cx);
        let key = TextWidthsKey {
            generation: self.generation,
            font_size: px(settings.buffer_font_size),
            font_family: settings.buffer_font_family.clone(),
        };
        if let Some((cached, widths)) = &self.text_widths
            && *cached == key
        {
            return *widths;
        }
        // The font SelectableText uses for monospace text.
        let mut font = window.text_style().font();
        font.family = key.font_family.clone();
        let shape = |text: SharedString| {
            let run = TextRun {
                len: text.len(),
                font: font.clone(),
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(text, key.font_size, &[run], None)
                .width
        };
        let cell = shape(SharedString::new_static("m"));
        let widest_row = self
            .text_rows
            .rows
            .get(self.text_rows.widest_row)
            .cloned()
            .filter(|row| !row.is_empty())
            .map_or(px(0.), shape);
        let widths = TextWidths {
            gutter: cell * gutter_digits(self.text_rows.line_count),
            // The cell count catches rows that are wider than the one measured.
            text: widest_row.max(cell * self.text_rows.widest_cells),
        };
        self.text_widths = Some((key, widths));
        widths
    }

    fn set_preview(&mut self, preview: bool, cx: &mut Context<Self>) {
        if self.preview == preview {
            return;
        }
        self.preview = preview;
        self._svg = Task::ready(());
        self._markdown = Task::ready(());
        self.generation += 1;
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        match &self.state {
            State::Image { frame, .. } => {
                let frame = frame.clone();
                self.state = State::Text;
                cx.drop_image(frame, None);
            }
            State::ImageFailed(_) | State::ImageTooLarge if is_svg(&self.path) => {
                self.state = State::Text;
            }
            State::Loading if is_svg(&self.path) || is_markdown(&self.path) => {
                self.state = State::Text;
            }
            _ => {}
        }
        if preview {
            if is_svg(&self.path) && !self.text_rows.rows.is_empty() {
                self.render_svg(cx);
            } else if is_markdown(&self.path) {
                self.render_markdown(cx);
            }
        }
        cx.notify();
    }

    /// Colors the text again for a new theme, in the background.
    fn rehighlight(&mut self, cx: &mut Context<Self>) {
        if self.text.is_empty() {
            return;
        }
        let load_id = self.load_id;
        let text = self.text.clone();
        let path = self.path.clone();
        let colors = cx.theme().colors.syntax;
        self._highlight = cx.spawn(async move |this, cx| {
            let text_rows = cx
                .background_spawn(
                    async move { TextRows::new(text.as_ref(), language(&path), &colors) },
                )
                .await;
            this.update(cx, |this, cx| {
                // A newer read brings its own colors.
                if this.load_id == load_id {
                    this.text_rows = text_rows;
                    cx.notify();
                }
            })
            .ok();
        });
    }

    fn copy_selection(&mut self, _: &CopySelection, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.selection.read(cx).selected_text() {
            crate::platform::write_clipboard(cx, text);
        }
    }

    fn render_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let path = self.path.clone();
        let preview_toggle = (is_markdown(&self.path) || is_svg(&self.path)).then(|| {
            h_flex()
                .gap(px(2.))
                .child(
                    Button::new("file-preview-toggle", t!("file-preview"))
                        .size(ButtonSize::Compact)
                        .toggle_state(self.preview)
                        .on_click(cx.listener(|this, _, _, cx| this.set_preview(true, cx))),
                )
                .child(
                    Button::new("file-source-toggle", t!("file-source"))
                        .size(ButtonSize::Compact)
                        .toggle_state(!self.preview)
                        .on_click(cx.listener(|this, _, _, cx| this.set_preview(false, cx))),
                )
        });
        let wrap_toggle = (matches!(self.state, State::Text)
            && !self.text_rows.rows.is_empty()
            && !(is_markdown(&self.path) && self.preview))
            .then(|| {
                Button::new("file-wrap-toggle", t!("file-wrap"))
                    .size(ButtonSize::Compact)
                    .toggle_state(self.wrap)
                    .tooltip(Tooltip::text(if self.wrap {
                        t!("file-wrap-hint-on")
                    } else {
                        t!("file-wrap-hint-off")
                    }))
                    .on_click(cx.listener(|this, _, _, cx| this.set_wrap(!this.wrap, cx)))
            });
        h_flex()
            .flex_none()
            .h(ui_px(34., cx))
            .px(px(12.))
            .gap(px(8.))
            .border_b_1()
            .border_color(colors.border_variant)
            .bg(colors.panel_background)
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(crate::sessions::display_path(&self.path))
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .truncate(),
                ),
            )
            .children(preview_toggle)
            .children(wrap_toggle)
            .child(
                Button::new("file-open-in-editor", t!("files-open-in-editor"))
                    .icon(IconName::File)
                    .on_click(move |_, _, _| crate::platform::open_in_editor(&path)),
            )
            .into_any_element()
    }

    fn render_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let wrap = self.wrap;
        let widths = match self.state {
            State::Text => self.text_widths(window, cx),
            _ => TextWidths::default(),
        };
        match &self.state {
            State::Loading => v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .child(Spinner::new().size(IconSize::Large).color(Color::Muted))
                .child(LoadingLabel::new(t!("file-loading")))
                .into_any_element(),
            State::Binary => message(t!("file-binary")),
            State::TooLarge { .. } => message(t!(
                "file-too-large",
                megabytes = if crate::attachments::is_image(&self.path) {
                    MAX_IMAGE_BYTES
                } else {
                    MAX_TEXT_BYTES
                } / (1024 * 1024)
            )),
            State::Failed(error) => message(t!("file-read-failed", error = error)),
            State::ImageTooLarge => message(t!("file-image-too-large")),
            State::ImageFailed(error) => message(t!("file-image-failed", error = error)),
            // At its own size, made smaller to fit, never larger.
            State::Image { frame, .. } => div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(12.))
                .child(
                    gpui::img(gpui::ImageSource::Render(frame.clone()))
                        .max_w_full()
                        .max_h_full()
                        .object_fit(gpui::ObjectFit::Contain),
                )
                .into_any_element(),
            State::Text if self.text_rows.rows.is_empty() => message(t!("file-empty")),
            State::Text if is_markdown(&self.path) && self.preview => {
                let blocks = list(
                    self.markdown_list.clone(),
                    cx.processor(move |this, index: usize, window, cx| {
                        div()
                            .px(px(16.))
                            .child(markdown::render_node(
                                &format!("file-md:{}", this.generation),
                                &this.markdown_nodes,
                                index,
                                &this.selection,
                                window,
                                cx,
                            ))
                            .into_any_element()
                    }),
                )
                .size_full()
                .py(px(12.));
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(blocks)
                    .child(Scrollbar::new(
                        "file-markdown-scrollbar",
                        self.markdown_list.clone(),
                    ))
                    .into_any_element()
            }
            State::Text => {
                let settings = crate::settings::Settings::get(cx);
                let font_size = px(settings.buffer_font_size);
                let line_height = px(settings.buffer_line_height());
                let font_family = settings.buffer_font_family.clone();
                let gutter_color = cx.theme().colors.text_placeholder;
                let gutter_background = cx.theme().colors.editor_background;
                let gutter_digits = gutter_digits(self.text_rows.line_count);
                // Padding, numbers and the gap before the text.
                let gutter_width = px(ROW_PADDING + GUTTER_GAP) + widths.gutter;
                let lines = list(
                    self.list.clone(),
                    cx.processor(move |this, index: usize, _, _| {
                        let line = this.text_rows.rows.get(index).cloned().unwrap_or_default();
                        let spans = this.text_rows.spans.get(index).cloned().unwrap_or_default();
                        let text = if line.is_empty() {
                            SharedString::new_static(" ")
                        } else {
                            line
                        };
                        let text = SelectableText::new(
                            SharedString::from(format!("file:{}:{}", this.generation, index)),
                            text,
                            &this.selection,
                        )
                        .text_size(font_size, line_height)
                        .monospace()
                        .spans(spans);
                        let number = match this.text_rows.line_numbers.get(index).copied().flatten()
                        {
                            Some(number) => format!("{number:>gutter_digits$}"),
                            None => String::new(),
                        };
                        // The numbers stay in place while the text scrolls sideways
                        // under them, as in an editor.
                        let scrolled = if wrap {
                            px(0.)
                        } else {
                            -this.h_scroll.offset().x
                        };
                        div()
                            .relative()
                            .pl(gutter_width)
                            .pr(px(ROW_PADDING))
                            .child(if wrap { text } else { text.no_wrap() })
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(scrolled)
                                    .w(gutter_width)
                                    .pl(px(ROW_PADDING))
                                    .bg(gutter_background)
                                    .block_mouse_except_scroll()
                                    .font_family(font_family.clone())
                                    .text_size(font_size)
                                    .line_height(line_height)
                                    .text_color(gutter_color)
                                    .child(number),
                            )
                            .into_any_element()
                    }),
                )
                .size_full()
                .py(px(8.));
                if wrap {
                    div()
                        .relative()
                        .flex_1()
                        .min_h(px(0.))
                        .child(lines)
                        .child(Scrollbar::new("file-view-scrollbar", self.list.clone()))
                        .into_any_element()
                } else {
                    let unwrapped_width =
                        gutter_width + widths.text + px(ROW_PADDING + UNWRAPPED_WIDTH_SLACK);
                    let mut scroller = div()
                        .id("file-view-scroll")
                        .size_full()
                        .overflow_x_scroll()
                        .track_scroll(&self.h_scroll)
                        .child(div().h_full().min_w(unwrapped_width).child(lines));
                    // Vertical wheel scrolling must keep moving the list.
                    scroller.style().restrict_scroll_to_axis = Some(true);
                    div()
                        .relative()
                        .flex_1()
                        .min_h(px(0.))
                        .child(scroller)
                        .child(Scrollbar::new("file-view-scrollbar", self.list.clone()))
                        .into_any_element()
                }
            }
        }
    }

    /// The facts the footer shows, empty while there is nothing to say yet.
    fn footer_facts(&self) -> Vec<String> {
        let size = self.stamp.map(|stamp| format_size(stamp.length));
        match &self.state {
            State::Loading | State::Failed(_) | State::ImageFailed(_) => Vec::new(),
            State::Binary | State::ImageTooLarge => size.into_iter().collect(),
            State::TooLarge { bytes } => vec![format_size(*bytes)],
            State::Image { dimensions, .. } => {
                let mut facts: Vec<String> = size.into_iter().collect();
                facts.push(format_dimensions(*dimensions));
                facts
            }
            State::Text => {
                let mut facts: Vec<String> = size.into_iter().collect();
                // A Markdown or SVG preview shows no text statistics.
                if self.preview && (is_markdown(&self.path) || is_svg(&self.path)) {
                    return facts;
                }
                let Some(stats) = self.stats.filter(|stats| stats.lines > 0) else {
                    return facts;
                };
                facts.push(t!(
                    "file-status-lines",
                    count = stats.lines,
                    shown = thousands(stats.lines)
                ));
                facts.push(t!(
                    "file-status-chars",
                    count = stats.characters,
                    shown = thousands(stats.characters)
                ));
                match stats.endings {
                    Some(LineEndings::Lf) => facts.push("LF".to_string()),
                    Some(LineEndings::CrLf) => facts.push("CRLF".to_string()),
                    Some(LineEndings::Mixed) => facts.push(t!("file-status-eol-mixed")),
                    None => {}
                }
                facts
            }
        }
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let facts = self.footer_facts();
        if facts.is_empty() {
            return None;
        }
        let colors = cx.theme().colors.clone();
        Some(
            h_flex()
                .flex_none()
                .h(ui_px(24., cx))
                .px(px(12.))
                .items_center()
                .border_t_1()
                .border_color(colors.border_variant)
                .bg(colors.panel_background)
                .child(
                    Label::new(facts.join(" · "))
                        .size(LabelSize::XSmall)
                        .color(Color::Placeholder),
                )
                .into_any_element(),
        )
    }
}

fn message(text: String) -> AnyElement {
    v_flex()
        .flex_1()
        .items_center()
        .justify_center()
        .px(px(24.))
        .child(
            div().text_center().child(
                Label::new(text)
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
            ),
        )
        .into_any_element()
}

impl Focusable for FileView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for FileView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        self.animation
            .set_active(matches!(self.state, State::Loading), cx);
        v_flex()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::copy_selection))
            .size_full()
            .text_color(colors.text)
            .child(self.render_toolbar(cx))
            .child(self.render_body(window, cx))
            .children(self.render_footer(cx))
    }
}

/// Whether a read started under `request` is still the newest one.
fn read_is_current(request: u64, latest: u64) -> bool {
    request == latest
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(extension.to_ascii_lowercase().as_str(), "md" | "markdown")
        })
}

fn is_svg(path: &Path) -> bool {
    crate::attachments::is_svg(path)
}

/// The syntax `crate::highlight` looks up for the file: its extension.
fn language(path: &Path) -> Option<&str> {
    path.extension().and_then(|extension| extension.to_str())
}

/// The file's stamp before reading it, and what the viewer shows of it.
fn read_with_stamp(path: &Path) -> (Option<FileStamp>, Preview) {
    let stamp = FileStamp::read(path);
    (stamp, read_preview(path))
}

/// What the viewer shows of a file read in the background.
fn read_preview(path: &Path) -> Preview {
    // Opening a FIFO or a device could block the reading thread for good.
    match std::fs::metadata(path) {
        Ok(metadata) if !metadata.is_file() => {
            return Preview::Failed("not a regular file".to_string());
        }
        Ok(_) => {}
        Err(error) => return Preview::Failed(error.to_string()),
    }
    if crate::attachments::is_image(path) {
        return read_image(path);
    }
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) => return Preview::Failed(error.to_string()),
    };
    let length = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => return Preview::Failed(error.to_string()),
    };
    if length > MAX_TEXT_BYTES {
        return Preview::TooLarge { bytes: length };
    }
    let mut bytes = Vec::with_capacity(length as usize);
    if let Err(error) = file.take(MAX_TEXT_BYTES + 1).read_to_end(&mut bytes) {
        return Preview::Failed(error.to_string());
    }
    if bytes.len() as u64 > MAX_TEXT_BYTES {
        return Preview::TooLarge {
            bytes: bytes.len() as u64,
        };
    }
    if bytes.contains(&0) {
        return Preview::Binary;
    }
    Preview::Text(String::from_utf8_lossy(&bytes).into_owned())
}

fn read_image(path: &Path) -> Preview {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) => return Preview::Failed(error.to_string()),
    };
    let length = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => return Preview::Failed(error.to_string()),
    };
    if length > MAX_IMAGE_BYTES {
        return Preview::TooLarge { bytes: length };
    }
    let mut bytes = Vec::with_capacity(length as usize);
    if let Err(error) = file.take(MAX_IMAGE_BYTES + 1).read_to_end(&mut bytes) {
        return Preview::Failed(error.to_string());
    }
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Preview::TooLarge {
            bytes: bytes.len() as u64,
        };
    }
    let reader = |bytes| image::ImageReader::new(Cursor::new(bytes)).with_guessed_format();
    // The header tells the size, before any pixels are decoded.
    let (width, height) = match reader(&bytes).map(|reader| reader.into_dimensions()) {
        Ok(Ok((width, height))) if !picture_fits(width as f32, height as f32) => {
            return Preview::ImageTooLarge;
        }
        Ok(Ok((width, height))) => (width, height),
        Ok(Err(error)) => return Preview::ImageFailed(error.to_string()),
        Err(error) => return Preview::ImageFailed(error.to_string()),
    };
    let decoded = match reader(&bytes).map(|reader| reader.decode()) {
        Ok(Ok(decoded)) => decoded,
        Ok(Err(error)) => return Preview::ImageFailed(error.to_string()),
        Err(error) => return Preview::ImageFailed(error.to_string()),
    };
    let mut pixels = decoded.into_rgba8();
    // GPUI textures are BGRA.
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Preview::Image {
        frame: Arc::new(gpui::RenderImage::new(vec![image::Frame::new(pixels)])),
        dimensions: Dimensions {
            width: width as f32,
            height: height as f32,
        },
    }
}

/// Whether a picture of this many pixels can be shown.
fn picture_fits(width: f32, height: f32) -> bool {
    width <= MAX_PICTURE_SIDE && height <= MAX_PICTURE_SIDE
}

/// The size in pixels gpui renders an SVG at. An SVG declares any size it
/// likes, and rendering a huge one would allocate gigabytes.
fn svg_size(source: &[u8]) -> Result<(f32, f32), String> {
    let tree = usvg::Tree::from_data(source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    let size = tree.size();
    Ok((size.width() * SVG_SCALE, size.height() * SVG_SCALE))
}

/// The picture a Markdown image in a document in `base` shows: a local
/// raster image or SVG small enough to show. Links to the web stay links.
fn local_picture(base: &Path, source: &str) -> Option<PathBuf> {
    let source = source.trim();
    if source.is_empty() || has_url_scheme(source) {
        return None;
    }
    // An absolute `source` replaces `base`.
    let path = base.join(source).canonicalize().ok()?;
    let metadata = std::fs::metadata(&path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let fits = if is_svg(&path) {
        metadata.len() <= MAX_TEXT_BYTES
            && std::fs::read(&path)
                .ok()
                .and_then(|source| svg_size(&source).ok())
                .is_some_and(|(width, height)| picture_fits(width, height))
    } else if crate::attachments::is_image(&path) {
        metadata.len() <= MAX_IMAGE_BYTES
            && image::image_dimensions(&path)
                .is_ok_and(|(width, height)| picture_fits(width as f32, height as f32))
    } else {
        false
    };
    fits.then_some(path)
}

/// The unit a file size is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SizeUnit {
    Bytes,
    Kilobytes,
    Megabytes,
    Gigabytes,
}

/// A byte count as shown in the footer: `512 B`, `1.5 KB`, `2 MB`.
fn format_size(bytes: u64) -> String {
    let (size, unit) = size_in_units(bytes);
    match unit {
        SizeUnit::Bytes => t!("file-status-bytes", size = size),
        SizeUnit::Kilobytes => t!("file-status-kilobytes", size = size),
        SizeUnit::Megabytes => t!("file-status-megabytes", size = size),
        SizeUnit::Gigabytes => t!("file-status-gigabytes", size = size),
    }
}

/// A byte count in the largest unit it reaches: kilobytes and up are 1024
/// bytes, with one decimal unless it is whole.
fn size_in_units(bytes: u64) -> (String, SizeUnit) {
    if bytes < 1024 {
        return (bytes.to_string(), SizeUnit::Bytes);
    }
    let mut value = bytes as f64 / 1024.;
    let mut unit = SizeUnit::Kilobytes;
    for next in [SizeUnit::Megabytes, SizeUnit::Gigabytes] {
        // Compared as shown, so 1023.99 KB reads 1 MB and not 1024 KB.
        if tenths(value) < 1024. {
            break;
        }
        value /= 1024.;
        unit = next;
    }
    (one_decimal(value), unit)
}

fn tenths(value: f64) -> f64 {
    (value * 10.).round() / 10.
}

/// `2`, or `1.5` when the value is not whole after rounding to tenths.
fn one_decimal(value: f64) -> String {
    let rounded = tenths(value);
    if rounded.fract() == 0. {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

/// `1920 × 1080`, or `4.5 × 2` when a dimension is fractional.
fn format_dimensions(dimensions: Dimensions) -> String {
    format!(
        "{} × {}",
        one_decimal(f64::from(dimensions.width)),
        one_decimal(f64::from(dimensions.height))
    )
}

/// The logical lines of a text: a trailing newline ends the last line instead
/// of starting an empty one; an empty text has none.
fn logical_lines(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let newlines = text.bytes().filter(|&byte| byte == b'\n').count();
    newlines + usize::from(!text.ends_with('\n'))
}

/// The line endings of a text, `None` when it has no newline.
fn line_endings(text: &str) -> Option<LineEndings> {
    let bytes = text.as_bytes();
    let mut lf = false;
    let mut crlf = false;
    for (index, &byte) in bytes.iter().enumerate() {
        if byte != b'\n' {
            continue;
        }
        if index > 0 && bytes[index - 1] == b'\r' {
            crlf = true;
        } else {
            lf = true;
        }
        if lf && crlf {
            return Some(LineEndings::Mixed);
        }
    }
    match (lf, crlf) {
        (true, false) => Some(LineEndings::Lf),
        (false, true) => Some(LineEndings::CrLf),
        _ => None,
    }
}

/// `https://…`, `data:…` and other scheme links are never local paths.
fn has_url_scheme(source: &str) -> bool {
    let Some((scheme, _)) = source.split_once(':') else {
        return false;
    };
    // A Windows drive letter (`C:\…`) is one character.
    if scheme.len() <= 1 || scheme.contains(['/', '\\']) {
        return false;
    }
    scheme
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "+.-_".contains(character))
}

/// The rows of the text view as byte ranges of `text`: a line without its
/// line ending, or a piece of `MAX_ROW_BYTES` of a longer one. A trailing
/// newline ends the last line instead of starting an empty one. Alongside
/// each row is the 1-based logical line it starts (`None` on a continuation
/// row of a long line).
fn row_ranges(text: &str) -> (Vec<Range<usize>>, Vec<Option<u32>>) {
    let mut rows = Vec::new();
    let mut line_numbers = Vec::new();
    let mut line_start = 0;
    let mut line_number = 0u32;
    while line_start < text.len() {
        line_number += 1;
        let newline = text[line_start..]
            .find('\n')
            .map_or(text.len(), |offset| line_start + offset);
        let line_end = if text[line_start..newline].ends_with('\r') {
            newline - 1
        } else {
            newline
        };
        let mut start = line_start;
        let mut continuation = false;
        loop {
            let mut end = (start + MAX_ROW_BYTES).min(line_end);
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            rows.push(start..end);
            line_numbers.push((!continuation).then_some(line_number));
            if end >= line_end {
                break;
            }
            start = end;
            continuation = true;
        }
        line_start = newline + 1;
    }
    (rows, line_numbers)
}

/// What the text widths were measured for.
#[derive(Clone, PartialEq)]
struct TextWidthsKey {
    generation: u64,
    font_size: Pixels,
    font_family: SharedString,
}

/// Widths of the text view in the buffer font.
#[derive(Clone, Copy, Default)]
struct TextWidths {
    /// The line numbers, without the padding around them.
    gutter: Pixels,
    /// The widest row when lines do not wrap.
    text: Pixels,
}

/// How many digits the line numbers of `line_count` lines take.
fn gutter_digits(line_count: usize) -> usize {
    line_count.max(1).to_string().len()
}

/// About how many monospace cells a row takes, to find the widest one: a tab
/// is four, an East Asian wide character (CJK, Hangul, fullwidth forms,
/// emoji) two, a control character none, any other character one.
fn display_cells(text: &str) -> usize {
    text.chars()
        .map(|character| match character {
            '\t' => 4,
            character if character.is_control() => 0,
            character if is_wide(character) => 2,
            _ => 1,
        })
        .sum()
}

/// Characters that take two cells in a monospace font, by the main blocks of
/// Unicode's East Asian Width "W" and "F".
fn is_wide(character: char) -> bool {
    matches!(
        u32::from(character),
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1F64F
            | 0x1F900..=0x1F9FF
            | 0x20000..=0x3FFFD
    )
}

/// The syntax color ranges of each row, relative to that row. `spans` are
/// sorted and do not overlap.
fn row_spans(
    rows: &[Range<usize>],
    spans: &[(Range<usize>, Hsla)],
) -> Vec<Vec<(Range<usize>, Hsla)>> {
    rows.iter()
        .map(|row| {
            let first = spans.partition_point(|(range, _)| range.end <= row.start);
            spans[first..]
                .iter()
                .take_while(|(range, _)| range.start < row.end)
                .map(|(range, color)| {
                    (
                        range.start.max(row.start) - row.start..range.end.min(row.end) - row.start,
                        *color,
                    )
                })
                .filter(|(range, _)| !range.is_empty())
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let directory = std::env::temp_dir().join(format!(
            "pi-gpui-view-{}-{nanos}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn preview_reads_text_and_rejects_binary_and_large_files() {
        let directory = temp_dir("preview");
        let text = directory.join("notes.txt");
        std::fs::write(&text, "hello\nworld\n").unwrap();
        assert_eq!(read_preview(&text), Preview::Text("hello\nworld\n".into()));
        let binary = directory.join("image.bin");
        std::fs::write(&binary, b"abc\0def").unwrap();
        assert_eq!(read_preview(&binary), Preview::Binary);
        let big = directory.join("big.txt");
        std::fs::write(&big, vec![b'a'; (MAX_TEXT_BYTES + 1) as usize]).unwrap();
        assert_eq!(
            read_preview(&big),
            Preview::TooLarge {
                bytes: MAX_TEXT_BYTES + 1
            }
        );
        let svg = directory.join("icon.svg");
        let source =
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"4\" height=\"4\"/></svg>\n";
        std::fs::write(&svg, source).unwrap();
        assert_eq!(read_preview(&svg), Preview::Text(source.into()));
        assert!(matches!(
            read_preview(&directory.join("missing.txt")),
            Preview::Failed(_)
        ));
        // Not opened: a FIFO there would block the reading thread.
        assert_eq!(
            read_preview(&directory),
            Preview::Failed("not a regular file".into())
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn odd_text_files_read_without_panics() {
        let directory = temp_dir("odd");
        let cases: [(&str, &[u8], &[&str]); 4] = [
            ("empty.txt", b"", &[]),
            ("no-newline.txt", b"one\ntwo", &["one", "two"]),
            ("crlf.txt", b"one\r\ntwo\r\n", &["one", "two"]),
            ("latin1.txt", b"caf\xe9\n", &["caf\u{fffd}"]),
        ];
        for (name, bytes, rows) in cases {
            let file = directory.join(name);
            std::fs::write(&file, bytes).unwrap();
            let Preview::Text(text) = read_preview(&file) else {
                panic!("{name} is not text");
            };
            let text_rows = TextRows::new(&text, Some("txt"), &SyntaxColors::github_dark());
            assert_eq!(text_rows.rows, rows.to_vec(), "{name}");
            assert_eq!(text_rows.spans.len(), rows.len(), "{name}");
        }
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn pictures_too_large_for_a_texture_are_not_decoded() {
        let directory = temp_dir("pictures");
        let wide = directory.join("wide.png");
        image::RgbaImage::new(MAX_PICTURE_SIDE as u32 + 1, 1)
            .save(&wide)
            .unwrap();
        assert_eq!(read_preview(&wide), Preview::ImageTooLarge);
        let small = directory.join("small.png");
        image::RgbaImage::new(3, 2).save(&small).unwrap();
        match read_preview(&small) {
            Preview::Image { dimensions, .. } => assert_eq!(
                dimensions,
                Dimensions {
                    width: 3.,
                    height: 2.,
                }
            ),
            other => panic!("{other:?}"),
        }

        let svg = |size: u32| {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\"/>"
            )
        };
        assert_eq!(svg_size(svg(64).as_bytes()), Ok((128., 128.)));
        let (width, height) = svg_size(svg(200_000).as_bytes()).unwrap();
        assert!(!picture_fits(width, height));
        assert!(svg_size(b"not svg").is_err());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn markdown_shows_only_local_pictures_that_fit() {
        let directory = temp_dir("markdown");
        let png = directory.join("cat.png");
        image::RgbaImage::new(2, 2).save(&png).unwrap();
        let svg = directory.join("icon.svg");
        std::fs::write(
            &svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"/>",
        )
        .unwrap();
        let huge = directory.join("huge.svg");
        std::fs::write(
            &huge,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90000\" height=\"8\"/>",
        )
        .unwrap();
        std::fs::write(directory.join("notes.txt"), b"x").unwrap();
        assert_eq!(
            local_picture(&directory, "https://example.com/cat.png"),
            None
        );
        assert_eq!(
            local_picture(&directory, "data:image/png;base64,AAAA"),
            None
        );
        assert_eq!(local_picture(&directory, "notes.txt"), None);
        assert_eq!(local_picture(&directory, "missing.png"), None);
        assert_eq!(local_picture(&directory, "huge.svg"), None);
        assert_eq!(
            local_picture(&directory, "cat.png"),
            Some(png.canonicalize().unwrap())
        );
        assert_eq!(
            local_picture(&directory, " icon.svg "),
            Some(svg.canonicalize().unwrap())
        );
        assert_eq!(
            local_picture(Path::new("/elsewhere"), &png.display().to_string()),
            Some(png.canonicalize().unwrap())
        );
        assert!(!has_url_scheme("C:\\pictures\\cat.png"));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn stamp_changes_with_the_file_on_disk() {
        let directory = temp_dir("stamp");
        let file = directory.join("log.txt");
        std::fs::write(&file, "one").unwrap();
        let first = FileStamp::read(&file).unwrap();
        std::fs::write(&file, "one two").unwrap();
        let second = FileStamp::read(&file).unwrap();
        assert_ne!(first, second);
        let _ = std::fs::remove_file(&file);
        assert_eq!(FileStamp::read(&file), None);
        assert_ne!(FileStamp::read(&file), Some(second));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn bytes_are_shown_in_readable_units() {
        let size = size_in_units;
        let shown = |size: &str, unit| (size.to_string(), unit);
        assert_eq!(size(0), shown("0", SizeUnit::Bytes));
        assert_eq!(size(512), shown("512", SizeUnit::Bytes));
        assert_eq!(size(1023), shown("1023", SizeUnit::Bytes));
        assert_eq!(size(1024), shown("1", SizeUnit::Kilobytes));
        assert_eq!(size(1536), shown("1.5", SizeUnit::Kilobytes));
        assert_eq!(size(12 * 1024), shown("12", SizeUnit::Kilobytes));
        assert_eq!(size(2 * 1024 * 1024), shown("2", SizeUnit::Megabytes));
        assert_eq!(
            size(1024 * 1024 + 512 * 1024),
            shown("1.5", SizeUnit::Megabytes)
        );
        assert_eq!(size(1024 * 1024 - 1), shown("1", SizeUnit::Megabytes));
        assert_eq!(size(1024 * 1024 * 1024), shown("1", SizeUnit::Gigabytes));
    }

    #[test]
    fn line_endings_and_text_stats_are_told_apart() {
        assert_eq!(line_endings(""), None);
        assert_eq!(line_endings("one line"), None);
        assert_eq!(line_endings("a\nb\n"), Some(LineEndings::Lf));
        assert_eq!(line_endings("a\r\nb\r\n"), Some(LineEndings::CrLf));
        assert_eq!(line_endings("a\r\nb\n"), Some(LineEndings::Mixed));
        assert_eq!(line_endings("a\r\n\r\nb"), Some(LineEndings::CrLf));
        assert_eq!(logical_lines(""), 0);
        assert_eq!(logical_lines("\n"), 1);
        assert_eq!(logical_lines("a"), 1);
        assert_eq!(logical_lines("a\n"), 1);
        assert_eq!(logical_lines("a\r\nb"), 2);
        let stats = TextStats::new("one\r\ntwo\r\n");
        assert_eq!(stats.lines, 2);
        assert_eq!(stats.characters, 10);
        assert_eq!(stats.endings, Some(LineEndings::CrLf));
        assert_eq!(TextStats::new("").lines, 0);
        assert_eq!(TextStats::new("a\n").characters, 2);
    }

    #[test]
    fn dimensions_are_shown_for_pictures() {
        assert_eq!(
            format_dimensions(Dimensions {
                width: 1920.,
                height: 1080.,
            }),
            "1920 × 1080"
        );
        assert_eq!(
            format_dimensions(Dimensions {
                width: 4.5,
                height: 2.,
            }),
            "4.5 × 2"
        );
    }

    #[test]
    fn older_reads_are_stale() {
        assert!(read_is_current(3, 3));
        assert!(!read_is_current(2, 3));
    }

    #[test]
    fn rows_ignore_line_endings_and_the_last_newline() {
        let rows = |text: &str| -> Vec<String> {
            row_ranges(text)
                .0
                .into_iter()
                .map(|range| text[range].to_string())
                .collect()
        };
        assert_eq!(rows(""), Vec::<String>::new());
        assert_eq!(rows("a\nb\n"), ["a", "b"]);
        assert_eq!(rows("a\r\nb\r\n"), ["a", "b"]);
        assert_eq!(rows("\n"), [""]);
        assert_eq!(rows("a\n\nb"), ["a", "", "b"]);
        assert_eq!(rows("a\n\n"), ["a", ""]);
    }

    #[test]
    fn long_lines_split_into_rows_on_character_boundaries() {
        // "é" is two bytes: the first row cannot end inside the last one.
        let line = format!("{}é{}", "a".repeat(MAX_ROW_BYTES - 1), "b".repeat(10));
        let text = format!("{line}\nnext");
        let rows = row_ranges(&text).0;
        assert_eq!(
            rows,
            [
                0..MAX_ROW_BYTES - 1,
                MAX_ROW_BYTES - 1..line.len(),
                line.len() + 1..text.len()
            ]
        );
        let huge = "x".repeat(MAX_ROW_BYTES * 3 + 5);
        assert_eq!(row_ranges(&huge).0.len(), 4);
    }

    #[test]
    fn rows_know_the_logical_line_they_start() {
        let numbers = |text: &str| row_ranges(text).1;
        assert_eq!(numbers(""), Vec::<Option<u32>>::new());
        assert_eq!(numbers("a\nb\n"), [Some(1), Some(2)]);
        assert_eq!(numbers("a\r\nb\r\n"), [Some(1), Some(2)]);
        assert_eq!(numbers("\n"), [Some(1)]);
        assert_eq!(numbers("a\n\nb"), [Some(1), Some(2), Some(3)]);
        let long = "x".repeat(MAX_ROW_BYTES + 1);
        let text = format!("first\n{long}\nlast");
        assert_eq!(numbers(&text), [Some(1), Some(2), None, Some(3)]);
        let rows = TextRows::new(&text, Some("txt"), &SyntaxColors::github_dark());
        assert_eq!(rows.line_numbers, [Some(1), Some(2), None, Some(3)]);
        assert_eq!(rows.line_count, 3);
    }

    #[test]
    fn widest_row_is_the_one_with_the_most_cells() {
        let colors = SyntaxColors::github_dark();
        assert_eq!(display_cells("hello"), 5);
        assert_eq!(display_cells("a\tb"), 6);
        assert_eq!(display_cells("日本語"), 6);
        assert_eq!(display_cells("한글"), 4);
        // Cyrillic and accented letters take one cell, like ASCII.
        assert_eq!(display_cells("привет"), 6);
        assert_eq!(display_cells("café"), 4);
        let rows = TextRows::new("ab\n\tindented\n", None, &colors);
        assert_eq!((rows.widest_row, rows.widest_cells), (1, 12));
        // A long Russian comment is narrower than a longer line of code.
        let rows = TextRows::new(
            &format!("// {}\n{}\n", "ж".repeat(30), "x".repeat(40)),
            None,
            &colors,
        );
        assert_eq!((rows.widest_row, rows.widest_cells), (1, 40));
        let long = "x".repeat(MAX_ROW_BYTES + 10);
        let rows = TextRows::new(&long, None, &colors);
        assert_eq!(rows.rows.len(), 2);
        assert_eq!((rows.widest_row, rows.widest_cells), (0, MAX_ROW_BYTES));
        let cjk = "日".repeat(700);
        let rows = TextRows::new(&cjk, None, &colors);
        assert_eq!(rows.widest_cells, 666 * 2);
        assert_eq!(TextRows::new("", None, &colors).widest_cells, 0);
    }

    #[test]
    fn rust_code_rows_keep_their_syntax_colors() {
        let colors = crate::ui::SyntaxColors::github_dark();
        let code = "// note\r\nfn main() { let s = \"hi\"; }\n";
        let spans = crate::highlight::highlight_uncached(code, Some("rs"), &colors).unwrap();
        let rows = row_spans(&row_ranges(code).0, &spans);
        assert_eq!(rows.len(), 2);
        let color_at = |spans: &[(Range<usize>, Hsla)], offset: usize| {
            spans
                .iter()
                .find(|(range, _)| range.contains(&offset))
                .map(|(_, color)| *color)
        };
        assert_eq!(color_at(&rows[0], 3), Some(colors.comment));
        assert_eq!(color_at(&rows[1], 0), Some(colors.keyword));
        // Colors stop at the row's end, before the line ending.
        assert!(
            rows[0]
                .iter()
                .all(|(range, _)| range.end <= "// note".len())
        );
    }
}

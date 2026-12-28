//! A read-only file tab: the file read in the background, shown as text with
//! syntax highlighting in a virtualized list, or as Markdown or an image.
//! SVG files also preview as an image, rendered from their source.

use std::io::Cursor;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime};

use futures::lock::Mutex;
use gpui::{
    AnyElement, App, Asset as _, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable,
    Hsla, KeyBinding, ListAlignment, ListOffset, ListState, MouseButton, Pixels, ScrollHandle,
    SharedString, Subscription, Task, TextRun, Window, actions, div, list, point, px,
};

use crate::chat::{CloseFind, FindInSession, FindNext, FindPrevious, Submit};
use crate::diff::{ChangeBlock, ChangeKind, file_changes, head_log};
use crate::hub::thousands;
use crate::markdown;
use crate::place;
use crate::selectable::{SelectableText, SpanStyle, TextSelection, find_matches};
use crate::text_input::{self, TextInput};
use crate::ui::prelude::*;
use crate::ui::{AnimationTicker, SyntaxColors};

mod edit;

pub use edit::FileSaved;

actions!(
    file_view,
    [CopySelection, NextChange, PreviousChange, SaveFile]
);

const KEY_CONTEXT: &str = "FileView";
const FILE_FIND_CONTEXT: &str = "FileFind";
/// Matches kept for one query; the count shows `+` when there are more.
const MAX_FIND_MATCHES: usize = 10_000;
/// How far the current match is kept from the edges of the view, which
/// also clears the find bar at the top (as in the chat).
const FIND_MARGIN: f32 = 40.;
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
/// The strip at the left edge of a line that changed since HEAD.
const CHANGE_STRIP_WIDTH: f32 = 3.;
/// Extra room beside the widest row when lines scroll sideways.
const UNWRAPPED_WIDTH_SLACK: f32 = 24.;

pub fn bind_keys(cx: &mut gpui::App) {
    cx.bind_keys([
        KeyBinding::new(
            &crate::keys::binding("cmd-c"),
            CopySelection,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-f"),
            FindInSession,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-g"), FindNext, Some(KEY_CONTEXT)),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-g"),
            FindPrevious,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-f8"),
            NextChange,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(
            &crate::keys::binding("cmd-shift-f8"),
            PreviousChange,
            Some(KEY_CONTEXT),
        ),
        KeyBinding::new(&crate::keys::binding("cmd-s"), SaveFile, Some(KEY_CONTEXT)),
        KeyBinding::new("escape", CloseFind, Some(FILE_FIND_CONTEXT)),
        KeyBinding::new("escape", CloseFind, Some(KEY_CONTEXT)),
    ]);
    // The usual find keys on Linux and Windows.
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([
        KeyBinding::new("f3", FindNext, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-f3", FindPrevious, Some(KEY_CONTEXT)),
    ]);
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
    /// The text, and whether the file is exactly that (valid UTF-8).
    Text(String, bool),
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
    line_numbers: Arc<Vec<Option<u32>>>,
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
            line_numbers: Arc::new(line_numbers),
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
        Self::check(path).ok().flatten()
    }

    /// `None` for a file that is gone; an error when nobody can tell, because
    /// there is no connection to its machine.
    fn check(path: &Path) -> Result<Option<Self>, std::io::Error> {
        match place::metadata(path) {
            Ok(metadata) => Ok(Some(Self {
                modified: metadata.modified,
                length: metadata.len,
            })),
            Err(error) if place::is_offline(&error) => Err(error),
            Err(_) => Ok(None),
        }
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

/// The change marks of the text view since HEAD, one entry per list row.
///
/// A deletion is drawn on the row of the line that follows it, or under the
/// last row when it sits after the last line; all rows of a split logical
/// line carry the marks of that line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct RowMarks {
    added: Vec<bool>,
    changed: Vec<bool>,
    deleted_before: Vec<bool>,
    deleted_at_end: bool,
    /// Rows to jump to, one per hunk, sorted and without duplicates.
    jumps: Vec<usize>,
    /// Number of hunks.
    count: usize,
}

/// Maps the hunks of a file's diff since HEAD onto the rows of the text view.
fn row_marks(blocks: &[ChangeBlock], line_numbers: &[Option<u32>]) -> RowMarks {
    let len = line_numbers.len();
    let mut marks = RowMarks {
        added: vec![false; len],
        changed: vec![false; len],
        deleted_before: vec![false; len],
        deleted_at_end: false,
        jumps: Vec::new(),
        count: blocks.len(),
    };
    if len == 0 {
        return marks;
    }
    let mut line_of_row = Vec::with_capacity(len);
    let mut line = 0;
    for number in line_numbers {
        if let Some(number) = number {
            line = *number;
        }
        line_of_row.push(line);
    }
    let last_line_row = line_of_row.partition_point(|&row_line| row_line < line);
    for block in blocks {
        let first = line_of_row.partition_point(|&row_line| row_line < block.first_line);
        match block.kind {
            ChangeKind::Added | ChangeKind::Changed => {
                let end_line = block.first_line.saturating_add(block.lines);
                let end = line_of_row.partition_point(|&row_line| row_line < end_line);
                let rows = match block.kind {
                    ChangeKind::Added => &mut marks.added,
                    _ => &mut marks.changed,
                };
                rows[first..end].fill(true);
            }
            ChangeKind::Deleted if first < len => marks.deleted_before[first] = true,
            ChangeKind::Deleted => marks.deleted_at_end = true,
        }
        marks.jumps.push(first.min(last_line_row));
    }
    marks.jumps.sort_unstable();
    marks.jumps.dedup();
    marks
}

/// Only one tab at a time runs git for its marks. Leaving a tab drops its
/// check while it waits, so switching tabs quickly does not pile up processes.
static CHANGES_CHECK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

/// The next or previous of the `jumps`, around the end if needed. As in Zed it
/// starts from the marked row while that is `on_screen`, else from the `top` row.
fn change_jump(jumps: &[usize], on_screen: Option<usize>, top: usize, step: Step) -> Option<usize> {
    let from = on_screen.unwrap_or(top);
    match step {
        Step::Next => jumps
            .iter()
            .find(|&&row| row > from || (row == from && on_screen.is_none()))
            .or(jumps.first()),
        Step::Previous => jumps.iter().rfind(|&&row| row < from).or(jumps.last()),
    }
    .copied()
}

/// A match of the find text in a row of the file, as byte offsets in the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileMatch {
    row: usize,
    start: usize,
    end: usize,
}

struct FileFind {
    input: Entity<TextInput>,
    query: String,
    matches: Vec<FileMatch>,
    truncated: bool,
    current: Option<usize>,
    /// The current match still has to be scrolled into view. That happens
    /// as the view renders, from where the match was drawn.
    reveal: Option<Reveal>,
    /// Where an edited query starts looking (a row and a byte offset in it),
    /// so typing on does not start again from where the last match was shown.
    from: Option<(usize, usize)>,
    _input_subscription: Subscription,
}

/// How far bringing the current match into view has got. Only a drawn
/// match has a place on screen, so this can take a frame or two.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reveal {
    /// Just picked.
    Start,
    /// Its row is on screen; waiting one frame for the match to be drawn.
    Waited,
    /// Its row was scrolled to the top; waiting for it to be drawn there.
    Scrolled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Next,
    Previous,
}

pub struct FileView {
    path: PathBuf,
    state: State,
    text: SharedString,
    text_rows: TextRows,
    stats: Option<TextStats>,
    list: ListState,
    selection: Entity<TextSelection>,
    find: Option<FileFind>,
    /// The change marks since HEAD; only set in the text view of the source.
    changes: Option<RowMarks>,
    /// The log of HEAD and its stamp when the marks were read. The marks are
    /// read again when it moves, for a commit made outside the app.
    head: Option<(PathBuf, Option<FileStamp>)>,
    focus_handle: FocusHandle,
    generation: u64,
    /// Monotonic id of the newest file read; older reads are ignored.
    load_id: u64,
    /// A read is in flight: the watch waits for it instead of starting another.
    reading: bool,
    stamp: Option<FileStamp>,
    /// The line the file was last opened at or a change jumped to, marked by
    /// its number.
    target_line: Option<u32>,
    /// `target_line` still has to be scrolled to, once the read finishes.
    scroll_to_target: bool,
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
    _changes: Task<()>,
    _watch: Task<()>,
    /// The editor while the file is being edited.
    edit: Option<edit::Edit>,
    /// The text is the file byte for byte, so it can be written back.
    utf8: bool,
    _restore: Task<()>,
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
            find: None,
            changes: None,
            head: None,
            focus_handle,
            generation: 0,
            load_id: 0,
            reading: false,
            stamp: None,
            target_line: None,
            scroll_to_target: false,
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
            _changes: Task::ready(()),
            _watch: Task::ready(()),
            edit: None,
            utf8: false,
            _restore: Task::ready(()),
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
                Preview::Text(text, _) => (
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
                this.restore_edits(cx);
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
            self.refresh_changes(cx);
            self.watch(cx)
        } else {
            self._changes = Task::ready(());
            Task::ready(())
        };
    }

    /// The line at the top of the text view, where the editor opens.
    fn first_shown_line(&self) -> u32 {
        let top = self.list.logical_scroll_top().item_ix;
        let numbers = self.text_rows.line_numbers.get(..=top).unwrap_or_default();
        numbers.iter().rev().flatten().next().copied().unwrap_or(1)
    }

    /// Whether the text view currently shows change marks.
    fn shows_changes(&self) -> bool {
        matches!(self.state, State::Text)
            && !self.text_rows.rows.is_empty()
            && !(self.preview && (is_markdown(&self.path) || is_svg(&self.path)))
    }

    /// Looks for changes since HEAD in the background. The old marks stay
    /// until then, so they do not blink on every edit.
    pub fn refresh_changes(&mut self, cx: &mut Context<Self>) {
        if !self.shown || !self.shows_changes() {
            return;
        }
        let load_id = self.load_id;
        let path = self.path.clone();
        let line_numbers = self.text_rows.line_numbers.clone();
        let line_count = u32::try_from(self.text_rows.line_count).unwrap_or(u32::MAX);
        let check = cx.background_spawn(async move {
            let _one_at_a_time = CHANGES_CHECK.lock().await;
            let log = head_log(&path)?;
            // Read before the diff: a commit made meanwhile shows as a move.
            let stamp = FileStamp::read(&log);
            let blocks = file_changes(&path, line_count);
            let marks = (!blocks.is_empty()).then(|| row_marks(&blocks, &line_numbers));
            Some(((log, stamp), marks))
        });
        self._changes = cx.spawn(async move |this, cx| {
            let (head, marks) = check.await.unzip();
            this.update(cx, |this, cx| {
                if this.load_id != load_id || !this.shows_changes() {
                    return;
                }
                this.head = head;
                this.changes = marks.flatten();
                cx.notify();
            })
            .ok();
        });
    }

    /// Closes the menu over the text. `false` when there is none.
    pub fn close_popup(&mut self, cx: &mut Context<Self>) -> bool {
        self.selection
            .update(cx, TextSelection::dismiss_markdown_menu)
    }

    /// Brings a 1-based line into view and marks its number. A tab that was
    /// open already may show an older text, so the file is read again first.
    pub fn go_to_line(&mut self, line: u32, cx: &mut Context<Self>) {
        if let Some(input) = self.editor() {
            input.update(cx, |input, cx| input.go_to_line(line, cx));
            return;
        }
        self.target_line = Some(line);
        self.scroll_to_target = true;
        if !self.reading {
            self.request_read(false, cx);
        }
        cx.notify();
    }

    fn watch(&self, cx: &mut Context<Self>) -> Task<()> {
        let path = self.path.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(head) = this.read_with(cx, |this, _| this.head.clone()) else {
                    return;
                };
                let check = cx.background_spawn({
                    let path = path.clone();
                    async move {
                        let moved = head.and_then(|(log, stamp)| {
                            let now = FileStamp::check(&log).ok()?;
                            (now != stamp).then_some((log, now))
                        });
                        (FileStamp::check(&path), moved)
                    }
                });
                let (stamp, head_moved) = check.await;
                let watched = this.update(cx, |this, cx| {
                    if this.reading {
                        return;
                    }
                    // Without a connection the text on screen stays.
                    let Ok(stamp) = stamp else {
                        return;
                    };
                    if this.is_editing() {
                        if stamp != this.stamp {
                            this.stamp = stamp;
                            this.look_at_disk(cx);
                        }
                    } else if stamp != this.stamp {
                        this.request_read(false, cx);
                    } else if head_moved.is_some() {
                        // Kept now, so a slow check is not started again.
                        this.head = head_moved;
                        this.refresh_changes(cx);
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
        let mut scroll = self.list.logical_scroll_top();
        if std::mem::take(&mut self.scroll_to_target)
            && let Some(line) = self.target_line
        {
            scroll = ListOffset {
                item_ix: first_row_to_show(&text_rows, line),
                offset_in_item: px(0.),
            };
        }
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
            Preview::Text(text, utf8) => {
                self.utf8 = utf8;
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
        if matches!(self.state, State::Text) && self.find.is_some() {
            self.recompute_find(cx);
        } else {
            self.stop_find(cx);
        }
        if let Some(frame) = previous_image {
            cx.drop_image(frame, None);
        }
        if self.shows_changes() {
            self.refresh_changes(cx);
        } else {
            self.changes = None;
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
        if let Some(input) = self.editor() {
            input.update(cx, |input, cx| input.set_wrap(wrap, cx));
        }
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
        self.changes = None;
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        self.stop_find(cx);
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
        } else {
            self.refresh_changes(cx);
        }
        cx.notify();
    }

    /// Colors the text again for a new theme, in the background.
    fn rehighlight(&mut self, cx: &mut Context<Self>) {
        self.highlight_editor(false, cx);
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

    fn open_find(&mut self, _: &FindInSession, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_editing()
            || !matches!(self.state, State::Text)
            || self.text_rows.rows.is_empty()
            || (self.preview && (is_markdown(&self.path) || is_svg(&self.path)))
        {
            return;
        }
        if self.find.is_none() {
            let input = cx.new(|cx| TextInput::single_line(t!("file-find-placeholder"), cx));
            let subscription = cx.observe(&input, |this, _, cx| this.find_query_changed(cx));
            self.find = Some(FileFind {
                input,
                query: String::new(),
                matches: Vec::new(),
                truncated: false,
                current: None,
                reveal: None,
                from: None,
                _input_subscription: subscription,
            });
        }
        let seed = self.selection.read(cx).find_seed();
        if let Some(find) = &mut self.find {
            if seed.is_some() {
                // Start at the selection, even with the same text as before.
                find.query.clear();
            }
            let input = find.input.clone();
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

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.take().is_some() {
            self.selection
                .update(cx, |selection, cx| selection.set_find(None, cx));
            window.focus(&self.focus_handle);
            cx.notify();
        }
    }

    /// Closes the find bar without moving focus, e.g. when the view reloads.
    fn stop_find(&mut self, cx: &mut Context<Self>) {
        if self.find.take().is_some() {
            self.selection
                .update(cx, |selection, cx| selection.set_find(None, cx));
            cx.notify();
        }
    }

    fn find_query_changed(&mut self, cx: &mut Context<Self>) {
        let Some(find) = &self.find else {
            return;
        };
        let query = find.input.read(cx).text().to_string();
        if find.query == query {
            return;
        }
        let (matches, truncated) = find_in_rows(&self.text_rows.rows, &query, MAX_FIND_MATCHES);
        let from = self.find_start(find, cx);
        let Some(find) = &mut self.find else {
            return;
        };
        find.query = query;
        find.matches = matches;
        find.truncated = truncated;
        find.from = Some(from);
        find.current = first_match_from(&find.matches, from);
        let query = find.query.clone();
        self.selection
            .update(cx, |selection, cx| selection.set_find(Some(&query), cx));
        self.show_current_match(cx);
    }

    /// Where a new query starts looking. As Zed starts from the cursor: from
    /// the selected text when it is on screen, or else from the top row
    /// shown. While the query is being edited the start stays, unless the
    /// view was scrolled away from the current match.
    fn find_start(&self, find: &FileFind, cx: &App) -> (usize, usize) {
        let current_in_view = find.reveal.is_some()
            || find
                .current
                .and_then(|index| find.matches.get(index))
                .is_none_or(|matched| self.row_on_screen(matched.row));
        if let Some(from) = find.from
            && !find.query.is_empty()
            && current_in_view
        {
            return from;
        }
        self.selection
            .read(cx)
            .selection_start()
            .and_then(|(key, offset)| Some((row_of_key(self.generation, key)?, offset)))
            .filter(|(row, _)| self.row_on_screen(*row))
            .unwrap_or((self.list.logical_scroll_top().item_ix, 0))
    }

    fn row_on_screen(&self, row: usize) -> bool {
        self.list
            .bounds_for_item(row)
            .is_some_and(|bounds| bounds.intersects(&self.list.viewport_bounds()))
    }

    /// Finds the current query again after the text changed on disk.
    fn recompute_find(&mut self, cx: &mut Context<Self>) {
        let Some(find) = &self.find else {
            return;
        };
        let (matches, truncated) =
            find_in_rows(&self.text_rows.rows, &find.query, MAX_FIND_MATCHES);
        let Some(find) = &mut self.find else {
            return;
        };
        find.matches = matches;
        find.truncated = truncated;
        find.current = clamped_current(find.current, find.matches.len());
        let query = find.query.clone();
        self.selection
            .update(cx, |selection, cx| selection.set_find(Some(&query), cx));
        self.sync_current_match(cx);
    }

    fn sync_current_match(&self, cx: &mut Context<Self>) {
        let Some(find) = &self.find else {
            return;
        };
        let current = find
            .current
            .and_then(|index| find.matches.get(index).copied());
        let generation = self.generation;
        self.selection.update(cx, |selection, cx| {
            selection.set_current_match(
                current.map(|matched| (row_key(generation, matched.row), matched.start)),
                cx,
            );
        });
    }

    fn show_current_match(&mut self, cx: &mut Context<Self>) {
        self.sync_current_match(cx);
        if let Some(find) = &mut self.find {
            find.reveal = Some(Reveal::Start);
        }
        cx.notify();
    }

    /// At the start of a render, before the blocks report their matches
    /// again: brings the current match into view once it has been drawn,
    /// clear of the edges and of the find bar. A match that is not on screen
    /// gets its row scrolled to first.
    fn reveal_current_match(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        let Some(reveal) = find.reveal.take() else {
            return;
        };
        let Some(matched) = find
            .current
            .and_then(|index| find.matches.get(index).copied())
        else {
            return;
        };
        let key = row_key(self.generation, matched.row);
        let drawn = self
            .selection
            .read(cx)
            .found()
            .iter()
            .find(|found| found.key == key && found.start == matched.start)
            .map(|found| found.bounds);
        if let Some(bounds) = drawn {
            self.scroll_to_match(bounds, window, cx);
            return;
        }
        let row_on_screen = self.row_on_screen(matched.row);
        let next = match reveal {
            // The query just changed: the last frame marked the old one.
            Reveal::Start if row_on_screen => Reveal::Waited,
            Reveal::Start | Reveal::Waited => {
                self.list.scroll_to(ListOffset {
                    item_ix: matched.row,
                    offset_in_item: px(0.),
                });
                Reveal::Scrolled
            }
            Reveal::Scrolled => return,
        };
        if let Some(find) = &mut self.find {
            find.reveal = Some(next);
        }
        window.request_animation_frame();
    }

    /// Scrolls so the match drawn at `bounds` (its first line, in window
    /// coordinates) is in view: a third from the top when it is near an edge
    /// or out of view, as in the chat, and with Wrap off sideways just far
    /// enough, as Zed's editor does for a selection.
    fn scroll_to_match(&mut self, bounds: Bounds<Pixels>, window: &Window, cx: &App) {
        let margin = px(FIND_MARGIN);
        let viewport = self.list.viewport_bounds();
        if bounds.top() < viewport.top() + margin || bounds.bottom() > viewport.bottom() - margin {
            self.list
                .scroll_by(bounds.top() - (viewport.top() + viewport.size.height / 3.));
        }
        if self.wrap {
            return;
        }
        // The line numbers stay in place over the left of the text.
        let gutter = px(ROW_PADDING + GUTTER_GAP) + self.text_widths(window, cx).gutter;
        let scroller = self.h_scroll.bounds();
        let offset = self.h_scroll.offset();
        let scroll_left = sideways_scroll(
            -offset.x,
            self.h_scroll.max_offset().width,
            bounds.left()..bounds.right(),
            scroller.left() + gutter + margin..scroller.right() - margin,
        );
        self.h_scroll.set_offset(point(-scroll_left, offset.y));
    }

    fn find_step(&mut self, step: Step, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        find.current = step_match(find.current, find.matches.len(), step);
        if let Some(matched) = find.current.and_then(|index| find.matches.get(index)) {
            find.from = Some((matched.row, matched.start));
        }
        self.show_current_match(cx);
    }

    /// Goes to the next or previous change and marks its line by its number.
    fn change_step(&mut self, step: Step, cx: &mut Context<Self>) {
        let Some(changes) = &self.changes else {
            return;
        };
        let line_numbers = &self.text_rows.line_numbers;
        let on_screen = self
            .target_line
            .and_then(|line| line_numbers.iter().position(|&number| number == Some(line)))
            .filter(|&row| self.row_on_screen(row));
        let top = self.list.logical_scroll_top().item_ix;
        let Some(line) = change_jump(&changes.jumps, on_screen, top, step)
            .and_then(|row| line_numbers.get(row).copied().flatten())
        else {
            return;
        };
        self.target_line = Some(line);
        self.list.scroll_to(ListOffset {
            item_ix: first_row_to_show(&self.text_rows, line),
            offset_in_item: px(0.),
        });
        cx.notify();
    }

    fn render_find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let find = self.find.as_ref()?;
        let colors = cx.theme().colors.clone();
        let label = if find.query.is_empty() {
            None
        } else if find.matches.is_empty() {
            Some(t!("find-no-matches"))
        } else {
            let current = find.current.unwrap_or(0) + 1;
            let total = find.matches.len();
            Some(if find.truncated {
                t!("file-find-count-more", current = current, total = total)
            } else {
                t!("file-find-count", current = current, total = total)
            })
        };
        let bar = h_flex()
            .key_context(FILE_FIND_CONTEXT)
            .on_action(cx.listener(|this, _: &CloseFind, window, cx| this.close_find(window, cx)))
            .on_action(cx.listener(|this, _: &Submit, _, cx| this.find_step(Step::Next, cx)))
            .on_action(cx.listener(|this, _: &FindNext, _, cx| this.find_step(Step::Next, cx)))
            .on_action(cx.listener(|this, _: &text_input::Newline, _, cx| {
                this.find_step(Step::Previous, cx)
            }))
            .on_action(
                cx.listener(|this, _: &FindPrevious, _, cx| this.find_step(Step::Previous, cx)),
            )
            .w(px(340.))
            // Narrower in a narrow pane, instead of reaching out of it.
            .min_w(px(0.))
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
            .child(div().flex_1().min_w(px(0.)).child(find.input.clone()))
            .when_some(label, |this, label| {
                this.child(
                    Label::new(label)
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                )
            })
            .child(
                IconButton::new("file-find-previous", IconName::ArrowUp)
                    .icon_size(IconSize::Small)
                    .disabled(find.matches.is_empty())
                    .tooltip(Tooltip::with_keys(t!("find-previous"), "⇧⏎"))
                    .on_click(cx.listener(|this, _, _, cx| this.find_step(Step::Previous, cx))),
            )
            .child(
                IconButton::new("file-find-next", IconName::ArrowDown)
                    .icon_size(IconSize::Small)
                    .disabled(find.matches.is_empty())
                    .tooltip(Tooltip::with_keys(t!("find-next"), "⏎"))
                    .on_click(cx.listener(|this, _, _, cx| this.find_step(Step::Next, cx))),
            )
            .child(
                IconButton::new("file-find-close", IconName::Close)
                    .icon_size(IconSize::Small)
                    .tooltip(Tooltip::with_keys(t!("find-close"), "esc"))
                    .on_click(cx.listener(|this, _, window, cx| this.close_find(window, cx))),
            );
        Some(
            h_flex()
                .absolute()
                .top(px(8.))
                .left(px(16.))
                .right(px(16.))
                .justify_end()
                .child(bar)
                .into_any_element(),
        )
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
            && !(is_markdown(&self.path) && self.preview)
            || self.is_editing())
        .then(|| {
            Button::new("file-wrap-toggle", t!("file-wrap"))
                .size(ButtonSize::Compact)
                .toggle_state(self.wrap)
                .tooltip(Tooltip::text(if self.wrap {
                    t!("file-wrap-hint-on")
                } else {
                    t!("file-wrap-hint-off")
                }))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.set_wrap(!this.wrap, cx);
                    window.focus(&this.focus_handle(cx));
                }))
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
            .children(preview_toggle.filter(|_| !self.is_editing()))
            .children(wrap_toggle)
            .children(self.render_edit_buttons(cx))
            .when(!self.is_editing(), |this| {
                this.child(
                    Button::new("file-open-in-editor", t!("files-open-in-editor"))
                        .icon(IconName::File)
                        .on_click(move |_, _, _| crate::platform::open_in_editor(&path)),
                )
            })
            .into_any_element()
    }

    fn render_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if let Some(input) = self.editor() {
            return div()
                .relative()
                .flex_1()
                .min_h(px(0.))
                .bg(cx.theme().colors.editor_background)
                .child(input.clone())
                .child(Scrollbar::new(
                    "file-editor-scrollbar",
                    input.read(cx).scroll_handle(),
                ))
                .into_any_element();
        }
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
                let target_color = cx.theme().colors.text;
                let target_line = self.target_line;
                let gutter_background = cx.theme().colors.editor_background;
                let added_color = cx.theme().colors.success;
                let changed_color = cx.theme().colors.warning;
                let deleted_height = line_height / 2.;
                let deleted_color = cx.theme().colors.error;
                let deleted_mark = move || {
                    div()
                        .absolute()
                        .left_0()
                        .w(px(2. * CHANGE_STRIP_WIDTH))
                        .h(deleted_height)
                        .rounded_r(deleted_height / 2.)
                        .bg(deleted_color)
                };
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
                            row_key(this.generation, index),
                            text,
                            &this.selection,
                        )
                        .text_size(font_size, line_height)
                        .monospace()
                        .spans(spans);
                        let line_number = this.text_rows.line_numbers.get(index).copied().flatten();
                        let is_target = line_number.is_some() && line_number == target_line;
                        let number = match line_number {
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
                        let last_row = index + 1 == this.text_rows.rows.len();
                        let marks = this.changes.as_ref();
                        let marked = |rows: fn(&RowMarks) -> &Vec<bool>| {
                            marks.is_some_and(|marks| rows(marks).get(index) == Some(&true))
                        };
                        let strip = if marked(|marks| &marks.changed) {
                            Some(changed_color)
                        } else if marked(|marks| &marks.added) {
                            Some(added_color)
                        } else {
                            None
                        };
                        let deleted_above = marked(|marks| &marks.deleted_before);
                        let deleted_below =
                            last_row && marks.is_some_and(|marks| marks.deleted_at_end);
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
                                    .text_color(if is_target {
                                        target_color
                                    } else {
                                        gutter_color
                                    })
                                    .children(strip.map(|color| {
                                        div()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .left_0()
                                            .w(px(CHANGE_STRIP_WIDTH))
                                            .bg(color)
                                    }))
                                    // Half over each of the two lines the
                                    // deleted ones were between, as in Zed.
                                    .when(deleted_above, |this| {
                                        this.child(deleted_mark().top(-deleted_height / 2.))
                                    })
                                    .when(deleted_below, |this| {
                                        this.child(deleted_mark().bottom(-deleted_height / 2.))
                                    })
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
                        .children(self.render_find_bar(cx))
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
                        .children(self.render_find_bar(cx))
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
        // Here and not in the toolbar, which is full in a narrow side pane.
        let changes_button = self
            .changes
            .as_ref()
            .filter(|changes| changes.count > 0)
            .map(|changes| {
                Button::new(
                    "file-changes-count",
                    t!("file-changes-count", count = changes.count),
                )
                .size(ButtonSize::Compact)
                .tooltip(Tooltip::with_keys(t!("file-changes-count-hint"), "⌘F8"))
                .on_click(cx.listener(|this, _, _, cx| this.change_step(Step::Next, cx)))
            });
        Some(
            h_flex()
                .flex_none()
                .h(ui_px(24., cx))
                .pl(px(12.))
                .pr(px(6.))
                .gap(px(8.))
                .items_center()
                .border_t_1()
                .border_color(colors.border_variant)
                .bg(colors.panel_background)
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Label::new(facts.join(" · "))
                            .size(LabelSize::XSmall)
                            .color(Color::Placeholder)
                            .truncate(),
                    ),
                )
                .children(changes_button)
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
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match self.editor() {
            Some(input) => input.focus_handle(cx),
            None => self.focus_handle.clone(),
        }
    }
}

impl Render for FileView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        self.reveal_current_match(window, cx);
        self.selection
            .update(cx, |selection, _| selection.start_frame());
        self.animation
            .set_active(matches!(self.state, State::Loading), cx);
        v_flex()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::save_file))
            .on_action(cx.listener(Self::copy_selection))
            .on_action(cx.listener(Self::open_find))
            .on_action(cx.listener(|this, _: &NextChange, _, cx| this.change_step(Step::Next, cx)))
            .on_action(
                cx.listener(|this, _: &PreviousChange, _, cx| this.change_step(Step::Previous, cx)),
            )
            .on_action(cx.listener(|this, _: &FindNext, _, cx| this.find_step(Step::Next, cx)))
            .on_action(
                cx.listener(|this, _: &FindPrevious, _, cx| this.find_step(Step::Previous, cx)),
            )
            .on_action(cx.listener(|this, _: &CloseFind, window, cx| this.close_find(window, cx)))
            .size_full()
            .text_color(colors.text)
            .child(self.render_toolbar(cx))
            .children(self.render_edit_notice(cx))
            .child(self.render_body(window, cx))
            .children(self.render_footer(cx))
    }
}

/// The row at the top of the view when a file opens at `line`: a few rows
/// above it, unless long lines there could push it out of the view.
fn first_row_to_show(text_rows: &TextRows, line: u32) -> usize {
    const ROWS_ABOVE: usize = 3;
    const LONG_ROW_BYTES: usize = 200;
    let last_line = u32::try_from(text_rows.line_count).unwrap_or(u32::MAX);
    let line = Some(line.min(last_line));
    let row = text_rows
        .line_numbers
        .iter()
        .position(|number| *number == line)
        .unwrap_or(0);
    let above = text_rows.rows[..row]
        .iter()
        .rev()
        .take(ROWS_ABOVE)
        .take_while(|text| text.len() < LONG_ROW_BYTES)
        .count();
    row - above
}

/// Whether a read started under `request` is still the newest one.
fn read_is_current(request: u64, latest: u64) -> bool {
    request == latest
}

/// The `SelectableText` key of a row of the file in the list.
fn row_key(generation: u64, index: usize) -> SharedString {
    SharedString::from(format!("file:{generation}:{index}"))
}

/// Where `query` occurs in `rows` (ignoring case, without overlaps), as byte
/// offsets of the row; stops at `cap` matches and says whether there were more.
fn find_in_rows(rows: &[SharedString], query: &str, cap: usize) -> (Vec<FileMatch>, bool) {
    let needle: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let mut matches = Vec::new();
    if needle.is_empty() {
        return (matches, false);
    }
    for (row, text) in rows.iter().enumerate() {
        for range in find_matches(text, &needle) {
            if matches.len() >= cap {
                return (matches, true);
            }
            matches.push(FileMatch {
                row,
                start: range.start,
                end: range.end,
            });
        }
    }
    (matches, false)
}

/// The next match index in `step` direction, wrapping around.
fn step_match(current: Option<usize>, count: usize, step: Step) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (current, step) {
        (Some(index), Step::Next) => (index + 1) % count,
        (Some(index), Step::Previous) => (index + count - 1) % count,
        (None, Step::Next) => 0,
        (None, Step::Previous) => count - 1,
    })
}

/// The sideways scroll (from the left, at most `max`) that brings `found`
/// into `visible`, both measured at the current `scroll`. It moves as little
/// as possible; a match wider than `visible` lines up on its left.
fn sideways_scroll(
    scroll: Pixels,
    max: Pixels,
    found: Range<Pixels>,
    visible: Range<Pixels>,
) -> Pixels {
    let distance =
        if found.start < visible.start || found.end - found.start > visible.end - visible.start {
            found.start - visible.start
        } else if found.end > visible.end {
            found.end - visible.end
        } else {
            px(0.)
        };
    (scroll + distance).clamp(px(0.), max.max(px(0.)))
}

/// The row of a `row_key` of this generation.
fn row_of_key(generation: u64, key: &str) -> Option<usize> {
    key.strip_prefix(&format!("file:{generation}:"))?
        .parse()
        .ok()
}

/// The match at `from` (a row and a byte offset in it) or the first one
/// after it, else the first one (wrapping around).
fn first_match_from(matches: &[FileMatch], from: (usize, usize)) -> Option<usize> {
    if matches.is_empty() {
        return None;
    }
    Some(
        matches
            .iter()
            .position(|matched| (matched.row, matched.end) >= from)
            .unwrap_or(0),
    )
}

/// `current` kept inside `0..count`, the first match when there was none.
fn clamped_current(current: Option<usize>, count: usize) -> Option<usize> {
    (count > 0).then(|| current.unwrap_or(0).min(count - 1))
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
    let length = match place::metadata(path) {
        Ok(metadata) if !metadata.is_file => {
            return Preview::Failed("not a regular file".to_string());
        }
        Ok(metadata) => metadata.len,
        Err(error) => return Preview::Failed(error.to_string()),
    };
    if crate::attachments::is_image(path) {
        return read_image(path, length);
    }
    if length > MAX_TEXT_BYTES {
        return Preview::TooLarge { bytes: length };
    }
    let bytes = match place::read(path, MAX_TEXT_BYTES + 1) {
        Ok(bytes) => bytes,
        Err(error) => return Preview::Failed(error.to_string()),
    };
    if bytes.len() as u64 > MAX_TEXT_BYTES {
        return Preview::TooLarge {
            bytes: bytes.len() as u64,
        };
    }
    if bytes.contains(&0) {
        return Preview::Binary;
    }
    match String::from_utf8(bytes) {
        Ok(text) => Preview::Text(text, true),
        Err(error) => Preview::Text(
            String::from_utf8_lossy(error.as_bytes()).into_owned(),
            false,
        ),
    }
}

fn read_image(path: &Path, length: u64) -> Preview {
    if length > MAX_IMAGE_BYTES {
        return Preview::TooLarge { bytes: length };
    }
    let bytes = match place::read(path, MAX_IMAGE_BYTES + 1) {
        Ok(bytes) => bytes,
        Err(error) => return Preview::Failed(error.to_string()),
    };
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
    // Pictures are drawn from local files; those of another machine show as
    // links.
    if crate::remote_path::is_remote(base) {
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
pub fn format_size(bytes: u64) -> String {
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
        assert_eq!(
            read_preview(&text),
            Preview::Text("hello\nworld\n".into(), true)
        );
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
        assert_eq!(read_preview(&svg), Preview::Text(source.into(), true));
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
            let Preview::Text(text, utf8) = read_preview(&file) else {
                panic!("{name} is not text");
            };
            let text_rows = TextRows::new(&text, Some("txt"), &SyntaxColors::github_dark());
            assert_eq!(utf8, name != "latin1.txt", "{name}");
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
    fn find_in_rows_finds_every_row_ignoring_case() {
        let rows: Vec<SharedString> = ["one two", "none", "Two"]
            .into_iter()
            .map(|text| SharedString::from(text.to_string()))
            .collect();
        assert_eq!(
            find_in_rows(&rows, "two", 100),
            (
                vec![
                    FileMatch {
                        row: 0,
                        start: 4,
                        end: 7,
                    },
                    FileMatch {
                        row: 2,
                        start: 0,
                        end: 3,
                    },
                ],
                false,
            )
        );
        assert_eq!(find_in_rows(&rows, "", 100), (Vec::new(), false));
        assert_eq!(find_in_rows(&rows, "missing", 100), (Vec::new(), false));
    }

    #[test]
    fn find_in_rows_uses_byte_offsets_and_unicode() {
        let rows: Vec<SharedString> = ["Привет, ПРИВЕТ", "Straße", "éé x"]
            .into_iter()
            .map(|text| SharedString::from(text.to_string()))
            .collect();
        let (matches, _) = find_in_rows(&rows, "привет", 100);
        assert_eq!(
            matches,
            [
                FileMatch {
                    row: 0,
                    start: 0,
                    end: 12,
                },
                FileMatch {
                    row: 0,
                    start: 14,
                    end: 26,
                },
            ]
        );
        let (matches, _) = find_in_rows(&rows, "é", 100);
        assert_eq!(
            matches,
            [
                FileMatch {
                    row: 2,
                    start: 0,
                    end: 2,
                },
                FileMatch {
                    row: 2,
                    start: 2,
                    end: 4,
                },
            ]
        );
        // Non-overlapping, as in the chat: `aaaa` has two `aa` matches.
        let rows = vec![SharedString::from("aaaa".to_string())];
        let (matches, _) = find_in_rows(&rows, "aa", 100);
        assert_eq!(
            matches,
            [
                FileMatch {
                    row: 0,
                    start: 0,
                    end: 2,
                },
                FileMatch {
                    row: 0,
                    start: 2,
                    end: 4,
                },
            ]
        );
    }

    #[test]
    fn find_in_rows_stops_at_the_cap_and_says_it_was_truncated() {
        let rows = vec![SharedString::from("xx xx xx".to_string())];
        let (matches, truncated) = find_in_rows(&rows, "xx", 2);
        assert_eq!(matches.len(), 2);
        assert!(truncated);
        let (matches, truncated) = find_in_rows(&rows, "xx", 3);
        assert_eq!(matches.len(), 3);
        assert!(!truncated);
    }

    #[test]
    fn find_in_rows_searches_continuation_rows_of_a_long_line() {
        let text = format!(
            "first\n{}needle{}\nlast",
            "a".repeat(MAX_ROW_BYTES - 10),
            "b".repeat(10)
        );
        let rows: Vec<SharedString> = row_ranges(&text)
            .0
            .into_iter()
            .map(|range| SharedString::from(text[range].to_string()))
            .collect();
        assert_eq!(rows.len(), 4);
        let (matches, truncated) = find_in_rows(&rows, "needle", MAX_FIND_MATCHES);
        assert_eq!(
            matches,
            [FileMatch {
                row: 1,
                start: MAX_ROW_BYTES - 10,
                end: MAX_ROW_BYTES - 4,
            }]
        );
        assert!(!truncated);
    }

    #[test]
    fn step_match_wraps_around_and_handles_no_matches() {
        assert_eq!(step_match(None, 3, Step::Next), Some(0));
        assert_eq!(step_match(None, 3, Step::Previous), Some(2));
        assert_eq!(step_match(Some(2), 3, Step::Next), Some(0));
        assert_eq!(step_match(Some(0), 3, Step::Previous), Some(2));
        assert_eq!(step_match(Some(1), 3, Step::Next), Some(2));
        assert_eq!(step_match(Some(1), 3, Step::Previous), Some(0));
        assert_eq!(step_match(None, 0, Step::Next), None);
        assert_eq!(step_match(Some(0), 0, Step::Previous), None);
    }

    #[test]
    fn change_marks_map_hunks_to_rows() {
        let lines = [Some(1), Some(2), Some(3)];
        let blocks = [
            ChangeBlock {
                first_line: 1,
                lines: 2,
                kind: ChangeKind::Added,
            },
            ChangeBlock {
                first_line: 3,
                lines: 1,
                kind: ChangeKind::Changed,
            },
        ];
        assert_eq!(
            row_marks(&blocks, &lines),
            RowMarks {
                added: vec![true, true, false],
                changed: vec![false, false, true],
                deleted_before: vec![false, false, false],
                deleted_at_end: false,
                jumps: vec![0, 2],
                count: 2,
            }
        );
        // An untracked file is all added.
        let untracked = [ChangeBlock {
            first_line: 1,
            lines: 3,
            kind: ChangeKind::Added,
        }];
        let marks = row_marks(&untracked, &lines);
        assert_eq!(marks.added, vec![true, true, true]);
        assert_eq!(marks.jumps, vec![0]);
        assert_eq!(marks.count, 1);
        // A continuation row of a long line carries its line's mark.
        let text = format!("first\n{}\nlast", "x".repeat(MAX_ROW_BYTES + 1));
        let numbers = row_ranges(&text).1;
        assert_eq!(numbers, [Some(1), Some(2), None, Some(3)]);
        let mark = [ChangeBlock {
            first_line: 2,
            lines: 1,
            kind: ChangeKind::Changed,
        }];
        let marks = row_marks(&mark, &numbers);
        assert_eq!(marks.changed, vec![false, true, true, false]);
        assert_eq!(marks.jumps, vec![1]);
        assert_eq!(row_marks(&[], &numbers).count, 0);
        assert_eq!(row_marks(&[], &numbers).jumps, Vec::<usize>::new());
        assert!(row_marks(&[], &[]).added.is_empty());
    }

    #[test]
    fn deleted_change_marks_sit_before_their_boundary() {
        let lines = [Some(1), Some(2), Some(3), Some(4)];
        let deleted = |first_line| {
            row_marks(
                &[ChangeBlock {
                    first_line,
                    lines: 1,
                    kind: ChangeKind::Deleted,
                }],
                &lines,
            )
        };
        let first = deleted(1);
        assert_eq!(first.deleted_before, vec![true, false, false, false]);
        assert_eq!(first.jumps, vec![0]);
        let middle = deleted(3);
        assert_eq!(middle.deleted_before, vec![false, false, true, false]);
        assert_eq!(middle.jumps, vec![2]);
        // After the last line, the mark goes under the last row.
        let end = deleted(5);
        assert_eq!(end.deleted_before, vec![false; 4]);
        assert!(end.deleted_at_end);
        assert_eq!(end.jumps, vec![3]);
        // A wrapped line moves the boundary to its first row.
        let wrapped = [Some(1), None, Some(2), Some(3)];
        let marks = row_marks(
            &[ChangeBlock {
                first_line: 2,
                lines: 1,
                kind: ChangeKind::Deleted,
            }],
            &wrapped,
        );
        assert_eq!(marks.deleted_before, vec![false, false, true, false]);
        assert_eq!(marks.jumps, vec![2]);
    }

    #[test]
    fn change_jumps_are_sorted_and_deduplicated() {
        let lines = [Some(1), Some(2), Some(3)];
        let blocks = [
            ChangeBlock {
                first_line: 3,
                lines: 1,
                kind: ChangeKind::Added,
            },
            ChangeBlock {
                first_line: 1,
                lines: 1,
                kind: ChangeKind::Changed,
            },
            ChangeBlock {
                first_line: 3,
                lines: 1,
                kind: ChangeKind::Deleted,
            },
        ];
        let marks = row_marks(&blocks, &lines);
        assert_eq!(marks.jumps, vec![0, 2]);
        assert_eq!(marks.count, 3);
        assert_eq!(marks.added, vec![false, false, true]);
        assert_eq!(marks.changed, vec![true, false, false]);
        assert_eq!(marks.deleted_before, vec![false, false, true]);
    }

    #[test]
    fn change_steps_start_from_the_marked_row_or_the_top_of_the_view() {
        let jumps = [2, 10, 30];
        let next = |on_screen, top| change_jump(&jumps, on_screen, top, Step::Next);
        let previous = |on_screen, top| change_jump(&jumps, on_screen, top, Step::Previous);
        assert_eq!(next(None, 0), Some(2));
        assert_eq!(next(Some(2), 0), Some(10));
        assert_eq!(next(Some(10), 7), Some(30));
        assert_eq!(next(Some(30), 27), Some(2));
        assert_eq!(previous(Some(10), 7), Some(2));
        assert_eq!(previous(Some(2), 0), Some(30));
        // Scrolled away from the marked row: from what is on screen.
        assert_eq!(next(None, 10), Some(10));
        assert_eq!(next(None, 11), Some(30));
        assert_eq!(previous(None, 10), Some(2));
        assert_eq!(change_jump(&[], None, 0, Step::Next), None);
    }

    #[test]
    fn a_new_query_starts_at_the_first_match_from_the_reader() {
        let at = |row, start| FileMatch {
            row,
            start,
            end: start + 3,
        };
        let matches = [at(2, 0), at(2, 10), at(7, 4), at(30, 0)];
        // From the top row shown.
        assert_eq!(first_match_from(&matches, (0, 0)), Some(0));
        assert_eq!(first_match_from(&matches, (2, 0)), Some(0));
        assert_eq!(first_match_from(&matches, (3, 0)), Some(2));
        assert_eq!(first_match_from(&matches, (30, 0)), Some(3));
        // From a selection: the match it is in, or the next one.
        assert_eq!(first_match_from(&matches, (2, 10)), Some(1));
        assert_eq!(first_match_from(&matches, (2, 12)), Some(1));
        assert_eq!(first_match_from(&matches, (2, 14)), Some(2));
        // Past the last match: around to the first.
        assert_eq!(first_match_from(&matches, (31, 0)), Some(0));
        assert_eq!(first_match_from(&[], (5, 0)), None);
        assert_eq!(row_of_key(3, &row_key(3, 41)), Some(41));
        assert_eq!(row_of_key(3, &row_key(2, 41)), None);
        assert_eq!(row_of_key(3, "file-md:3:0"), None);
    }

    #[test]
    fn sideways_scroll_moves_just_enough_to_show_the_match() {
        let scroll = |scroll: f32, found: (f32, f32)| {
            sideways_scroll(
                px(scroll),
                px(1000.),
                px(found.0)..px(found.1),
                px(100.)..px(500.),
            )
        };
        // Already in view: no scroll.
        assert_eq!(scroll(200., (150., 200.)), px(200.));
        // Right of the view: its right edge comes to the right of the view.
        assert_eq!(scroll(200., (600., 650.)), px(350.));
        // Left of the view (under the line numbers): its left edge comes to the left.
        assert_eq!(scroll(200., (50., 80.)), px(150.));
        // Wider than the view: lined up on the left.
        assert_eq!(scroll(0., (300., 800.)), px(200.));
        // Never before the start or past the end.
        assert_eq!(scroll(20., (0., 10.)), px(0.));
        assert_eq!(scroll(900., (900., 1000.)), px(1000.));
    }

    #[test]
    fn current_match_is_clamped_after_a_reload() {
        assert_eq!(clamped_current(None, 0), None);
        assert_eq!(clamped_current(Some(4), 0), None);
        assert_eq!(clamped_current(None, 3), Some(0));
        assert_eq!(clamped_current(Some(2), 3), Some(2));
        assert_eq!(clamped_current(Some(9), 3), Some(2));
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
        assert_eq!(*rows.line_numbers, [Some(1), Some(2), None, Some(3)]);
        assert_eq!(rows.line_count, 3);
    }

    #[test]
    fn a_file_opens_a_few_rows_above_its_line() {
        let colors = SyntaxColors::github_dark();
        let rows = |text: &str| TextRows::new(text, None, &colors);
        let short = rows(&"x\n".repeat(20));
        assert_eq!(first_row_to_show(&short, 10), 6);
        assert_eq!(first_row_to_show(&short, 2), 0);
        // Past the end after the file got shorter: the last line.
        assert_eq!(first_row_to_show(&short, 90), 16);
        assert_eq!(first_row_to_show(&rows(""), 5), 0);
        // Rows count the pieces of a long line, and long ones stay out.
        let long = rows(&format!("{}\na\nb\n", "x".repeat(MAX_ROW_BYTES + 1)));
        assert_eq!(first_row_to_show(&long, 3), 1);
        let wrapped = rows(&format!("a\n{}\nb\n", "x".repeat(400)));
        assert_eq!(first_row_to_show(&wrapped, 3), 2);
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

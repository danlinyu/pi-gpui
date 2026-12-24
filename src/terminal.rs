//! Integrated interactive terminal dock panel backed by `pty.rs` (Unix PTY /
//! Windows ConPTY) and `vt100` for ANSI / 256-color / truecolor VT emulation.
//!
//! Supports multiple tabs, dynamic PTY resizing to the panel's pixel bounds,
//! mouse text selection (single-drag, double-click word, triple-click line),
//! bracketed paste, and Wayland-safe clipboard copy.

use std::cell::Cell;
use std::ffi::OsString;
use std::io::{Read as _, Write as _};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{
    AnyElement, App, Bounds, Context, ElementId, FocusHandle, Focusable, FontWeight,
    HighlightStyle, Hsla, KeyDownEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollWheelEvent, SharedString, StyledText, Task, TextRun,
    UnderlineStyle, Window, div, px,
};

use crate::pty::{self, Pty};
use crate::sessions;
use crate::settings::Settings;
use crate::ui::prelude::*;

const DEFAULT_ROWS: u16 = 28;
const DEFAULT_COLS: u16 = 80;
const MIN_ROWS: u16 = 6;
const MAX_ROWS: u16 = 120;
const MIN_COLS: u16 = 20;
const MAX_COLS: u16 = 240;
const SURFACE_PADDING: f32 = 8.;
const SCROLLBACK_LINES: usize = 2_000;

type StyledRow = (String, Vec<(std::ops::Range<usize>, HighlightStyle)>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct CellPos {
    row: u16,
    col: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TerminalSelection {
    anchor: CellPos,
    head: CellPos,
    dragging: bool,
}

impl TerminalSelection {
    fn ordered(self) -> (CellPos, CellPos) {
        if self.anchor <= self.head {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }

    fn is_empty(self) -> bool {
        self.anchor == self.head
    }

    /// Inclusive-start, inclusive-end cell test so dragging to a character
    /// highlights that character cleanly.
    fn contains(self, row: u16, col: u16) -> bool {
        if self.is_empty() {
            return false;
        }
        let pos = CellPos { row, col };
        let (start, end) = self.ordered();
        pos >= start && pos <= end
    }
}

struct LiveTerminal {
    pty: Pty,
    parser: Arc<Mutex<vt100::Parser>>,
    exited: Option<Option<i32>>,
}

impl Drop for LiveTerminal {
    fn drop(&mut self) {
        self.pty.child.kill();
    }
}

struct TerminalTab {
    id: u64,
    title: String,
    cwd: Option<PathBuf>,
    live: Option<Arc<Mutex<LiveTerminal>>>,
    error: Option<String>,
    scroll_offset: usize,
    selection: Option<TerminalSelection>,
    _pump_task: Task<()>,
}

pub struct TerminalPanel {
    workspace: Option<PathBuf>,
    focus_handle: FocusHandle,
    tabs: Vec<TerminalTab>,
    active: usize,
    next_tab_id: u64,
    rows: u16,
    cols: u16,
    surface_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    cell_width: f32,
    line_height: f32,
}

impl Focusable for TerminalPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TerminalPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            workspace: None,
            focus_handle: cx.focus_handle(),
            tabs: Vec::new(),
            active: 0,
            next_tab_id: 0,
            rows: DEFAULT_ROWS,
            cols: DEFAULT_COLS,
            surface_bounds: Rc::new(Cell::new(None)),
            cell_width: 7.5,
            line_height: 17.,
        }
    }

    pub fn set_workspace(&mut self, workspace: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.workspace == workspace {
            return;
        }
        self.workspace = workspace;
        if self.tabs.is_empty() && self.workspace.is_some() {
            cx.notify();
        }
    }

    /// Starts the first interactive shell tab if none exist yet.
    pub fn ensure_started(&mut self, cx: &mut Context<Self>) {
        if self.tabs.is_empty() {
            self.new_tab(cx);
        }
    }

    /// Spawns a new interactive shell tab in the current workspace and activates it.
    pub fn new_tab(&mut self, cx: &mut Context<Self>) {
        self.next_tab_id += 1;
        let id = self.next_tab_id;
        let cwd = self.workspace.clone().or_else(sessions::home_directory);
        let base_name = cwd
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| t!("panel-terminal"));
        let title = if self.tabs.is_empty() {
            base_name
        } else {
            format!("{base_name} #{id}")
        };
        let mut tab = TerminalTab {
            id,
            title,
            cwd,
            live: None,
            error: None,
            scroll_offset: 0,
            selection: None,
            _pump_task: Task::ready(()),
        };
        spawn_into_tab(&mut tab, self.rows, self.cols, cx);
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
        cx.notify();
    }

    fn close_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.active = 0;
            self.new_tab(cx);
            return;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        } else if index < self.active {
            self.active -= 1;
        }
        cx.notify();
    }

    fn select_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.tabs.len() && self.active != index {
            self.active = index;
            cx.notify();
        }
    }

    pub fn restart(&mut self, cx: &mut Context<Self>) {
        let rows = self.rows;
        let cols = self.cols;
        let fallback_cwd = self.workspace.clone().or_else(sessions::home_directory);
        if let Some(tab) = self.tabs.get_mut(self.active) {
            if tab.cwd.is_none() {
                tab.cwd = fallback_cwd;
            }
            spawn_into_tab(tab, rows, cols, cx);
            cx.notify();
        } else {
            self.new_tab(cx);
        }
    }

    fn active_tab(&self) -> Option<&TerminalTab> {
        self.tabs.get(self.active)
    }

    fn active_tab_mut(&mut self) -> Option<&mut TerminalTab> {
        self.tabs.get_mut(self.active)
    }

    fn write_bytes(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        if bytes.is_empty() {
            return;
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.selection = None;
        if tab.scroll_offset != 0 {
            tab.scroll_offset = 0;
            if let Some(live) = &tab.live
                && let Ok(guard) = live.lock()
                && let Ok(mut parser) = guard.parser.lock()
            {
                parser.screen_mut().set_scrollback(0);
            }
        }
        if let Some(live) = &tab.live
            && let Ok(mut guard) = live.lock()
            && guard.exited.is_none()
        {
            let _ = guard.pty.input.write_all(bytes);
            let _ = guard.pty.input.flush();
        }
        cx.notify();
    }

    fn copy_selection_or_screen(&self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let Some(live) = &tab.live else {
            return;
        };
        let selection = tab.selection.filter(|sel| !sel.is_empty());
        let text = live
            .lock()
            .ok()
            .and_then(|guard| {
                guard.parser.lock().ok().map(|parser| {
                    if let Some(sel) = selection {
                        extract_selection_text(parser.screen(), sel)
                    } else {
                        parser.screen().contents()
                    }
                })
            })
            .unwrap_or_default();
        if !text.is_empty() {
            crate::platform::write_clipboard(cx, text);
        }
    }

    fn paste_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let bracketed = self
            .active_tab()
            .and_then(|tab| tab.live.as_ref())
            .and_then(|live| live.lock().ok())
            .and_then(|guard| {
                guard
                    .parser
                    .lock()
                    .ok()
                    .map(|p| p.screen().bracketed_paste())
            })
            .unwrap_or(false);
        let payload = encode_paste(&text, bracketed);
        self.write_bytes(&payload, cx);
    }

    fn clear_terminal(&mut self, cx: &mut Context<Self>) {
        self.write_bytes(&[0x0c], cx);
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let copy = (cfg!(target_os = "macos") && ks.modifiers.platform && ks.key == "c")
            || (!cfg!(target_os = "macos")
                && ks.modifiers.control
                && ks.modifiers.shift
                && ks.key.eq_ignore_ascii_case("c"));
        if copy {
            self.copy_selection_or_screen(cx);
            cx.stop_propagation();
            return;
        }
        let paste = (cfg!(target_os = "macos") && ks.modifiers.platform && ks.key == "v")
            || (!cfg!(target_os = "macos")
                && ks.modifiers.control
                && ks.modifiers.shift
                && ks.key.eq_ignore_ascii_case("v"));
        if paste {
            self.paste_clipboard(cx);
            cx.stop_propagation();
            return;
        }
        // Ctrl+Shift+T opens a new terminal tab while focused in the terminal.
        let new_tab = (!cfg!(target_os = "macos")
            && ks.modifiers.control
            && ks.modifiers.shift
            && ks.key.eq_ignore_ascii_case("t"))
            || (cfg!(target_os = "macos")
                && ks.modifiers.platform
                && ks.modifiers.shift
                && ks.key.eq_ignore_ascii_case("t"));
        if new_tab {
            self.new_tab(cx);
            cx.stop_propagation();
            return;
        }
        // Let app-level Cmd shortcuts bubble on macOS.
        if ks.modifiers.platform {
            return;
        }
        if let Some(bytes) = keystroke_to_bytes(ks) {
            self.write_bytes(&bytes, cx);
            cx.stop_propagation();
        }
    }

    fn on_scroll(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let delta_lines = match event.delta {
            gpui::ScrollDelta::Lines(delta) => delta.y.round() as isize,
            gpui::ScrollDelta::Pixels(delta) => (f32::from(delta.y) / 16.).round() as isize,
        };
        if delta_lines == 0 {
            return;
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let next = if delta_lines > 0 {
            tab.scroll_offset
                .saturating_add(delta_lines.unsigned_abs() * 3)
                .min(SCROLLBACK_LINES)
        } else {
            tab.scroll_offset
                .saturating_sub(delta_lines.unsigned_abs() * 3)
        };
        if let Some(live) = &tab.live
            && let Ok(guard) = live.lock()
            && let Ok(mut parser) = guard.parser.lock()
        {
            parser.screen_mut().set_scrollback(next);
            tab.scroll_offset = parser.screen().scrollback();
            tab.selection = None;
            cx.notify();
        }
    }

    fn cell_at(&self, position: Point<Pixels>) -> Option<CellPos> {
        let bounds = self.surface_bounds.get()?;
        let x = (f32::from(position.x - bounds.origin.x) - SURFACE_PADDING).max(0.);
        let y = (f32::from(position.y - bounds.origin.y) - SURFACE_PADDING).max(0.);
        let col = ((x / self.cell_width.max(1.)).floor() as u16).min(self.cols.saturating_sub(1));
        let row = ((y / self.line_height.max(1.)).floor() as u16).min(self.rows.saturating_sub(1));
        Some(CellPos { row, col })
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        cx.stop_propagation();
        let Some(pos) = self.cell_at(event.position) else {
            return;
        };
        let cols = self.cols;
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if event.click_count >= 3 {
            tab.selection = Some(TerminalSelection {
                anchor: CellPos {
                    row: pos.row,
                    col: 0,
                },
                head: CellPos {
                    row: pos.row,
                    col: cols.saturating_sub(1),
                },
                dragging: false,
            });
        } else if event.click_count == 2 {
            let row_text = tab
                .live
                .as_ref()
                .and_then(|live| live.lock().ok())
                .and_then(|guard| {
                    guard
                        .parser
                        .lock()
                        .ok()
                        .map(|p| row_plain_text(p.screen(), pos.row, cols))
                })
                .unwrap_or_default();
            if let Some((start_col, end_col)) = word_bounds_in_row(&row_text, pos.col as usize) {
                tab.selection = Some(TerminalSelection {
                    anchor: CellPos {
                        row: pos.row,
                        col: start_col as u16,
                    },
                    head: CellPos {
                        row: pos.row,
                        col: end_col as u16,
                    },
                    dragging: false,
                });
            } else {
                tab.selection = None;
            }
        } else {
            tab.selection = Some(TerminalSelection {
                anchor: pos,
                head: pos,
                dragging: true,
            });
        }
        cx.notify();
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_dragging = self
            .active_tab()
            .and_then(|tab| tab.selection)
            .is_some_and(|sel| sel.dragging);
        if !is_dragging {
            return;
        }
        let Some(pos) = self.cell_at(event.position) else {
            return;
        };
        if let Some(tab) = self.active_tab_mut()
            && let Some(sel) = &mut tab.selection
            && sel.head != pos
        {
            sel.head = pos;
            cx.notify();
        }
    }

    fn on_mouse_up(&mut self, _event: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let Some(sel) = &mut tab.selection
            && sel.dragging
        {
            sel.dragging = false;
            if sel.is_empty() {
                tab.selection = None;
            }
            cx.notify();
        }
    }

    fn resize_all(&mut self, rows: u16, cols: u16, cx: &mut Context<Self>) {
        let rows = rows.clamp(MIN_ROWS, MAX_ROWS);
        let cols = cols.clamp(MIN_COLS, MAX_COLS);
        if rows == self.rows && cols == self.cols {
            return;
        }
        self.rows = rows;
        self.cols = cols;
        for tab in &mut self.tabs {
            tab.selection = None;
            if let Some(live) = &tab.live
                && let Ok(guard) = live.lock()
            {
                guard.pty.resize(rows, cols);
                if let Ok(mut parser) = guard.parser.lock() {
                    parser
                        .screen_mut()
                        .set_size(non_zero_u16(rows), non_zero_u16(cols));
                }
            }
        }
        cx.notify();
    }

    fn snapshot_rows(
        &self,
        focused: bool,
        colors: &crate::ui::ThemeColors,
    ) -> (Vec<StyledRow>, Option<Option<i32>>) {
        let Some(tab) = self.active_tab() else {
            return (Vec::new(), None);
        };
        let Some(live) = &tab.live else {
            return (Vec::new(), None);
        };
        let Ok(guard) = live.lock() else {
            return (Vec::new(), None);
        };
        let exited = guard.exited;
        let selection = tab.selection.filter(|sel| !sel.is_empty());
        let Ok(parser) = guard.parser.lock() else {
            return (Vec::new(), exited);
        };
        let screen = parser.screen();
        let (rows, cols) = screen.size();
        let (rows, cols) = (rows.get(), cols.get());
        let cursor = (screen.scrollback() == 0 && !screen.hide_cursor() && exited.is_none())
            .then(|| screen.cursor_position());
        let mut rendered = Vec::with_capacity(rows as usize);

        for row in 0..rows {
            let mut text = String::with_capacity(cols as usize);
            let mut highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
            for col in 0..cols {
                let Some(cell) = screen.cell(row, col) else {
                    continue;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let start = text.len();
                let ch = cell.contents();
                if ch.is_empty() {
                    text.push(' ');
                } else {
                    text.push_str(ch);
                }
                let end = text.len();

                let is_cursor = cursor == Some((row, col));
                let is_selected = selection.is_some_and(|sel| sel.contains(row, col));
                let inverse = cell.inverse() ^ is_cursor;

                let mut fg = map_color(cell.fgcolor(), colors.text, colors);
                let mut bg = map_bg_color(cell.bgcolor(), colors);
                if inverse {
                    let prev_fg = fg;
                    fg = bg.unwrap_or(colors.editor_background);
                    bg = Some(if is_cursor && !focused {
                        colors.text_muted
                    } else if is_cursor {
                        colors.text_accent
                    } else {
                        prev_fg
                    });
                }
                if is_selected {
                    bg = Some(colors.text_accent.opacity(0.32));
                }

                let style = HighlightStyle {
                    color: Some(fg),
                    background_color: bg,
                    font_weight: cell.bold().then_some(FontWeight::BOLD),
                    underline: cell.underline().then_some(UnderlineStyle {
                        thickness: px(1.),
                        color: Some(fg),
                        wavy: false,
                    }),
                    ..Default::default()
                };
                if let Some((last_range, last_style)) = highlights.last_mut()
                    && last_range.end == start
                    && *last_style == style
                {
                    last_range.end = end;
                } else {
                    highlights.push((start..end, style));
                }
            }
            rendered.push((text, highlights));
        }

        (rendered, exited)
    }
}

fn spawn_into_tab(tab: &mut TerminalTab, rows: u16, cols: u16, cx: &mut Context<TerminalPanel>) {
    tab._pump_task = Task::ready(());
    tab.live = None;
    tab.error = None;
    tab.scroll_offset = 0;
    tab.selection = None;

    let (program, args) = default_shell();
    let env = shell_env();
    match pty::spawn_sized(&program, &args, &env, tab.cwd.as_deref(), rows, cols) {
        Ok(pty) => {
            let mut reader = match pty.reader.try_clone() {
                Ok(reader) => reader,
                Err(error) => {
                    tab.error = Some(error.to_string());
                    return;
                }
            };
            let parser = Arc::new(Mutex::new(vt100::Parser::new(
                non_zero_u16(rows),
                non_zero_u16(cols),
                SCROLLBACK_LINES,
            )));
            let live = Arc::new(Mutex::new(LiveTerminal {
                pty,
                parser: parser.clone(),
                exited: None,
            }));
            tab.live = Some(live.clone());

            let (mut tx, mut rx) = mpsc::channel::<bool>(4);
            let live_for_reader = Arc::downgrade(&live);
            thread::spawn(move || {
                let mut buf = [0u8; 8192];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            if let Ok(mut guard) = parser.lock() {
                                guard.process(&buf[..n]);
                            }
                            let _ = tx.try_send(false);
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                if let Some(live) = live_for_reader.upgrade()
                    && let Ok(mut guard) = live.lock()
                {
                    let code = match guard.pty.child.try_wait() {
                        pty::Status::Exited(code) => code,
                        pty::Status::Running => None,
                    };
                    guard.exited = Some(code);
                }
                let _ = tx.try_send(true);
            });

            tab._pump_task = cx.spawn(async move |this, cx| {
                while let Some(_ended) = rx.next().await {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            });
        }
        Err(error) => {
            tab.error = Some(t!("terminal-spawn-failed", error = error));
        }
    }
}

impl Render for TerminalPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        let settings = Settings::get(cx);
        let font = settings.buffer_font_family.clone();
        let font_size = settings.buffer_font_size.clamp(10., 18.);
        let line_height = (font_size * 1.4).round();
        let focused = self.focus_handle.is_focused(window);

        // Measure the exact advance width of one monospace cell for dynamic
        // resizing and pixel-accurate mouse text selection.
        let measure_run = TextRun {
            len: 1,
            font: gpui::font(font.clone()),
            color: colors.text,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let cell_width = f32::from(
            window
                .text_system()
                .shape_line(SharedString::from("M"), px(font_size), &[measure_run], None)
                .width,
        )
        .max(font_size * 0.5);
        self.cell_width = cell_width;
        self.line_height = line_height;

        if let Some(bounds) = self.surface_bounds.get() {
            let (rows, cols) = compute_grid_size(
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
                cell_width,
                line_height,
            );
            if rows != self.rows || cols != self.cols {
                self.resize_all(rows, cols, cx);
            }
        }

        let (lines, exited) = self.snapshot_rows(focused, &colors);
        let active_scroll = self.active_tab().map_or(0, |tab| tab.scroll_offset);
        let active_error = self.active_tab().and_then(|tab| tab.error.clone());
        let multiple_tabs = self.tabs.len() > 1;

        let tab_pills: Vec<AnyElement> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(index, tab)| {
                let is_active = index == self.active;
                let tab_exited = tab
                    .live
                    .as_ref()
                    .and_then(|live| live.lock().ok())
                    .and_then(|g| g.exited);
                let dot_color = if tab.error.is_some() {
                    Color::Error
                } else if tab_exited.is_some() {
                    Color::Muted
                } else if tab.live.is_some() {
                    Color::Success
                } else {
                    Color::Muted
                };
                let label = match tab_exited {
                    Some(Some(code)) if is_active => t!("terminal-exited-code", code = code),
                    Some(None) if is_active => t!("terminal-exited"),
                    _ => tab.title.clone(),
                };
                h_flex()
                    .id(ElementId::Name(format!("terminal-tab:{}", tab.id).into()))
                    .flex_none()
                    .max_w(px(150.))
                    .h(ui_px(22., cx))
                    .pl(px(6.))
                    .pr(if multiple_tabs { px(2.) } else { px(6.) })
                    .gap(px(5.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(if is_active {
                        colors.border_variant
                    } else {
                        gpui::transparent_black()
                    })
                    .bg(if is_active {
                        colors.elevated_surface_background
                    } else {
                        gpui::transparent_black()
                    })
                    .cursor_pointer()
                    .when(!is_active, |this| {
                        this.hover(|style| style.bg(colors.ghost_element_hover))
                    })
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.close_tab(index, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_tab(index, cx);
                        window.focus(&this.focus_handle);
                    }))
                    .child(Indicator::dot(dot_color))
                    .child(
                        div().min_w(px(0.)).child(
                            Label::new(label)
                                .size(LabelSize::XSmall)
                                .color(if is_active {
                                    Color::Default
                                } else {
                                    Color::Muted
                                })
                                .monospace()
                                .truncate(),
                        ),
                    )
                    .when(multiple_tabs, |this| {
                        this.child(
                            IconButton::new(
                                ElementId::Name(format!("terminal-close:{}", tab.id).into()),
                                IconName::Close,
                            )
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(t!("terminal-close-tab")))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.close_tab(index, cx);
                                },
                            )),
                        )
                    })
                    .into_any_element()
            })
            .collect();

        let toolbar = h_flex()
            .flex_none()
            .h(ui_px(30., cx))
            .pl(px(6.))
            .pr(px(6.))
            .gap(px(4.))
            .border_b_1()
            .border_color(colors.border_variant)
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .gap(px(3.))
                    .children(tab_pills)
                    .child(
                        IconButton::new("terminal-new-tab", IconName::Plus)
                            .size(ButtonSize::Compact)
                            .icon_size(IconSize::XSmall)
                            .tooltip(Tooltip::text(t!("terminal-new-tab")))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.new_tab(cx);
                                window.focus(&this.focus_handle);
                            })),
                    ),
            )
            .when(active_scroll > 0, |this| {
                this.child(
                    Label::new(format!("↑{active_scroll}"))
                        .size(LabelSize::XSmall)
                        .color(Color::Accent),
                )
            })
            .child(
                IconButton::new("terminal-copy", IconName::Copy)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("terminal-copy")))
                    .on_click(cx.listener(|this, _, _, cx| this.copy_selection_or_screen(cx))),
            )
            .child(
                IconButton::new("terminal-clear", IconName::Dash)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("terminal-clear")))
                    .on_click(cx.listener(|this, _, _, cx| this.clear_terminal(cx))),
            )
            .child(
                IconButton::new("terminal-restart", IconName::Refresh)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("terminal-restart")))
                    .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
            );

        let body: AnyElement = if let Some(error) = active_error {
            v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .px(px(16.))
                .child(Label::new(error).size(LabelSize::Small).color(Color::Error))
                .child(
                    Button::new("terminal-retry", t!("terminal-restart"))
                        .icon(IconName::Refresh)
                        .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                )
                .into_any_element()
        } else {
            let bounds_cell = self.surface_bounds.clone();
            let current_rows = self.rows;
            let current_cols = self.cols;
            let entity = cx.entity().downgrade();
            let resize_observer = gpui::canvas(
                move |bounds, _window, cx| {
                    bounds_cell.set(Some(bounds));
                    let (rows, cols) = compute_grid_size(
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                        cell_width,
                        line_height,
                    );
                    if rows != current_rows || cols != current_cols {
                        let entity = entity.clone();
                        cx.defer(move |cx| {
                            let _ = entity.update(cx, |this, cx| this.resize_all(rows, cols, cx));
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full();

            let _ = exited;
            v_flex()
                .id("terminal-surface")
                .relative()
                .flex_1()
                .min_h(px(0.))
                .overflow_hidden()
                .p(px(SURFACE_PADDING))
                .bg(colors.editor_background)
                .cursor_text()
                .font_family(font)
                .text_size(px(font_size))
                .line_height(px(line_height))
                .track_focus(&self.focus_handle)
                .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(|this, _, window, cx| {
                        window.focus(&this.focus_handle);
                        this.paste_clipboard(cx);
                        cx.stop_propagation();
                    }),
                )
                .on_mouse_move(cx.listener(Self::on_mouse_move))
                .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
                .on_key_down(cx.listener(Self::on_key_down))
                .on_scroll_wheel(cx.listener(|this, event, _, cx| this.on_scroll(event, cx)))
                .child(resize_observer)
                .children(lines.into_iter().map(|(text, highlights)| {
                    div()
                        .w_full()
                        .h(px(line_height))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(StyledText::new(text).with_highlights(highlights))
                }))
                .into_any_element()
        };

        v_flex().size_full().child(toolbar).child(body)
    }
}

fn non_zero_u16(value: u16) -> NonZeroU16 {
    NonZeroU16::new(value.max(1)).expect("non-zero u16")
}

fn compute_grid_size(width: f32, height: f32, cell_width: f32, line_height: f32) -> (u16, u16) {
    let usable_w = (width - SURFACE_PADDING * 2.).max(0.);
    let usable_h = (height - SURFACE_PADDING * 2.).max(0.);
    let cols = ((usable_w / cell_width.max(1.)).floor() as u16).clamp(MIN_COLS, MAX_COLS);
    let rows = ((usable_h / line_height.max(1.)).floor() as u16).clamp(MIN_ROWS, MAX_ROWS);
    (rows, cols)
}

fn encode_paste(text: &str, bracketed: bool) -> Vec<u8> {
    if !bracketed {
        return text.as_bytes().to_vec();
    }
    let mut out = Vec::with_capacity(text.len() + 12);
    out.extend_from_slice(b"\x1b[200~");
    out.extend_from_slice(text.as_bytes());
    out.extend_from_slice(b"\x1b[201~");
    out
}

fn row_plain_text(screen: &vt100::Screen, row: u16, cols: u16) -> String {
    let mut line = String::with_capacity(cols as usize);
    for col in 0..cols {
        if let Some(cell) = screen.cell(row, col) {
            if cell.is_wide_continuation() {
                continue;
            }
            let ch = cell.contents();
            if ch.is_empty() {
                line.push(' ');
            } else {
                line.push_str(ch);
            }
        }
    }
    line
}

fn extract_selection_text(screen: &vt100::Screen, selection: TerminalSelection) -> String {
    if selection.is_empty() {
        return String::new();
    }
    let (rows, cols) = screen.size();
    let (rows, cols) = (rows.get(), cols.get());
    let (start, end) = selection.ordered();
    let last_row = end.row.min(rows.saturating_sub(1));
    let mut out = Vec::new();
    for row in start.row..=last_row {
        let col_start = if row == start.row { start.col } else { 0 };
        let col_end = if row == end.row {
            end.col.min(cols.saturating_sub(1))
        } else {
            cols.saturating_sub(1)
        };
        let mut line = String::new();
        for col in col_start..=col_end {
            if let Some(cell) = screen.cell(row, col) {
                if cell.is_wide_continuation() {
                    continue;
                }
                let ch = cell.contents();
                if ch.is_empty() {
                    line.push(' ');
                } else {
                    line.push_str(ch);
                }
            }
        }
        out.push(line.trim_end_matches(' ').to_string());
    }
    out.join("\n")
}

fn word_bounds_in_row(line: &str, target_col: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    if target_col >= chars.len() {
        return None;
    }
    let is_word = |c: char| !c.is_whitespace() && !matches!(c, '(' | ')' | '[' | ']' | '"' | '\'');
    if !is_word(chars[target_col]) {
        return None;
    }
    let mut start = target_col;
    while start > 0 && is_word(chars[start - 1]) {
        start -= 1;
    }
    let mut end = target_col;
    while end + 1 < chars.len() && is_word(chars[end + 1]) {
        end += 1;
    }
    Some((start, end))
}

fn default_shell() -> (PathBuf, Vec<OsString>) {
    #[cfg(target_os = "windows")]
    {
        if let Some(pwsh) = crate::pi::find_on_path("pwsh") {
            return (pwsh, vec![OsString::from("-NoLogo")]);
        }
        if let Some(ps) = crate::pi::find_on_path("powershell") {
            return (ps, vec![OsString::from("-NoLogo")]);
        }
        (PathBuf::from("cmd.exe"), Vec::new())
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(shell) = std::env::var_os("SHELL").filter(|s| !s.is_empty()) {
            let path = PathBuf::from(shell);
            if path.is_file() {
                return (path, Vec::new());
            }
        }
        for fallback in ["/bin/bash", "/bin/zsh", "/bin/sh"] {
            let path = PathBuf::from(fallback);
            if path.is_file() {
                return (path, Vec::new());
            }
        }
        (PathBuf::from("/bin/sh"), Vec::new())
    }
}

fn shell_env() -> Vec<(&'static str, OsString)> {
    vec![
        ("TERM", OsString::from("xterm-256color")),
        ("COLORTERM", OsString::from("truecolor")),
    ]
}

/// Converts a GPUI `Keystroke` into VT100/ANSI byte sequences for the PTY.
pub(crate) fn keystroke_to_bytes(ks: &Keystroke) -> Option<Vec<u8>> {
    // Ctrl+<letter> (e.g. Ctrl+C -> 0x03, Ctrl+D -> 0x04, Ctrl+L -> 0x0c).
    if ks.modifiers.control && !ks.modifiers.alt && !ks.modifiers.platform {
        let key = ks.key.as_str();
        if key.len() == 1 {
            let b = key.as_bytes()[0].to_ascii_lowercase();
            if b.is_ascii_lowercase() {
                return Some(vec![b - b'a' + 1]);
            }
            return match b {
                b'[' => Some(vec![0x1b]),
                b'\\' => Some(vec![0x1c]),
                b']' => Some(vec![0x1d]),
                b'^' => Some(vec![0x1e]),
                b'_' => Some(vec![0x1f]),
                _ => None,
            };
        }
    }

    let special: Option<&[u8]> = match ks.key.as_str() {
        "enter" => Some(b"\r"),
        "backspace" => Some(b"\x7f"),
        "tab" => Some(if ks.modifiers.shift { b"\x1b[Z" } else { b"\t" }),
        "escape" => Some(b"\x1b"),
        "up" => Some(b"\x1b[A"),
        "down" => Some(b"\x1b[B"),
        "right" => Some(b"\x1b[C"),
        "left" => Some(b"\x1b[D"),
        "home" => Some(b"\x1b[H"),
        "end" => Some(b"\x1b[F"),
        "delete" => Some(b"\x1b[3~"),
        "pageup" => Some(b"\x1b[5~"),
        "pagedown" => Some(b"\x1b[6~"),
        _ => None,
    };
    if let Some(seq) = special {
        return Some(seq.to_vec());
    }

    if let Some(ch) = &ks.key_char
        && !ch.is_empty()
    {
        if ks.modifiers.alt {
            let mut out = vec![0x1b];
            out.extend_from_slice(ch.as_bytes());
            return Some(out);
        }
        return Some(ch.as_bytes().to_vec());
    }

    None
}

fn map_color(color: vt100::Color, default: Hsla, theme: &crate::ui::ThemeColors) -> Hsla {
    match color {
        vt100::Color::Default => default,
        vt100::Color::Idx(idx) => ansi_index_color(idx, theme),
        vt100::Color::Rgb(r, g, b) => rgb_hsla(r, g, b),
    }
}

fn map_bg_color(color: vt100::Color, theme: &crate::ui::ThemeColors) -> Option<Hsla> {
    match color {
        vt100::Color::Default => None,
        vt100::Color::Idx(idx) => Some(ansi_index_color(idx, theme)),
        vt100::Color::Rgb(r, g, b) => Some(rgb_hsla(r, g, b)),
    }
}

fn rgb_hsla(r: u8, g: u8, b: u8) -> Hsla {
    gpui::rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32)).into()
}

fn ansi_index_color(idx: u8, theme: &crate::ui::ThemeColors) -> Hsla {
    match idx {
        0 => rgb_hsla(0x1f, 0x24, 0x30),
        1 => theme.error,
        2 => theme.success,
        3 => theme.warning,
        4 => theme.info,
        5 => rgb_hsla(0xd4, 0x8f, 0xff),
        6 => rgb_hsla(0x5c, 0xcf, 0xe6),
        7 => theme.text,
        8 => theme.text_muted,
        9 => rgb_hsla(0xff, 0x6b, 0x6b),
        10 => rgb_hsla(0xba, 0xe6, 0x7e),
        11 => rgb_hsla(0xff, 0xd5, 0x80),
        12 => rgb_hsla(0x73, 0xd0, 0xff),
        13 => rgb_hsla(0xdf, 0xbf, 0xff),
        14 => rgb_hsla(0x95, 0xe6, 0xcb),
        15 => rgb_hsla(0xff, 0xff, 0xff),
        16..=231 => {
            let n = idx - 16;
            let r = n / 36;
            let g = (n % 36) / 6;
            let b = n % 6;
            let level = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            rgb_hsla(level(r), level(g), level(b))
        }
        232..=255 => {
            let gray = 8 + (idx - 232) * 10;
            rgb_hsla(gray, gray, gray)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_control_navigation_and_printable_keystrokes() {
        let mut ctrl_c = Keystroke::parse("ctrl-c").unwrap();
        ctrl_c.key_char = None;
        assert_eq!(keystroke_to_bytes(&ctrl_c), Some(vec![0x03]));

        let up = Keystroke::parse("up").unwrap();
        assert_eq!(keystroke_to_bytes(&up), Some(b"\x1b[A".to_vec()));

        let enter = Keystroke::parse("enter").unwrap();
        assert_eq!(keystroke_to_bytes(&enter), Some(b"\r".to_vec()));

        let mut letter = Keystroke::parse("a").unwrap();
        letter.key_char = Some("a".to_string());
        assert_eq!(keystroke_to_bytes(&letter), Some(b"a".to_vec()));
    }

    #[test]
    fn vt100_parses_ansi_colored_output() {
        let mut parser = vt100::Parser::new(non_zero_u16(10), non_zero_u16(40), 100);
        parser.process(b"\x1b[32mhello\x1b[0m world\r\n");
        let screen = parser.screen();
        assert!(screen.contents().contains("hello world"));
        assert_eq!(screen.cell(0, 0).unwrap().fgcolor(), vt100::Color::Idx(2));
        assert_eq!(screen.cell(0, 6).unwrap().fgcolor(), vt100::Color::Default);
    }

    #[test]
    fn computes_grid_size_from_pixel_bounds_and_clamps() {
        assert_eq!(compute_grid_size(416., 356., 8., 17.), (20, 50));
        assert_eq!(compute_grid_size(20., 20., 8., 17.), (MIN_ROWS, MIN_COLS));
        assert_eq!(
            compute_grid_size(9000., 9000., 8., 17.),
            (MAX_ROWS, MAX_COLS)
        );
    }

    #[test]
    fn selection_extracts_single_and_multiline_text_and_word_bounds() {
        let mut parser = vt100::Parser::new(non_zero_u16(6), non_zero_u16(40), 100);
        parser.process(b"cargo test --locked\r\npassed 42 tests\r\n");
        let single = TerminalSelection {
            anchor: CellPos { row: 0, col: 6 },
            head: CellPos { row: 0, col: 9 },
            dragging: false,
        };
        assert_eq!(extract_selection_text(parser.screen(), single), "test");

        // Reversed drag direction (bottom-right to top-left) works identically.
        let multi = TerminalSelection {
            anchor: CellPos { row: 1, col: 8 },
            head: CellPos { row: 0, col: 11 },
            dragging: false,
        };
        assert_eq!(
            extract_selection_text(parser.screen(), multi),
            "--locked\npassed 42"
        );

        assert_eq!(word_bounds_in_row("cargo test --locked", 7), Some((6, 9)));
        assert_eq!(word_bounds_in_row("cargo test --locked", 5), None);
    }

    #[test]
    fn bracketed_paste_wraps_only_when_mode_is_enabled() {
        assert_eq!(encode_paste("echo hi\n", false), b"echo hi\n");
        assert_eq!(
            encode_paste("echo hi\n", true),
            b"\x1b[200~echo hi\n\x1b[201~"
        );
    }
}

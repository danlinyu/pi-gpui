//! Integrated interactive terminal dock panel backed by `pty.rs` (Unix PTY /
//! Windows ConPTY) and `vt100` for ANSI / 256-color / truecolor VT emulation.

use std::ffi::OsString;
use std::io::{Read as _, Write as _};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{
    AnyElement, App, Context, FocusHandle, Focusable, FontWeight, HighlightStyle, Hsla,
    KeyDownEvent, Keystroke, MouseButton, ScrollWheelEvent, StyledText, Task, UnderlineStyle,
    Window, div, px,
};

use crate::pty::{self, Pty};
use crate::sessions;
use crate::settings::Settings;
use crate::ui::prelude::*;

const DEFAULT_ROWS: u16 = 32;
const DEFAULT_COLS: u16 = 96;
const SCROLLBACK_LINES: usize = 1_000;

type StyledRow = (String, Vec<(std::ops::Range<usize>, HighlightStyle)>);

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

pub struct TerminalPanel {
    workspace: Option<PathBuf>,
    focus_handle: FocusHandle,
    live: Option<Arc<Mutex<LiveTerminal>>>,
    error: Option<String>,
    scroll_offset: usize,
    rows: u16,
    cols: u16,
    _pump_task: Task<()>,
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
            live: None,
            error: None,
            scroll_offset: 0,
            rows: DEFAULT_ROWS,
            cols: DEFAULT_COLS,
            _pump_task: Task::ready(()),
        }
    }

    pub fn set_workspace(&mut self, workspace: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.workspace == workspace {
            return;
        }
        let had_live = self.live.is_some();
        self.workspace = workspace;
        // Only auto-restart if a shell wasn't already running or cwd was never initialized.
        if !had_live && self.workspace.is_some() {
            cx.notify();
        }
    }

    /// Starts the interactive shell if one is not running yet.
    pub fn ensure_started(&mut self, cx: &mut Context<Self>) {
        if self.live.is_none() && self.error.is_none() {
            self.restart(cx);
        }
    }

    pub fn restart(&mut self, cx: &mut Context<Self>) {
        self._pump_task = Task::ready(());
        self.live = None;
        self.error = None;
        self.scroll_offset = 0;

        let cwd = self.workspace.clone().or_else(sessions::home_directory);
        let (program, args) = default_shell();
        let env = shell_env();
        let rows = self.rows;
        let cols = self.cols;

        match pty::spawn_sized(&program, &args, &env, cwd.as_deref(), rows, cols) {
            Ok(pty) => {
                let mut reader = match pty.reader.try_clone() {
                    Ok(reader) => reader,
                    Err(error) => {
                        self.error = Some(error.to_string());
                        cx.notify();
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
                self.live = Some(live.clone());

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

                self._pump_task = cx.spawn(async move |this, cx| {
                    while let Some(_ended) = rx.next().await {
                        if this.update(cx, |_, cx| cx.notify()).is_err() {
                            break;
                        }
                    }
                });
            }
            Err(error) => {
                self.error = Some(t!("terminal-spawn-failed", error = error));
            }
        }
        cx.notify();
    }

    fn write_bytes(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        if bytes.is_empty() {
            return;
        }
        if self.scroll_offset != 0 {
            self.scroll_offset = 0;
            if let Some(live) = &self.live
                && let Ok(guard) = live.lock()
                && let Ok(mut parser) = guard.parser.lock()
            {
                parser.screen_mut().set_scrollback(0);
            }
        }
        if let Some(live) = &self.live
            && let Ok(mut guard) = live.lock()
            && guard.exited.is_none()
        {
            let _ = guard.pty.input.write_all(bytes);
            let _ = guard.pty.input.flush();
        }
        cx.notify();
    }

    fn copy_screen(&self, cx: &mut Context<Self>) {
        let Some(live) = &self.live else {
            return;
        };
        let text = live
            .lock()
            .ok()
            .and_then(|guard| guard.parser.lock().ok().map(|p| p.screen().contents()))
            .unwrap_or_default();
        if !text.is_empty() {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        }
    }

    fn paste_clipboard(&mut self, cx: &mut Context<Self>) {
        if let Some(item) = cx.read_from_clipboard()
            && let Some(text) = item.text()
        {
            self.write_bytes(text.as_bytes(), cx);
        }
    }

    fn clear_terminal(&mut self, cx: &mut Context<Self>) {
        self.write_bytes(&[0x0c], cx);
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        // Platform copy/paste inside the terminal.
        let copy = (cfg!(target_os = "macos") && ks.modifiers.platform && ks.key == "c")
            || (!cfg!(target_os = "macos")
                && ks.modifiers.control
                && ks.modifiers.shift
                && ks.key.eq_ignore_ascii_case("c"));
        if copy {
            self.copy_screen(cx);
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
        // Let app-level shortcuts (Cmd/Ctrl+K, P, B, R, N, W, etc.) bubble unless Ctrl is a terminal control key.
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
        let next = if delta_lines > 0 {
            self.scroll_offset
                .saturating_add(delta_lines.unsigned_abs() * 3)
                .min(SCROLLBACK_LINES)
        } else {
            self.scroll_offset
                .saturating_sub(delta_lines.unsigned_abs() * 3)
        };
        if let Some(live) = &self.live
            && let Ok(guard) = live.lock()
            && let Ok(mut parser) = guard.parser.lock()
        {
            parser.screen_mut().set_scrollback(next);
            self.scroll_offset = parser.screen().scrollback();
            cx.notify();
        }
    }

    fn adjust_size(&mut self, rows: u16, cols: u16) {
        let rows = rows.clamp(8, 120);
        let cols = cols.clamp(30, 240);
        if rows == self.rows && cols == self.cols {
            return;
        }
        self.rows = rows;
        self.cols = cols;
        if let Some(live) = &self.live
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

    fn snapshot_rows(
        &self,
        focused: bool,
        colors: &crate::ui::ThemeColors,
    ) -> (Vec<StyledRow>, Option<Option<i32>>) {
        let Some(live) = &self.live else {
            return (Vec::new(), None);
        };
        let Ok(guard) = live.lock() else {
            return (Vec::new(), None);
        };
        let exited = guard.exited;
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
                let inverse = cell.inverse() ^ is_cursor;
                let mut fg = map_color(cell.fgcolor(), colors.text, colors);
                let mut bg = map_bg_color(cell.bgcolor(), colors);
                if inverse {
                    let orig_fg = fg;
                    fg = bg.unwrap_or(colors.editor_background);
                    bg = Some(if is_cursor && !focused {
                        colors.text_muted.opacity(0.4)
                    } else if is_cursor {
                        colors.text_accent
                    } else {
                        orig_fg
                    });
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
                    ..HighlightStyle::default()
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
            // Trim trailing plain spaces when cursor isn't on this row to keep layout lightweight.
            if cursor.map(|(r, _)| r) != Some(row) {
                let trimmed_len = text.trim_end_matches(' ').len();
                if trimmed_len == 0 {
                    text.clear();
                    text.push(' ');
                    highlights.clear();
                }
            }
            rendered.push((text, highlights));
        }
        (rendered, exited)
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

        // Adapt terminal columns slightly to viewport height when needed.
        let est_rows = ((f32::from(window.viewport_size().height) - 140.) / line_height)
            .floor()
            .max(12.) as u16;
        self.adjust_size(est_rows.min(60), self.cols);

        let (lines, exited) = self.snapshot_rows(focused, &colors);
        let cwd_label = self
            .workspace
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| t!("panel-terminal"));
        let status_color = if self.error.is_some() {
            Color::Error
        } else if exited.is_some() {
            Color::Muted
        } else if self.live.is_some() {
            Color::Success
        } else {
            Color::Muted
        };

        let toolbar = h_flex()
            .flex_none()
            .h(ui_px(30., cx))
            .pl(px(10.))
            .pr(px(6.))
            .gap(px(6.))
            .border_b_1()
            .border_color(colors.border_variant)
            .child(Indicator::dot(status_color))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Label::new(match exited {
                        Some(Some(code)) => t!("terminal-exited-code", code = code),
                        Some(None) => t!("terminal-exited"),
                        None => cwd_label,
                    })
                    .size(LabelSize::XSmall)
                    .color(Color::Muted)
                    .monospace()
                    .truncate(),
                ),
            )
            .when(self.scroll_offset > 0, |this| {
                this.child(
                    Label::new(format!("↑{}", self.scroll_offset))
                        .size(LabelSize::XSmall)
                        .color(Color::Accent),
                )
            })
            .child(
                IconButton::new("terminal-copy", IconName::Copy)
                    .size(ButtonSize::Compact)
                    .icon_size(IconSize::XSmall)
                    .tooltip(Tooltip::text(t!("terminal-copy")))
                    .on_click(cx.listener(|this, _, _, cx| this.copy_screen(cx))),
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

        let body: AnyElement = if let Some(error) = &self.error {
            v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .px(px(16.))
                .child(
                    Label::new(error.clone())
                        .size(LabelSize::Small)
                        .color(Color::Error),
                )
                .child(
                    Button::new("terminal-retry", t!("terminal-restart"))
                        .icon(IconName::Refresh)
                        .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                )
                .into_any_element()
        } else {
            let focus = self.focus_handle.clone();
            v_flex()
                .id("terminal-surface")
                .flex_1()
                .min_h(px(0.))
                .overflow_hidden()
                .p(px(8.))
                .bg(colors.editor_background)
                .font_family(font)
                .text_size(px(font_size))
                .line_height(px(line_height))
                .track_focus(&self.focus_handle)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.focus(&focus);
                    cx.stop_propagation();
                })
                .on_key_down(cx.listener(Self::on_key_down))
                .on_scroll_wheel(cx.listener(|this, event, _, cx| this.on_scroll(event, cx)))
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
}

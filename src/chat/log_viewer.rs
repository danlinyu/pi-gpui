//! One tool call in an overlay: the whole command or its arguments, and the
//! log, live while the command runs and complete once it ends (from the file
//! pi saves when it cuts long output).

use gpui::relative;

use super::*;

pub(super) const LOG_CONTEXT: &str = "ToolLog";
/// The tail of a log file larger than this is shown.
const MAX_FILE_BYTES: u64 = 16 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LogPart {
    /// What the agent asked for.
    Call,
    /// What came back.
    Output,
}

pub(super) struct LogViewer {
    pub row: usize,
    part: LogPart,
    /// The colors of each line of the call.
    line_colors: Vec<Vec<(std::ops::Range<usize>, gpui::Hsla)>>,
    lines: Vec<SharedString>,
    /// The row text the lines were split from; `None` once they come from
    /// the log file.
    source: Option<Arc<str>>,
    /// The whole text shown, for copying.
    text: Arc<str>,
    /// The text shown is a diff, so its lines get diff colors. Decided when
    /// the text changes, not on every frame.
    is_diff: bool,
    loading: bool,
    /// The file held more than the viewer reads.
    cut_bytes: u64,
    error: Option<String>,
    list: ListState,
    focus: FocusHandle,
    _load: Task<()>,
}

impl LogViewer {
    /// The lines follow the interface scale, and the list keeps the heights
    /// it measured, those of the lines out of view too: after a settings
    /// change they are measured again, like the rows of the chat.
    pub(super) fn remeasure(&self) {
        self.list.reset(self.lines.len());
    }
}

impl ChatView {
    pub(super) fn open_log(
        &mut self,
        row: usize,
        part: LogPart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Row::Tool {
            status, log, call, ..
        }) = self.rows.get(row)
        else {
            return;
        };
        let load_file =
            part == LogPart::Output && *status != ToolStatus::Running && log.file.is_some();
        let (text, line_colors) = match part {
            LogPart::Call => (
                call.text.clone(),
                crate::highlight::highlight_uncached(
                    &call.text,
                    call.language.as_deref(),
                    &cx.theme().colors.syntax,
                )
                .map(|colors| colors_by_line(&call.text, &colors))
                .unwrap_or_default(),
            ),
            LogPart::Output => (Arc::from(""), Vec::new()),
        };
        let lines: Vec<SharedString> = text
            .lines()
            .map(|line| SharedString::from(line.to_string()))
            .collect();
        // A log is read from its end, a call from its start.
        let alignment = match part {
            LogPart::Call => ListAlignment::Top,
            LogPart::Output => ListAlignment::Bottom,
        };
        let focus = cx.focus_handle();
        window.focus(&focus);
        self.log_viewer = Some(LogViewer {
            row,
            part,
            line_colors,
            list: ListState::new(lines.len(), alignment, px(400.)),
            lines,
            source: None,
            text,
            is_diff: false,
            loading: false,
            cut_bytes: 0,
            error: None,
            focus,
            _load: Task::ready(()),
        });
        self.sync_log_viewer();
        if load_file {
            self.load_log_file(cx);
        }
        cx.notify();
    }

    pub(super) fn close_log(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.log_viewer.take().is_some() {
            window.focus(&self.composer.read(cx).focus_handle(cx));
            cx.notify();
        }
    }

    pub(super) fn log_close(&mut self, _: &LogClose, window: &mut Window, cx: &mut Context<Self>) {
        self.close_log(window, cx);
    }

    /// Takes the row's latest output, unless the full file is shown.
    fn sync_log_viewer(&mut self) {
        let Some(viewer) = &mut self.log_viewer else {
            return;
        };
        let Some(Row::Tool { name, log, .. }) = self.rows.get(viewer.row) else {
            return;
        };
        if viewer.part == LogPart::Call
            || viewer.loading
            || (viewer.source.is_none() && !viewer.lines.is_empty())
            || viewer
                .source
                .as_ref()
                .is_some_and(|source| Arc::ptr_eq(source, &log.text))
        {
            return;
        }
        let lines: Vec<SharedString> = log
            .text
            .lines()
            .map(|line| SharedString::from(line.to_string()))
            .collect();
        let previous = viewer.lines.len();
        // Appended lines keep the scroll position; a moved window (pi sends
        // only the newest lines of a long run) starts over at the bottom.
        let appended = lines.len() >= previous
            && previous > 0
            && lines[..previous - 1] == viewer.lines[..previous - 1];
        if appended {
            viewer
                .list
                .splice(previous - 1..previous, lines.len() - previous + 1);
        } else {
            viewer.list.reset(lines.len());
        }
        viewer.lines = lines;
        viewer.is_diff = crate::highlight::looks_like_diff(&log.text, name == "edit");
        viewer.text = log.text.clone();
        viewer.source = Some(log.text.clone());
    }

    /// Reads the complete output pi saved, in the background.
    pub(super) fn load_log_file(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = &mut self.log_viewer else {
            return;
        };
        let Some(Row::Tool { name, log, .. }) = self.rows.get(viewer.row) else {
            return;
        };
        let Some(file) = log.file.clone() else {
            return;
        };
        let is_edit = name == "edit";
        viewer.loading = true;
        let row = viewer.row;
        let read = cx.background_spawn(async move { read_tail(&file) });
        viewer._load = cx.spawn(async move |this, cx| {
            let result = read.await;
            this.update(cx, |this, cx| {
                let Some(viewer) = this.log_viewer.as_mut().filter(|viewer| viewer.row == row)
                else {
                    return;
                };
                viewer.loading = false;
                match result {
                    Ok((text, cut_bytes)) => {
                        viewer.lines = text
                            .lines()
                            .map(|line| SharedString::from(line.to_string()))
                            .collect();
                        viewer.list.reset(viewer.lines.len());
                        viewer.is_diff = crate::highlight::looks_like_diff(&text, is_edit);
                        viewer.text = Arc::from(text);
                        viewer.source = None;
                        viewer.cut_bytes = cut_bytes;
                    }
                    // Cleaned up temp files: the row's own output stays.
                    Err(error) => viewer.error = Some(error),
                }
                cx.notify();
            })
            .ok();
        });
    }

    pub(super) fn render_log_viewer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(row) = self.log_finished.take()
            && self
                .log_viewer
                .as_ref()
                .is_some_and(|viewer| viewer.row == row && viewer.part == LogPart::Output)
        {
            self.load_log_file(cx);
        }
        self.sync_log_viewer();
        let viewer = self.log_viewer.as_ref()?;
        let Some(Row::Tool {
            name,
            detail,
            call,
            status,
            log,
            ..
        }) = self.rows.get(viewer.row)
        else {
            return None;
        };
        let colors = cx.theme().colors.clone();
        let running = *status == ToolStatus::Running;
        let row = viewer.row;
        let part = viewer.part;
        let parts = (!call.text.is_empty()).then(|| {
            h_flex().flex_none().gap(px(2.)).children(
                [
                    (LogPart::Call, t!("log-call")),
                    (LogPart::Output, t!("log-output")),
                ]
                .map(|(other, label)| {
                    let selected = other == part;
                    div()
                        .id(ElementId::Name(format!("log-part:{label}").into()))
                        .px(px(8.))
                        .py(px(2.))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .when(selected, |this| this.bg(colors.ghost_element_selected))
                        .when(!selected, |this| {
                            this.hover(|style| style.bg(colors.ghost_element_hover))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_log(row, other, window, cx)
                        }))
                        .child(Label::new(label).size(LabelSize::Small).color(if selected {
                            Color::Default
                        } else {
                            Color::Muted
                        }))
                }),
            )
        });

        let mut facts = vec![match status {
            ToolStatus::Running => "running".to_string(),
            ToolStatus::Done => "done".to_string(),
            ToolStatus::Failed => "failed".to_string(),
        }];
        match (running, log.started, log.duration_ms) {
            (true, Some(started), _) => {
                facts.push(t!("duration-s", seconds = started.elapsed().as_secs()))
            }
            (false, _, Some(ms)) => facts.push(format_duration(ms)),
            _ => {}
        }
        facts.push(t!("log-lines", count = viewer.lines.len()));

        // Where the text shown comes from, when it is not everything.
        let note = if part == LogPart::Call {
            None
        } else if viewer.loading {
            Some(t!("log-loading"))
        } else if let Some(error) = &viewer.error {
            Some(t!("log-file-gone", error = error))
        } else if viewer.cut_bytes > 0 {
            Some(t!(
                "log-showing-the-end",
                megabytes = viewer.cut_bytes >> 20
            ))
        } else if running && log.file.is_some() {
            Some(t!("log-live").to_string())
        } else if !running && viewer.source.is_some() && log.text.contains("Full output: ") {
            Some(t!("log-cut-and-gone"))
        } else {
            None
        };

        let body = if viewer.lines.is_empty() {
            h_flex()
                .flex_1()
                .justify_center()
                .py(px(40.))
                .child(
                    Label::new(if running {
                        t!("log-no-output-yet")
                    } else {
                        t!("log-no-output")
                    })
                    .size(LabelSize::Small)
                    .color(Color::Placeholder),
                )
                .into_any_element()
        } else {
            let font = crate::settings::Settings::get(cx)
                .buffer_font_family
                .clone();
            let is_diff = viewer.is_diff;
            let scrollbar = Scrollbar::new("log-scrollbar", viewer.list.clone());
            let lines = list(
                viewer.list.clone(),
                cx.processor(move |this, index: usize, _, cx| {
                    let Some(line) = this
                        .log_viewer
                        .as_ref()
                        .and_then(|viewer| viewer.lines.get(index))
                    else {
                        return div().into_any_element();
                    };
                    let diff_style = is_diff
                        .then(|| crate::highlight::diff_line_style(line, &cx.theme().colors))
                        .flatten();
                    let text = if line.is_empty() {
                        SharedString::new_static(" ")
                    } else {
                        line.clone()
                    };
                    let spans = diff_style
                        .map(|(color, _)| {
                            vec![(
                                0..text.len(),
                                crate::selectable::SpanStyle {
                                    color: Some(color),
                                    ..Default::default()
                                },
                            )]
                        })
                        .or_else(|| {
                            let colors = this.log_viewer.as_ref()?.line_colors.get(index)?;
                            Some(highlight_spans(colors))
                        })
                        .unwrap_or_default();
                    div()
                        .px(px(14.))
                        .when_some(diff_style.and_then(|(_, bg)| bg), |this, bg| this.bg(bg))
                        .child(
                            SelectableText::new(
                                SharedString::from(format!("log:{row}:{index}")),
                                text,
                                &this.selection,
                            )
                            .spans(spans)
                            .size(LabelSize::XSmall)
                            .monospace(),
                        )
                        .into_any_element()
                }),
            )
            .font_family(font)
            .size_full()
            .py(px(8.));
            div()
                .relative()
                .flex_1()
                .min_h(px(0.))
                .child(lines)
                .child(scrollbar)
                .into_any_element()
        };

        let copy_text = viewer.text.clone();
        let file = log
            .file
            .clone()
            .filter(|_| part == LogPart::Output && viewer.source.is_none());
        let editor_text = viewer.text.clone();
        Some(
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
                    cx.listener(|this, _, window, cx| this.close_log(window, cx)),
                )
                .child(
                    v_flex()
                        .key_context(LOG_CONTEXT)
                        .track_focus(&viewer.focus)
                        .w(px(980.))
                        .max_w(relative(0.94))
                        .h(relative(0.86))
                        .rounded(px(10.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.editor_background)
                        .shadow_lg()
                        .overflow_hidden()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            h_flex()
                                .flex_none()
                                .gap(px(8.))
                                .px(px(14.))
                                .py(px(8.))
                                .border_b_1()
                                .border_color(colors.border_variant)
                                .bg(colors.panel_background)
                                .child(match status {
                                    ToolStatus::Running => Spinner::new()
                                        .size(IconSize::XSmall)
                                        .color(Color::Accent)
                                        .into_any_element(),
                                    ToolStatus::Done => Icon::new(IconName::Check)
                                        .size(IconSize::XSmall)
                                        .color(Color::Success)
                                        .into_any_element(),
                                    ToolStatus::Failed => Icon::new(IconName::Close)
                                        .size(IconSize::XSmall)
                                        .color(Color::Error)
                                        .into_any_element(),
                                })
                                .child(Label::new(name.clone()).weight(FontWeight::MEDIUM))
                                .child(
                                    div().flex_1().min_w(px(0.)).child(
                                        Label::new(attachments::display_text(detail))
                                            .size(LabelSize::Small)
                                            .color(Color::Muted)
                                            .monospace()
                                            .truncate(),
                                    ),
                                )
                                .children(parts)
                                .child(
                                    Label::new(facts.join(" · "))
                                        .size(LabelSize::XSmall)
                                        .color(Color::Placeholder),
                                )
                                .child(
                                    IconButton::new("log-copy", IconName::Copy)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::text(match part {
                                            LogPart::Call => t!("log-copy-the-call"),
                                            LogPart::Output => t!("log-copy-the-log"),
                                        }))
                                        .on_click(move |_, _, cx| {
                                            crate::platform::write_clipboard(
                                                cx,
                                                copy_text.to_string(),
                                            )
                                        }),
                                )
                                .child(
                                    IconButton::new("log-open", IconName::File)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::text(t!("log-open-in-editor")))
                                        .on_click(move |_, _, _| {
                                            open_log_in_editor(file.as_deref(), &editor_text)
                                        }),
                                )
                                .child(
                                    IconButton::new("log-close", IconName::Close)
                                        .size(ButtonSize::Compact)
                                        .icon_size(IconSize::XSmall)
                                        .tooltip(Tooltip::with_keys(t!("log-close"), "Esc"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.close_log(window, cx)
                                        })),
                                ),
                        )
                        .children(note.map(|note| {
                            h_flex()
                                .flex_none()
                                .gap(px(6.))
                                .px(px(14.))
                                .py(px(5.))
                                .border_b_1()
                                .border_color(colors.border_variant)
                                .child(
                                    Icon::new(IconName::Info)
                                        .size(IconSize::XSmall)
                                        .color(Color::Muted),
                                )
                                .child(Label::new(note).size(LabelSize::XSmall).color(Color::Muted))
                        }))
                        .child(body),
                )
                .into_any_element(),
        )
    }
}

/// The file, or its last `MAX_FILE_BYTES` and how many bytes came before.
fn read_tail(path: &Path) -> Result<(String, u64), String> {
    let size = crate::place::metadata(path)
        .map_err(|error| error.to_string())?
        .len;
    let skip = size.saturating_sub(MAX_FILE_BYTES);
    let bytes =
        crate::place::read_from(path, skip, MAX_FILE_BYTES).map_err(|error| error.to_string())?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    // Start at a whole line when the head was skipped.
    if skip > 0
        && let Some(newline) = text.find('\n')
    {
        text.drain(..=newline);
    }
    Ok((text, skip))
}

/// The log file itself, or the text in a temporary file.
fn open_log_in_editor(file: Option<&Path>, text: &str) {
    if let Some(file) = file.filter(|file| !crate::remote_path::is_remote(file)) {
        crate::platform::open_in_editor(file);
        return;
    }
    let path = std::env::temp_dir().join(format!(
        "pi-gpui-log-{}.log",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|age| age.as_millis())
            .unwrap_or_default()
    ));
    match std::fs::write(&path, text) {
        Ok(()) => crate::platform::open_in_editor(&path),
        Err(error) => eprintln!("pi-gpui: could not write {}: {error}", path.display()),
    }
}

/// Splits the colors of a text into those of its lines, as `str::lines` cuts
/// them.
fn colors_by_line(
    text: &str,
    colors: &[(std::ops::Range<usize>, gpui::Hsla)],
) -> Vec<Vec<(std::ops::Range<usize>, gpui::Hsla)>> {
    let mut start = 0;
    let mut next = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let end = start + line.trim_end_matches(['\r', '\n']).len();
            let mut of_line = Vec::new();
            while let Some((range, color)) = colors.get(next).filter(|(range, _)| range.start < end)
            {
                let cut = range.start.max(start) - start..range.end.min(end) - start;
                if !cut.is_empty() {
                    of_line.push((cut, *color));
                }
                // A color that goes on is looked at again on the next line.
                if range.end > end {
                    break;
                }
                next += 1;
            }
            start += line.len();
            while colors
                .get(next)
                .is_some_and(|(range, _)| range.end <= start)
            {
                next += 1;
            }
            of_line
        })
        .collect()
}

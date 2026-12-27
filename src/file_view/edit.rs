//! Editing a text file in its tab.
//!
//! pi writes to the same files, so nothing is overwritten unseen: before every
//! save the file must still be what the editor started from. As in Zed, a
//! file that changed on disk is simply read again while there are no edits,
//! and unsaved edits are kept over a restart (`drafts.rs`).

use gpui::Entity;
use sha2::{Digest as _, Sha256};

use super::*;
use crate::drafts::{self, FileEdits};

/// Typing pauses this long before the colors are worked out again.
const HIGHLIGHT_DELAY: Duration = Duration::from_millis(150);

/// A file as somebody else sees it; `None` when there is none.
type OnDisk = Option<Vec<u8>>;

/// The file was saved here.
pub struct FileSaved;

impl EventEmitter<FileSaved> for FileView {}

pub(super) struct Edit {
    input: Entity<TextInput>,
    /// The text in the file, as the editor has it (`\n` line ends).
    saved: SharedString,
    /// The file the edits started from.
    disk: OnDisk,
    /// What it has become since, by somebody else.
    changed: Option<OnDisk>,
    /// Why the last save did not work.
    failed: Option<String>,
    crlf: bool,
    dirty: bool,
    saving: bool,
    /// The text the colors were made for.
    highlighted: SharedString,
    _highlight: Task<()>,
    _look: Task<()>,
    _changes: Subscription,
}

enum Saved {
    Done(Vec<u8>, Option<FileStamp>),
    /// Somebody else changed it.
    Changed(OnDisk),
    Failed(String),
}

impl FileView {
    pub fn is_editing(&self) -> bool {
        self.edit.is_some()
    }

    /// Whether there are edits that are not in the file.
    pub fn is_dirty(&self) -> bool {
        self.edit.as_ref().is_some_and(|edit| edit.dirty)
    }

    /// Whether the file changed on disk under unsaved edits.
    pub fn has_conflict(&self) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|edit| edit.dirty && edit.changed.is_some())
    }

    pub(super) fn editor(&self) -> Option<&Entity<TextInput>> {
        self.edit.as_ref().map(|edit| &edit.input)
    }

    /// Small enough to color and lay out as a whole, and written back without
    /// losing a character.
    pub(super) fn can_edit(&self) -> bool {
        matches!(self.state, State::Text)
            && self.utf8
            && self.text.len() <= crate::highlight::MAX_HIGHLIGHTED_BYTES
    }

    pub(super) fn begin_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.is_some() || !self.can_edit() {
            return;
        }
        let line = self.first_shown_line();
        self.open_editor(Some(self.text.as_bytes().to_vec()), None, cx);
        if let Some(input) = self.editor().cloned() {
            input.update(cx, |input, cx| input.go_to_line(line, cx));
            window.focus(&input.focus_handle(cx));
        }
    }

    /// Edits from before a restart, or of a tab that was not saved.
    pub(super) fn restore_edits(&mut self, cx: &mut Context<Self>) {
        let Some(kept) = drafts::file_edits(&self.path, cx) else {
            return;
        };
        if self.edit.is_some() {
            return;
        }
        let path = self.path.clone();
        self._restore = cx.spawn(async move |this, cx| {
            let disk = cx.background_spawn(async move { read_disk(&path) }).await;
            this.update(cx, |this, cx| {
                // Without a connection to its machine: with the next read.
                if let Ok(disk) = disk
                    && this.edit.is_none()
                {
                    this.open_editor(disk, Some(kept), cx);
                }
            })
            .ok();
        });
    }

    fn open_editor(&mut self, disk: OnDisk, kept: Option<FileEdits>, cx: &mut Context<Self>) {
        self.stop_find(cx);
        self.selection
            .update(cx, |selection, cx| selection.clear(cx));
        let (saved, crlf) = as_text(disk.as_deref().unwrap_or_default());
        let text = kept
            .as_ref()
            .map_or(saved.clone(), |kept| kept.text.clone());
        let conflict = kept.is_some_and(|kept| kept.disk != fingerprint(&disk));
        let wrap = self.wrap;
        let input = cx.new(|cx| TextInput::editor(text.clone(), wrap, cx));
        self.edit = Some(Edit {
            dirty: text != saved,
            // With other contents in the file nobody knows what the edits
            // started from; saving has to ask.
            changed: conflict.then(|| disk.clone()),
            _changes: cx.observe(&input, |this, _, cx| this.text_edited(cx)),
            input,
            saved,
            disk,
            failed: None,
            crlf,
            saving: false,
            highlighted: SharedString::default(),
            _highlight: Task::ready(()),
            _look: Task::ready(()),
        });
        self.highlight_editor(false, cx);
        cx.notify();
    }

    fn text_edited(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else {
            return;
        };
        let text = edit.input.read(cx).text();
        let dirty = text != edit.saved;
        if text != edit.highlighted {
            let kept = dirty.then(|| FileEdits {
                text: text.clone(),
                disk: fingerprint(&edit.disk),
            });
            drafts::set_file_edits(&self.path, kept, cx);
        }
        if std::mem::replace(&mut edit.dirty, dirty) != dirty {
            cx.notify();
        }
        self.highlight_editor(true, cx);
    }

    /// New colors for the text; also after a change of the theme.
    pub(super) fn highlight_editor(&mut self, wait: bool, cx: &mut Context<Self>) {
        let path = self.path.clone();
        let colors = cx.theme().colors.syntax;
        let Some(edit) = &mut self.edit else {
            return;
        };
        let text = edit.input.read(cx).text();
        if wait && text == edit.highlighted {
            return;
        }
        edit.highlighted = text.clone();
        let input = edit.input.downgrade();
        edit._highlight = cx.spawn(async move |_, cx| {
            if wait {
                cx.background_executor().timer(HIGHLIGHT_DELAY).await;
            }
            let spans = cx.background_spawn(async move {
                crate::highlight::highlight_uncached(&text, language(&path), &colors)
            });
            let spans = spans.await.unwrap_or_default();
            input
                .update(cx, |input, cx| input.set_spans(spans, cx))
                .ok();
        });
    }

    /// Writes the edits to the file, unless somebody else changed it. The
    /// task says whether they are there now.
    pub fn save(&mut self, cx: &mut Context<Self>) -> Task<bool> {
        let Some(edit) = &mut self.edit else {
            return Task::ready(true);
        };
        if edit.saving {
            return Task::ready(false);
        }
        edit.saving = true;
        edit.failed = None;
        let text = edit.input.read(cx).text();
        let bytes = match edit.crlf {
            true => text.replace('\n', "\r\n").into_bytes(),
            false => text.as_bytes().to_vec(),
        };
        let expected = match &edit.changed {
            Some(_) => None,
            None => Some(edit.disk.clone()),
        };
        let path = self.path.clone();
        let write = cx.background_spawn(async move { write_checked(&path, expected, bytes) });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let saved = write.await;
            this.update(cx, |this, cx| this.saved(saved, text, cx))
                .unwrap_or(false)
        })
    }

    fn saved(&mut self, saved: Saved, text: SharedString, cx: &mut Context<Self>) -> bool {
        let Some(edit) = &mut self.edit else {
            return false;
        };
        edit.saving = false;
        cx.notify();
        match saved {
            Saved::Done(bytes, stamp) => {
                edit.disk = Some(bytes);
                edit.changed = None;
                edit.saved = text;
                self.stamp = stamp;
                // More may have been typed meanwhile.
                let now = edit.input.read(cx).text();
                edit.dirty = now != edit.saved;
                let kept = edit.dirty.then(|| FileEdits {
                    text: now,
                    disk: fingerprint(&edit.disk),
                });
                drafts::set_file_edits(&self.path, kept, cx);
                self.request_read(false, cx);
                cx.emit(FileSaved);
                true
            }
            Saved::Changed(disk) => {
                edit.changed = Some(disk);
                false
            }
            Saved::Failed(error) => {
                edit.failed = Some(error);
                false
            }
        }
    }

    pub(super) fn save_file(&mut self, _: &SaveFile, _: &mut Window, cx: &mut Context<Self>) {
        self.save(cx).detach();
    }

    /// Back to the read-only view, with the edits saved.
    fn finish_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_dirty() {
            self.close_editor(window, cx);
            return;
        }
        let save = self.save(cx);
        cx.spawn_in(window, async move |this, cx| {
            if save.await {
                this.update_in(cx, |this, window, cx| {
                    if !this.is_dirty() {
                        this.close_editor(window, cx);
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    fn close_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.discard_edits(cx);
        self.request_read(false, cx);
        window.focus(&self.focus_handle);
        cx.notify();
    }

    /// The edits are not wanted any more.
    pub fn discard_edits(&mut self, cx: &mut Context<Self>) {
        self.edit = None;
        drafts::set_file_edits(&self.path, None, cx);
    }

    /// The file has another stamp than before, and there is an editor.
    pub(super) fn look_at_disk(&mut self, cx: &mut Context<Self>) {
        let path = self.path.clone();
        let read = cx.background_spawn(async move { read_disk(&path) });
        let look = cx.spawn(async move |this, cx| {
            if let Ok(disk) = read.await {
                this.update(cx, |this, cx| this.found_on_disk(disk, cx))
                    .ok();
            }
        });
        if let Some(edit) = &mut self.edit {
            edit._look = look;
        }
    }

    fn found_on_disk(&mut self, disk: OnDisk, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else {
            return;
        };
        if edit.saving || edit.changed.as_ref() == Some(&disk) {
            return;
        }
        if disk == edit.disk {
            edit.changed = None;
        } else {
            let gone = disk.is_none();
            edit.changed = Some(disk);
            if !edit.dirty && !gone {
                self.load_changed(cx);
            }
        }
        cx.notify();
    }

    /// Takes the text somebody else wrote; the edits go. ⌘Z brings them back.
    fn load_changed(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.edit else {
            return;
        };
        let Some(disk) = edit.changed.take() else {
            return;
        };
        let editable = disk.as_ref().is_some_and(|bytes| {
            bytes.len() <= crate::highlight::MAX_HIGHLIGHTED_BYTES
                && !bytes.contains(&0)
                && std::str::from_utf8(bytes).is_ok()
        });
        if editable {
            let (text, crlf) = as_text(disk.as_deref().unwrap_or_default());
            edit.disk = disk;
            edit.saved = text.clone();
            edit.crlf = crlf;
            edit.dirty = false;
            edit.input.update(cx, |input, cx| input.reload(text, cx));
            drafts::set_file_edits(&self.path, None, cx);
            self.highlight_editor(false, cx);
        } else {
            self.discard_edits(cx);
        }
        self.request_read(false, cx);
    }

    /// The file on disk gives way to the edits.
    fn overwrite(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = &mut self.edit
            && let Some(disk) = edit.changed.take()
        {
            edit.disk = disk;
        }
        self.save(cx).detach();
    }

    pub(super) fn render_edit_buttons(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let button =
            |id: &'static str, label: String| Button::new(id, label).size(ButtonSize::Compact);
        if let Some(edit) = &self.edit {
            let save = button("file-save", t!("file-save"))
                .disabled(!edit.dirty || edit.saving)
                .tooltip(Tooltip::with_keys(t!("file-save-hint"), "⌘S"))
                .on_click(cx.listener(|this, _, _, cx| this.save(cx).detach()));
            let done = button("file-edit-done", t!("file-edit-done"))
                .on_click(cx.listener(|this, _, window, cx| this.finish_edit(window, cx)));
            return Some(
                h_flex()
                    .gap(px(2.))
                    .child(save)
                    .child(done)
                    .into_any_element(),
            );
        }
        if !matches!(self.state, State::Text) {
            return None;
        }
        let can_edit = self.can_edit();
        let hint = match can_edit {
            true => t!("file-edit-hint"),
            false if self.utf8 => t!("file-edit-too-large"),
            false => t!("file-edit-not-utf8"),
        };
        Some(
            button("file-edit", t!("file-edit"))
                .disabled(!can_edit)
                .tooltip(Tooltip::text(hint))
                .on_click(cx.listener(|this, _, window, cx| this.begin_edit(window, cx)))
                .into_any_element(),
        )
    }

    /// Above the text when the file and the edits cannot both stay.
    pub(super) fn render_edit_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let edit = self.edit.as_ref()?;
        let colors = cx.theme().colors.clone();
        let button =
            |id: &'static str, label: String| Button::new(id, label).size(ButtonSize::Compact);
        let load = || {
            button("file-disk-load", t!("file-disk-load"))
                .on_click(cx.listener(|this, _, _, cx| this.load_changed(cx)))
        };
        let overwrite = |label: String| {
            button("file-disk-overwrite", label)
                .on_click(cx.listener(|this, _, _, cx| this.overwrite(cx)))
        };
        let (text, actions) = match (&edit.failed, &edit.changed) {
            (Some(error), _) => (t!("file-save-failed", error = error), Vec::new()),
            (None, Some(Some(_))) => (
                t!("file-disk-changed"),
                vec![load(), overwrite(t!("file-disk-overwrite"))],
            ),
            (None, Some(None)) => (t!("file-disk-gone"), vec![overwrite(t!("file-save"))]),
            (None, None) => return None,
        };
        Some(
            h_flex()
                .flex_none()
                .min_h(ui_px(30., cx))
                .px(px(12.))
                .gap(px(8.))
                .border_b_1()
                .border_color(colors.warning)
                .bg(colors.warning.opacity(0.12))
                .child(
                    Icon::new(IconName::Warning)
                        .size(IconSize::Small)
                        .color(Color::Warning),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Label::new(text).size(LabelSize::Small)),
                )
                .children(actions)
                .into_any_element(),
        )
    }
}

fn read_disk(path: &Path) -> std::io::Result<OnDisk> {
    match place::read(path, MAX_TEXT_BYTES + 1) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// `expected` is `None` when the file is known to have changed.
fn write_checked(path: &Path, expected: Option<OnDisk>, bytes: Vec<u8>) -> Saved {
    let now = match read_disk(path) {
        Ok(now) => now,
        Err(error) => return Saved::Failed(error.to_string()),
    };
    // Somebody may have written the same text.
    if now.as_ref() != Some(&bytes) {
        if expected.as_ref() != Some(&now) {
            return Saved::Changed(now);
        }
        if let Err(error) = place::write(path, &bytes) {
            return Saved::Failed(error.to_string());
        }
    }
    let stamp = FileStamp::read(path);
    Saved::Done(bytes, stamp)
}

/// The text with `\n` line ends, and whether the file has `\r\n`. A file with
/// both gets one kind when it is saved, as in Zed.
fn as_text(bytes: &[u8]) -> (SharedString, bool) {
    let text = String::from_utf8_lossy(bytes);
    let crlf = text.contains("\r\n");
    (text.replace("\r\n", "\n").into(), crlf)
}

/// Tells after a restart whether the file is still the one the edits
/// started from.
fn fingerprint(disk: &OnDisk) -> String {
    disk.as_ref().map_or(String::new(), |bytes| {
        let hash = Sha256::digest(bytes);
        hash.iter().map(|byte| format!("{byte:02x}")).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_never_overwrites_the_work_of_somebody_else() {
        let directory = std::env::temp_dir().join(format!("pi-gpui-save-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("notes.txt");
        std::fs::write(&file, "one\n").unwrap();
        let start = read_disk(&file).unwrap();
        assert!(matches!(
            write_checked(&file, Some(start.clone()), b"two\n".to_vec()),
            Saved::Done(..)
        ));
        assert_eq!(std::fs::read(&file).unwrap(), b"two\n");

        // pi was here since `start`.
        let Saved::Changed(Some(now)) = write_checked(&file, Some(start), b"mine".to_vec()) else {
            panic!("overwritten");
        };
        assert_eq!(now, b"two\n");
        assert_eq!(std::fs::read(&file).unwrap(), b"two\n");
        // The same text from somebody else is no conflict.
        assert!(matches!(
            write_checked(&file, Some(None), b"two\n".to_vec()),
            Saved::Done(..)
        ));

        std::fs::remove_file(&file).unwrap();
        assert!(matches!(
            write_checked(&file, Some(Some(now)), b"mine".to_vec()),
            Saved::Changed(None)
        ));
        assert!(!file.exists());
        assert!(matches!(
            write_checked(&file, Some(None), b"mine".to_vec()),
            Saved::Done(..)
        ));
        assert_eq!(std::fs::read(&file).unwrap(), b"mine");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn line_ends_and_fingerprints() {
        assert_eq!(as_text(b"a\r\nb"), ("a\nb".into(), true));
        assert_eq!(as_text(b"a\nb"), ("a\nb".into(), false));
        assert_ne!(fingerprint(&None), fingerprint(&Some(Vec::new())));
        assert_eq!(fingerprint(&Some(b"a".to_vec())).len(), 64);
    }
}

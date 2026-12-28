//! Unsent text of the message field, per session, and unsaved edits of files
//! (`drafts.json` in the app data folder), so they are still there after
//! closing the session or the app.
//!
//! The file is a list with the oldest draft first:
//! `[{"session": "/….jsonl", "text": "…", "attachments": […]}]`. The text of a
//! new session has `"project"` and `"setup"` instead of `"session"`: pi writes
//! a session file with the first message, so until then there is nothing to
//! open again. The next new session in that project continues it. Edits have
//! `"file"` and `"disk"`, which tells whether the file is still the same.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gpui::{App, Global, SharedString};
use serde_json::{Value, json};

use crate::attachments::{Attachment, AttachmentKind};
use crate::sessions;
use crate::settings::Settings;
use crate::setups::SetupKey;

/// Changes are written at most this often while the user types.
const SAVE_INTERVAL: Duration = Duration::from_millis(400);
/// Past this many, the draft that was edited longest ago goes.
const MAX_DRAFTS: usize = 200;

/// What the message field holds: its text, and the files behind the
/// `[label]` chips in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub text: SharedString,
    pub attachments: Vec<Attachment>,
}

impl Draft {
    /// This draft and `next` below it. A file in `next` gets another label
    /// when this one has its label already.
    pub fn followed_by(mut self, next: Draft) -> Draft {
        if self.text.trim().is_empty() {
            return next;
        }
        if next.text.trim().is_empty() {
            return self;
        }
        let mut text = next.text.to_string();
        let mut attachments = next.attachments.clone();
        for index in 0..attachments.len() {
            let taken = |label: &str| {
                self.attachments.iter().any(|file| file.label == label)
                    || attachments
                        .iter()
                        .enumerate()
                        .any(|(other, file)| other != index && file.label == label)
            };
            let label = attachments[index].label.clone();
            if !self.attachments.iter().any(|file| file.label == label) {
                continue;
            }
            let free = (2..)
                .map(|copy| format!("{label} ({copy})"))
                .find(|label| !taken(label))
                .unwrap_or_default();
            let token = attachments[index].token();
            attachments[index].label = free;
            text = text.replacen(&token, &attachments[index].token(), 1);
        }
        self.text = format!("{}\n\n{text}", self.text.trim_end()).into();
        self.attachments.extend(attachments);
        self
    }
}

/// What a draft belongs to.
#[derive(Clone, Debug, PartialEq)]
pub enum Owner {
    /// The session in this file.
    Session(PathBuf),
    /// A new session with no message yet. `tab` is the open chat's handle;
    /// `None` when the app quit while the chat was open.
    NewSession {
        project: PathBuf,
        setup: SetupKey,
        tab: Option<String>,
    },
    /// Unsaved edits of this file, and a fingerprint of the file they
    /// started from.
    File { path: PathBuf, disk: String },
}

/// Edits of a file that are not saved.
pub struct FileEdits {
    pub text: SharedString,
    /// Fingerprint of the file they started from.
    pub disk: String,
}

impl Owner {
    pub fn new_session(project: &Path, tab: &str, cx: &App) -> Self {
        Owner::NewSession {
            project: project.to_path_buf(),
            setup: Settings::get(cx).setup_key(project),
            tab: Some(tab.to_string()),
        }
    }
}

/// The draft edited last is at the end.
type Drafts = Vec<(Owner, Draft)>;

struct DraftStore {
    path: Option<PathBuf>,
    drafts: Drafts,
    /// Counts the changes to `drafts`.
    revision: u64,
    /// The save loop runs; it picks up later changes by itself.
    saving: bool,
    /// The newest revision in the file. Locked while the file is written, so
    /// a slow write never replaces the one made on quit.
    written: Arc<Mutex<u64>>,
}

impl Global for DraftStore {}

/// Loads the drafts, and saves the last changes when the app quits.
pub fn init(cx: &mut App) {
    let path = sessions::app_data_directory().map(|directory| directory.join("drafts.json"));
    cx.set_global(DraftStore {
        drafts: path.as_deref().map(load).unwrap_or_default(),
        path,
        revision: 0,
        saving: false,
        written: Arc::new(Mutex::new(0)),
    });
    // gpui waits up to 100 ms for this, which covers quitting from the menu,
    // closing the last window and restarting for an update.
    cx.on_app_quit(|cx| {
        let save = cx.global::<DraftStore>().save();
        cx.background_executor().spawn(async move { save() })
    })
    .detach();
}

pub fn get(owner: &Owner, cx: &App) -> Option<Draft> {
    let store = cx.global::<DraftStore>();
    let (_, draft) = store.drafts.iter().find(|(other, _)| other == owner)?;
    Some(draft.clone())
}

/// The newest text a new session of the same project had when the app quit.
/// It belongs to `owner` from now on.
pub fn take_over(owner: &Owner, cx: &mut App) -> Option<Draft> {
    take_left(&mut cx.global_mut::<DraftStore>().drafts, owner)
}

/// Keeps `draft` for `owner`; an empty one removes what was kept.
pub fn set(owner: &Owner, draft: Draft, cx: &mut App) {
    let changed = put(&mut cx.global_mut::<DraftStore>().drafts, owner, draft);
    if changed {
        schedule_save(cx);
    }
}

/// Counts the change and makes sure the save loop runs.
fn schedule_save(cx: &mut App) {
    let store = cx.global_mut::<DraftStore>();
    store.revision += 1;
    if std::mem::replace(&mut store.saving, true) {
        return;
    }
    cx.spawn(async move |cx| {
        let mut saved = 0;
        loop {
            cx.background_executor().timer(SAVE_INTERVAL).await;
            let save = cx.update_global(|store: &mut DraftStore, _| {
                store.saving = store.revision != saved;
                saved = store.revision;
                store.saving.then(|| store.save())
            });
            let Ok(Some(save)) = save else {
                break;
            };
            cx.background_executor().spawn(async move { save() }).await;
        }
    })
    .detach();
}

pub fn file_edits(file: &Path, cx: &App) -> Option<FileEdits> {
    let store = cx.global::<DraftStore>();
    store.drafts.iter().find_map(|(owner, draft)| match owner {
        Owner::File { path, disk } if path == file => Some(FileEdits {
            text: draft.text.clone(),
            disk: disk.clone(),
        }),
        _ => None,
    })
}

/// The files with unsaved edits, the ones edited last at the end.
pub fn edited_files(cx: &App) -> Vec<PathBuf> {
    let store = cx.global::<DraftStore>();
    let owners = store.drafts.iter().map(|(owner, _)| owner);
    owners
        .filter_map(|owner| match owner {
            Owner::File { path, .. } => Some(path.clone()),
            _ => None,
        })
        .collect()
}

/// Keeps the edits of a file; `None` when they are saved or not wanted.
pub fn set_file_edits(file: &Path, edits: Option<FileEdits>, cx: &mut App) {
    let disk = edits.as_ref().map(|edits| edits.disk.as_str());
    let old = cx
        .global::<DraftStore>()
        .drafts
        .iter()
        .find_map(|(owner, _)| {
            let Owner::File { path, disk: old } = owner else {
                return None;
            };
            (path == file && Some(old.as_str()) != disk).then(|| owner.clone())
        });
    if let Some(old) = old {
        remove(&old, cx);
    }
    if let Some(FileEdits { text, disk }) = edits {
        let path = file.to_path_buf();
        let draft = Draft {
            text,
            attachments: Vec::new(),
        };
        set(&Owner::File { path, disk }, draft, cx);
    }
}

pub fn remove(owner: &Owner, cx: &mut App) {
    if !matches!(owner, Owner::File { .. }) {
        set(owner, Draft::default(), cx);
        return;
    }
    let changed = remove_entry(&mut cx.global_mut::<DraftStore>().drafts, owner);
    if changed {
        schedule_save(cx);
    }
}

impl DraftStore {
    /// Writes the drafts as they are now; to be run off the UI thread.
    fn save(&self) -> impl FnOnce() + Send + use<> {
        let path = self.path.clone();
        let drafts = self.drafts.clone();
        let revision = self.revision;
        let written = self.written.clone();
        move || {
            let Some(path) = path else {
                return;
            };
            if let Err(error) = write_revision(&path, &drafts, revision, &written) {
                eprintln!("pi-gpui: could not save {}: {error}", path.display());
            }
        }
    }
}

/// Puts a draft at the end of the list. `false` when nothing changed.
fn put(drafts: &mut Drafts, owner: &Owner, draft: Draft) -> bool {
    let position = drafts.iter().position(|(other, _)| other == owner);
    let blank = draft.text.trim().is_empty() && !matches!(owner, Owner::File { .. });
    if blank {
        return remove_entry(drafts, owner);
    }
    if let Some(position) = position {
        if drafts[position].1 == draft {
            return false;
        }
        drafts.remove(position);
    }
    drafts.push((owner.clone(), draft));
    if drafts.len() > MAX_DRAFTS {
        drafts.remove(0);
    }
    true
}

/// Removes the draft of `owner`. `false` when there was none.
fn remove_entry(drafts: &mut Drafts, owner: &Owner) -> bool {
    let Some(position) = drafts.iter().position(|(other, _)| other == owner) else {
        return false;
    };
    drafts.remove(position);
    true
}

/// The file stays as it is: the text is still that of a new session.
fn take_left(drafts: &mut Drafts, owner: &Owner) -> Option<Draft> {
    let Owner::NewSession { project, setup, .. } = owner else {
        return None;
    };
    let left = Owner::NewSession {
        project: project.clone(),
        setup: setup.clone(),
        tab: None,
    };
    let (other, draft) = drafts.iter_mut().rfind(|(other, _)| *other == left)?;
    *other = owner.clone();
    Some(draft.clone())
}

/// Does nothing when the file already has this revision or a newer one.
fn write_revision(
    path: &Path,
    drafts: &Drafts,
    revision: u64,
    written: &Mutex<u64>,
) -> Result<(), String> {
    let mut written = written.lock().unwrap_or_else(PoisonError::into_inner);
    if *written >= revision {
        return Ok(());
    }
    write(path, drafts)?;
    *written = revision;
    Ok(())
}

fn write(path: &Path, drafts: &Drafts) -> Result<(), String> {
    let contents = Value::from_iter(drafts.iter().map(|(owner, draft)| {
        let mut entry = json!({
            "text": draft.text.as_ref(),
            "attachments": draft.attachments.iter().map(|attachment| json!({
                "label": attachment.label,
                "path": attachment.path.to_string_lossy(),
                "image": attachment.kind == AttachmentKind::Image,
            })).collect::<Vec<_>>(),
        });
        match owner {
            Owner::Session(file) => entry["session"] = json!(file.to_string_lossy()),
            Owner::NewSession { project, setup, .. } => {
                entry["project"] = json!(project.to_string_lossy());
                entry["setup"] = json!(setup.as_ref().map(|name| name.as_ref()));
            }
            Owner::File { path, disk } => {
                entry["file"] = json!(path.to_string_lossy());
                entry["disk"] = json!(disk);
            }
        }
        entry
    }));
    let contents = serde_json::to_vec_pretty(&contents).map_err(|error| error.to_string())?;
    let directory = path.parent().ok_or("no parent folder")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // Text nobody has sent yet is for the user's eyes only.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(&temporary)
        .and_then(|mut file| file.write_all(&contents))
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|error| error.to_string())
}

fn load(path: &Path) -> Drafts {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    let saved: Value = match serde_json::from_slice(&bytes) {
        Ok(saved) => saved,
        Err(error) => {
            eprintln!("pi-gpui: ignoring unreadable {}: {error}", path.display());
            return Vec::new();
        }
    };
    let mut drafts = Vec::new();
    for entry in saved.as_array().into_iter().flatten() {
        let owner = if let Some(file) = entry["session"].as_str() {
            Owner::Session(file.into())
        } else if let Some(project) = entry["project"].as_str() {
            Owner::NewSession {
                project: project.into(),
                setup: entry["setup"].as_str().map(|name| name.to_string().into()),
                tab: None,
            }
        } else if let Some(path) = entry["file"].as_str() {
            Owner::File {
                path: path.into(),
                disk: entry["disk"].as_str().unwrap_or_default().to_string(),
            }
        } else {
            continue;
        };
        let text = entry["text"].as_str().unwrap_or_default();
        let attachments = entry["attachments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|attachment| {
                Some(Attachment {
                    label: attachment["label"].as_str()?.to_string(),
                    path: PathBuf::from(attachment["path"].as_str()?),
                    kind: if attachment["image"].as_bool() == Some(true) {
                        AttachmentKind::Image
                    } else {
                        AttachmentKind::File
                    },
                })
            })
            .collect();
        let draft = Draft {
            text: text.to_string().into(),
            attachments,
        };
        drafts.push((owner, draft));
    }
    drafts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(text: &str) -> Draft {
        Draft {
            text: text.to_string().into(),
            attachments: Vec::new(),
        }
    }

    #[test]
    fn joined_drafts_keep_every_file() {
        let with_file = |text: &str, path: &str| Draft {
            text: text.to_string().into(),
            attachments: vec![Attachment {
                label: "Image 1".into(),
                path: path.into(),
                kind: crate::attachments::AttachmentKind::Image,
            }],
        };
        let first = with_file("look at [Image 1]", "/a.png");
        let joined = first
            .clone()
            .followed_by(with_file("and [Image 1]", "/b.png"));
        assert_eq!(joined.text, "look at [Image 1]\n\nand [Image 1 (2)]");
        assert_eq!(joined.attachments[1].token(), "[Image 1 (2)]");
        assert_eq!(joined.attachments[1].path, PathBuf::from("/b.png"));
        assert_eq!(first.clone().followed_by(draft("")), first);
        assert_eq!(draft(" ").followed_by(first.clone()), first);
    }

    fn new_session(project: &str, setup: Option<&'static str>, tab: Option<&str>) -> Owner {
        Owner::NewSession {
            project: project.into(),
            setup: setup.map(Into::into),
            tab: tab.map(str::to_string),
        }
    }

    /// What the next run of the app finds.
    fn quit_and_start(drafts: &Drafts, name: &str) -> Drafts {
        let path = temporary_file(name);
        write(&path, drafts).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_dir_all(path.parent().unwrap());
        loaded
    }

    fn temporary_file(name: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("pi-gpui-drafts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        directory.join("drafts.json")
    }

    #[test]
    fn drafts_round_trip_with_their_attachments() {
        let path = temporary_file("round-trip");
        assert!(load(&path).is_empty());

        let mut with_chips = draft("why is [Image 1] cut off?\nsee [notes.txt]");
        with_chips.attachments = vec![
            Attachment {
                label: "Image 1".into(),
                path: "/tmp/pi-clipboard-1.png".into(),
                kind: AttachmentKind::Image,
            },
            Attachment {
                label: "notes.txt".into(),
                path: "/tmp/pi-gpui-attachments/1/notes.txt".into(),
                kind: AttachmentKind::File,
            },
        ];
        let drafts = vec![
            (Owner::Session("/s/z.jsonl".into()), draft("older")),
            (Owner::Session("/s/a.jsonl".into()), with_chips),
            (new_session("/code/a", None, None), draft("first prompt")),
            (new_session("/code/a", Some("work"), None), draft("other")),
        ];
        write(&path, &drafts).unwrap();
        assert_eq!(load(&path), drafts);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }

        fs::write(&path, b"{not valid json").unwrap();
        assert!(load(&path).is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn blank_text_removes_the_draft() {
        let mut drafts = Vec::new();
        let session = Owner::Session("/s/a.jsonl".into());
        assert!(!put(&mut drafts, &session, draft("")));
        assert!(put(&mut drafts, &session, draft("hello")));
        assert!(!put(&mut drafts, &session, draft("hello")));
        assert!(put(&mut drafts, &session, draft("  \n")));
        assert!(drafts.is_empty());
    }

    #[test]
    fn blank_file_edits_stay_until_removed() {
        let file = Owner::File {
            path: "/code/a.txt".into(),
            disk: "d1".into(),
        };
        let mut drafts = Vec::new();
        assert!(put(&mut drafts, &file, draft("")));
        assert!(put(&mut drafts, &file, draft(" \n\t")));
        let mut drafts = quit_and_start(&drafts, "blank-file");
        assert_eq!(drafts, vec![(file.clone(), draft(" \n\t"))]);
        assert!(remove_entry(&mut drafts, &file));
        assert!(!remove_entry(&mut drafts, &file));
        assert!(quit_and_start(&drafts, "blank-file-removed").is_empty());

        let session = Owner::Session("/s/a.jsonl".into());
        assert!(put(&mut drafts, &session, draft("text")));
        assert!(put(&mut drafts, &session, draft("  \n")));
        assert!(drafts.is_empty());
    }

    #[test]
    fn the_draft_edited_longest_ago_makes_room() {
        let mut drafts = Vec::new();
        // Names in reverse order: the alphabet must not decide who goes.
        let session = |index: usize| Owner::Session(format!("/s/{:03}.jsonl", 999 - index).into());
        for index in 0..MAX_DRAFTS {
            put(&mut drafts, &session(index), draft("text"));
        }
        put(&mut drafts, &session(0), draft("edited again"));
        put(&mut drafts, &session(MAX_DRAFTS), draft("new"));
        assert_eq!(drafts.len(), MAX_DRAFTS);
        assert!(drafts.iter().all(|(owner, _)| *owner != session(1)));
        assert!(drafts.iter().any(|(owner, _)| *owner == session(0)));
        assert_eq!(drafts.last().unwrap().0, session(MAX_DRAFTS));
    }

    #[test]
    fn a_late_write_does_not_replace_a_newer_one() {
        let path = temporary_file("late-write");
        let written = Mutex::new(0);
        let session = Owner::Session("/s/a.jsonl".into());
        let older = vec![(session.clone(), draft("hel"))];
        let newer = vec![(session, draft("hello"))];
        write_revision(&path, &newer, 2, &written).unwrap();
        write_revision(&path, &older, 1, &written).unwrap();
        assert_eq!(load(&path), newer);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_new_session_takes_over_the_text_left_when_the_app_quit_once() {
        let mut drafts = Vec::new();
        put(
            &mut drafts,
            &new_session("/code/a", None, Some("1")),
            draft("a long first prompt"),
        );
        let mut drafts = quit_and_start(&drafts, "once");
        let (first, second) = (
            new_session("/code/a", None, Some("1")),
            new_session("/code/a", None, Some("2")),
        );
        assert_eq!(
            take_left(&mut drafts, &first),
            Some(draft("a long first prompt"))
        );
        assert_eq!(take_left(&mut drafts, &second), None);

        // Quitting again before sending it leaves it for the next run.
        let mut again = quit_and_start(&drafts, "once-again");
        assert!(take_left(&mut again, &second).is_some());

        // Sent: nothing is left.
        assert!(put(&mut drafts, &first, draft("")));
        assert!(quit_and_start(&drafts, "once-sent").is_empty());
    }

    #[test]
    fn closing_a_new_session_discards_its_text() {
        let mut drafts = Vec::new();
        let (closed, open) = (
            new_session("/code/a", None, Some("1")),
            new_session("/code/a", None, Some("2")),
        );
        put(&mut drafts, &open, draft("still open"));
        put(&mut drafts, &closed, draft("not wanted"));
        // `remove` puts an empty draft.
        put(&mut drafts, &closed, Draft::default());
        let mut drafts = quit_and_start(&drafts, "closed");
        let next = new_session("/code/a", None, Some("1"));
        assert_eq!(take_left(&mut drafts, &next), Some(draft("still open")));
        assert_eq!(take_left(&mut drafts, &open), None);
    }

    #[test]
    fn two_new_sessions_never_share_a_draft() {
        let mut drafts = Vec::new();
        let (first, second) = (
            new_session("/code/a", None, Some("1")),
            new_session("/code/a", None, Some("2")),
        );
        put(&mut drafts, &first, draft("one"));
        // The first one is still open, so its text is not up for taking.
        assert_eq!(take_left(&mut drafts, &second), None);
        put(&mut drafts, &second, draft("two"));

        // Both were open when the app quit: the newest goes first.
        let mut drafts = quit_and_start(&drafts, "two");
        assert_eq!(take_left(&mut drafts, &first), Some(draft("two")));
        assert_eq!(take_left(&mut drafts, &second), Some(draft("one")));
        put(&mut drafts, &second, draft("one, edited"));
        assert!(drafts.contains(&(first, draft("two"))));
    }

    #[test]
    fn another_project_or_setup_does_not_get_the_text() {
        let mut drafts = vec![(new_session("/code/a", Some("work"), None), draft("text"))];
        for other in [
            new_session("/code/b", Some("work"), Some("1")),
            new_session("/code/a", None, Some("1")),
            Owner::Session("/code/a".into()),
        ] {
            assert_eq!(take_left(&mut drafts, &other), None);
        }
        let same = new_session("/code/a", Some("work"), Some("1"));
        assert!(take_left(&mut drafts, &same).is_some());
    }
}

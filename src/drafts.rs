//! Per-session composer draft autosave (`drafts.json` in the app data folder).
//!
//! Drafts are cached in memory for instant restore when reopening a session and
//! written atomically on a debounced background task so typing never blocks the
//! UI thread.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{App, Global, Task};

use crate::sessions;

const SAVE_DEBOUNCE: Duration = Duration::from_millis(400);
const MAX_DRAFTS: usize = 200;

pub struct DraftStore {
    path: Option<PathBuf>,
    entries: BTreeMap<String, String>,
    _save_task: Task<()>,
}

impl Global for DraftStore {}

/// Loads saved drafts once at startup and registers the global store.
pub fn init(cx: &mut App) {
    let path = drafts_file_path();
    let entries = path.as_deref().map(load_from_disk).unwrap_or_default();
    cx.set_global(DraftStore {
        path,
        entries,
        _save_task: Task::ready(()),
    });
}

/// Stable key for a session's draft. Only persisted sessions get a key so two
/// brand-new sessions in the same folder do not overwrite each other.
pub fn session_key(session_file: Option<&Path>) -> Option<String> {
    session_file.map(|file| file.display().to_string())
}

/// Returns the saved draft for `session_file`, if any.
pub fn get(cx: &App, session_file: Option<&Path>) -> Option<String> {
    let key = session_key(session_file)?;
    cx.try_global::<DraftStore>()?
        .entries
        .get(&key)
        .filter(|draft| !draft.trim().is_empty())
        .cloned()
}

/// Updates or removes the draft for `session_file` and schedules an atomic save.
pub fn set(cx: &mut App, session_file: Option<&Path>, text: &str) {
    let Some(key) = session_key(session_file) else {
        return;
    };
    if !cx.has_global::<DraftStore>() {
        return;
    }
    let (changed, path, snapshot) = {
        let store = cx.global_mut::<DraftStore>();
        let changed = if text.trim().is_empty() {
            store.entries.remove(&key).is_some()
        } else if store.entries.get(&key).map(String::as_str) == Some(text) {
            false
        } else {
            store.entries.insert(key, text.to_string());
            while store.entries.len() > MAX_DRAFTS {
                if let Some(oldest) = store.entries.keys().next().cloned() {
                    store.entries.remove(&oldest);
                } else {
                    break;
                }
            }
            true
        };
        if !changed {
            return;
        }
        (changed, store.path.clone(), store.entries.clone())
    };
    let Some(path) = path.filter(|_| changed) else {
        return;
    };
    let executor = cx.background_executor().clone();
    let task = cx.spawn(async move |_| {
        executor.timer(SAVE_DEBOUNCE).await;
        executor
            .spawn(async move {
                if let Err(error) = write_atomically(&path, &snapshot) {
                    eprintln!(
                        "pi-gpui: could not save drafts to {}: {error}",
                        path.display()
                    );
                }
            })
            .await;
    });
    cx.global_mut::<DraftStore>()._save_task = task;
}

fn drafts_file_path() -> Option<PathBuf> {
    Some(sessions::app_data_directory()?.join("drafts.json"))
}

fn load_from_disk(path: &Path) -> BTreeMap<String, String> {
    let Ok(bytes) = fs::read(path) else {
        return BTreeMap::new();
    };
    match serde_json::from_slice::<BTreeMap<String, String>>(&bytes) {
        Ok(mut map) => {
            map.retain(|_, value| !value.trim().is_empty());
            map
        }
        Err(error) => {
            eprintln!("pi-gpui: ignoring unreadable {}: {error}", path.display());
            BTreeMap::new()
        }
    }
}

fn write_atomically(path: &Path, entries: &BTreeMap<String, String>) -> Result<(), String> {
    let directory = path.parent().ok_or("no parent folder")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    let contents = serde_json::to_vec_pretty(entries).map_err(|error| error.to_string())?;
    fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    fs::rename(&temporary, path).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drafts_round_trip_and_skip_blank_or_corrupt_files() {
        let dir = std::env::temp_dir().join(format!("pi-gpui-drafts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("drafts.json");

        assert!(load_from_disk(&path).is_empty());

        let mut map = BTreeMap::new();
        map.insert("/tmp/a.jsonl".to_string(), "finish refactor".to_string());
        map.insert("/tmp/blank.jsonl".to_string(), "   \n ".to_string());
        write_atomically(&path, &map).unwrap();

        let loaded = load_from_disk(&path);
        assert_eq!(loaded.len(), 1);
        assert_eq!(
            loaded.get("/tmp/a.jsonl").map(String::as_str),
            Some("finish refactor")
        );

        fs::write(&path, b"{not valid json").unwrap();
        assert!(load_from_disk(&path).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_key_requires_persisted_session_file() {
        assert_eq!(session_key(None), None);
        assert_eq!(
            session_key(Some(Path::new("/tmp/s1.jsonl"))),
            Some("/tmp/s1.jsonl".to_string())
        );
    }
}

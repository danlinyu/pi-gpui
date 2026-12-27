//! The keys of the message field: which ones send, start a new line, and queue
//! a message while pi works.
//!
//! `"send_key"` in settings.json decides. Without it the keys are those of pi's
//! terminal, from `keybindings.json` in its agent folder, so somebody who set
//! them there does not do it twice.
//!
//! A binding cannot be taken back in gpui. Every change therefore gets a key
//! context of its own (`Keys1`, `Keys2`, …), and the message field carries the
//! newest one.

use gpui::{App, AppContext as _, Global, KeyBinding, Keystroke};
use serde_json::Value;

use crate::chat::{QueueMessage, Submit};
use crate::pi::Launch;
use crate::settings::{SendKey, Settings};
use crate::text_input::Newline;

/// The message field, beside the context of every text field.
const CONTEXT: &str = "Composer";
/// Enter picks something now: an entry of a menu, or the answer to a question.
const ANSWERING: &str = "Answering";

/// Keys as gpui writes them (`cmd-enter`).
#[derive(Clone, Debug, PartialEq)]
struct Keys {
    send: Vec<String>,
    new_line: Vec<String>,
    queue: Vec<String>,
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            send: vec!["enter".into()],
            new_line: vec!["shift-enter".into()],
            queue: vec!["alt-enter".into()],
        }
    }
}

struct ComposerKeys {
    keys: Keys,
    /// Counts the changes.
    version: usize,
}

impl Global for ComposerKeys {}

pub fn init(cx: &mut App) {
    cx.set_global(ComposerKeys {
        keys: Keys::default(),
        version: 0,
    });
    bind(cx);
    refresh(cx);
    cx.observe_global::<Settings>(refresh).detach();
}

/// Reads the keys again. Also called when the window becomes active: pi's file
/// is changed in an editor.
pub fn refresh(cx: &mut App) {
    let setting = Settings::get(cx).send_key;
    let file = (setting == SendKey::Pi)
        .then(|| Launch::default().agent_directory())
        .flatten()
        .map(|folder| folder.join("keybindings.json"));
    cx.spawn(async move |cx| {
        let pi = cx.background_spawn(async move {
            let bytes = std::fs::read(file?).ok()?;
            serde_json::from_slice::<Value>(&bytes).ok()
        });
        let keys = keys(setting, pi.await.as_ref());
        cx.update(|cx| {
            if cx.global::<ComposerKeys>().keys != keys {
                let composer = cx.global_mut::<ComposerKeys>();
                composer.keys = keys;
                composer.version += 1;
                bind(cx);
                cx.refresh_windows();
            }
        })
        .ok();
    })
    .detach();
}

/// What the message field adds to its key context.
pub fn context(answering: bool, cx: &App) -> String {
    let version = cx.global::<ComposerKeys>().version;
    let answering = if answering { ANSWERING } else { "" };
    format!("{CONTEXT} Keys{version} {answering}")
}

/// The key that sends, as it is shown: `Enter`, `⌘↩`.
pub fn send_label(cx: &App) -> String {
    match cx.global::<ComposerKeys>().keys.send.first() {
        Some(key) if key != "enter" => label(key),
        _ => "Enter".to_string(),
    }
}

/// The key that queues; `None` when there is none.
pub fn queue_label(cx: &App) -> Option<String> {
    let keys = &cx.global::<ComposerKeys>().keys;
    keys.queue.first().map(|key| label(key))
}

fn label(key: &str) -> String {
    crate::keys::label(&crate::plugins::display_keys(key))
}

fn bind(cx: &mut App) {
    let ComposerKeys { keys, version } = cx.global::<ComposerKeys>();
    let context = format!("{CONTEXT} && Keys{version}");
    let answering = format!("{context} && {ANSWERING}");
    let context = Some(context.as_str());
    // Of two bindings for a key the later one wins. The other one gets the key
    // when the first has nothing to do.
    let mut bindings = vec![KeyBinding::new("enter", Newline, context)];
    for key in &keys.queue {
        // While pi does nothing there is nothing to queue behind.
        bindings.push(match key.as_str() {
            "alt-enter" => KeyBinding::new(key, Newline, context),
            _ => KeyBinding::new(key, Submit, context),
        });
    }
    let new_line = keys.new_line.iter();
    bindings.extend(new_line.map(|key| KeyBinding::new(key, Newline, context)));
    let send = keys.send.iter();
    bindings.extend(send.map(|key| KeyBinding::new(key, Submit, context)));
    let queue = keys.queue.iter();
    bindings.extend(queue.map(|key| KeyBinding::new(key, QueueMessage, context)));
    bindings.push(KeyBinding::new("enter", Submit, Some(&answering)));
    cx.bind_keys(bindings);
}

fn keys(setting: SendKey, pi: Option<&Value>) -> Keys {
    let defaults = Keys::default();
    match setting {
        SendKey::Enter => defaults,
        // As Zed does with "use_modifier_to_send".
        SendKey::ModifierEnter => Keys {
            send: vec![crate::keys::binding("cmd-enter")],
            new_line: vec!["enter".into(), "shift-enter".into()],
            ..defaults
        },
        SendKey::Pi => {
            let action = |name: &str, fallback: Vec<String>| match pi.map(|file| &file[name]) {
                None | Some(Value::Null) => fallback,
                Some(Value::Array(keys)) => keys.iter().filter_map(from_pi).collect(),
                Some(key) => from_pi(key).into_iter().collect(),
            };
            let send = action("tui.input.submit", defaults.send.clone());
            Keys {
                // Without a key nothing could be sent at all.
                send: if send.is_empty() { defaults.send } else { send },
                new_line: action("tui.input.newLine", defaults.new_line),
                queue: action("app.message.followUp", defaults.queue),
            }
        }
    }
}

/// `ctrl+enter` → `ctrl-enter`. `None` for a key gpui does not know, and for
/// one that is needed for typing.
fn from_pi(key: &Value) -> Option<String> {
    let text = key.as_str()?.to_lowercase();
    let mut parts: Vec<&str> = text.split('+').collect();
    let key = match parts.pop()? {
        "" => return None,
        "return" => "enter",
        key => key,
    };
    let modifiers = parts.into_iter().map(|part| match part {
        "super" => "cmd",
        part => part,
    });
    let keys = modifiers.chain([key]).collect::<Vec<_>>().join("-");
    let parsed = Keystroke::parse(&keys).ok()?;
    let held = parsed.modifiers.control || parsed.modifiers.alt || parsed.modifiers.platform;
    (key == "enter" || held).then_some(keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_keys_come_from_pi_unless_they_are_set_here() {
        let pi = json!({
            "tui.input.submit": ["ctrl+enter", "super+return"],
            "tui.input.newLine": "enter",
        });
        let there = keys(SendKey::Pi, Some(&pi));
        assert_eq!(there.send, ["ctrl-enter", "cmd-enter"]);
        assert_eq!(there.new_line, ["enter"]);
        assert_eq!(there.queue, ["alt-enter"]);
        assert_eq!(keys(SendKey::Enter, Some(&pi)), Keys::default());
        assert_eq!(keys(SendKey::Pi, None), Keys::default());
        assert_eq!(keys(SendKey::Pi, Some(&json!({}))), Keys::default());

        let modifier = keys(SendKey::ModifierEnter, None);
        assert!(!modifier.send.contains(&"enter".to_string()));
        assert!(modifier.new_line.contains(&"enter".to_string()));
    }

    #[test]
    fn keys_that_cannot_work_are_left_out() {
        for key in ["a", "shift+a", "", "hyper+enter", "ctrl+"] {
            assert_eq!(from_pi(&json!(key)), None, "{key}");
        }
        assert_eq!(from_pi(&json!("alt+Enter")).as_deref(), Some("alt-enter"));
        // Nothing can be sent without a key.
        let pi = json!({ "tui.input.submit": ["x"], "app.message.followUp": [] });
        let keys = keys(SendKey::Pi, Some(&pi));
        assert_eq!(keys.send, ["enter"]);
        assert!(keys.queue.is_empty());
    }
}

//! Slash commands in the message field, as in pi's terminal UI.
//!
//! pi's own commands (extension commands, prompt templates, skills) come from
//! RPC `get_commands` and run by sending the text as a prompt. pi's built-in
//! terminal commands do not exist in RPC mode, so the app implements the
//! useful ones itself on top of RPC commands.
//!
//! pi loads a skill only when a message starts with `/skill:name`. Here a
//! skill can be named anywhere in the message, and several at once: the app
//! then does what pi does for the one at the start, and puts each skill's
//! instructions before the message.

use std::ops::Range;
use std::path::{Path, PathBuf};

use gpui::SharedString;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Source {
    /// Implemented by the app.
    App,
    Extension,
    Prompt,
    Skill,
}

impl Source {
    pub(super) fn label(self) -> String {
        match self {
            Source::App => t!("slash-source-app"),
            Source::Extension => t!("slash-source-extension"),
            Source::Prompt => t!("slash-source-prompt"),
            Source::Skill => t!("slash-source-skill"),
        }
    }
}

/// What a command takes after its name, as the menu hints it.
#[derive(Clone, Debug)]
pub(super) struct Arguments {
    pub hint: SharedString,
    /// The command also runs without them.
    pub optional: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SlashCommand {
    /// Without the leading slash.
    pub name: SharedString,
    pub description: SharedString,
    pub source: Source,
    /// Shown as a hint after the name, e.g. `[instructions]`.
    pub arguments: Option<Arguments>,
    /// Keyboard shortcut for the same action, if any.
    pub keys: Option<&'static str>,
    /// The file behind one of pi's commands; for a skill, its `SKILL.md`.
    pub path: Option<PathBuf>,
}

/// The app's commands. Names follow pi's terminal UI.
pub(super) fn builtin() -> Vec<SlashCommand> {
    let command = |name: &'static str,
                   description: String,
                   arguments: Option<Arguments>,
                   keys: Option<&'static str>| SlashCommand {
        name: name.into(),
        description: description.into(),
        source: Source::App,
        arguments,
        keys,
        path: None,
    };
    let optional = |hint: String| {
        Some(Arguments {
            hint: hint.into(),
            optional: true,
        })
    };
    let required = |hint: String| {
        Some(Arguments {
            hint: hint.into(),
            optional: false,
        })
    };
    vec![
        command(
            "compact",
            t!("slash-compact"),
            optional(t!("slash-arguments-instructions")),
            None,
        ),
        command("tree", t!("slash-tree"), None, Some("⌘⇧T")),
        command("fork", t!("slash-fork"), None, None),
        command("clone", t!("slash-clone"), None, None),
        command("model", t!("slash-model"), None, Some("⌘⇧M")),
        command(
            "login",
            t!("slash-login"),
            optional(t!("slash-arguments-provider")),
            None,
        ),
        command("logout", t!("slash-logout"), None, None),
        command("new", t!("slash-new"), None, Some("⌘N")),
        command(
            "name",
            t!("slash-name"),
            required(t!("slash-arguments-name")),
            None,
        ),
        command("session", t!("slash-session"), None, None),
        command("copy", t!("slash-copy"), None, None),
        command("export", t!("slash-export"), None, None),
    ]
}

/// pi's commands from a `get_commands` response.
/// `workspace` tells which machine the paths are on.
pub(super) fn from_pi(data: &Value, workspace: &Path) -> Vec<SlashCommand> {
    data["commands"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|command| {
            let name = command["name"].as_str()?;
            if name == crate::pi::NAVIGATE_COMMAND || name == crate::pi::MODE_COMMAND {
                return None;
            }
            let source = match command["source"].as_str() {
                Some("prompt") => Source::Prompt,
                Some("skill") => Source::Skill,
                _ => Source::Extension,
            };
            Some(SlashCommand {
                name: name.to_string().into(),
                description: command["description"]
                    .as_str()
                    .map(|text| crate::sessions::one_line(text, 120))
                    .unwrap_or_default()
                    .into(),
                source,
                arguments: None,
                keys: None,
                path: command["sourceInfo"]["path"]
                    .as_str()
                    .map(|path| crate::remote_path::beside(workspace, path)),
            })
        })
        .collect()
}

/// The command name being typed at the cursor: a word that starts with `/`
/// and ends at the cursor. Returns where the word starts and the name so far.
pub(super) fn typed_token(text: &str, cursor: usize) -> Option<(usize, &str)> {
    let before = text.get(..cursor)?;
    let after = text.get(cursor..)?;
    if after
        .chars()
        .next()
        .is_some_and(|next| !next.is_whitespace())
    {
        return None;
    }
    let start = before
        .char_indices()
        .rev()
        .find(|(_, character)| character.is_whitespace())
        .map_or(0, |(index, character)| index + character.len_utf8());
    let query = before[start..].strip_prefix('/')?;
    Some((start, query))
}

/// Commands for a name typed at `start`. A message can only start with a
/// command, so later in the text only skills are offered, and only those
/// whose name starts with what was typed: paths start with a slash too, and
/// a looser match would open the menu over them.
pub(super) fn matching_at(commands: &[SlashCommand], start: usize, query: &str) -> Vec<usize> {
    if start == 0 {
        return matching(commands, query);
    }
    let query = query.to_lowercase();
    commands
        .iter()
        .enumerate()
        .filter(|(_, command)| {
            let name = command.name.to_lowercase();
            command.source == Source::Skill
                && (name.starts_with(&query)
                    || name
                        .strip_prefix("skill:")
                        .is_some_and(|short| short.starts_with(&query)))
        })
        .map(|(index, _)| index)
        .collect()
}

/// Indices of commands matching `query`: name prefixes first, then names
/// containing it, then descriptions containing it. Skills also match without
/// their `skill:` prefix.
pub(super) fn matching(commands: &[SlashCommand], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    let mut ranked: Vec<(u8, usize)> = commands
        .iter()
        .enumerate()
        .filter_map(|(index, command)| {
            let name = command.name.to_lowercase();
            let short = name.strip_prefix("skill:").unwrap_or(&name);
            let rank = if name.starts_with(&query) || short.starts_with(&query) {
                0
            } else if name.contains(&query) {
                1
            } else if command.description.to_lowercase().contains(&query) {
                2
            } else {
                return None;
            };
            Some((rank, index))
        })
        .collect();
    ranked.sort_by_key(|(rank, index)| (*rank, *index));
    ranked.into_iter().map(|(_, index)| index).collect()
}

/// Where `text` names commands that will run: the word it starts with, and
/// skills anywhere. Only whole names count, so `/tmp/x` stays plain text.
pub(super) fn named_ranges(text: &str, commands: &[SlashCommand]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut position = 0;
    for word in text.split_inclusive(char::is_whitespace) {
        let start = position;
        position += word.len();
        let Some(name) = word.trim_end().strip_prefix('/') else {
            continue;
        };
        let is_first = text[..start].trim().is_empty();
        let name = match name.strip_prefix("skill:") {
            // A comma or a bracket after it belongs to the sentence.
            Some(skill) => &name[.."skill:".len() + skill_name(skill).len()],
            None => name,
        };
        let known = commands.iter().any(|command| {
            command.name.as_ref() == name && (is_first || command.source == Source::Skill)
        });
        if known {
            ranges.push(start..start + 1 + name.len());
        }
    }
    ranges
}

/// The skill's name at the start of `text`: letters, digits and hyphens.
fn skill_name(text: &str) -> &str {
    let end = text
        .find(|character: char| !character.is_ascii_alphanumeric() && !"-_".contains(character))
        .unwrap_or(text.len());
    &text[..end]
}

/// Skills named in `message` as `/skill:name`, in order and each once.
fn mentioned_skills<'a>(message: &str, commands: &'a [SlashCommand]) -> Vec<&'a SlashCommand> {
    let mut mentioned: Vec<&SlashCommand> = Vec::new();
    for word in message.split_whitespace() {
        let Some(rest) = word.strip_prefix("/skill:") else {
            continue;
        };
        // A comma or a bracket after it belongs to the sentence.
        let name = skill_name(rest);
        let skill = commands.iter().find(|command| {
            command.source == Source::Skill && command.name.strip_prefix("skill:") == Some(name)
        });
        if let Some(skill) = skill
            && !mentioned.iter().any(|known| known.name == skill.name)
        {
            mentioned.push(skill);
        }
    }
    mentioned
}

/// A skill's instructions the way pi puts them into a message.
fn skill_block(skill: &SlashCommand) -> Option<String> {
    let path = skill.path.as_deref()?;
    let name = skill.name.strip_prefix("skill:")?;
    let content = crate::place::read_to_string(path).ok()?;
    let path = crate::remote_path::there(path);
    Some(format!(
        "<skill name=\"{name}\" location=\"{}\">\nReferences are relative to {}.\n\n{}\n</skill>",
        path.display(),
        path.parent().unwrap_or(Path::new("")).display(),
        strip_frontmatter(&content).trim(),
    ))
}

/// The file without its `---` header, as pi reads a skill.
fn strip_frontmatter(content: &str) -> String {
    let content = content.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    if !content.starts_with("---") {
        return content;
    }
    match content.get(3..).and_then(|rest| rest.find("\n---")) {
        Some(end) => content[end + 3 + 4..].trim().to_string(),
        None => content,
    }
}

/// What to send to pi for `message` and what pi will then keep as the
/// message, in that order.
///
/// A single skill at the very start is pi's own case: the text goes as it
/// is, and pi replaces the command with the skill's instructions. Skills
/// named anywhere else get the same treatment here: their instructions go
/// before the message, which keeps its `/skill:name` words so the model sees
/// where each one applies.
pub(super) fn with_skills(message: &str, commands: &[SlashCommand]) -> (String, String) {
    let mentioned = mentioned_skills(message, commands);
    if mentioned.is_empty() {
        return (message.to_string(), message.to_string());
    }
    let blocks: Vec<String> = mentioned
        .iter()
        .filter_map(|skill| skill_block(skill))
        .collect();
    if blocks.is_empty() {
        return (message.to_string(), message.to_string());
    }
    let skills_named = message
        .split_whitespace()
        .filter(|word| word.starts_with("/skill:"))
        .count();
    // pi takes the name up to the first space and the rest as the request.
    let leading = message
        .split_once(' ')
        .map_or((message, ""), |(command, request)| {
            (command, request.trim())
        });
    let is_pi_case = skills_named == 1
        && mentioned.len() == 1
        && leading.0.strip_prefix('/') == Some(mentioned[0].name.as_ref());
    if is_pi_case {
        let kept = if leading.1.is_empty() {
            blocks[0].clone()
        } else {
            format!("{}\n\n{}", blocks[0], leading.1)
        };
        return (message.to_string(), kept);
    }
    let expanded = format!("{}\n\n{message}", blocks.join("\n\n"));
    (expanded.clone(), expanded)
}

/// Splits `/name rest` into the name and trimmed arguments.
pub(super) fn parse(text: &str) -> Option<(&str, &str)> {
    let rest = text.trim().strip_prefix('/')?;
    let (name, arguments) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    (!name.is_empty()).then(|| (name, arguments.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str, path: Option<PathBuf>) -> SlashCommand {
        SlashCommand {
            name: format!("skill:{name}").into(),
            description: "".into(),
            source: Source::Skill,
            arguments: None,
            keys: None,
            path,
        }
    }

    #[test]
    fn the_word_at_the_cursor_is_the_command_being_typed() {
        assert_eq!(typed_token("/com", 4), Some((0, "com")));
        assert_eq!(typed_token("/", 1), Some((0, "")));
        // Past the name, or inside a word, nothing is being typed.
        assert_eq!(typed_token("/compact now", 12), None);
        assert_eq!(typed_token("/compact", 4), None);
        assert_eq!(typed_token("hello", 5), None);
        // Anywhere in the message, also after non-ASCII text and a newline.
        assert_eq!(typed_token("fix it /hum", 11), Some((7, "hum")));
        assert_eq!(typed_token("почини\n/hum потом", 17), Some((13, "hum")));
        assert_eq!(typed_token("a/b", 3), None);
    }

    #[test]
    fn later_in_the_text_only_skills_match_and_only_by_the_start_of_the_name() {
        let mut commands = builtin();
        commands.push(skill("commit", None));
        commands.push(skill("fetch-docs", None));
        let names = |start, query| -> Vec<String> {
            matching_at(&commands, start, query)
                .into_iter()
                .map(|index| commands[index].name.to_string())
                .collect()
        };
        assert_eq!(names(5, "co"), ["skill:commit"]);
        assert_eq!(names(5, "skill:fe"), ["skill:fetch-docs"]);
        assert_eq!(names(5, ""), ["skill:commit", "skill:fetch-docs"]);
        // "/etc" is a path, not the skill with "etc" in its name.
        assert!(names(5, "etc").is_empty());
        assert!(names(5, "tmp/file").is_empty());
        // At the start everything matches as before.
        assert_eq!(names(0, "co")[..3], ["compact", "copy", "skill:commit"]);
    }

    #[test]
    fn whole_command_names_are_marked() {
        let mut commands = builtin();
        commands.push(skill("commit", None));
        let named = |text: &str| -> Vec<String> {
            named_ranges(text, &commands)
                .into_iter()
                .map(|range| text[range].to_string())
                .collect()
        };
        assert_eq!(named("/compact keep the API"), ["/compact"]);
        assert_eq!(named("  /tree"), ["/tree"]);
        assert_eq!(
            named("почини, then /skill:commit, and\n(/skill:commit) /skill:commit"),
            ["/skill:commit", "/skill:commit"]
        );
        // Half a name, a path, and an app command that is not at the start.
        assert!(named("/comp").is_empty());
        assert!(named("/tmp/x and /compact").is_empty());
        assert!(named("/skill:nope /").is_empty());
    }

    #[test]
    fn skills_named_in_a_message_go_before_it() {
        let directory = std::env::temp_dir().join(format!("pi-gpui-skills-{}", std::process::id()));
        let file = |name: &str, content: &str| {
            let path = directory.join(name).join("SKILL.md");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            path
        };
        let commit = file(
            "commit",
            "---\nname: commit\ndescription: x\n---\n\nWrite a commit.\n",
        );
        let plain = file("plain", "No header here.");
        let commands = vec![
            skill("commit", Some(commit.clone())),
            skill("plain", Some(plain.clone())),
        ];
        let block = |name: &str, path: &Path, body: &str| {
            format!(
                "<skill name=\"{name}\" location=\"{}\">\nReferences are relative to {}.\n\n{body}\n</skill>",
                path.display(),
                path.parent().unwrap().display()
            )
        };

        // pi's own case goes as typed; pi will keep the instructions and the request.
        let (sent, kept) = with_skills("/skill:commit the fix", &commands);
        assert_eq!(sent, "/skill:commit the fix");
        assert_eq!(
            kept,
            format!("{}\n\nthe fix", block("commit", &commit, "Write a commit."))
        );

        // Named later, and two of them: both go before the untouched message.
        let message = "fix it, then /skill:commit, like /skill:plain says. /skill:commit";
        let (sent, kept) = with_skills(message, &commands);
        assert_eq!(sent, kept);
        assert_eq!(
            sent,
            format!(
                "{}\n\n{}\n\n{message}",
                block("commit", &commit, "Write a commit."),
                block("plain", &plain, "No header here.")
            )
        );

        // Unknown names and plain text stay as they are.
        let (sent, _) = with_skills("see /skill:nope and /tmp/x", &commands);
        assert_eq!(sent, "see /skill:nope and /tmp/x");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn prefixes_rank_first_and_skills_match_short_names() {
        let mut commands = builtin();
        commands.push(SlashCommand {
            name: "skill:commit".into(),
            description: "Create a git commit".into(),
            source: Source::Skill,
            arguments: None,
            keys: None,
            path: None,
        });
        let names = |query| -> Vec<String> {
            matching(&commands, query)
                .into_iter()
                .map(|index| commands[index].name.to_string())
                .collect()
        };
        assert_eq!(names("co")[..3], ["compact", "copy", "skill:commit"]);
        assert!(names("git").contains(&"skill:commit".to_string()));
    }

    #[test]
    fn parse_splits_name_and_arguments() {
        assert_eq!(
            parse("/compact  keep the API notes "),
            Some(("compact", "keep the API notes"))
        );
        assert_eq!(parse("/tree"), Some(("tree", "")));
        assert_eq!(parse("/"), None);
        assert_eq!(parse("plain"), None);
    }
}

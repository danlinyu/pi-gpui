//! pi setups: named ways to run pi, so each project can have its own.
//!
//! A setup is an entry of `pi_setups` in `settings.json`: which pi to run,
//! which agent directory it uses (its accounts, settings and extensions),
//! extra environment and arguments, and the projects that use it. A project
//! that no setup lists runs on the default one: the pi found on the system
//! with its own agent directory, as before setups existed.

use std::path::{Path, PathBuf};

use gpui::SharedString;
use serde_json::Value;

use crate::pi::Launch;
use crate::remote_path;

/// Which setup: its name, or `None` for the default one.
pub type SetupKey = Option<SharedString>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PiSetup {
    pub name: SharedString,
    pub launch: Launch,
    /// The project folders that run on this setup.
    pub projects: Vec<PathBuf>,
}

/// The setups of a settings file, and what is wrong with the entries that
/// were left out.
pub fn parse(value: &Value) -> (Vec<PiSetup>, Vec<String>) {
    let mut setups: Vec<PiSetup> = Vec::new();
    let mut problems = Vec::new();
    let entries = match value {
        Value::Null => return (setups, problems),
        Value::Array(entries) => entries,
        _ => {
            problems.push(t!("setups-not-a-list"));
            return (setups, problems);
        }
    };
    for (index, entry) in entries.iter().enumerate() {
        let name = entry["name"].as_str().map(str::trim).unwrap_or_default();
        if !entry.is_object() || name.is_empty() {
            problems.push(t!("setups-no-name", number = index + 1));
            continue;
        }
        if setups
            .iter()
            .any(|setup| setup.name.eq_ignore_ascii_case(name))
        {
            problems.push(t!("setups-duplicate", name = name));
            continue;
        }
        let path = |key: &str| {
            entry[key]
                .as_str()
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(expand)
        };
        let mut projects: Vec<PathBuf> = Vec::new();
        for project in entry["projects"].as_array().into_iter().flatten() {
            let Some(project) = project
                .as_str()
                .map(str::trim)
                .filter(|path| !path.is_empty())
            else {
                continue;
            };
            let project = same_folder(&expand(project));
            // The first setup that lists a project has it.
            match setups
                .iter()
                .find(|setup| setup.projects.contains(&project))
            {
                Some(other) => problems.push(t!(
                    "setups-project-twice",
                    project = project.display(),
                    first = other.name,
                    second = name
                )),
                None if !projects.contains(&project) => projects.push(project),
                None => {}
            }
        }
        setups.push(PiSetup {
            name: name.to_string().into(),
            launch: Launch {
                executable: path("executable"),
                agent_dir: path("agent_dir"),
                env: variables(&entry["env"]),
                args: arguments(&entry["args"]),
                host: None,
            },
            projects,
        });
    }
    (setups, problems)
}

/// `remote_setups`: a pi on another machine, reached with `ssh <host>`. A
/// kind of its own instead of a `host` in `pi_setups`: a version of the app
/// that does not know it would run the pi of this computer in a folder of the
/// other one.
pub fn parse_remote(value: &Value, local: &[PiSetup]) -> (Vec<PiSetup>, Vec<String>) {
    let mut setups: Vec<PiSetup> = Vec::new();
    let mut problems = Vec::new();
    let entries = match value {
        Value::Null => return (setups, problems),
        Value::Array(entries) => entries,
        _ => {
            problems.push(t!("remote-setups-not-a-list"));
            return (setups, problems);
        }
    };
    for (index, entry) in entries.iter().enumerate() {
        let text = |key: &str| {
            entry[key]
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
        };
        let Some(host) = text("host").filter(|host| is_host(host)) else {
            problems.push(t!("remote-setups-no-host", number = index + 1));
            continue;
        };
        // The machine names a setup that has no name of its own.
        let name = text("name").unwrap_or(host);
        if local
            .iter()
            .chain(&setups)
            .any(|setup| setup.name.eq_ignore_ascii_case(name))
        {
            problems.push(t!("setups-duplicate", name = name));
            continue;
        }
        let mut projects: Vec<PathBuf> = Vec::new();
        for project in entry["projects"].as_array().into_iter().flatten() {
            let Some(path) = project
                .as_str()
                .map(str::trim)
                .filter(|path| path.starts_with('/') || *path == "~" || path.starts_with("~/"))
            else {
                continue;
            };
            // git and pi answer with full paths; `~` stays only until the
            // machine has told its home folder.
            let path = path.trim_end_matches('/');
            let path = remote_path::join(host, crate::machine::expand_home(host, path));
            match setups.iter().find(|setup| setup.projects.contains(&path)) {
                Some(other) => problems.push(t!(
                    "setups-project-twice",
                    project = path.display(),
                    first = other.name,
                    second = name
                )),
                None if !projects.contains(&path) => projects.push(path),
                None => {}
            }
        }
        setups.push(PiSetup {
            name: name.to_string().into(),
            launch: Launch {
                host: Some(host.to_string()),
                // Paths there: `~` is the home folder of that machine.
                executable: text("executable").map(PathBuf::from),
                agent_dir: text("agent_dir").map(PathBuf::from),
                env: variables(&entry["env"]),
                args: arguments(&entry["args"]),
            },
            projects,
        });
    }
    (setups, problems)
}

/// Something `ssh` takes as a destination: a name of `~/.ssh/config` or
/// `user@address`. Not an option, and nothing that ends the name in a path.
pub fn is_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host
            .chars()
            .all(|character| character.is_alphanumeric() || "@._-%".contains(character))
}

pub fn remote_to_json(setups: &[PiSetup]) -> Value {
    Value::Array(
        setups
            .iter()
            .map(|setup| {
                let launch = &setup.launch;
                let mut entry = serde_json::Map::new();
                entry.insert("name".into(), setup.name.to_string().into());
                entry.insert("host".into(), launch.host.clone().into());
                for (key, path) in [
                    ("executable", &launch.executable),
                    ("agent_dir", &launch.agent_dir),
                ] {
                    if let Some(path) = path {
                        entry.insert(key.into(), path.display().to_string().into());
                    }
                }
                if !launch.env.is_empty() {
                    let variables = launch
                        .env
                        .iter()
                        .map(|(name, value)| (name.clone(), value.clone().into()));
                    entry.insert("env".into(), Value::Object(variables.collect()));
                }
                if !launch.args.is_empty() {
                    entry.insert("args".into(), launch.args.clone().into());
                }
                let projects: Vec<String> = setup
                    .projects
                    .iter()
                    .map(|project| remote_path::there(project).display().to_string())
                    .collect();
                entry.insert("projects".into(), projects.into());
                Value::Object(entry)
            })
            .collect(),
    )
}

fn variables(value: &Value) -> Vec<(String, String)> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(key, value)| {
            let value = match value {
                Value::String(text) => text.clone(),
                Value::Number(_) | Value::Bool(_) => value.to_string(),
                _ => return None,
            };
            Some((key.clone(), value))
        })
        .collect()
}

fn arguments(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|argument| argument.as_str().map(str::to_string))
        .collect()
}

/// `pi_setups` as it goes back into the file.
pub fn to_json(setups: &[PiSetup]) -> Value {
    Value::Array(
        setups
            .iter()
            .map(|setup| {
                let mut entry = serde_json::Map::new();
                entry.insert("name".into(), setup.name.to_string().into());
                if let Some(executable) = &setup.launch.executable {
                    entry.insert("executable".into(), shorten(executable).into());
                }
                if let Some(agent_dir) = &setup.launch.agent_dir {
                    entry.insert("agent_dir".into(), shorten(agent_dir).into());
                }
                if !setup.launch.env.is_empty() {
                    entry.insert(
                        "env".into(),
                        Value::Object(
                            setup
                                .launch
                                .env
                                .iter()
                                .map(|(key, value)| (key.clone(), value.clone().into()))
                                .collect(),
                        ),
                    );
                }
                if !setup.launch.args.is_empty() {
                    entry.insert("args".into(), setup.launch.args.clone().into());
                }
                entry.insert(
                    "projects".into(),
                    setup
                        .projects
                        .iter()
                        .map(|project| shorten(project))
                        .collect::<Vec<_>>()
                        .into(),
                );
                Value::Object(entry)
            })
            .collect(),
    )
}

/// The setup a project runs on, if any lists it.
pub fn of_project<'a>(setups: &'a [PiSetup], project: &Path) -> Option<&'a PiSetup> {
    let project = same_folder(project);
    setups
        .iter()
        .find(|setup| setup.projects.contains(&project))
}

pub fn named<'a>(setups: &'a [PiSetup], key: &SetupKey) -> Option<&'a PiSetup> {
    let name = key.as_ref()?;
    setups.iter().find(|setup| setup.name == *name)
}

/// `setups` with `project` moved to the setup `key` (out of every setup for
/// the default one).
pub fn assign(setups: &[PiSetup], project: &Path, key: &SetupKey) -> Vec<PiSetup> {
    let project = same_folder(project);
    let mut setups = setups.to_vec();
    for setup in &mut setups {
        setup.projects.retain(|listed| *listed != project);
        if Some(&setup.name) == key.as_ref() {
            setup.projects.push(project.clone());
        }
    }
    setups
}

/// `~/code` as a full path.
pub fn expand(path: &str) -> PathBuf {
    let home = crate::sessions::home_directory();
    match (
        path,
        path.strip_prefix("~/").or(path.strip_prefix("~\\")),
        home,
    ) {
        ("~", _, Some(home)) => home,
        (_, Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

/// A path under the home folder as `~/…`, the way it reads best in the file.
fn shorten(path: &Path) -> String {
    let text = crate::sessions::display_path(path);
    // Forward slashes also work on Windows and need no escaping in JSON.
    if cfg!(target_os = "windows") {
        text.replace('\\', "/")
    } else {
        text
    }
}

/// One spelling for a folder, so a project matches however it was typed.
fn same_folder(path: &Path) -> PathBuf {
    // Asking another machine would block, and its paths are compared as
    // they are written.
    if remote_path::is_remote(path) {
        return path.to_path_buf();
    }
    crate::platform::canonical(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn remote_setups_keep_to_their_machine() {
        let entries = json!([
            { "name": "Mini", "host": "mini", "projects": ["~/site/", "/srv/app", "relative", 3] },
            { "host": "me@10.0.0.2", "agent_dir": "~/.pi2/agent", "env": { "A": 1 }, "args": ["-x"],
              "projects": ["/srv/app"] },
            { "name": "Mini 2", "host": "mini", "projects": ["/srv/app"] },
            { "name": "mini", "host": "other" },
            { "name": "Bad", "host": "-oProxyCommand=x" },
            { "name": "Bad", "host": "a b" },
            { "name": "None" },
        ]);
        let (setups, problems) = parse_remote(&entries, &[]);
        let names: Vec<&str> = setups.iter().map(|setup| setup.name.as_ref()).collect();
        assert_eq!(names, ["Mini", "me@10.0.0.2", "Mini 2"]);
        assert_eq!(
            setups[0].projects,
            [
                PathBuf::from("/ssh:mini:~/site"),
                "/ssh:mini:/srv/app".into()
            ]
        );
        // The same folder on another machine is another project; on the same
        // machine the first setup has it.
        assert_eq!(
            setups[1].projects,
            [PathBuf::from("/ssh:me@10.0.0.2:/srv/app")]
        );
        assert!(setups[2].projects.is_empty());
        assert_eq!(setups[1].launch.host.as_deref(), Some("me@10.0.0.2"));
        assert_eq!(setups[1].launch.env, [("A".to_string(), "1".to_string())]);
        assert_eq!(problems.len(), 5);

        let written = remote_to_json(&setups);
        assert_eq!(
            written[0],
            json!({ "name": "Mini", "host": "mini", "projects": ["~/site", "/srv/app"] })
        );
        assert_eq!(parse_remote(&written, &[]), (setups, Vec::new()));

        let local = [PiSetup {
            name: "Mini".into(),
            ..PiSetup::default()
        }];
        assert_eq!(parse_remote(&json!([{ "host": "mini" }]), &local).0, []);
    }

    #[test]
    fn no_setups_means_only_the_default_one() {
        assert_eq!(parse(&Value::Null), (Vec::new(), Vec::new()));
        let (setups, problems) = parse(&json!([]));
        assert!(setups.is_empty() && problems.is_empty());
        assert!(of_project(&setups, Path::new("/code/acme")).is_none());
    }

    #[test]
    fn a_setup_reads_its_fields_and_owns_its_projects() {
        let (setups, problems) = parse(&json!([
            {
                "name": "Work",
                "executable": "/opt/pi/bin/pi",
                "agent_dir": "/home/me/.pi/work",
                "env": { "HTTPS_PROXY": "http://proxy:3128", "PI_OFFLINE": 1 },
                "args": ["--no-mcp"],
                "projects": ["/code/acme", "/code/acme-api"]
            },
            { "name": "Personal", "projects": ["/code/blog"] }
        ]));
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(setups.len(), 2);
        let work = &setups[0];
        assert_eq!(
            work.launch.executable.as_deref(),
            Some(Path::new("/opt/pi/bin/pi"))
        );
        assert_eq!(
            work.launch.agent_dir.as_deref(),
            Some(Path::new("/home/me/.pi/work"))
        );
        assert_eq!(
            work.launch.env,
            [
                ("HTTPS_PROXY".to_string(), "http://proxy:3128".to_string()),
                ("PI_OFFLINE".to_string(), "1".to_string())
            ]
        );
        assert_eq!(work.launch.args, ["--no-mcp"]);
        assert_eq!(
            of_project(&setups, Path::new("/code/acme-api"))
                .unwrap()
                .name,
            "Work"
        );
        assert_eq!(
            of_project(&setups, Path::new("/code/blog")).unwrap().name,
            "Personal"
        );
        assert!(of_project(&setups, Path::new("/code/other")).is_none());
        // A setup with nothing but a name is the default pi under that name.
        assert_eq!(setups[1].launch, Launch::default());
    }

    #[test]
    fn broken_entries_are_reported_and_the_rest_still_load() {
        let (setups, problems) = parse(&json!([
            { "agent_dir": "/a" },
            "Work",
            { "name": "Work", "projects": ["/code/acme"] },
            { "name": "work" },
            { "name": "Other", "projects": ["/code/acme", "/code/blog"] }
        ]));
        let names: Vec<&str> = setups.iter().map(|setup| setup.name.as_ref()).collect();
        assert_eq!(names, ["Work", "Other"]);
        // Two without a name, one duplicate, one project listed twice.
        assert_eq!(problems.len(), 4, "{problems:?}");
        // The first setup keeps the project.
        assert_eq!(
            of_project(&setups, Path::new("/code/acme")).unwrap().name,
            "Work"
        );
        assert_eq!(
            of_project(&setups, Path::new("/code/blog")).unwrap().name,
            "Other"
        );

        let (setups, problems) = parse(&json!({ "name": "Work" }));
        assert!(setups.is_empty());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn assigning_moves_a_project_between_setups() {
        let (setups, _) = parse(&json!([
            { "name": "Work", "projects": ["/code/acme"] },
            { "name": "Personal", "projects": [] }
        ]));
        let moved = assign(&setups, Path::new("/code/acme"), &Some("Personal".into()));
        assert!(moved[0].projects.is_empty());
        assert_eq!(moved[1].projects, [PathBuf::from("/code/acme")]);
        // Back to the default one: no setup lists it.
        let cleared = assign(&moved, Path::new("/code/acme"), &None);
        assert!(cleared.iter().all(|setup| setup.projects.is_empty()));
        // What is written reads back the same.
        assert_eq!(parse(&to_json(&moved)).0, moved);
    }
}

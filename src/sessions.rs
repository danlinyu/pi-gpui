//! Read-only access to pi's session files: where they live, short summaries for
//! the sidebar and pi-gui's single-writer leases. Never writes into pi's data.
//!
//! All functions block on the filesystem; call them from a background task.

use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "windows"))]
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};

pub use pi_gpui_host::sessions::{
    SessionSummary, home_directory, message_text, one_line, same_directory, split_skill_blocks,
    trim_line, typed_text,
};

use crate::pi::Launch;
use crate::{machine, remote_path};

/// pi-gui refreshes its leases every minute and treats them as stale after five.
const LEASE_TTL: Duration = Duration::from_secs(5 * 60);

/// The most recently modified sessions of `workspace`, from every setup.
/// An error only for a project on a machine that cannot be reached.
pub fn list_sessions(workspace: &Path, limit: usize) -> std::io::Result<Vec<SessionSummary>> {
    let Some(host) = remote_path::host(workspace) else {
        return Ok(pi_gpui_host::sessions::list(
            workspace,
            &launches(),
            limit,
            &crate::attachments::display_text,
        ));
    };
    let mut request = request_there(host, &[workspace.to_path_buf()]);
    request["limit"] = limit.into();
    let answer = machine::get(host).request("sessions.list", request)?;
    Ok(answer["workspaces"][0]["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|session| {
            Some(SessionSummary {
                path: remote_path::join(host, session["path"].as_str()?),
                title: session["title"].as_str()?.to_string(),
                modified: crate::place::time(&session["modified"])?,
            })
        })
        .collect())
}

/// The default way to run pi and every setup's.
///
/// A project can have sessions from more than one setup (it was moved from
/// one to another, or pi was used in a terminal with another profile), so the
/// folders of every setup are looked at, the default one first.
pub fn launches() -> Vec<Launch> {
    let mut launches = vec![Launch::default()];
    launches.extend(setup_launches(None));
    launches
}

/// How the setups on one machine run pi.
fn setup_launches(host: Option<&str>) -> Vec<Launch> {
    SETUP_LAUNCHES.read().map_or_else(
        |_| Vec::new(),
        |setups| {
            let there = setups
                .iter()
                .filter(|launch| launch.host.as_deref() == host);
            there.cloned().collect()
        },
    )
}

/// The parameters of the host's session requests.
pub fn request_there(host: &str, workspaces: &[PathBuf]) -> Value {
    let launches: Vec<Value> = setup_launches(Some(host))
        .iter()
        .map(|launch| {
            let variables: serde_json::Map<String, Value> = launch
                .env
                .iter()
                .map(|(name, value)| (name.clone(), value.clone().into()))
                .collect();
            json!({ "agent_dir": launch.agent_dir, "env": variables })
        })
        .collect();
    let workspaces: Vec<PathBuf> = workspaces
        .iter()
        .map(|workspace| remote_path::there(workspace))
        .collect();
    json!({ "workspaces": workspaces, "launches": launches })
}

pub fn session_directories(workspace: &Path) -> Vec<PathBuf> {
    pi_gpui_host::sessions::directories(workspace, &launches())
}

/// How the setups of `settings.json` run pi: where else sessions can be.
static SETUP_LAUNCHES: std::sync::RwLock<Vec<Launch>> = std::sync::RwLock::new(Vec::new());

/// Called when the settings are read.
pub fn set_setup_launches(launches: Vec<Launch>) {
    if let Ok(mut current) = SETUP_LAUNCHES.write() {
        *current = launches;
    }
}

/// The sidebar title of a session file whose header `cwd` is `workspace`.
pub fn session_title(path: &Path, workspace: &Path) -> Option<String> {
    if remote_path::is_remote(path) {
        return None;
    }
    pi_gpui_host::sessions::read_title(path, workspace, &crate::attachments::display_text)
}

/// Who else holds `session` open, according to pi-gui's lease convention.
/// pi itself does not prevent two writers, so this is the only signal we get.
pub fn foreign_lease_holder(session: &Path) -> Option<String> {
    // pi-gui runs on this computer; on a machine the host program sees to it
    // that a session has one pi.
    if remote_path::is_remote(session) {
        return None;
    }
    let lease_path = PathBuf::from(format!("{}.lease", session.display()));
    let age = fs::metadata(&lease_path)
        .and_then(|metadata| metadata.modified())
        .ok()?
        .elapsed()
        .unwrap_or_default();
    if age > LEASE_TTL {
        return None;
    }
    let lease: Value = serde_json::from_slice(&fs::read(&lease_path).ok()?).ok()?;
    if let Some(pid) = lease["pid"].as_u64()
        && !process_is_alive(pid)
    {
        return None;
    }
    Some(
        lease["surface"]
            .as_str()
            .map_or_else(|| t!("hub-another-app"), str::to_string),
    )
}

#[cfg(not(target_os = "windows"))]
fn process_is_alive(pid: u64) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(target_os = "windows")]
fn process_is_alive(pid: u64) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    // What GetExitCodeProcess reports while the process has not ended.
    const STILL_ACTIVE: u32 = 259;
    // SAFETY: the handle is closed before returning; the out-pointer is valid.
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid as u32) else {
            return false;
        };
        let mut code = 0;
        let alive = GetExitCodeProcess(process, &mut code).is_ok() && code == STILL_ACTIVE;
        let _ = CloseHandle(process);
        alive
    }
}

/// "now", "5m", "3h", "2d".
pub fn relative_age(modified: SystemTime) -> String {
    let seconds = modified.elapsed().map_or(0, |elapsed| elapsed.as_secs());
    match seconds {
        0..60 => t!("age-now"),
        60..3_600 => t!("age-minutes", count = seconds / 60),
        3_600..86_400 => t!("age-hours", count = seconds / 3_600),
        _ => t!("age-days", count = seconds / 86_400),
    }
}

/// `/Users/me/project` → `~/project`.
pub fn display_path(path: &Path) -> String {
    if let Some((host, there)) = remote_path::split(path) {
        let there = match machine::get(host).home() {
            Some(home) => match there.strip_prefix(&home) {
                Ok(relative) => format!("~/{}", relative.display()),
                Err(_) => there.display().to_string(),
            },
            None => there.display().to_string(),
        };
        return format!("{host}:{there}");
    }
    match home_directory() {
        Some(home) => match path.strip_prefix(&home) {
            Ok(relative_path) => format!("~/{}", relative_path.display()),
            Err(_) => path.display().to_string(),
        },
        None => path.display().to_string(),
    }
}

/// The home folder of the machine `path` is on, as a path of the app.
pub fn home_of(path: &Path) -> Option<PathBuf> {
    match remote_path::host(path) {
        Some(host) => Some(remote_path::join(host, machine::get(host).home()?)),
        None => home_directory(),
    }
}

/// The app's own files (settings, projects, plugins): `~/Library/Application
/// Support/pi-gpui` on macOS, `$XDG_CONFIG_HOME/pi-gpui` (`~/.config/pi-gpui`)
/// elsewhere.
pub fn app_data_directory() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return Some(home_directory()?.join("Library/Application Support/pi-gpui"));
    }
    if cfg!(target_os = "windows") {
        return std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|path| path.join("pi-gpui"))
            .or_else(|| Some(home_directory()?.join("AppData/Roaming/pi-gpui")));
    }
    Some(xdg_directory("XDG_CONFIG_HOME", ".config")?.join("pi-gpui"))
}

/// Downloads that can be thrown away: `~/Library/Caches/pi-gpui` on macOS,
/// `$XDG_CACHE_HOME/pi-gpui` (`~/.cache/pi-gpui`) elsewhere.
pub fn app_cache_directory() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return Some(home_directory()?.join("Library/Caches/pi-gpui"));
    }
    if cfg!(target_os = "windows") {
        return std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|path| path.join("pi-gpui/cache"))
            .or_else(|| Some(home_directory()?.join("AppData/Local/pi-gpui/cache")));
    }
    Some(xdg_directory("XDG_CACHE_HOME", ".cache")?.join("pi-gpui"))
}

/// An XDG base directory; relative values are ignored, as the spec says.
fn xdg_directory(variable: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(home_directory()?.join(fallback)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pi_gpui_host::sessions::{encode_workspace, session_directories_of, setting_session_dir};
    use std::fs::File;
    use std::io::Write as _;

    #[test]
    fn skill_blocks_come_off_a_sent_message() {
        let block = |name: &str| {
            format!(
                "<skill name=\"{name}\" location=\"/s/{name}/SKILL.md\">\nReferences are relative to /s/{name}.\n\nDo it.\n</skill>"
            )
        };
        // pi's form: the instructions, then the request.
        let stored = format!("{}\n\nfix the tests", block("commit"));
        assert_eq!(
            split_skill_blocks(&stored),
            (vec!["commit"], "fix the tests")
        );
        assert_eq!(typed_text(&stored), "/skill:commit fix the tests");
        // The app's form keeps the names in the message.
        let stored = format!(
            "{}\n\n{}\n\nfix it, then /skill:commit like /skill:plain",
            block("commit"),
            block("plain")
        );
        assert_eq!(split_skill_blocks(&stored).0, ["commit", "plain"]);
        assert_eq!(
            typed_text(&stored),
            "fix it, then /skill:commit like /skill:plain"
        );
        // A skill alone, and text without skills.
        assert_eq!(typed_text(&block("commit")), "/skill:commit");
        assert_eq!(
            split_skill_blocks("plain <skill> text"),
            (vec![], "plain <skill> text")
        );
        assert_eq!(typed_text("plain"), "plain");
    }

    #[test]
    fn workspace_encoding_matches_pi() {
        assert_eq!(
            encode_workspace(Path::new("/Users/me/projects/pi-gpui")),
            "--Users-me-projects-pi-gpui--"
        );
        // Windows, with the path as `platform::canonical` gives it.
        assert_eq!(
            encode_workspace(Path::new(r"C:\Users\JC")),
            "--C--Users-JC--"
        );
    }

    #[test]
    fn title_prefers_latest_session_name() {
        let directory = std::env::temp_dir().join(format!("pi-gpui-test-{}", std::process::id()));
        fs::create_dir_all(&directory).expect("temp dir");
        let workspace = crate::platform::canonical(&directory).expect("canonical");
        let session = workspace.join("session.jsonl");
        let mut file = File::create(&session).expect("session file");
        // serde_json escapes the backslashes Windows paths contain.
        let header = serde_json::json!({
            "type": "session",
            "version": 3,
            "id": "x",
            "cwd": workspace.to_string_lossy(),
        });
        writeln!(file, "{header}").expect("write");
        writeln!(file, r#"{{"type":"message","id":"a","message":{{"role":"user","content":"  \nFirst question\nsecond line"}}}}"#).expect("write");
        drop(file);
        assert_eq!(
            session_title(&session, &workspace).as_deref(),
            Some("First question")
        );

        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&session)
            .expect("append");
        writeln!(
            file,
            r#"{{"type":"session_info","id":"b","name":"Refactoring"}}"#
        )
        .expect("write");
        drop(file);
        assert_eq!(
            session_title(&session, &workspace).as_deref(),
            Some("Refactoring")
        );

        assert_eq!(session_title(&session, Path::new("/elsewhere")), None);
        fs::remove_dir_all(&directory).ok();
    }

    /// `session_directories` as 0.2.24 had it, before setups.
    fn session_directories_0_2_24(workspace: &Path) -> Vec<PathBuf> {
        let agent_directory = std::env::var_os("PI_CODING_AGENT_DIR")
            .map(PathBuf::from)
            .or_else(|| home_directory().map(|home| home.join(".pi/agent")));
        let base = std::env::var_os("PI_CODING_AGENT_SESSION_DIR")
            .map(PathBuf::from)
            .or_else(|| setting_session_dir(&workspace.join(".pi/settings.json")))
            .or_else(|| {
                agent_directory
                    .as_ref()
                    .and_then(|directory| setting_session_dir(&directory.join("settings.json")))
            })
            .or_else(|| agent_directory.map(|directory| directory.join("sessions")));
        let Some(base) = base else {
            return Vec::new();
        };
        let base = if base.is_relative() {
            workspace.join(base)
        } else {
            base
        };
        vec![base.join(encode_workspace(workspace)), base]
    }

    /// Set only in the child processes of
    /// `the_environment_still_decides_the_default_setup`.
    const CHILD: &str = "PI_GPUI_TEST_DEFAULT_SETUP";

    /// The environment can only be changed safely in a process of its own,
    /// so each case runs `default_setup_in_this_environment` in a child.
    #[test]
    fn the_environment_still_decides_the_default_setup() {
        let home =
            std::env::temp_dir().join(format!("pi-gpui-default-setup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let plain = home.join("code/plain");
        let custom = home.join("code/custom");
        fs::create_dir_all(&plain).unwrap();
        fs::create_dir_all(custom.join(".pi")).unwrap();
        fs::write(
            custom.join(".pi/settings.json"),
            r#"{ "sessionDir": "here" }"#,
        )
        .unwrap();
        let other = home.join("other-agent");
        fs::create_dir_all(&other).unwrap();
        let global = home.join("global-sessions");
        fs::write(
            other.join("settings.json"),
            serde_json::json!({ "sessionDir": global }).to_string(),
        )
        .unwrap();
        let agent = home.join(".pi/agent");
        let path = |path: &Path| path.as_os_str().to_os_string();

        // The variables of a case, its project and the session folder it expects.
        type Case<'a> = (Vec<(&'a str, std::ffi::OsString)>, &'a Path, PathBuf);
        let mut cases: Vec<Case> = vec![
            (vec![], &plain, agent.join("sessions")),
            (vec![], &custom, custom.join("here")),
            (
                vec![("PI_CODING_AGENT_DIR", path(&other))],
                &plain,
                global.clone(),
            ),
            (
                vec![("PI_CODING_AGENT_DIR", path(&other))],
                &custom,
                custom.join("here"),
            ),
            (
                vec![("PI_CODING_AGENT_SESSION_DIR", path(&home.join("s")))],
                &custom,
                home.join("s"),
            ),
        ];
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let pi = home.join("bin/pi");
            fs::create_dir_all(pi.parent().unwrap()).unwrap();
            fs::write(&pi, format!("#!/bin/sh\necho {}\n", crate::pi::MIN_PI)).unwrap();
            fs::set_permissions(&pi, fs::Permissions::from_mode(0o755)).unwrap();
            cases.push((
                vec![("PI_EXECUTABLE", path(&pi))],
                &plain,
                agent.join("sessions"),
            ));
        }

        for (variables, workspace, base) in cases {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            child
                .args([
                    "sessions::tests::default_setup_in_this_environment",
                    "--exact",
                    "--ignored",
                    "--test-threads=1",
                ])
                .env_remove("PI_EXECUTABLE")
                .env_remove("PI_CODING_AGENT_DIR")
                .env_remove("PI_CODING_AGENT_SESSION_DIR")
                .env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, &home)
                .env(CHILD, "1")
                .env("PI_GPUI_TEST_WORKSPACE", workspace)
                .env("PI_GPUI_TEST_BASE", &base);
            for (name, value) in &variables {
                child.env(name, value);
            }
            let output = child.output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed"),
                "{variables:?}\n{stdout}\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        fs::remove_dir_all(&home).ok();
    }

    #[test]
    #[ignore = "runs in a child process of the_environment_still_decides_the_default_setup"]
    fn default_setup_in_this_environment() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        let workspace = PathBuf::from(std::env::var_os("PI_GPUI_TEST_WORKSPACE").unwrap());
        let base = PathBuf::from(std::env::var_os("PI_GPUI_TEST_BASE").unwrap());

        // Without setups: the folders 0.2.24 read, and nothing else.
        let directories = session_directories(&workspace);
        assert_eq!(directories, session_directories_0_2_24(&workspace));
        assert_eq!(directories, [base.join(encode_workspace(&workspace)), base]);

        // A setup adds its own folders after those.
        let work = home_directory().unwrap().join(".pi/work");
        set_setup_launches(vec![Launch {
            agent_dir: Some(work.clone()),
            ..Launch::default()
        }]);
        let with_setup = session_directories(&workspace);
        set_setup_launches(Vec::new());
        assert!(with_setup.starts_with(&directories), "{with_setup:?}");
        let own = session_directories_of(
            &workspace,
            &Launch {
                agent_dir: Some(work),
                ..Launch::default()
            },
        );
        assert!(own.iter().all(|directory| with_setup.contains(directory)));

        // PI_EXECUTABLE names the default pi, which gets only PATH from the app.
        if let Some(executable) = std::env::var_os("PI_EXECUTABLE") {
            let installation = crate::pi::check_installation(&Launch::default()).unwrap();
            assert_eq!(installation.executable, PathBuf::from(executable));
            let names: Vec<String> = installation
                .environment()
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            assert_eq!(names, ["PATH"]);
        }
    }
}

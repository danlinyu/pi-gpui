//! Installed pi: discovery, version gating and starting `pi --mode rpc`.
//!
//! Everything here blocks; call it from a background task.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::RwLock;
use std::thread;
use std::time::{Duration, Instant};

use futures::channel::mpsc;

pub use pi_gpui_host::sessions::Launch;

use crate::jsonl::{JsonlMessage, JsonlProcess};
use crate::{machine, place, remote_path};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);

/// Where `node` lives when it is not next to pi (mise, fnm, or pi's own
/// installer with the user's node), by pi executable: each setup can run
/// another pi. Looking it up can need a login shell, so `check_installation`
/// does that in the background and spawning pi only reads the answer.
static NODE_DIRECTORY: RwLock<Vec<(PathBuf, NodeDirectory)>> = RwLock::new(Vec::new());

/// The directory of the `node` pi should run with, and where it goes in the
/// child's PATH.
#[derive(Clone, Debug, PartialEq)]
struct NodeDirectory {
    directory: PathBuf,
    /// The inherited PATH entry whose other `node` would win; ours goes right
    /// before it. `None`: no other node is ahead of ours.
    before: Option<PathBuf>,
}

/// Field order makes the derived ordering compare major, then minor, then patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// Finds the first `x.y.z` in `text`, ignoring prefixes such as `v` or `pi `.
    pub fn find_in(text: &str) -> Option<Self> {
        text.split(|character: char| !(character.is_ascii_digit() || character == '.'))
            .find_map(|candidate| {
                let mut parts = candidate.split('.');
                let major = parts.next()?.parse().ok()?;
                let minor = parts.next()?.parse().ok()?;
                let patch = parts.next()?.parse().ok()?;
                Some(Self {
                    major,
                    minor,
                    patch,
                })
            })
    }

    pub fn app() -> Self {
        Self {
            major: env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap_or(0),
            minor: env!("CARGO_PKG_VERSION_MINOR").parse().unwrap_or(0),
            patch: env!("CARGO_PKG_VERSION_PATCH").parse().unwrap_or(0),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The oldest pi the app supports. Newer pi versions with the same major are
/// supported too; a new major is not (see docs/APP_PRINCIPLES.md).
pub const MIN_PI: Version = Version {
    major: 1,
    minor: 4,
    patch: 0,
};

/// The newest pi minor the app was tested with. Newer minors of the same
/// major still run, with a note that they are untested.
pub const TESTED_PI: Version = Version {
    major: 1,
    minor: 10,
    patch: 0,
};

/// Whether this app supports `pi`: at least `MIN_PI`, same major.
pub fn supports(pi: Version) -> bool {
    pi >= MIN_PI && pi.major == MIN_PI.major
}

/// Supported, but newer than anything the app was tested with.
pub fn is_untested(pi: Version) -> bool {
    (pi.major, pi.minor) > (TESTED_PI.major, TESTED_PI.minor)
}

/// The app's pi support as JSON, published next to each release so the
/// updater can tell which release fits the installed pi.
pub fn compatibility_json() -> String {
    serde_json::json!({
        "app": env!("CARGO_PKG_VERSION"),
        "pi": {
            "min": MIN_PI.to_string(),
            "major": MIN_PI.major,
            "tested": format!("{}.{}", TESTED_PI.major, TESTED_PI.minor),
        },
    })
    .to_string()
}

#[derive(Clone, Debug)]
pub struct Installation {
    pub executable: PathBuf,
    pub version: Version,
    pub launch: Launch,
}

impl Installation {
    pub fn is_untested(&self) -> bool {
        is_untested(self.version)
    }

    /// pi as this setup runs it: its `PATH`, agent directory and variables.
    /// Every pi the app starts for the setup goes through here.
    pub fn command(&self) -> Command {
        let mut command = command(&self.executable);
        for (name, value) in self.environment() {
            command.env(name, value);
        }
        command
    }

    /// Runs this pi with `arguments` to its end, here or on its machine.
    pub fn run(&self, arguments: &[&str], timeout: Duration) -> std::io::Result<place::Output> {
        if let Some(host) = &self.launch.host {
            return place::run(
                host,
                serde_json::json!({
                    "program": self.executable,
                    "args": arguments,
                    "env": self.variables_there(),
                    "timeout": timeout.as_millis() as u64,
                }),
            );
        }
        let output = self
            .command()
            .args(arguments)
            .stdin(Stdio::null())
            .output()?;
        Ok(place::Output {
            success: output.status.success(),
            status: output.status.to_string(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }

    /// The variables of the setup for a pi on another machine; its `PATH` is
    /// the host program's business.
    pub fn variables_there(&self) -> serde_json::Map<String, serde_json::Value> {
        let agent_dir = self.launch.agent_dir.as_ref();
        agent_dir
            .map(|directory| {
                (
                    "PI_CODING_AGENT_DIR".to_string(),
                    directory.display().to_string().into(),
                )
            })
            .into_iter()
            .chain(
                self.launch
                    .env
                    .iter()
                    .map(|(name, value)| (name.clone(), value.clone().into())),
            )
            .collect()
    }

    /// The variables `command` sets, for the places that start pi another
    /// way (the login runs in a pseudo-terminal).
    pub fn environment(&self) -> Vec<(String, OsString)> {
        let mut environment = vec![(
            "PATH".to_string(),
            path_with_executable_dir(&self.executable),
        )];
        // The variable, not `--agent-dir`: every supported pi reads it.
        if let Some(agent_dir) = &self.launch.agent_dir {
            environment.push(("PI_CODING_AGENT_DIR".to_string(), agent_dir.into()));
        }
        environment.extend(
            self.launch
                .env
                .iter()
                .map(|(name, value)| (name.clone(), OsString::from(value))),
        );
        environment
    }
}

#[derive(Clone, Debug)]
pub enum CheckError {
    NotFound,
    /// No pi on another machine.
    NotFoundThere {
        host: String,
    },
    /// No connection to the machine; it is tried again by itself.
    Unreachable {
        host: String,
        reason: String,
    },
    VersionUnreadable {
        executable: PathBuf,
        details: String,
    },
    Unsupported {
        // Boxed: an installation is large, and the error travels in a `Result`.
        installation: Box<Installation>,
    },
}

impl fmt::Display for CheckError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::NotFound => formatter.write_str(&t!("pi-not-found")),
            CheckError::NotFoundThere { host } => {
                formatter.write_str(&t!("pi-not-found-there", host = host))
            }
            CheckError::Unreachable { host, reason } => {
                formatter.write_str(&t!("machine-not-connected", host = host, reason = reason))
            }
            CheckError::VersionUnreadable {
                executable,
                details,
            } => formatter.write_str(&t!(
                "pi-version-unreadable",
                program = executable.display(),
                details = details
            )),
            CheckError::Unsupported { installation } if installation.version < MIN_PI => formatter
                .write_str(&t!(
                    "pi-too-old",
                    version = installation.version,
                    program = installation.executable.display(),
                    needed = MIN_PI
                )),
            CheckError::Unsupported { installation } => formatter.write_str(&t!(
                "pi-too-new",
                version = installation.version,
                program = installation.executable.display(),
                major = MIN_PI.major.to_string()
            )),
        }
    }
}

/// A `Command` that runs pi without opening a console window.
///
/// On Windows pi is usually the npm shim `pi.cmd`. Rust starts a batch file
/// through `cmd.exe` itself and escapes the arguments the way `cmd.exe` reads
/// them (or refuses the ones it cannot escape), so a folder called `R&D` in a
/// session path is not read as a second command. A hand-written `cmd /c`
/// would get the plain quoting, which `cmd.exe` does not follow.
fn command(executable: &Path) -> Command {
    let mut command = Command::new(executable);
    crate::platform::hide_console(&mut command);
    command
}

/// Finds pi, reads its version and checks that the app supports it.
pub fn check_installation(launch: &Launch) -> Result<Installation, CheckError> {
    if let Some(host) = &launch.host {
        return check_installation_there(host, launch);
    }
    let executable = match &launch.executable {
        // A setup names its pi; a wrong path is its own mistake to show.
        Some(executable) if executable.is_file() => executable.clone(),
        Some(executable) => {
            return Err(CheckError::VersionUnreadable {
                executable: executable.clone(),
                details: t!("pi-no-such-file"),
            });
        }
        None => discover().ok_or(CheckError::NotFound)?,
    };
    remember_node_directory(&executable);
    let mut version_command = command(&executable);
    let output = run_with_timeout(
        version_command
            .arg("--version")
            .env("PATH", path_with_executable_dir(&executable)),
        COMMAND_TIMEOUT,
    )
    .map_err(|details| CheckError::VersionUnreadable {
        executable: executable.clone(),
        details,
    })?;

    let version = Version::find_in(&output).ok_or_else(|| CheckError::VersionUnreadable {
        executable: executable.clone(),
        details: t!("pi-unexpected-output", output = output.trim()),
    })?;

    let installation = Installation {
        executable,
        version,
        launch: launch.clone(),
    };
    if supports(installation.version) {
        Ok(installation)
    } else {
        Err(CheckError::Unsupported {
            installation: Box::new(installation),
        })
    }
}

/// The same for a pi on another machine. `agent_dir` may start with `~`; the
/// result has full paths of that machine.
fn check_installation_there(host: &str, launch: &Launch) -> Result<Installation, CheckError> {
    let machine = machine::get(host);
    let unreachable = |reason: String| CheckError::Unreachable {
        host: host.to_string(),
        reason,
    };
    let find = |path: &Path| machine.request("fs.stat", serde_json::json!({ "path": path }));
    let executable = match &launch.executable {
        Some(executable) => match find(executable) {
            Ok(_) => expand_there(&machine, executable),
            Err(error) if error.is_offline() => return Err(unreachable(error.message)),
            Err(_) => {
                return Err(CheckError::VersionUnreadable {
                    executable: executable.clone(),
                    details: t!("pi-no-such-file"),
                });
            }
        },
        None => machine
            .request("which", serde_json::json!({ "name": "pi" }))
            .map_err(|error| unreachable(error.message))?["path"]
            .as_str()
            .map(PathBuf::from)
            .ok_or_else(|| CheckError::NotFoundThere {
                host: host.to_string(),
            })?,
    };
    let mut launch = launch.clone();
    launch.agent_dir = launch
        .agent_dir
        .map(|directory| expand_there(&machine, &directory));
    let mut installation = Installation {
        executable: executable.clone(),
        version: MIN_PI,
        launch,
    };
    let output = installation
        .run(&["--version"], COMMAND_TIMEOUT)
        .map_err(|error| unreachable(error.to_string()))?;
    let text = String::from_utf8_lossy(&output.stdout);
    installation.version =
        Version::find_in(&text).ok_or_else(|| CheckError::VersionUnreadable {
            executable,
            details: if output.success {
                t!("pi-unexpected-output", output = text.trim())
            } else {
                String::from_utf8_lossy(&output.stderr).trim().to_string()
            },
        })?;
    if supports(installation.version) {
        Ok(installation)
    } else {
        Err(CheckError::Unsupported {
            installation: Box::new(installation),
        })
    }
}

/// `~/x` with the home folder of the machine.
fn expand_there(machine: &machine::Machine, path: &Path) -> PathBuf {
    match (path.strip_prefix("~"), machine.home()) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.to_path_buf(),
    }
}

/// Explicit `PI_EXECUTABLE` first, then the general lookup.
fn discover() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("PI_EXECUTABLE") {
        let path = PathBuf::from(explicit);
        return path.is_file().then_some(path);
    }
    find_executable("pi")
}

/// The inherited `PATH`, then the user's login shell. Apps started from Finder
/// do not inherit PATH entries added by shell rc files (nvm, fnm, volta), so
/// the shell lookup can find programs such as `pi` there. Blocking.
pub fn find_executable(name: &str) -> Option<PathBuf> {
    find_on_path(name).or_else(|| find_in_login_shell(name))
}

pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let extensions = executable_extensions(name);
    std::env::split_paths(&path).find_map(|directory| {
        extensions
            .iter()
            .map(|extension| directory.join(format!("{name}{extension}")))
            .find(|candidate| candidate.is_file())
    })
}

/// Windows runs programs through one of the extensions in `PATHEXT` (`pi` is
/// really `pi.cmd`); other systems have no extension to add.
#[cfg(target_os = "windows")]
fn executable_extensions(name: &str) -> Vec<String> {
    if Path::new(name).extension().is_some() {
        return vec![String::new()];
    }
    let mut extensions: Vec<String> = Vec::new();
    if let Ok(pathext) = std::env::var("PATHEXT") {
        extensions.extend(
            pathext
                .split(';')
                .filter(|extension| !extension.is_empty())
                .map(str::to_string),
        );
    }
    if extensions.is_empty() {
        extensions.extend([".COM", ".EXE", ".BAT", ".CMD"].map(str::to_string));
    }
    // npm also writes an extensionless `pi` shell script next to `pi.cmd`;
    // Windows cannot start that, so it is only the last resort.
    extensions.push(String::new());
    extensions
}

#[cfg(not(target_os = "windows"))]
fn executable_extensions(_name: &str) -> Vec<String> {
    vec![String::new()]
}

#[cfg(target_os = "windows")]
fn find_in_login_shell(_name: &str) -> Option<PathBuf> {
    // There is no login shell; a windowed app inherits the user's PATH.
    None
}

#[cfg(not(target_os = "windows"))]
fn find_in_login_shell(name: &str) -> Option<PathBuf> {
    // `name` comes from our code or a plugin manifest: only plain names are looked up.
    if !name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
    {
        return None;
    }
    let shell = std::env::var_os("SHELL").unwrap_or_else(|| {
        OsString::from(if cfg!(target_os = "macos") {
            "/bin/zsh"
        } else {
            "/bin/bash"
        })
    });
    let output = run_with_timeout(
        Command::new(shell).args(["-ilc", &format!("command -v {name}")]),
        COMMAND_TIMEOUT,
    )
    .ok()?;

    // Interactive shells may print banners; the answer is the last absolute path.
    output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| line.starts_with('/'))
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

#[cfg(target_os = "windows")]
fn node_executable_name() -> &'static str {
    "node.exe"
}

#[cfg(not(target_os = "windows"))]
fn node_executable_name() -> &'static str {
    "node"
}

/// Finds `node` for a pi that has none next to it and keeps its directory for
/// `path_with_executable_dir`. Every check looks again, so "Check again" picks
/// up a node installed or switched since. Blocking.
fn remember_node_directory(executable: &Path) {
    let beside_pi = executable
        .parent()
        .is_some_and(|directory| directory.join(node_executable_name()).is_file());
    let node_directory = if beside_pi {
        None
    } else {
        // The node a terminal would use: the login shell's choice (mise, fnm
        // and others set it up in shell rc files), else the inherited PATH.
        let on_path = find_on_path("node");
        find_in_login_shell("node")
            .or_else(|| on_path.clone())
            .and_then(|node| {
                Some(NodeDirectory {
                    directory: node.parent()?.to_path_buf(),
                    before: on_path
                        .filter(|other| !same_file(other, &node))
                        .and_then(|other| other.parent().map(Path::to_path_buf)),
                })
            })
    };
    if let Ok(mut remembered) = NODE_DIRECTORY.write() {
        remembered.retain(|(known, _)| known != executable);
        if let Some(node_directory) = node_directory {
            remembered.push((executable.to_path_buf(), node_directory));
        }
    }
}

/// Whether two paths are the same file, through symlinks too.
fn same_file(left: &Path, right: &Path) -> bool {
    left == right
        || matches!(
            (left.canonicalize(), right.canonicalize()),
            (Ok(left), Ok(right)) if left == right
        )
}

/// pi is usually a `#!/usr/bin/env node` script, so the child needs `node` on
/// PATH: the executable's directory comes first (nvm puts `node` there), then
/// the inherited PATH with the remembered node's directory (see
/// `child_path`). Does not block.
pub fn path_with_executable_dir(executable: &Path) -> OsString {
    // Another program (a plugin) gets the node of the pi checked last, as
    // before setups. The executable's own directory stays first either way.
    let node_directory = NODE_DIRECTORY.read().ok().and_then(|remembered| {
        remembered
            .iter()
            .find(|(known, _)| known == executable)
            .or(remembered.last())
            .map(|(_, node_directory)| node_directory.clone())
    });
    child_path(
        executable,
        std::env::var_os("PATH").as_deref(),
        node_directory.as_ref(),
    )
}

/// The node directory moves as little as it can, so the other tools on the
/// PATH (the agent's shell commands use it too) keep their order: right
/// before the entry whose node it must beat, or at the end when it only
/// fills a gap.
fn child_path(
    executable: &Path,
    inherited: Option<&OsStr>,
    node: Option<&NodeDirectory>,
) -> OsString {
    let mut directories: Vec<PathBuf> = executable
        .parent()
        .map(|directory| vec![directory.to_path_buf()])
        .unwrap_or_default();
    let inherited = inherited.map(std::env::split_paths).into_iter().flatten();
    match node {
        Some(NodeDirectory {
            directory,
            before: Some(before),
        }) => {
            let mut placed = false;
            for entry in inherited {
                if !placed && entry == *before {
                    directories.push(directory.clone());
                    placed = true;
                }
                // Its old place further down would be a duplicate.
                if entry != *directory {
                    directories.push(entry);
                }
            }
            if !placed {
                directories.push(directory.clone());
            }
        }
        Some(NodeDirectory {
            directory,
            before: None,
        }) => {
            directories.extend(inherited);
            if !directories.contains(directory) {
                directories.push(directory.clone());
            }
        }
        None => directories.extend(inherited),
    }
    std::env::join_paths(directories).unwrap_or_default()
}

pub(crate) fn run_with_timeout(command: &mut Command, timeout: Duration) -> Result<String, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;

    let mut stdout = child.stdout.take().ok_or("stdout is unavailable")?;
    let mut stderr = child.stderr.take().ok_or("stderr is unavailable")?;
    let reader = thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).map(|_| text)
    });
    // Read stderr too, so a chatty child cannot block on a full pipe; its
    // last line explains failures (e.g. "env: node: No such file or directory").
    let error_reader = thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let text = reader
                    .join()
                    .map_err(|_| "the reader thread panicked".to_string())?
                    .map_err(|error| error.to_string())?;
                let error_text = error_reader.join().unwrap_or_default();
                return if status.success() {
                    Ok(text)
                } else {
                    match error_text
                        .lines()
                        .rev()
                        .map(str::trim)
                        .find(|line| !line.is_empty())
                    {
                        Some(line) => Err(line.to_string()),
                        None => Err(t!("pi-exited-with", status = status)),
                    }
                };
            }
            Ok(None) if started.elapsed() > timeout => {
                if let Err(error) = child.kill() {
                    return Err(t!("pi-timed-out", error = error));
                }
                return Err(t!("pi-no-answer", seconds = timeout.as_secs()));
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// Starts `pi --mode rpc` in `workspace`: a new session, or `session` resumed.
pub fn spawn_pi(
    installation: &Installation,
    workspace: &Path,
    session: Option<&Path>,
    extensions: &[PathBuf],
) -> std::io::Result<(JsonlProcess, mpsc::Receiver<JsonlMessage>)> {
    if remote_path::host(workspace) != installation.launch.host.as_deref() {
        // A project never runs on the wrong machine, whatever went wrong.
        return Err(std::io::Error::other(t!("machine-wrong-project")));
    }
    if let Some((host, there)) = remote_path::split(workspace) {
        return Ok(spawn_pi_there(installation, host, there, session));
    }
    let mut command = installation.command();
    command.args(["--mode", "rpc"]);
    if let Some(bridge) = bridge_extension() {
        command.arg("--extension").arg(bridge);
    }
    // Tools that plugins ship for the agent, e.g. one whose calls a plugin draws.
    for extension in extensions {
        command.arg("--extension").arg(extension);
    }
    if let Some(session) = session {
        command.arg("--session").arg(session);
    }
    // The setup's own arguments last, so they can add to ours.
    command.args(&installation.launch.args);
    command.current_dir(workspace);
    JsonlProcess::spawn(&mut command)
}

/// The same on another machine. Extensions of plugins stay out: they talk to
/// a program on this computer.
fn spawn_pi_there(
    installation: &Installation,
    host: &str,
    workspace: PathBuf,
    session: Option<&Path>,
) -> (JsonlProcess, mpsc::Receiver<JsonlMessage>) {
    let session = session.map(remote_path::there);
    let program = installation.executable.clone();
    let variables = installation.variables_there();
    let own = installation.launch.args.clone();
    let (process, receiver) = machine::get(host).start_pi(move |machine| {
        let bridge = machine.keep("pi-gpui-bridge.ts", BRIDGE_SOURCE)?;
        let mut args = vec![
            "--mode".to_string(),
            "rpc".into(),
            "--extension".into(),
            bridge,
        ];
        if let Some(session) = &session {
            args.extend(["--session".into(), session.display().to_string()]);
        }
        args.extend(own.iter().cloned());
        Ok(serde_json::json!({
            "program": &program,
            "cwd": &workspace,
            "args": args,
            "session": &session,
            "env": &variables,
        }))
    });
    (JsonlProcess::elsewhere(process), receiver)
}

const BRIDGE_SOURCE: &str = include_str!("../extensions/pi-gpui-bridge.ts");

/// The app's own extension (session tree navigation, see
/// `extensions/pi-gpui-bridge.ts`). It is embedded in the binary and written
/// to the app's data directory, then loaded with `--extension` for our pi
/// processes only. `None` if it cannot be written; tree navigation is then
/// unavailable but everything else works.
pub fn bridge_extension() -> Option<&'static Path> {
    static PATH: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let dir = crate::sessions::app_data_directory()?.join("extensions");
        let path = dir.join("pi-gpui-bridge.ts");
        // Left over from when the app was called Pi GPU UI.
        let _ = std::fs::remove_file(dir.join("pi-gpu-ui-bridge.ts"));
        if std::fs::read_to_string(&path).ok().as_deref() != Some(BRIDGE_SOURCE) {
            let written =
                std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, BRIDGE_SOURCE));
            if let Err(error) = written {
                eprintln!("pi-gpui: could not write the bridge extension: {error}");
                return None;
            }
        }
        Some(path)
    })
    .as_deref()
}

/// Names a session that is not open: starts pi on it just long enough to send
/// `set_session_name`, so pi itself writes the change.
pub async fn rename_session(
    installation: Installation,
    workspace: PathBuf,
    session: PathBuf,
    name: String,
) -> Result<(), String> {
    use futures::StreamExt as _;
    let (process, mut receiver) = spawn_pi(&installation, &workspace, Some(&session), &[])
        .map_err(|error| error.to_string())?;
    process
        .send(serde_json::json!({ "id": "rename", "type": "set_session_name", "name": name }))?;
    let mut result = Err(t!("pi-exited-before-rename"));
    while let Some(message) = receiver.next().await {
        match message {
            JsonlMessage::Record(record)
                if record["type"] == "response" && record["id"] == "rename" =>
            {
                result = if record["success"].as_bool() == Some(true) {
                    Ok(())
                } else {
                    Err(record["error"]
                        .as_str()
                        .map_or_else(|| t!("pi-rename-failed"), str::to_string))
                };
                break;
            }
            JsonlMessage::Exited { stderr_tail, .. } => {
                if !stderr_tail.trim().is_empty() {
                    result = Err(stderr_tail.trim().to_string());
                }
                return result;
            }
            _ => {}
        }
    }
    if remote_path::is_remote(&workspace) {
        process.leave();
        return result;
    }
    // Closing stdin ends pi; wait for it so the session file is complete.
    drop(process);
    while let Some(message) = receiver.next().await {
        if matches!(message, JsonlMessage::Exited { .. }) {
            break;
        }
    }
    result
}

/// The bridge's command; hidden from the command menu.
pub const NAVIGATE_COMMAND: &str = "pi-gpui-navigate";
pub const MODE_COMMAND: &str = "pi-gpui-mode";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_the_minimum_and_newer_minors_of_the_same_major() {
        let version = |text| Version::find_in(text).expect("version");
        assert!(!supports(version("1.3.9")));
        assert!(supports(version("1.4.0")));
        assert!(supports(version("1.4.7")));
        assert!(supports(version("1.9.0")));
        assert!(!supports(version("2.0.0")));
        assert!(!is_untested(version("1.4.7")));
        assert!(supports(version("1.10.0")));
        assert!(!is_untested(version("1.10.2")));
        assert!(is_untested(version("1.11.0")));
    }

    #[test]
    fn version_is_found_inside_noise() {
        assert_eq!(
            Version::find_in("pi v1.4.0\n"),
            Some(Version {
                major: 1,
                minor: 4,
                patch: 0
            })
        );
        assert_eq!(Version::find_in("no version"), None);
    }

    fn node(directory: &str, before: Option<&str>) -> NodeDirectory {
        NodeDirectory {
            directory: PathBuf::from(directory),
            before: before.map(PathBuf::from),
        }
    }

    /// A PATH the way this system writes it, so the tests run everywhere.
    fn joined(parts: &[&str]) -> OsString {
        std::env::join_paths(parts.iter().map(Path::new)).unwrap()
    }

    #[test]
    fn node_directory_goes_before_the_node_it_must_beat() {
        // Finder's PATH has Homebrew's node; the shell picked mise's.
        let path = child_path(
            Path::new("/pi/bin/pi"),
            Some(&joined(&["/pyenv/shims", "/opt/homebrew/bin", "/usr/bin"])),
            Some(&node("/mise/node/bin", Some("/opt/homebrew/bin"))),
        );
        assert_eq!(
            path,
            joined(&[
                "/pi/bin",
                "/pyenv/shims",
                "/mise/node/bin",
                "/opt/homebrew/bin",
                "/usr/bin",
            ])
        );
    }

    #[test]
    fn node_directory_behind_another_node_moves_before_it() {
        let path = child_path(
            Path::new("/pi/bin/pi"),
            Some(&joined(&[
                "/opt/homebrew/bin",
                "/usr/local/bin",
                "/usr/bin",
            ])),
            Some(&node("/usr/local/bin", Some("/opt/homebrew/bin"))),
        );
        assert_eq!(
            path,
            joined(&["/pi/bin", "/usr/local/bin", "/opt/homebrew/bin", "/usr/bin",])
        );
    }

    #[test]
    fn node_directory_fills_a_gap_at_the_end() {
        let path = child_path(
            Path::new("/pi/bin/pi"),
            Some(&joined(&["/usr/bin", "/bin"])),
            Some(&node("/mise/node/bin", None)),
        );
        assert_eq!(
            path,
            joined(&["/pi/bin", "/usr/bin", "/bin", "/mise/node/bin"])
        );
    }

    #[test]
    fn node_directory_that_already_wins_keeps_its_place() {
        let path = child_path(
            Path::new("/pi/bin/pi"),
            Some(&joined(&["/pyenv/shims", "/usr/bin"])),
            Some(&node("/usr/bin", None)),
        );
        assert_eq!(path, joined(&["/pi/bin", "/pyenv/shims", "/usr/bin"]));
    }

    #[test]
    fn path_without_a_remembered_node_is_unchanged() {
        let path = child_path(Path::new("/pi/bin/pi"), Some(&joined(&["/usr/bin"])), None);
        assert_eq!(path, joined(&["/pi/bin", "/usr/bin"]));
    }

    #[test]
    fn the_default_setup_sets_only_path_and_a_setup_adds_its_own() {
        let installation = |launch| Installation {
            executable: PathBuf::from("/opt/pi/bin/pi"),
            version: MIN_PI,
            launch,
        };
        let variables = |installation: &Installation| -> Vec<OsString> {
            installation
                .command()
                .get_envs()
                .map(|(name, _)| name.to_os_string())
                .collect()
        };
        // As in 0.2.24: pi gets the app's environment with its PATH.
        let default = installation(Launch::default());
        assert_eq!(variables(&default), ["PATH"]);
        assert_eq!(default.environment().len(), 1);

        let setup = installation(Launch {
            agent_dir: Some(PathBuf::from("/home/me/.pi/work")),
            env: vec![("HTTPS_PROXY".into(), "http://proxy:3128".into())],
            args: vec!["--no-mcp".into()],
            ..Launch::default()
        });
        assert_eq!(
            setup.environment()[1..],
            [
                (
                    "PI_CODING_AGENT_DIR".to_string(),
                    "/home/me/.pi/work".into()
                ),
                ("HTTPS_PROXY".to_string(), "http://proxy:3128".into())
            ]
        );
        let mut names = variables(&setup);
        names.sort();
        assert_eq!(names, ["HTTPS_PROXY", "PATH", "PI_CODING_AGENT_DIR"]);
    }
}

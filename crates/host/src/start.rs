//! Finding the daemon, or starting it, and joining ssh's stdin and stdout to
//! its socket.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead as _, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::daemon::{self, Limits};
use crate::protocol::PROTOCOL;
use crate::sessions::home_directory;

const START_TIMEOUT: Duration = Duration::from_secs(20);
const SHELL_TIMEOUT: Duration = Duration::from_secs(10);
/// Marks our line among whatever the login shell prints.
const MARKER: &str = "pi-gpui-environment:";
const LOG_LIMIT: u64 = 1 << 20;

/// `~/.pi-gpui`: the program, its socket, its log and uploaded files. Only
/// the user may look inside; the socket has no other lock.
pub fn directory() -> std::io::Result<PathBuf> {
    let directory = std::env::var_os("PI_GPUI_HOST_DIR")
        .map(PathBuf::from)
        .or_else(|| Some(home_directory()?.join(".pi-gpui")))
        .ok_or_else(|| std::io::Error::other("no home folder"))?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)?;
    let mut permissions = std::fs::metadata(&directory)?.permissions();
    if permissions.mode() & 0o077 != 0 {
        permissions.set_mode(0o700);
        std::fs::set_permissions(&directory, permissions)?;
    }
    Ok(directory)
}

fn socket() -> std::io::Result<PathBuf> {
    Ok(directory()?.join(format!("host-p{PROTOCOL}.sock")))
}

/// What ssh runs: stdin and stdout become a connection to the daemon.
pub fn connect() -> std::io::Result<()> {
    let stream = reach_daemon()?;
    let mut from_daemon = stream.try_clone()?;
    let output = thread::spawn(move || {
        let _ = copy(&mut from_daemon, &mut std::io::stdout().lock());
        // The daemon is gone: end, so ssh and the app notice at once instead
        // of waiting for the next line on stdin.
        std::process::exit(0);
    });
    let mut to_daemon = stream;
    let _ = copy(&mut std::io::stdin().lock(), &mut to_daemon);
    // ssh is gone. Closing both directions tells the daemon.
    let _ = to_daemon.shutdown(std::net::Shutdown::Both);
    let _ = output.join();
    Ok(())
}

fn copy(from: &mut impl Read, to: &mut impl Write) -> std::io::Result<()> {
    let mut buffer = vec![0; 64 * 1024];
    loop {
        match from.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(length) => {
                to.write_all(&buffer[..length])?;
                to.flush()?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

fn reach_daemon() -> std::io::Result<UnixStream> {
    let socket = socket()?;
    if let Ok(stream) = UnixStream::connect(&socket) {
        return Ok(stream);
    }
    // Two windows connecting at once must not start two daemons. The lock
    // goes away with this process, however it ends.
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(directory()?.join("start.lock"))?;
    lock.lock()?;
    if let Ok(stream) = UnixStream::connect(&socket) {
        return Ok(stream);
    }
    start_daemon()?;
    let started = Instant::now();
    loop {
        match UnixStream::connect(&socket) {
            Ok(stream) => return Ok(stream),
            Err(error) if started.elapsed() > START_TIMEOUT => {
                return Err(std::io::Error::other(format!(
                    "the host did not start ({error}); see {}",
                    directory()?.join("host.log").display()
                )));
            }
            Err(_) => thread::sleep(Duration::from_millis(10)),
        }
    }
}

fn start_daemon() -> std::io::Result<()> {
    let log_path = directory()?.join("host.log");
    let full = std::fs::metadata(&log_path).is_ok_and(|metadata| metadata.len() > LOG_LIMIT);
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(!full)
        .write(true)
        .truncate(full)
        .mode(0o600)
        .open(log_path)?;
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("daemon")
        .current_dir("/")
        .env_clear()
        .envs(login_environment())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log);
    // SAFETY: setsid is async-signal-safe and touches no memory. A session of
    // its own keeps the daemon alive when ssh ends.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        })
    };
    command.spawn().map(drop)
}

/// The environment a terminal on this machine would have. `ssh host command`
/// skips the shell's rc files, and with them the PATH entries of nvm, mise
/// and others, where pi and node are.
fn login_environment() -> BTreeMap<OsString, OsString> {
    let mut environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
    match shell_environment() {
        Some(from_shell) => environment.extend(from_shell),
        None => eprintln!("the login shell did not tell its environment, using the plain one"),
    }
    // They belong to this one connection (or terminal), not to the daemon.
    environment.retain(|name, _| {
        let name = name.to_string_lossy();
        !name.starts_with("SSH_")
            && !matches!(
                name.as_ref(),
                "TERM" | "PWD" | "OLDPWD" | "SHLVL" | "_" | "COLUMNS" | "LINES"
            )
    });
    environment
}

fn shell_environment() -> Option<BTreeMap<OsString, OsString>> {
    let shell = std::env::var_os("SHELL").unwrap_or_else(|| {
        OsString::from(if cfg!(target_os = "macos") {
            "/bin/zsh"
        } else {
            "/bin/sh"
        })
    });
    let program = std::env::current_exe().ok()?;
    let quoted = program.to_string_lossy().replace('\'', r"'\''");
    let mut command = Command::new(shell);
    command
        .args(["-i", "-l", "-c", &format!("'{quoted}' environment")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // SAFETY: as in `start_daemon`. An interactive shell without a terminal of
    // its own would otherwise stop itself to wait for one.
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        })
    };
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let (sender, receiver) = std::sync::mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line).into_owned();
            // An rc file can leave text without a line feed in front.
            if let Some((_, json)) = line.split_once(MARKER) {
                let _ = sender.send(json.to_string());
                return;
            }
        }
    });
    let answer = receiver.recv_timeout(SHELL_TIMEOUT).ok();
    // A shell that never answers is stopped with what it started.
    // SAFETY: plain system call; the child has not been waited for.
    unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL) };
    let _ = child.wait();
    let variables: Value = serde_json::from_str(&answer?).ok()?;
    Some(
        variables
            .as_object()?
            .iter()
            .filter_map(|(name, value)| Some((name.into(), value.as_str()?.into())))
            .collect(),
    )
}

/// Run by the login shell: its environment as one marked line.
pub fn print_environment() {
    let variables: serde_json::Map<String, Value> = std::env::vars_os()
        .filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?.into()))
        })
        .collect();
    println!("{MARKER}{}", Value::Object(variables));
}

/// The daemon itself. Its caller holds the start lock.
pub fn run_daemon() -> std::io::Result<()> {
    let socket = socket()?;
    // Left by a daemon that crashed or a server that was switched off.
    if UnixStream::connect(&socket).is_err() {
        let _ = std::fs::remove_file(&socket);
    }
    let listener = UnixListener::bind(&socket)?;
    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
    daemon::serve(listener, socket, limits());
    Ok(())
}

/// Tests shorten the waiting times.
fn limits() -> Limits {
    let mut limits = Limits::default();
    let number = |name: &str| std::env::var(name).ok()?.parse::<u64>().ok();
    if let Some(milliseconds) = number("PI_GPUI_HOST_IDLE_PI_MS") {
        limits.idle_pi = Duration::from_millis(milliseconds);
    }
    if let Some(milliseconds) = number("PI_GPUI_HOST_IDLE_DAEMON_MS") {
        limits.idle_daemon = Duration::from_millis(milliseconds);
    }
    if let Some(bytes) = number("PI_GPUI_HOST_KEPT_BYTES") {
        limits.kept_bytes = bytes as usize;
    }
    limits
}

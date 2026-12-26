//! What the app asks the host about files, programs and sessions. Every
//! answer is plain data; the app decides what to show.

use std::io::{Read, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::daemon::Failure;
use crate::search::{Query, Role};
use crate::sessions::{self, Launch};
use crate::{base64, start};

/// Entries of one folder; more would not be looked at anyway.
const MAX_ENTRIES: usize = 20_000;
const MAX_READ_BYTES: u64 = 32 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
/// Uploaded attachments are deleted after this.
const KEPT_UPLOADS: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub fn answer(method: &str, params: &Value, cancel: &AtomicBool) -> Result<Value, Failure> {
    match method {
        "fs.stat" => stat(&path(&params["path"])?),
        "fs.list" => list(&path(&params["path"])?),
        "fs.read" => read(params),
        "fs.put" => put(params),
        "fs.trash" => trash(&path(&params["path"])?),
        "exec" => exec(params, cancel),
        "which" => Ok(json!({ "path": which(params["name"].as_str().unwrap_or_default()) })),
        "sessions.list" => list_sessions(params),
        "sessions.search" => search(params, cancel),
        "machine.status" => Ok(crate::status::status()),
        _ => Err(Failure::new(
            "unknown_method",
            format!("this host does not know {method}"),
        )),
    }
}

/// An absolute path, `~` meaning the home folder of this machine.
pub fn path(value: &Value) -> Result<PathBuf, Failure> {
    let text = value.as_str().unwrap_or_default();
    let path = match text.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => {
            sessions::home_directory().map(|home| match rest.trim_start_matches('/') {
                "" => home,
                rest => home.join(rest),
            })
        }
        _ => Some(PathBuf::from(text)),
    };
    path.filter(|path| path.is_absolute())
        .ok_or_else(|| Failure::new("bad_path", format!("{text:?} is not a full path")))
}

fn milliseconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64)
}

fn stat(path: &Path) -> Result<Value, Failure> {
    let metadata = std::fs::metadata(path)?;
    Ok(json!({
        "kind": if metadata.is_dir() { "dir" } else if metadata.is_file() { "file" } else { "other" },
        "size": metadata.len(),
        "modified": metadata.modified().map_or(0, milliseconds),
        "canonical": path.canonicalize().ok(),
    }))
}

fn list(path: &Path) -> Result<Value, Failure> {
    let mut entries = Vec::new();
    let mut truncated = false;
    for entry in std::fs::read_dir(path)?.flatten() {
        if entries.len() == MAX_ENTRIES {
            truncated = true;
            break;
        }
        let kind = entry.file_type().ok();
        let link = kind.is_some_and(|kind| kind.is_symlink());
        // Follows links, so a linked folder can be opened.
        let dir = if link {
            std::fs::metadata(entry.path()).is_ok_and(|metadata| metadata.is_dir())
        } else {
            kind.is_some_and(|kind| kind.is_dir())
        };
        entries.push(json!({
            "name": entry.file_name().to_string_lossy(), "dir": dir, "link": link,
        }));
    }
    Ok(json!({ "entries": entries, "truncated": truncated }))
}

/// `offset` and `length` read a part of a big file.
fn read(params: &Value) -> Result<Value, Failure> {
    use std::io::{Seek as _, SeekFrom};
    let path = path(&params["path"])?;
    let metadata = std::fs::metadata(&path)?;
    // A pipe or a device could block for ever or never end.
    if !metadata.is_file() {
        return Err(Failure::new("not_a_file", "not a regular file"));
    }
    let mut file = std::fs::File::open(&path)?;
    file.seek(SeekFrom::Start(params["offset"].as_u64().unwrap_or(0)))?;
    let length = params["length"]
        .as_u64()
        .unwrap_or(MAX_READ_BYTES)
        .min(MAX_READ_BYTES);
    let mut bytes = Vec::new();
    file.take(length).read_to_end(&mut bytes)?;
    let mut answer = json!({
        "size": metadata.len(),
        "modified": metadata.modified().map_or(0, milliseconds),
    });
    // Text goes as it is: smaller than Base64 and compressed better by ssh.
    match String::from_utf8(bytes) {
        Ok(text) => answer["text"] = text.into(),
        Err(error) => answer["base64"] = base64::encode(error.as_bytes()).into(),
    }
    Ok(answer)
}

/// A file of the app itself, kept under a name made from its contents: every
/// start of the app asks for it, and there is one copy.
fn keep(name: &str, bytes: &[u8]) -> Result<Value, Failure> {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3);
    }
    let directory = start::directory()?.join("app").join(format!("{hash:016x}"));
    let file = directory.join(name);
    if std::fs::read(&file).is_ok_and(|known| known == bytes) {
        return Ok(json!({ "path": file }));
    }
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)?;
    // Moved into place: a pi that starts now must not read half of it.
    let new = directory.join(format!(".{name}.{:?}", thread::current().id()));
    std::fs::write(&new, bytes)?;
    std::fs::rename(&new, &file)?;
    Ok(json!({ "path": file }))
}

/// Stores an attachment under the host's own folder and returns its path.
/// Big files come in parts, the later ones with the `path` of the first.
fn put(params: &Value) -> Result<Value, Failure> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let bytes = params["base64"]
        .as_str()
        .and_then(base64::decode)
        .ok_or_else(|| Failure::new("bad_request", "no file contents"))?;
    let uploads = start::directory()?.join("uploads");
    if let Some(begun) = params["path"].as_str() {
        let begun = PathBuf::from(begun);
        let ours = begun
            .canonicalize()
            .ok()
            .zip(uploads.canonicalize().ok())
            .is_some_and(|(file, uploads)| file.starts_with(uploads));
        if !ours {
            return Err(Failure::new("denied", "not an upload"));
        }
        std::fs::OpenOptions::new()
            .append(true)
            .open(&begun)?
            .write_all(&bytes)?;
        return Ok(json!({ "path": begun }));
    }
    let name = params["name"]
        .as_str()
        .and_then(|name| Path::new(name).file_name())
        .ok_or_else(|| Failure::new("bad_request", "the file has no name"))?;
    if params["keep"] == true {
        return keep(&name.to_string_lossy(), &bytes);
    }
    forget_old_uploads(&uploads);
    let directory = uploads.join(format!(
        "{:x}-{:x}-{}",
        milliseconds(SystemTime::now()),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)?;
    let file = directory.join(name);
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file)?
        .write_all(&bytes)?;
    Ok(json!({ "path": file }))
}

fn forget_old_uploads(uploads: &Path) {
    for entry in std::fs::read_dir(uploads).into_iter().flatten().flatten() {
        let old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > KEPT_UPLOADS);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Moves a session file to this machine's trash; never deletes for good.
fn trash(path: &Path) -> Result<Value, Failure> {
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_file() || path.extension().is_none_or(|kind| kind != "jsonl") {
        return Err(Failure::new("denied", "only session files can be deleted"));
    }
    if cfg!(target_os = "macos") {
        let home =
            sessions::home_directory().ok_or_else(|| Failure::new("io", "no home folder"))?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        // An account nobody has logged into on screen has no trash yet.
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(home.join(".Trash"))?;
        // Finder writes the time into the name too when it is taken.
        let mut target = home.join(".Trash").join(format!("{name}.jsonl"));
        if target.exists() {
            let now = milliseconds(SystemTime::now());
            target = home.join(".Trash").join(format!("{name} {now}.jsonl"));
        }
        std::fs::rename(path, target)?;
        return Ok(json!({}));
    }
    for (program, arguments) in [("gio", &["trash", "--"][..]), ("trash-put", &["--"][..])] {
        match Command::new(program).args(arguments).arg(path).output() {
            Ok(output) if output.status.success() => return Ok(json!({})),
            _ => continue,
        }
    }
    // A server without a desktop has neither: the freedesktop.org trash is
    // two folders, so put the file there by hand.
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(sessions::home_directory()?.join(".local/share")))
        .ok_or_else(|| Failure::new("io", "no home folder"))?
        .join("Trash");
    let (files, information) = (base.join("files"), base.join("info"));
    for directory in [&files, &information] {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(directory)?;
    }
    let now = milliseconds(SystemTime::now());
    let name = format!(
        "{}-{now}.jsonl",
        path.file_stem().unwrap_or_default().to_string_lossy()
    );
    let escaped: String = path
        .as_os_str()
        .as_bytes()
        .iter()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'.' | b'-' | b'_' => {
                char::from(*byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    std::fs::write(
        information.join(format!("{name}.trashinfo")),
        format!("[Trash Info]\nPath={escaped}\nDeletionDate=1970-01-01T00:00:00\n"),
    )?;
    std::fs::rename(path, files.join(name))?;
    Ok(json!({}))
}

fn which(name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt as _;
    if name.is_empty() || name.contains('/') {
        return None;
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|directory| directory.join(name))
        .find(|candidate| {
            std::fs::metadata(candidate).is_ok_and(|metadata| {
                metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
            })
        })
}

/// The variables of a setup, and the folder of the program first on the PATH:
/// nvm and others keep the `node` a pi was installed with next to it.
pub fn set_environment(command: &mut Command, program: &Path, variables: &Value) {
    let mut directories: Vec<PathBuf> = program
        .is_absolute()
        .then(|| program.parent().map(Path::to_path_buf))
        .flatten()
        .into_iter()
        .collect();
    if let Some(inherited) = std::env::var_os("PATH") {
        directories.extend(std::env::split_paths(&inherited));
    }
    if let Ok(joined) = std::env::join_paths(directories) {
        command.env("PATH", joined);
    }
    for (name, value) in variables.as_object().into_iter().flatten() {
        if let Some(value) = value.as_str() {
            command.env(name, value);
        }
    }
}

/// Runs a program to its end and returns what it printed.
fn exec(params: &Value, cancel: &AtomicBool) -> Result<Value, Failure> {
    let name = params["program"].as_str().unwrap_or_default();
    let program = if name.contains('/') || name.starts_with('~') {
        path(&params["program"])?
    } else {
        which(name).ok_or_else(|| Failure::new("not_found", format!("{name}: not installed")))?
    };
    let mut command = Command::new(&program);
    command
        .args(
            params["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    if !params["cwd"].is_null() {
        let cwd = path(&params["cwd"])?;
        if !cwd.is_dir() {
            return Err(Failure::new(
                "not_found",
                format!("{}: no such folder", cwd.display()),
            ));
        }
        command.current_dir(cwd);
    }
    set_environment(&mut command, &program, &params["env"]);
    let mut child = command
        .spawn()
        .map_err(|error| Failure::new("spawn", format!("{}: {error}", program.display())))?;
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(Failure::new("spawn", "no pipes to the process"));
    };
    let stdout = thread::spawn(move || read_limited(stdout));
    let stderr = thread::spawn(move || read_limited(stderr));
    let timeout = params["timeout"]
        .as_u64()
        .map_or(DEFAULT_TIMEOUT, Duration::from_millis);
    let started = Instant::now();
    let mut pause = Duration::from_millis(1);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        let timed_out = started.elapsed() > timeout;
        if timed_out || cancel.load(Ordering::Relaxed) {
            // SAFETY: plain system call; the child has not been waited for,
            // so its id still names its group.
            unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL) };
            let _ = child.wait();
            return Err(if timed_out {
                Failure::new("timeout", format!("no answer for {} s", timeout.as_secs()))
            } else {
                Failure::new("cancelled", "cancelled")
            });
        }
        thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(25));
    };
    let (stdout, cut) = stdout.join().unwrap_or_default();
    let (stderr, _) = stderr.join().unwrap_or_default();
    Ok(json!({
        "code": status.code(),
        "stdout": String::from_utf8_lossy(&stdout),
        "stderr": String::from_utf8_lossy(&stderr),
        "truncated": cut,
    }))
}

/// Everything is read, so the program never waits on a full pipe, but only
/// the first part is kept.
fn read_limited(mut stream: impl Read) -> (Vec<u8>, bool) {
    let mut kept = Vec::new();
    let _ = stream
        .by_ref()
        .take(MAX_OUTPUT_BYTES as u64)
        .read_to_end(&mut kept);
    let rest = std::io::copy(&mut stream, &mut std::io::sink()).unwrap_or(0);
    (kept, rest > 0)
}

/// How the setups on this machine run pi, to find their session folders.
fn launches(params: &Value) -> Vec<Launch> {
    let mut launches = vec![Launch::default()];
    for launch in params["launches"].as_array().into_iter().flatten() {
        launches.push(Launch {
            host: None,
            executable: None,
            agent_dir: path(&launch["agent_dir"]).ok(),
            env: launch["env"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_string())))
                .collect(),
            args: Vec::new(),
        });
    }
    launches
}

fn workspaces(params: &Value) -> Vec<PathBuf> {
    params["workspaces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|workspace| path(workspace).ok())
        .collect()
}

/// Attachments of the app lie in its upload folder; a title shows their name.
fn display(text: &str) -> String {
    let Ok(uploads) = start::directory().map(|own| own.join("uploads")) else {
        return text.to_string();
    };
    let marker = format!("{}/", uploads.display());
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find(&marker) {
        shown.push_str(&rest[..position]);
        let after = &rest[position + marker.len()..];
        let folder = after.find('/').map_or(after.len(), |slash| slash + 1);
        rest = &after[folder..];
    }
    shown.push_str(rest);
    shown
}

fn list_sessions(params: &Value) -> Result<Value, Failure> {
    let limit = params["limit"].as_u64().unwrap_or(50) as usize;
    let launches = launches(params);
    let listed: Vec<Value> = workspaces(params)
        .iter()
        .map(|workspace| {
            // pi writes the real path of the folder into its session files.
            let real = workspace.canonicalize().unwrap_or(workspace.clone());
            let sessions: Vec<Value> = sessions::list(&real, &launches, limit, &display)
                .into_iter()
                .map(|session| {
                    json!({
                        "path": session.path,
                        "title": session.title,
                        "modified": milliseconds(session.modified),
                    })
                })
                .collect();
            json!({ "workspace": workspace, "sessions": sessions })
        })
        .collect();
    Ok(json!({ "workspaces": listed }))
}

fn search(params: &Value, cancel: &AtomicBool) -> Result<Value, Failure> {
    let flag = |name: &str| params[name].as_bool().unwrap_or(false);
    let query = Query {
        text: params["text"].as_str().unwrap_or_default().to_string(),
        case_sensitive: flag("case_sensitive"),
        whole_word: flag("whole_word"),
        regex: flag("regex"),
    };
    let Some(regex) = query
        .compile()
        .map_err(|error| Failure::new("bad_request", error))?
    else {
        return Ok(json!({ "sessions": [], "matches": 0, "truncated": false }));
    };
    let found = crate::search::search(
        &workspaces(params),
        &launches(params),
        &regex,
        &display,
        cancel,
    );
    let sessions: Vec<Value> = found
        .sessions
        .iter()
        .map(|session| {
            let hits: Vec<Value> = session
                .hits
                .iter()
                .map(|hit| {
                    json!({
                        "user": hit.role == Role::User,
                        "excerpt": hit.excerpt,
                        "line": hit.line,
                        "ranges": hit.ranges.iter()
                            .map(|range| [range.start, range.end]).collect::<Vec<_>>(),
                    })
                })
                .collect();
            json!({
                "workspace": session.workspace,
                "path": session.path,
                "title": session.title,
                "modified": milliseconds(session.modified),
                "matches": session.matches,
                "hits": hits,
            })
        })
        .collect();
    Ok(json!({
        "sessions": sessions, "matches": found.matches, "truncated": found.truncated,
    }))
}

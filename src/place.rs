//! Files and git of a project, wherever it is.
//!
//! Every function takes a path as the app writes it (`remote_path.rs`) and
//! goes to the disk or to the machine named in it. Code about projects uses
//! these instead of `std::fs` and `Command::new("git")`; what comes back has
//! the same meaning and errors either way. Everything blocks: call it from a
//! background task.

use std::io::{Error, ErrorKind, Read as _, Result, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::machine::{self, Failure};
use crate::remote_path;

/// No connection to the machine; the old state is still the best known one.
pub fn is_offline(error: &Error) -> bool {
    error.kind() == ErrorKind::NotConnected
}

impl From<Failure> for Error {
    fn from(failure: Failure) -> Self {
        let kind = match failure.code.as_str() {
            "offline" | "timeout" => ErrorKind::NotConnected,
            "not_found" => ErrorKind::NotFound,
            "denied" => ErrorKind::PermissionDenied,
            _ => ErrorKind::Other,
        };
        Error::new(kind, failure.message)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Metadata {
    pub len: u64,
    pub modified: Option<SystemTime>,
    pub is_dir: bool,
    pub is_file: bool,
}

pub fn time(milliseconds: &Value) -> Option<SystemTime> {
    let milliseconds = milliseconds.as_u64().filter(|time| *time > 0)?;
    Some(UNIX_EPOCH + Duration::from_millis(milliseconds))
}

/// Follows links, like `std::fs::metadata`.
pub fn metadata(path: &Path) -> Result<Metadata> {
    let Some((host, there)) = remote_path::split(path) else {
        let metadata = std::fs::metadata(path)?;
        return Ok(Metadata {
            len: metadata.len(),
            modified: metadata.modified().ok(),
            is_dir: metadata.is_dir(),
            is_file: metadata.is_file(),
        });
    };
    let answer = machine::get(host).request("fs.stat", json!({ "path": there }))?;
    Ok(Metadata {
        len: answer["size"].as_u64().unwrap_or(0),
        modified: time(&answer["modified"]),
        is_dir: answer["kind"] == "dir",
        is_file: answer["kind"] == "file",
    })
}

/// The real path behind links, `.` and `..`.
pub fn canonical(path: &Path) -> Result<PathBuf> {
    let Some((host, there)) = remote_path::split(path) else {
        return crate::platform::canonical(path);
    };
    let answer = machine::get(host).request("fs.stat", json!({ "path": there }))?;
    answer["canonical"]
        .as_str()
        .map(|path| remote_path::join(host, path))
        .ok_or_else(|| Error::from(ErrorKind::NotFound))
}

/// The first `limit` bytes of a file.
pub fn read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    read_from(path, 0, limit)
}

pub fn read_from(path: &Path, offset: u64, limit: u64) -> Result<Vec<u8>> {
    let Some((host, there)) = remote_path::split(path) else {
        let mut file = std::fs::File::open(path)?;
        file.seek(SeekFrom::Start(offset))?;
        let mut bytes = Vec::new();
        file.take(limit).read_to_end(&mut bytes)?;
        return Ok(bytes);
    };
    /// In parts, so pi's streams pass in between.
    const PART: u64 = 2 * 1024 * 1024;
    let machine = machine::get(host);
    let mut bytes = Vec::new();
    while (bytes.len() as u64) < limit {
        let wanted = PART.min(limit - bytes.len() as u64);
        let answer = machine.request(
            "fs.read",
            json!({ "path": there, "offset": offset + bytes.len() as u64, "length": wanted }),
        )?;
        let part = match (answer["text"].as_str(), answer["base64"].as_str()) {
            (Some(text), _) => text.as_bytes().to_vec(),
            (None, Some(encoded)) => pi_gpui_host::base64::decode(encoded).unwrap_or_default(),
            _ => Vec::new(),
        };
        let ended = (part.len() as u64) < wanted;
        bytes.extend(part);
        if ended {
            break;
        }
    }
    Ok(bytes)
}

/// Replaces what is in a file, as Zed saves one: the file itself stays, with
/// its owner, rights and links. For files a person edits, not for big ones.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let Some((host, there)) = remote_path::split(path) else {
        return std::fs::write(path, bytes);
    };
    // With two requests every version of the host program has.
    let machine = machine::get(host);
    let copy = machine.upload("edited", bytes)?;
    let written = run(
        host,
        json!({
            "program": "/bin/sh",
            "args": ["-c", "cat < \"$1\" > \"$2\" && rm -f \"$1\"", "sh", copy, there],
        }),
    )?;
    if written.success {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&written.stderr).trim().to_string();
    Err(Error::other(match reason.is_empty() {
        true => written.status,
        false => reason,
    }))
}

/// The whole file, for small ones like settings.
pub fn read_to_string(path: &Path) -> Result<String> {
    String::from_utf8(read(path, 8 * 1024 * 1024)?)
        .map_err(|_| Error::new(ErrorKind::InvalidData, "not UTF-8"))
}

pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    /// Also true for a link to a folder.
    pub is_dir: bool,
    pub is_link: bool,
}

pub fn read_dir(path: &Path) -> Result<Vec<Entry>> {
    let Some((host, there)) = remote_path::split(path) else {
        return Ok(std::fs::read_dir(path)?
            .flatten()
            .map(|entry| {
                let path = entry.path();
                Entry {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    is_dir: std::fs::metadata(&path).is_ok_and(|metadata| metadata.is_dir()),
                    is_link: entry.file_type().is_ok_and(|kind| kind.is_symlink()),
                    path,
                }
            })
            .collect());
    };
    let answer = machine::get(host).request("fs.list", json!({ "path": there }))?;
    Ok(answer["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let name = entry["name"].as_str()?.to_string();
            Some(Entry {
                path: remote_path::join(host, there.join(&name)),
                name,
                is_dir: entry["dir"] == true,
                is_link: entry["link"] == true,
            })
        })
        .collect())
}

pub struct Output {
    pub success: bool,
    /// "exit status: 128"
    pub status: String,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs git in `directory`. An error means it did not run at all.
pub fn git(directory: &Path, arguments: &[&str]) -> Result<Output> {
    let Some((host, there)) = remote_path::split(directory) else {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(directory)
            .args(arguments)
            .stdin(Stdio::null());
        crate::platform::hide_console(&mut command);
        let output = command.output()?;
        return Ok(Output {
            success: output.status.success(),
            status: output.status.to_string(),
            stdout: output.stdout,
            stderr: output.stderr,
        });
    };
    run(
        host,
        json!({ "program": "git", "args": arguments, "cwd": there, "timeout": 30_000 }),
    )
}

/// Runs a program on a machine to its end; `request` as the host's `exec`.
pub fn run(host: &str, request: Value) -> Result<Output> {
    let timeout = request["timeout"].as_u64().unwrap_or(30_000);
    let answer = machine::get(host).request_until(
        "exec",
        request,
        // The machine's own limit comes first; its answer says more.
        Duration::from_millis(timeout) + Duration::from_secs(10),
        None,
    )?;
    let text = |name: &str| {
        answer[name]
            .as_str()
            .unwrap_or_default()
            .as_bytes()
            .to_vec()
    };
    let code = answer["code"].as_i64();
    Ok(Output {
        success: code == Some(0),
        status: code.map_or("signal".to_string(), |code| format!("exit status: {code}")),
        stdout: text("stdout"),
        stderr: text("stderr"),
    })
}

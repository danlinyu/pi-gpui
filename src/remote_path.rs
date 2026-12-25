//! Paths on another machine, as the app writes them: `/ssh:mini:/home/me/app`
//! (the form Emacs' TRAMP uses).
//!
//! The machine is part of the path on purpose. Two servers can have the same
//! folder, and so can this computer; as one path they are three projects
//! everywhere without anyone comparing hosts. And code that does not know
//! about other machines gets "no such file" instead of a local file that
//! happens to have the same name.

use std::path::{Path, PathBuf};

const PREFIX: &str = "/ssh:";

/// The machine and the path on it, or `None` for a path on this computer.
pub fn split(path: &Path) -> Option<(&str, PathBuf)> {
    let text = path.to_str()?;
    // Windows joins with its own separator, also behind our prefix.
    let rest = text.strip_prefix(PREFIX).or(text.strip_prefix("\\ssh:"))?;
    let (host, path) = rest.split_once(':')?;
    if host.is_empty() {
        return None;
    }
    let path = if cfg!(target_os = "windows") {
        path.replace('\\', "/")
    } else {
        path.to_string()
    };
    Some((
        host,
        PathBuf::from(if path.is_empty() { "/" } else { &path }),
    ))
}

pub fn join(host: &str, path: impl AsRef<Path>) -> PathBuf {
    PathBuf::from(format!("{PREFIX}{host}:{}", path.as_ref().display()))
}

pub fn is_remote(path: &Path) -> bool {
    split(path).is_some()
}

pub fn host(path: &Path) -> Option<&str> {
    split(path).map(|(host, _)| host)
}

/// The path without the machine: what pi there and the person know it as.
pub fn there(path: &Path) -> PathBuf {
    split(path).map_or_else(|| path.to_path_buf(), |(_, path)| path)
}

/// `path` as pi on the machine of `near` reports it: a remote one becomes a
/// path of the app, a local one stays.
pub fn beside(near: &Path, path: impl AsRef<Path>) -> PathBuf {
    match host(near) {
        Some(host) if !is_remote(path.as_ref()) => join(host, path),
        _ => path.as_ref().to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_keeps_its_machine() {
        let project = join("me@mini", "/home/me/app");
        assert_eq!(project, Path::new("/ssh:me@mini:/home/me/app"));
        assert_eq!(split(&project), Some(("me@mini", "/home/me/app".into())));
        let file = project.join("src/main.rs");
        assert_eq!(there(&file), Path::new("/home/me/app/src/main.rs"));
        assert!(file.starts_with(&project));
        assert_eq!(
            file.strip_prefix(&project).unwrap(),
            Path::new("src/main.rs")
        );
        assert_eq!(project.file_name().unwrap(), "app");
        assert_eq!(
            beside(&project, "/tmp/log"),
            Path::new("/ssh:me@mini:/tmp/log")
        );
        assert_eq!(there(&join("mini", "/")), Path::new("/"));
        assert_ne!(join("a", "/x"), join("b", "/x"));
    }

    #[test]
    fn local_paths_stay_local() {
        for path in [
            "/home/me/app",
            "ssh:mini:/x",
            "/ssh:/x",
            "/ssh::/x",
            "",
            "/",
        ] {
            assert_eq!(split(Path::new(path)), None, "{path}");
            assert_eq!(there(Path::new(path)), Path::new(path));
        }
        assert_eq!(
            beside(Path::new("/home/me"), "/tmp/log"),
            Path::new("/tmp/log")
        );
    }

    /// The reason for the form: std must never find a file behind it.
    #[test]
    fn local_code_finds_nothing_behind_a_remote_path() {
        let here = std::env::temp_dir();
        assert!(here.exists());
        assert!(!join("mini", &here).exists());
        assert!(!join("mini", "/").exists());
    }
}

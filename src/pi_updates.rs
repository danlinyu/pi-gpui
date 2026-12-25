//! Updates for pi itself and its installed packages (extensions), checked
//! against the npm registry and applied only when the user asks, through
//! pi's own `pi update` commands.
//!
//! A pi update is judged against the app's support range first: a newer
//! minor is offered with an "untested" note, a new major is not offered
//! until an app release supports it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use crate::pi::{self, Installation, Version};

const PI_PACKAGE: &str = "@earendil-works/pi-coding-agent";
/// npm may download a lot.
const UPDATE_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const LIST_TIMEOUT: Duration = Duration::from_secs(10);
/// A little more than curl's own `--max-time`, whose message says more.
const REGISTRY_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq)]
pub struct PackageUpdate {
    /// As configured in pi, e.g. `npm:pi-subagents`; what `pi update` takes.
    pub source: String,
    pub name: String,
    pub current: String,
    pub latest: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PiCompatibility {
    /// Within the tested range.
    Supported,
    /// Same major, newer minor than the app was tested with.
    Untested,
    /// A new major: the app needs an update that supports it first.
    NeedsAppUpdate,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Updates {
    /// Newer pi on npm, if any.
    pub pi: Option<Version>,
    pub packages: Vec<PackageUpdate>,
}

/// What one check found. pi and its packages are looked up separately, so
/// one can fail without the other.
pub struct Check {
    pi: Result<Option<Version>, String>,
    packages: Result<Vec<PackageUpdate>, String>,
}

impl Updates {
    pub fn is_empty(&self) -> bool {
        self.pi.is_none() && self.packages.is_empty()
    }

    /// Takes over what a check found and returns why it failed, if it did.
    /// The part that failed keeps what was known before.
    pub fn apply(&mut self, check: Check) -> Option<String> {
        let mut failure = None;
        match check.packages {
            Ok(packages) => self.packages = packages,
            Err(error) => failure = Some(error),
        }
        match check.pi {
            Ok(pi) => self.pi = pi,
            Err(error) => failure = Some(error),
        }
        failure
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CheckReason {
    /// pi was found, reloaded or updated: a check that is already running
    /// may have looked at the old one.
    PiChanged,
    /// The user pressed the button and waits for an answer.
    User,
    /// A plugin called `app.checkUpdates`.
    Plugin,
}

/// Keeps a setup to one check at a time.
#[derive(Default)]
pub struct CheckState {
    running: bool,
    asked: bool,
    again: bool,
}

/// What to do when a check has ended.
#[derive(Debug, PartialEq)]
pub struct Finished {
    /// The user waits for the result.
    pub asked: bool,
    /// The result is out of date: check once more instead of using it.
    pub again: bool,
}

impl CheckState {
    /// Whether to start a check now. While one runs, the request joins it.
    pub fn request(&mut self, reason: CheckReason) -> bool {
        self.asked |= reason == CheckReason::User;
        self.again |= self.running && reason == CheckReason::PiChanged;
        !std::mem::replace(&mut self.running, true)
    }

    pub fn finish(&mut self) -> Finished {
        let Self { asked, again, .. } = std::mem::take(self);
        Finished { asked, again }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// A check the user asked for is running. One the app started by itself
    /// stays quiet.
    pub fn is_shown(&self) -> bool {
        self.running && self.asked
    }
}

pub fn compatibility(version: Version) -> PiCompatibility {
    if !pi::supports(version) {
        PiCompatibility::NeedsAppUpdate
    } else if pi::is_untested(version) {
        PiCompatibility::Untested
    } else {
        PiCompatibility::Supported
    }
}

/// Looks up what can be updated, always fresh from the registry. Blocking
/// (runs `pi list` and curl).
pub fn check(installation: &Installation) -> Check {
    Check {
        pi: latest_version(PI_PACKAGE).map(|latest| {
            latest
                .and_then(|latest| Version::find_in(&latest))
                .filter(|latest| *latest > installation.version)
        }),
        packages: check_packages(installation),
    }
}

fn check_packages(installation: &Installation) -> Result<Vec<PackageUpdate>, String> {
    let mut updates = Vec::new();
    for (source, path) in installed_packages(installation)? {
        let (Some(name), Some(current)) = (npm_name(&source), package_version(&path)) else {
            continue;
        };
        let Some(latest) = latest_version(&name)? else {
            continue;
        };
        if is_newer(&latest, &current) {
            updates.push(PackageUpdate {
                source,
                name,
                current,
                latest,
            });
        }
    }
    Ok(updates)
}

/// Runs `pi update <args>` and returns its output. Blocking.
pub fn run(installation: &Installation, args: &[&str]) -> Result<String, String> {
    let output = installation
        .run(&[&["update"], args].concat(), UPDATE_TIMEOUT)
        .map_err(|error| t!("pi-could-not-run-pi", error = error))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if output.success {
        Ok(text)
    } else {
        Err(text
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map_or_else(|| t!("pi-update-failed"), str::to_string))
    }
}

/// `(source, install path)` pairs from `pi list`.
fn installed_packages(installation: &Installation) -> Result<Vec<(String, PathBuf)>, String> {
    let text = if installation.launch.host.is_some() {
        let output = installation
            .run(&["list"], LIST_TIMEOUT)
            .map_err(|error| error.to_string())?;
        String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
        pi::run_with_timeout(installation.command().arg("list"), LIST_TIMEOUT)?
    };
    // The folders are on the machine of this pi.
    Ok(parse_list(&text)
        .into_iter()
        .map(|(source, path)| match &installation.launch.host {
            Some(host) => (source, crate::remote_path::join(host, path)),
            None => (source, path),
        })
        .collect())
}

fn parse_list(text: &str) -> Vec<(String, PathBuf)> {
    let mut packages = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let source = line.trim();
        let is_source = line.starts_with("  ") && !line.starts_with("    ") && !source.is_empty();
        if !is_source {
            continue;
        }
        if let Some(next) = lines.peek()
            && next.starts_with("    ")
        {
            packages.push((source.to_string(), PathBuf::from(next.trim())));
            lines.next();
        }
    }
    packages
}

/// The npm package name of an unpinned `npm:` source; pinned versions and
/// git sources are not offered (pi does not move them either).
fn npm_name(source: &str) -> Option<String> {
    let spec = source.strip_prefix("npm:")?;
    let (scope, rest) = match spec.strip_prefix('@') {
        Some(rest) => ("@", rest),
        None => ("", spec),
    };
    if rest.contains('@') {
        return None;
    }
    Some(format!("{scope}{rest}"))
}

fn package_version(path: &Path) -> Option<String> {
    let manifest: Value =
        serde_json::from_str(&crate::place::read_to_string(&path.join("package.json")).ok()?)
            .ok()?;
    manifest["version"].as_str().map(str::to_string)
}

/// The newest version on npm, `None` for a package that is not there (e.g.
/// one from a private registry).
fn latest_version(name: &str) -> Result<Option<String>, String> {
    let mut command = Command::new("curl");
    command
        .args(["-fsSL", "--max-time", "15"])
        .arg(format!("https://registry.npmjs.org/{name}/latest"));
    crate::platform::hide_console(&mut command);
    match pi::run_with_timeout(&mut command, REGISTRY_TIMEOUT) {
        Ok(text) => {
            let manifest: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
            Ok(manifest["version"].as_str().map(str::to_string))
        }
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// curl's message for a 404: "curl: (22) The requested URL returned error: 404".
fn is_not_found(error: &str) -> bool {
    error.starts_with("curl: (22)") && error.contains("404")
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (Version::find_in(latest), Version::find_in(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => latest != current,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pi_list_output() {
        let text = "User packages:\n  npm:pi-scraper\n    /home/u/.pi/agent/npm/node_modules/pi-scraper\n  npm:@gotgenes/pi-anthropic-auth\n    /home/u/.pi/agent/npm/node_modules/@gotgenes/pi-anthropic-auth\n";
        let packages = parse_list(text);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[1].0, "npm:@gotgenes/pi-anthropic-auth");
        assert!(packages[1].1.ends_with("@gotgenes/pi-anthropic-auth"));
    }

    #[test]
    fn only_unpinned_npm_sources_are_checked() {
        assert_eq!(
            npm_name("npm:pi-subagents").as_deref(),
            Some("pi-subagents")
        );
        assert_eq!(npm_name("npm:@scope/pkg").as_deref(), Some("@scope/pkg"));
        assert_eq!(npm_name("npm:pi-subagents@0.80.0"), None);
        assert_eq!(npm_name("npm:@scope/pkg@1.0.0"), None);
        assert_eq!(npm_name("git:github.com/a/b"), None);
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(is_newer("0.85.0", "0.83.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        let version = |text| Version::find_in(text).unwrap();
        assert_eq!(compatibility(version("1.10.9")), PiCompatibility::Supported);
        assert_eq!(compatibility(version("1.11.0")), PiCompatibility::Untested);
        assert_eq!(
            compatibility(version("2.0.0")),
            PiCompatibility::NeedsAppUpdate
        );
    }

    fn package(name: &str) -> PackageUpdate {
        PackageUpdate {
            source: format!("npm:{name}"),
            name: name.to_string(),
            current: "1.0.0".to_string(),
            latest: "1.1.0".to_string(),
        }
    }

    #[test]
    fn a_failed_part_of_a_check_keeps_what_was_known() {
        let mut updates = Updates {
            pi: Version::find_in("1.11.0"),
            packages: vec![package("old")],
        };
        let failure = updates.apply(Check {
            pi: Err("offline".to_string()),
            packages: Ok(vec![package("new")]),
        });
        assert_eq!(failure.as_deref(), Some("offline"));
        assert_eq!(updates.pi, Version::find_in("1.11.0"));
        assert_eq!(updates.packages, [package("new")]);

        let failure = updates.apply(Check {
            pi: Ok(None),
            packages: Ok(Vec::new()),
        });
        assert_eq!(failure, None);
        assert!(updates.is_empty());
    }

    #[test]
    fn a_setup_runs_one_check_at_a_time() {
        let mut checks = CheckState::default();
        assert!(checks.request(CheckReason::PiChanged));
        assert!(!checks.is_shown());
        // The user joins the check that is running, and gets its answer.
        assert!(!checks.request(CheckReason::User));
        assert!(!checks.request(CheckReason::User));
        assert!(checks.is_shown());
        assert_eq!(
            checks.finish(),
            Finished {
                asked: true,
                again: false
            }
        );
        assert!(!checks.is_running());
        // Nothing of it is left for the next one.
        assert!(checks.request(CheckReason::Plugin));
        assert!(!checks.is_shown());
    }

    #[test]
    fn a_check_that_saw_the_old_pi_runs_again() {
        let mut checks = CheckState::default();
        assert!(checks.request(CheckReason::User));
        assert!(!checks.request(CheckReason::PiChanged));
        assert_eq!(
            checks.finish(),
            Finished {
                asked: true,
                again: true
            }
        );
    }

    #[test]
    fn only_a_missing_package_is_not_an_error() {
        assert!(is_not_found(
            "curl: (22) The requested URL returned error: 404"
        ));
        assert!(!is_not_found(
            "curl: (22) The requested URL returned error: 503"
        ));
        assert!(!is_not_found(
            "curl: (6) Could not resolve host: registry.npmjs.org"
        ));
    }
}

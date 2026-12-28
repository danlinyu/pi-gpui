//! Updates, as in Zed: check GitHub Releases in the background, download and
//! stage the new app, then offer "Restart to update" in the title bar. The
//! `auto_update` setting can leave the download, or the checks too, to the
//! user.
//!
//! Each release carries `pi-compat.json` (from `pi-gpui --pi-compat`) with
//! the pi versions it supports. The updater offers the newest release that
//! supports the installed pi; pi itself is never updated by the app.
//!
//! A release is offered only with a signature this app trusts, and a download
//! is unpacked only when it is the file that was signed
//! (`release_signature`). On macOS the app's code signature is checked too.
//!
//! Network and file work runs in background threads through tools that are
//! always present (`curl`, plus `ditto` and `plutil` on macOS, `tar` on
//! Linux), so no HTTP stack is linked. Updates only run from an installed app
//! (`Pi GPUI.app` on macOS, `pi-gpui.app/` from the tarball on Linux);
//! development builds never check.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use futures::channel::oneshot;
use gpui::{App, AppContext as _, Context, Entity, Global, Task};
use serde_json::Value;

use crate::pi::Version;
use crate::release_signature;
use crate::settings::{AutoUpdate, Settings};

pub const REPOSITORY: &str = "bytesbay/pi-gpui";
const BUNDLE_ID: &str = "dev.pi-gpui.app";
/// The code signature a macOS update must carry: the release's identifier,
/// signed with a Developer ID certificate of the team that signs the
/// releases (README "Signing"). The fields are Apple's: the anchor is
/// Apple's root, the 6.1.13 extension marks a Developer ID Application
/// certificate and `subject.OU` is the team.
const CODE_REQUIREMENT: &str = "=identifier \"dev.pi-gpui.app\" and anchor apple generic \
     and certificate leaf[field.1.2.840.113635.100.6.1.13] \
     and certificate leaf[subject.OU] = \"G5K3YQC328\"";
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(15);
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    /// Found, and not downloaded: `auto_update` leaves that to the user
    /// ([`AutoUpdater::download_available`]).
    Available(Version),
    Downloading(Version),
    /// Staged next to the running app; a restart swaps them.
    Ready(Version),
    UpToDate,
    Failed(String),
}

pub struct AutoUpdater {
    status: UpdateStatus,
    current: Version,
    /// The installed pi's version: releases that do not support it are skipped.
    pi: Option<Version>,
    /// The running `.app`, `None` for development builds.
    bundle: Option<PathBuf>,
    /// `auto_update` as it was when the background checks were (not) started.
    setting: AutoUpdate,
    /// The release that waits for the user to download it.
    available: Option<SignedRelease>,
    /// The result of a check the user asked for, shown once by the hub.
    manual_result: Option<UpdateStatus>,
    manual: bool,
    /// Version before this launch, when the app was just updated.
    updated_from: Option<String>,
    /// Plugins waiting for the result of a check (`app.checkUpdates`).
    waiters: Vec<oneshot::Sender<UpdateStatus>>,
    _poll: Task<()>,
    _check: Task<()>,
}

struct GlobalUpdater(Entity<AutoUpdater>);

impl Global for GlobalUpdater {}

impl AutoUpdater {
    pub fn init(cx: &mut App) {
        let updater = cx.new(|cx| {
            let bundle = running_bundle();
            let mut this = Self {
                status: UpdateStatus::Idle,
                current: pretend_version().unwrap_or_else(Version::app),
                pi: None,
                bundle,
                setting: Settings::get(cx).auto_update,
                available: None,
                manual_result: None,
                manual: false,
                updated_from: remember_version(),
                waiters: Vec::new(),
                _poll: Task::ready(()),
                _check: Task::ready(()),
            };
            this.start_checks(FIRST_CHECK_DELAY, cx);
            // A changed setting counts from now on, not from the next check.
            cx.observe_global::<Settings>(|this: &mut Self, cx| {
                let setting = Settings::get(cx).auto_update;
                if this.setting != setting {
                    this.setting = setting;
                    this.start_checks(Duration::ZERO, cx);
                }
            })
            .detach();
            this
        });
        cx.set_global(GlobalUpdater(updater));
    }

    /// Checks in the background, first after `delay` and then every
    /// [`CHECK_INTERVAL`]; not at all with `"auto_update": "off"`.
    fn start_checks(&mut self, delay: Duration, cx: &mut Context<Self>) {
        if self.bundle.is_none() || self.setting == AutoUpdate::Off {
            self._poll = Task::ready(());
            return;
        }
        self._poll = cx.spawn(async move |this, cx| {
            let mut delay = delay;
            loop {
                cx.background_executor().timer(delay).await;
                if this.update(cx, |this, cx| this.check(false, cx)).is_err() {
                    return;
                }
                delay = CHECK_INTERVAL;
            }
        });
    }

    pub fn global(cx: &App) -> Entity<AutoUpdater> {
        cx.global::<GlobalUpdater>().0.clone()
    }

    pub fn status(&self) -> &UpdateStatus {
        &self.status
    }

    pub fn current_version(&self) -> Version {
        self.current
    }

    /// The result of a "Check for Updates" the user asked for, once.
    pub fn take_manual_result(&mut self) -> Option<UpdateStatus> {
        self.manual_result.take()
    }

    pub fn take_updated_from(&mut self) -> Option<String> {
        self.updated_from.take()
    }

    pub fn set_pi_version(&mut self, version: Version) {
        self.pi = Some(version);
    }

    /// A check whose result comes back through the receiver (and shows in
    /// the window like "Check for Updates…").
    pub fn check_and_wait(&mut self, cx: &mut Context<Self>) -> oneshot::Receiver<UpdateStatus> {
        let (sender, receiver) = oneshot::channel();
        self.waiters.push(sender);
        self.check(true, cx);
        receiver
    }

    /// The result of a check someone asked for: the hub shows it once and
    /// waiting plugins get it.
    fn report(&mut self, status: UpdateStatus, cx: &mut Context<Self>) {
        for waiter in self.waiters.drain(..) {
            waiter.send(status.clone()).ok();
        }
        self.manual_result = Some(status);
        cx.notify();
    }

    /// Looks for a newer release. With `"auto_update": "auto"` it is
    /// downloaded; otherwise it is put on offer, also when the user asked for
    /// the check.
    pub fn check(&mut self, manual: bool, cx: &mut Context<Self>) {
        if !manual && Settings::get(cx).auto_update == AutoUpdate::Off {
            return;
        }
        if matches!(
            self.status,
            UpdateStatus::Checking | UpdateStatus::Downloading(_)
        ) {
            // The running check reports when it ends.
            self.manual |= manual;
            return;
        }
        if let UpdateStatus::Ready(_) = self.status {
            if manual {
                self.report(self.status.clone(), cx);
            }
            return;
        }
        let Some(bundle) = self.bundle.clone() else {
            if manual {
                self.report(UpdateStatus::Failed(t!("update-not-in-dev-build")), cx);
            }
            return;
        };
        self.manual = manual;
        // An offer stays on screen while a background check looks again.
        if manual || self.available.is_none() {
            self.status = UpdateStatus::Checking;
        }
        cx.notify();

        let current = self.current;
        let pi = self.pi;
        let lookup = cx.background_spawn(async move { latest_signed_release(current, pi) });
        self._check = cx.spawn(async move |this, cx| {
            let found = lookup.await;
            this.update(cx, |this, cx| match found {
                Ok(Some(signed)) if Settings::get(cx).auto_update == AutoUpdate::Auto => {
                    this.available = None;
                    this.download(signed, bundle, cx);
                }
                Ok(Some(signed)) => {
                    let version = signed.release.version;
                    this.available = Some(signed);
                    this.finish(UpdateStatus::Available(version), cx);
                }
                Ok(None) => {
                    this.available = None;
                    this.finish(UpdateStatus::UpToDate, cx);
                }
                Err(error) => this.finish(UpdateStatus::Failed(error), cx),
            })
            .ok();
        });
    }

    /// Downloads the release on offer ([`UpdateStatus::Available`]).
    pub fn download_available(&mut self, cx: &mut Context<Self>) {
        let (Some(signed), Some(bundle)) = (self.available.clone(), self.bundle.clone()) else {
            return;
        };
        // The user asked for it, so a failure is shown.
        self.manual = true;
        self.download(signed, bundle, cx);
    }

    fn download(&mut self, signed: SignedRelease, bundle: PathBuf, cx: &mut Context<Self>) {
        let version = signed.release.version;
        self.status = UpdateStatus::Downloading(version);
        cx.notify();
        let staging = cx.background_spawn(async move { stage(&signed, &bundle) });
        self._check = cx.spawn(async move |this, cx| {
            let staged = staging.await;
            this.update(cx, |this, cx| {
                let status = match staged {
                    Ok(()) => {
                        this.available = None;
                        UpdateStatus::Ready(version)
                    }
                    Err(error) => UpdateStatus::Failed(error),
                };
                this.finish(status, cx)
            })
            .ok();
        });
    }

    fn finish(&mut self, status: UpdateStatus, cx: &mut Context<Self>) {
        if let UpdateStatus::Failed(error) = &status {
            eprintln!("pi-gpui: update check failed: {error}");
        }
        if std::mem::take(&mut self.manual) {
            self.report(status.clone(), cx);
        }
        self.status = match (status, &self.available) {
            // What was on offer still is, so the user can try again.
            (UpdateStatus::Failed(_), Some(signed)) => {
                UpdateStatus::Available(signed.release.version)
            }
            // A failed background check is retried later; it is not shown.
            (UpdateStatus::Failed(_) | UpdateStatus::UpToDate, _) => UpdateStatus::Idle,
            (status, _) => status,
        };
        cx.notify();
    }

    /// Swaps the staged app in, relaunches it once this process has exited,
    /// and quits. The running process keeps working from the old files
    /// until it exits, as macOS allows.
    pub fn restart_to_update(&mut self, cx: &mut Context<Self>) {
        let Some(bundle) = self.bundle.clone() else {
            return;
        };
        #[cfg(target_os = "windows")]
        self.restart_to_update_after_exit(&bundle, cx);
        #[cfg(not(target_os = "windows"))]
        match swap_in_staged(&bundle) {
            Ok(old) => {
                let cleanup = format!("rm -rf {}; ", shell_quote(&old));
                self.relaunch_after_exit(cleanup, cx);
            }
            Err(error) => {
                self.status = UpdateStatus::Idle;
                self.manual_result = Some(UpdateStatus::Failed(error));
                cx.notify();
            }
        }
    }

    /// Quits and starts the app again, applying a staged update if there is
    /// one. Development builds start the same binary again.
    pub fn restart(&mut self, cx: &mut Context<Self>) {
        if self.bundle.is_some() && matches!(self.status, UpdateStatus::Ready(_)) {
            self.restart_to_update(cx);
        } else {
            self.relaunch_after_exit(String::new(), cx);
        }
    }

    /// Windows keeps the running `.exe` locked, so the swap happens in a
    /// detached PowerShell process that waits for this one to exit.
    #[cfg(target_os = "windows")]
    fn restart_to_update_after_exit(&mut self, bundle: &Path, cx: &mut Context<Self>) {
        let staged = match staged_path(bundle) {
            Ok(staged) if staged.is_dir() => staged,
            Ok(_) => {
                self.status = UpdateStatus::Idle;
                self.manual_result = Some(UpdateStatus::Failed(t!("update-download-gone")));
                cx.notify();
                return;
            }
            Err(error) => {
                self.status = UpdateStatus::Idle;
                self.manual_result = Some(UpdateStatus::Failed(error));
                cx.notify();
                return;
            }
        };
        let old = bundle.with_file_name(format!(
            ".{}.old",
            bundle
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("app")
        ));
        let launch = bundle.join("bin/pi-gpui.exe");
        // The old folder moves aside first; Windows may hold it for a moment
        // after the app exits (a virus scanner, Explorer), so that is tried
        // for a few seconds. If the new folder then cannot take its place,
        // the old one goes back, and either way the app starts again.
        let script = format!(
            "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
             Remove-Item -LiteralPath {old} -Recurse -Force -ErrorAction SilentlyContinue; \
             $moved = $false; \
             foreach ($attempt in 1..20) {{ \
               try {{ Move-Item -LiteralPath {bundle} -Destination {old} -ErrorAction Stop; \
                     $moved = $true; break }} \
               catch {{ Start-Sleep -Milliseconds 250 }} }}; \
             if ($moved) {{ \
               try {{ Move-Item -LiteralPath {staged} -Destination {bundle} -ErrorAction Stop }} \
               catch {{ Move-Item -LiteralPath {old} -Destination {bundle} }} }}; \
             Start-Process -FilePath {launch}; \
             Start-Sleep -Milliseconds 500; \
             Remove-Item -LiteralPath {old} -Recurse -Force -ErrorAction SilentlyContinue",
            pid = std::process::id(),
            old = powershell_quote(&old),
            bundle = powershell_quote(bundle),
            staged = powershell_quote(&staged),
            launch = powershell_quote(&launch),
        );
        if let Err(error) = run_powershell(&script) {
            self.status = UpdateStatus::Idle;
            self.manual_result = Some(UpdateStatus::Failed(t!(
                "update-could-not-restart",
                error = error
            )));
            cx.notify();
            return;
        }
        cx.quit();
    }

    /// A shell waits for this process to exit, runs `cleanup`, then launches
    /// the app; this process quits.
    #[cfg(not(target_os = "windows"))]
    fn relaunch_after_exit(&mut self, cleanup: String, cx: &mut Context<Self>) {
        let launch = match &self.bundle {
            Some(bundle) if cfg!(target_os = "macos") => format!("open {}", shell_quote(bundle)),
            Some(bundle) => format!("exec {}", shell_quote(&bundle.join("bin/pi-gpui"))),
            None => match std::env::current_exe() {
                Ok(executable) => format!("exec {}", shell_quote(&executable)),
                Err(error) => {
                    self.manual_result = Some(UpdateStatus::Failed(t!(
                        "update-app-not-found",
                        error = error
                    )));
                    cx.notify();
                    return;
                }
            },
        };
        let script = format!(
            "while kill -0 {pid} 2>/dev/null; do sleep 0.1; done; {cleanup}{launch}",
            pid = std::process::id(),
        );
        let spawned = Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Err(error) = spawned {
            self.status = UpdateStatus::Idle;
            self.manual_result = Some(UpdateStatus::Failed(t!(
                "update-could-not-relaunch",
                error = error
            )));
            cx.notify();
            return;
        }
        cx.quit();
    }

    /// Windows: a detached PowerShell waits for this process, then starts the
    /// app again (the running `.exe` stays locked until then).
    #[cfg(target_os = "windows")]
    fn relaunch_after_exit(&mut self, _cleanup: String, cx: &mut Context<Self>) {
        let launch = match &self.bundle {
            Some(bundle) => bundle.join("bin/pi-gpui.exe"),
            None => match std::env::current_exe() {
                Ok(executable) => executable,
                Err(error) => {
                    self.manual_result = Some(UpdateStatus::Failed(t!(
                        "update-app-not-found",
                        error = error
                    )));
                    cx.notify();
                    return;
                }
            },
        };
        let script = format!(
            "Wait-Process -Id {pid} -ErrorAction SilentlyContinue; \
             Start-Process -FilePath {launch}",
            pid = std::process::id(),
            launch = powershell_quote(&launch),
        );
        if let Err(error) = run_powershell(&script) {
            self.status = UpdateStatus::Idle;
            self.manual_result = Some(UpdateStatus::Failed(t!(
                "update-could-not-relaunch",
                error = error
            )));
            cx.notify();
            return;
        }
        cx.quit();
    }
}

#[derive(Clone)]
struct Release {
    version: Version,
    url: String,
    /// `pi-compat.json`, when the release has one.
    compat_url: Option<String>,
}

impl Release {
    /// The URL of another asset of this release.
    fn asset_url(&self, name: &str) -> String {
        let base = self.url.rsplit_once('/').map_or("", |(base, _)| base);
        format!("{base}/{name}")
    }

    fn asset(&self) -> &str {
        self.url.rsplit_once('/').map_or("", |(_, asset)| asset)
    }
}

/// A release with a signature this app trusts.
#[derive(Clone)]
struct SignedRelease {
    release: Release,
    /// What the signature says the SHA-256 of the download is.
    sha256: String,
}

/// The newest release that is newer than `current` and supports `pi`, once
/// its signature is checked. Fails for a release without a valid one.
fn latest_signed_release(
    current: Version,
    pi: Option<Version>,
) -> Result<Option<SignedRelease>, String> {
    let Some(release) = latest_release(current, pi)? else {
        return Ok(None);
    };
    let signature_url = release.asset_url(release_signature::SIGNATURE_FILE);
    if !exists(&signature_url, current)? {
        return Err(t!("update-not-signed", version = release.version));
    }
    let signature = fetch(&signature_url, current)?;
    let sums = fetch(&release.asset_url(release_signature::SUMS_FILE), current)?;
    let sha256 = release_signature::signed_sha256(
        &sums,
        &signature,
        release.asset(),
        release.version,
        current,
    )?;
    Ok(Some(SignedRelease { release, sha256 }))
}

/// The page that says what is new in `version`.
pub fn release_notes_url(version: Version) -> String {
    format!("{}/tag/v{version}", releases_url())
}

/// Where the releases are.
fn releases_url() -> String {
    test_releases_url().unwrap_or_else(|| format!("https://github.com/{REPOSITORY}/releases"))
}

/// Testing aid: a debug build takes the releases from `PI_GPUI_UPDATE_URL`,
/// a server that answers like github.com, and then updates a bundle with any
/// identifier.
fn test_releases_url() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var("PI_GPUI_UPDATE_URL").ok()
}

/// How many newer releases are tried, newest first, to find one that
/// supports the installed pi.
const RELEASES_TRIED: usize = 5;

/// The newest release that is newer than `current` and supports `pi`.
///
/// The latest release is found through github.com's own pages, not the API:
/// the API answers 60 requests an hour per address without a login, and an
/// office, a VPN or a whole country can share one address. Only when the
/// latest release does not support the installed pi does the API list the
/// older ones.
fn latest_release(current: Version, pi: Option<Version>) -> Result<Option<Release>, String> {
    let Some(tag) = latest_tag(current)? else {
        return Ok(None);
    };
    let Some(version) = Version::find_in(&tag).filter(|version| *version > current) else {
        return Ok(None);
    };
    let base = format!("{}/download/{tag}", releases_url());
    let release = Release {
        version,
        url: format!(
            "{base}/{}",
            asset_name(std::env::consts::OS, version, std::env::consts::ARCH)
        ),
        compat_url: Some(format!("{base}/pi-compat.json")),
    };
    // The release is built one system at a time; this one may not be up yet.
    if !exists(&release.url, current)? {
        return Ok(None);
    }
    let Some(pi) = pi else {
        return Ok(Some(release));
    };
    let compat = release
        .compat_url
        .as_deref()
        .and_then(|url| fetch(url, current).ok())
        .and_then(|body| serde_json::from_slice::<Value>(&body).ok());
    match compat {
        Some(compat) if !release_supports(&compat, pi) => older_supported_release(current, pi),
        // No or unreadable pi-compat.json does not block updates.
        _ => Ok(Some(release)),
    }
}

/// The tag of the latest published release: github.com redirects
/// `releases/latest` to it. `None` while the repository has no release.
fn latest_tag(current: Version) -> Result<Option<String>, String> {
    let mut command = Command::new("curl");
    command
        .args([
            "-sS",
            "-o",
            NULL_DEVICE,
            "-w",
            "%{http_code} %{redirect_url}",
        ])
        .args(["--max-time", "30"])
        .args(["-H", &format!("User-Agent: pi-gpui/{current}")])
        .arg(format!("{}/latest", releases_url()));
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("update-could-not-run-curl", error = error))?;
    if !output.status.success() {
        return Err(t!(
            "update-github-did-not-answer",
            error = String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    parse_latest_tag(&String::from_utf8_lossy(&output.stdout))
}

/// `releases/latest` answers 301 or 302 to the release page; 404 means the
/// repository has no release.
fn parse_latest_tag(output: &str) -> Result<Option<String>, String> {
    let output = output.trim();
    let (code, redirect) = output.split_once(' ').unwrap_or((output, ""));
    match code {
        "404" => Ok(None),
        "403" | "429" => Err(t!("update-rate-limited")),
        "301" | "302" => {
            let prefix = format!("{}/tag/", releases_url());
            let tag = redirect.strip_prefix(prefix.as_str()).unwrap_or_default();
            if tag.is_empty() || tag.contains('/') {
                let error = if redirect.is_empty() {
                    format!("HTTP {code}")
                } else {
                    format!("HTTP {code} {redirect}")
                };
                return Err(t!("update-unexpected-answer", error = error));
            }
            Ok(Some(tag.to_string()))
        }
        code => Err(t!(
            "update-unexpected-answer",
            error = format!("HTTP {code}")
        )),
    }
}

/// Whether a file of a release can be downloaded yet.
fn exists(url: &str, current: Version) -> Result<bool, String> {
    let mut command = Command::new("curl");
    command
        .args(["-sS", "-o", NULL_DEVICE, "-w", "%{http_code}"])
        .args(["-IL", "--max-time", "30"])
        .args(["-H", &format!("User-Agent: pi-gpui/{current}")])
        .arg(url);
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("update-could-not-run-curl", error = error))?;
    if !output.status.success() {
        return Err(t!(
            "update-github-did-not-answer",
            error = String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    status_is_found(&String::from_utf8_lossy(&output.stdout))
}

/// 200 means the file is there, 404 that it is not yet; anything else is an
/// answer that says nothing about the file.
fn status_is_found(output: &str) -> Result<bool, String> {
    match output.trim() {
        "200" => Ok(true),
        "404" => Ok(false),
        "403" | "429" => Err(t!("update-rate-limited")),
        code => Err(t!(
            "update-github-did-not-answer",
            error = format!("HTTP {code}")
        )),
    }
}

#[cfg(target_os = "windows")]
const NULL_DEVICE: &str = "NUL";
#[cfg(not(target_os = "windows"))]
const NULL_DEVICE: &str = "/dev/null";

/// The newest release newer than `current` that supports `pi`, from the
/// API's list of releases.
fn older_supported_release(current: Version, pi: Version) -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases?per_page=30");
    let releases: Value = serde_json::from_slice(&fetch(&url, current)?)
        .map_err(|error| t!("update-unexpected-answer", error = error))?;
    for release in newer_releases(&releases, current, &asset_suffix(std::env::consts::ARCH))
        .into_iter()
        .take(RELEASES_TRIED)
    {
        let Some(compat_url) = &release.compat_url else {
            return Ok(Some(release));
        };
        let compat: Value = match fetch(compat_url, current)
            .and_then(|body| serde_json::from_slice(&body).map_err(|error| error.to_string()))
        {
            Ok(compat) => compat,
            Err(error) => {
                eprintln!("pi-gpui: skipping {} ({error})", release.version);
                continue;
            }
        };
        if release_supports(&compat, pi) {
            return Ok(Some(release));
        }
    }
    Ok(None)
}

fn fetch(url: &str, current: Version) -> Result<Vec<u8>, String> {
    let mut command = Command::new("curl");
    command
        .args(["-fsSL", "--max-time", "30"])
        .args(["-H", "Accept: application/vnd.github+json"])
        .args(["-H", &format!("User-Agent: pi-gpui/{current}")])
        .arg(url);
    crate::platform::hide_console(&mut command);
    let output = command
        .output()
        .map_err(|error| t!("update-could-not-run-curl", error = error))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
    // The API's limit for requests without a login.
    if url.contains("api.github.com") && (error.contains(" 403") || error.contains(" 429")) {
        return Err(t!("update-rate-limited"));
    }
    Err(t!("update-github-did-not-answer", error = error))
}

/// The release asset of `version` for this system, named as the release
/// workflow names it.
fn asset_name(os: &str, version: Version, arch: &str) -> String {
    let name = if os == "macos" { "Pi-GPUI" } else { "pi-gpui" };
    format!("{name}-{version}{}", asset_suffix_for(os, arch))
}

/// The end of this platform's release asset name.
fn asset_suffix(arch: &str) -> String {
    asset_suffix_for(std::env::consts::OS, arch)
}

/// `Pi-GPUI-1.2.3-aarch64.zip` on macOS, `pi-gpui-1.2.3-linux-x86_64.tar.gz`
/// on Linux, `pi-gpui-1.2.3-x86_64-windows.zip` on Windows. Released apps
/// keep looking for their suffix, so no system's name may end in another's:
/// that is why "windows" comes after the architecture.
fn asset_suffix_for(os: &str, arch: &str) -> String {
    match os {
        "macos" => format!("-{arch}.zip"),
        "windows" => format!("-{arch}-windows.zip"),
        _ => format!("-linux-{arch}.tar.gz"),
    }
}

/// Published and signed releases newer than `current` with an asset ending in
/// `suffix`, newest first.
fn newer_releases(releases: &Value, current: Version, suffix: &str) -> Vec<Release> {
    let mut found: Vec<Release> = releases
        .as_array()
        .into_iter()
        .flatten()
        .filter(|release| {
            release["draft"].as_bool() != Some(true)
                && release["prerelease"].as_bool() != Some(true)
        })
        .filter_map(|release| {
            let version = Version::find_in(release["tag_name"].as_str()?)?;
            if version <= current {
                return None;
            }
            let assets = release["assets"].as_array()?;
            let asset_url = |wanted: &dyn Fn(&str) -> bool| {
                assets
                    .iter()
                    .find(|asset| asset["name"].as_str().is_some_and(wanted))
                    .and_then(|asset| asset["browser_download_url"].as_str())
                    .map(str::to_string)
            };
            // Not signed (yet): there is nothing to install.
            asset_url(&|name| name == release_signature::SIGNATURE_FILE)?;
            Some(Release {
                version,
                url: asset_url(&|name| name.ends_with(suffix))?,
                compat_url: asset_url(&|name| name == "pi-compat.json"),
            })
        })
        .collect();
    found.sort_by_key(|release| std::cmp::Reverse(release.version));
    found
}

/// Whether a release's `pi-compat.json` covers `pi`: at least `min`, same major.
fn release_supports(compat: &Value, pi: Version) -> bool {
    let min = compat["pi"]["min"].as_str().and_then(Version::find_in);
    let major = compat["pi"]["major"].as_u64();
    match (min, major) {
        (Some(min), Some(major)) => pi >= min && pi.major == major,
        // An unreadable file does not block updates.
        _ => true,
    }
}

/// Downloads and unpacks the release, checks it, and copies it next to the
/// running app (same volume, so the restart is two renames).
fn stage(signed: &SignedRelease, bundle: &Path) -> Result<(), String> {
    let release = &signed.release;
    let cache = crate::sessions::app_cache_directory()
        .ok_or(t!("update-no-home"))?
        .join("updates")
        .join(release.version.to_string());
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).map_err(|error| error.to_string())?;
    let archive = cache.join("update.archive");
    run(Command::new("curl")
        .args(["-fsSL", "--max-time", "900", "-o"])
        .arg(&archive)
        .arg(&release.url))?;
    // Before anything reads the archive.
    if let Err(error) = release_signature::check_sha256(&archive, &signed.sha256) {
        let _ = std::fs::remove_dir_all(&cache);
        return Err(error);
    }
    let unpacked = cache.join("unpacked");
    if cfg!(target_os = "windows") {
        return stage_windows(release, bundle, &archive, &unpacked, &cache);
    }
    if !cfg!(target_os = "macos") {
        return stage_linux(release, bundle, &archive, &unpacked, &cache);
    }
    run(Command::new("ditto")
        .arg("-x")
        .arg("-k")
        .arg(&archive)
        .arg(&unpacked))?;
    let app = std::fs::read_dir(&unpacked)
        .map_err(|error| error.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "app"))
        .ok_or(t!("update-no-app-inside"))?;

    let plist = app.join("Contents/Info.plist");
    let identifier = plist_value(&plist, "CFBundleIdentifier")?;
    let version = plist_value(&plist, "CFBundleShortVersionString")?;
    if identifier != BUNDLE_ID || Version::find_in(&version) != Some(release.version) {
        return Err(t!(
            "update-wrong-app",
            version = release.version,
            identifier = identifier,
            found = version
        ));
    }
    // Info.plist says what any app can say; the signature says who made it.
    verify_code_signature(&app)?;

    let staged = staged_path(bundle)?;
    let _ = std::fs::remove_dir_all(&staged);
    run(Command::new("ditto").arg(&app).arg(&staged)).map_err(|error| {
        t!(
            "update-cannot-write-move",
            folder = bundle
                .parent()
                .map_or_else(String::new, |parent| parent.display().to_string()),
            error = error
        )
    })?;
    let _ = std::fs::remove_dir_all(&cache);
    Ok(())
}

/// Linux: the tarball holds `pi-gpui.app/` (`bin/`, `share/`). The new
/// binary must report the expected version before it is staged.
fn stage_linux(
    release: &Release,
    bundle: &Path,
    archive: &Path,
    unpacked: &Path,
    cache: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(unpacked).map_err(|error| error.to_string())?;
    run(Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(unpacked))?;
    let app = unpacked.join("pi-gpui.app");
    let binary = app.join("bin/pi-gpui");
    let output = Command::new(&binary)
        .arg("--version")
        .output()
        .map_err(|error| t!("update-app-does-not-run", error = error))?;
    let reported = String::from_utf8_lossy(&output.stdout);
    if Version::find_in(&reported) != Some(release.version) {
        return Err(t!(
            "update-wrong-version",
            version = release.version,
            found = reported.trim()
        ));
    }
    let staged = staged_path(bundle)?;
    let _ = std::fs::remove_dir_all(&staged);
    run(Command::new("cp").arg("-a").arg(&app).arg(&staged)).map_err(|error| {
        t!(
            "update-cannot-write",
            folder = bundle
                .parent()
                .map_or_else(String::new, |parent| parent.display().to_string()),
            error = error
        )
    })?;
    let _ = std::fs::remove_dir_all(cache);
    Ok(())
}

/// Windows: the zip holds `pi-gpui.app/` (`bin/`, `share/`); `tar` (bsdtar)
/// unpacks zip files too. The new binary must report the expected version
/// before it is staged.
fn stage_windows(
    release: &Release,
    bundle: &Path,
    archive: &Path,
    unpacked: &Path,
    cache: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(unpacked).map_err(|error| error.to_string())?;
    run(Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(unpacked))?;
    let app = unpacked.join("pi-gpui.app");
    let binary = app.join("bin/pi-gpui.exe");
    let output = Command::new(&binary)
        .arg("--version")
        .output()
        .map_err(|error| t!("update-app-does-not-run", error = error))?;
    let reported = String::from_utf8_lossy(&output.stdout);
    if Version::find_in(&reported) != Some(release.version) {
        return Err(t!(
            "update-wrong-version",
            version = release.version,
            found = reported.trim()
        ));
    }
    let staged = staged_path(bundle)?;
    let _ = std::fs::remove_dir_all(&staged);
    copy_directory(&app, &staged).map_err(|error| {
        t!(
            "update-cannot-write",
            folder = bundle
                .parent()
                .map_or_else(String::new, |parent| parent.display().to_string()),
            error = error
        )
    })?;
    let _ = std::fs::remove_dir_all(cache);
    Ok(())
}

/// A recursive copy; `cp -a` is not on Windows.
fn copy_directory(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let destination = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &destination)?;
        } else {
            std::fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

/// Moves the running app aside and the staged one into its place. Returns
/// where the old app went (removed after the relaunch). Windows swaps after
/// the process exits instead.
#[cfg(not(target_os = "windows"))]
fn swap_in_staged(bundle: &Path) -> Result<PathBuf, String> {
    let staged = staged_path(bundle)?;
    if !staged.is_dir() {
        return Err(t!("update-download-gone"));
    }
    // The staged app sat in a folder others may write to since it was
    // checked. A tenth of a second at the moment the app quits anyway.
    if cfg!(target_os = "macos")
        && let Err(error) = verify_code_signature(&staged)
    {
        let _ = std::fs::remove_dir_all(&staged);
        return Err(error);
    }
    let old = bundle.with_file_name(format!(
        ".{}.old",
        bundle
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("app")
    ));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(bundle, &old).map_err(|error| t!("update-could-not-replace", error = error))?;
    if let Err(error) = std::fs::rename(&staged, bundle) {
        let _ = std::fs::rename(&old, bundle);
        return Err(t!("update-could-not-install", error = error));
    }
    Ok(old)
}

fn staged_path(bundle: &Path) -> Result<PathBuf, String> {
    let name = bundle
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(t!("update-app-has-no-name"))?;
    Ok(bundle.with_file_name(format!(".{name}.update")))
}

/// macOS: `app` is signed by the developer of the releases
/// ([`CODE_REQUIREMENT`]), and no file in it changed since.
fn verify_code_signature(app: &Path) -> Result<(), String> {
    let mut command = Command::new("codesign");
    command
        .args(["--verify", "--deep", "--strict", "-R", CODE_REQUIREMENT])
        .arg(app);
    run(&mut command).map_err(|error| t!("update-not-signed-by-developer", error = error))
}

fn plist_value(plist: &Path, key: &str) -> Result<String, String> {
    let output = Command::new("plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(plist)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(t!("update-missing-key", key = key));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run(command: &mut Command) -> Result<(), String> {
    crate::platform::hide_console(command);
    let output = command.output().map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

/// `…/Pi GPUI.app` when running from a bundle; on Linux and Windows the
/// install folder from the release archive (`…/pi-gpui.app/bin/pi-gpui`). A
/// binary a distro package put in `/usr/bin` is not one: its package manager
/// updates it.
fn running_bundle() -> Option<PathBuf> {
    // Without Windows' verbatim prefix, which PowerShell's `Move-Item` and
    // `cmd.exe` do not take.
    bundle_of(&crate::platform::canonical(&std::env::current_exe().ok()?).ok()?)
}

/// The bundle `executable` belongs to, if it is one the app updates.
fn bundle_of(executable: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        let bin = executable.parent()?;
        let prefix = bin.parent()?;
        return (bin.file_name()? == "bin" && prefix.extension()? == "app")
            .then(|| prefix.to_path_buf());
    }
    let contents = executable.parent()?.parent()?;
    let bundle = contents.parent()?;
    if contents.file_name()? != "Contents" || bundle.extension()? != "app" {
        return None;
    }
    // A local build is another app ("Pi GPUI Dev", see script/bundle.sh): a
    // release put in its place would be the release under the wrong name.
    let identifier = plist_value(&contents.join("Info.plist"), "CFBundleIdentifier").ok()?;
    (identifier == BUNDLE_ID || test_releases_url().is_some()).then(|| bundle.to_path_buf())
}

/// Testing aid: `PI_GPUI_PRETEND_VERSION=1.4.0` makes the app believe it is
/// that version, so the update flow can be tried against a real release.
fn pretend_version() -> Option<Version> {
    Version::find_in(&std::env::var("PI_GPUI_PRETEND_VERSION").ok()?)
}

/// Stores this launch's version; returns the previous one if it differs.
fn remember_version() -> Option<String> {
    let path = crate::sessions::app_data_directory()?.join("last-version");
    let current = env!("CARGO_PKG_VERSION");
    let previous = std::fs::read_to_string(&path).ok();
    if previous.as_deref().map(str::trim) != Some(current) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, current);
    }
    previous
        .map(|previous| previous.trim().to_string())
        .filter(|previous| previous != current)
}

/// A PowerShell single-quoted string: paths may contain spaces and quotes.
#[cfg(target_os = "windows")]
fn powershell_quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "''"))
}

/// Starts a PowerShell command and leaves it running, without a console
/// window. The scripts wait for this process to exit, so waiting for them
/// here would never end; they outlive the app, which Windows allows.
#[cfg(target_os = "windows")]
fn run_powershell(script: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    use std::process::Stdio;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            script,
        ])
        // Not inside the app folder, which is about to be moved.
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "windows"))]
fn shell_quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn version(text: &str) -> Version {
        Version::find_in(text).unwrap()
    }

    fn releases() -> Value {
        let release = |tag: &str, prerelease: bool| {
            json!({
                "tag_name": tag,
                "draft": false,
                "prerelease": prerelease,
                "assets": [
                    {
                        "name": format!("Pi-GPUI-{}-aarch64.zip", &tag[1..]),
                        "browser_download_url": format!("https://example.com/{tag}.zip"),
                    },
                    {
                        "name": "pi-compat.json",
                        "browser_download_url": format!("https://example.com/{tag}.json"),
                    },
                    {
                        "name": "SHA256SUMS.minisig",
                        "browser_download_url": format!("https://example.com/{tag}.minisig"),
                    },
                ],
            })
        };
        json!([
            release("v0.3.0", true),
            release("v0.2.1", false),
            release("v0.1.0", false),
            release("v0.2.0", false),
        ])
    }

    #[test]
    fn no_system_takes_another_systems_download() {
        let names = [
            ("macos", "Pi-GPUI-1.2.3-x86_64.zip"),
            ("linux", "pi-gpui-1.2.3-linux-x86_64.tar.gz"),
            ("windows", "pi-gpui-1.2.3-x86_64-windows.zip"),
        ];
        for (os, _) in names {
            let suffix = asset_suffix_for(os, "x86_64");
            let taken: Vec<&str> = names
                .iter()
                .filter(|(_, name)| name.ends_with(&suffix))
                .map(|(owner, _)| *owner)
                .collect();
            assert_eq!(taken, [os]);
        }
    }

    /// Only the release bundle updates itself; a local "Pi GPUI Dev" build
    /// and a bare binary do not.
    #[cfg(target_os = "macos")]
    #[test]
    fn only_the_release_bundle_is_updated() {
        let root = std::env::temp_dir().join(format!("pi-gpui-bundles-{}", std::process::id()));
        let bundle = |name: &str, identifier: Option<&str>| {
            let contents = root.join(name).join("Contents");
            std::fs::create_dir_all(contents.join("MacOS")).unwrap();
            if let Some(identifier) = identifier {
                std::fs::write(
                    contents.join("Info.plist"),
                    format!(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\
                         <key>CFBundleIdentifier</key><string>{identifier}</string></dict></plist>"
                    ),
                )
                .unwrap();
            }
            contents.join("MacOS/pi-gpui")
        };
        assert_eq!(
            bundle_of(&bundle("Pi GPUI.app", Some(BUNDLE_ID))),
            Some(root.join("Pi GPUI.app"))
        );
        assert_eq!(
            bundle_of(&bundle("Pi GPUI Dev.app", Some("dev.pi-gpui.dev"))),
            None
        );
        assert_eq!(bundle_of(&bundle("Broken.app", None)), None);
        assert_eq!(bundle_of(&root.join("target/release/pi-gpui")), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An app with the release's identifier that someone else signed (here
    /// ad hoc) is not an update.
    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_signed_by_someone_else_is_refused() {
        let root = std::env::temp_dir().join(format!("pi-gpui-codesign-{}", std::process::id()));
        let app = root.join("Pi GPUI.app");
        std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        std::fs::write(
            app.join("Contents/Info.plist"),
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\
                 <key>CFBundleIdentifier</key><string>{BUNDLE_ID}</string>\
                 <key>CFBundleExecutable</key><string>pi-gpui</string></dict></plist>"
            ),
        )
        .unwrap();
        std::fs::copy("/usr/bin/true", app.join("Contents/MacOS/pi-gpui")).unwrap();
        // Unsigned, then signed ad hoc under the release's identifier.
        assert!(verify_code_signature(&app).is_err());
        run(Command::new("codesign")
            .args(["--force", "--sign", "-", "--identifier", BUNDLE_ID])
            .arg(&app))
        .unwrap();
        run(Command::new("codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(&app))
        .unwrap();
        assert!(verify_code_signature(&app).is_err());

        // Put in place of a staged update, it does not replace the app.
        let bundle = root.join("installed/Pi GPUI.app");
        std::fs::create_dir_all(&bundle).unwrap();
        let staged = staged_path(&bundle).unwrap();
        std::fs::rename(&app, &staged).unwrap();
        assert!(swap_in_staged(&bundle).is_err());
        assert!(bundle.is_dir());
        assert!(!staged.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The installed release passes; run with `cargo test -- --ignored` on a
    /// Mac with Pi GPUI in /Applications.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs Pi GPUI in /Applications"]
    fn the_installed_release_is_signed_by_its_developer() {
        assert_eq!(
            verify_code_signature(Path::new("/Applications/Pi GPUI.app")),
            Ok(())
        );
    }

    #[test]
    fn newer_published_releases_newest_first() {
        let found = newer_releases(&releases(), version("0.1.0"), "-aarch64.zip");
        let versions: Vec<String> = found
            .iter()
            .map(|release| release.version.to_string())
            .collect();
        // 0.3.0 is a prerelease.
        assert_eq!(versions, ["0.2.1", "0.2.0"]);
        assert_eq!(
            found[0].compat_url.as_deref(),
            Some("https://example.com/v0.2.1.json")
        );
        assert!(newer_releases(&releases(), version("0.1.0"), "-x86_64.zip").is_empty());
        assert!(newer_releases(&releases(), version("0.2.1"), "-aarch64.zip").is_empty());

        // A release without a signature is passed over.
        let mut unsigned = releases();
        unsigned[1]["assets"].as_array_mut().unwrap().pop();
        let found = newer_releases(&unsigned, version("0.1.0"), "-aarch64.zip");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].version, version("0.2.0"));
    }

    /// Asks github.com for real; run with `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn finds_the_latest_release_without_the_api() {
        let found = latest_release(version("0.2.20"), Some(version("1.10.0")))
            .expect("an answer")
            .expect("a newer release");
        assert!(found.version > version("0.2.20"));
        assert!(
            exists(&found.url, version("0.2.20")).unwrap(),
            "{}",
            found.url
        );
        assert!(latest_release(found.version, None).unwrap().is_none());
    }

    #[test]
    fn asset_check_reads_the_http_status() {
        assert_eq!(status_is_found("200\n"), Ok(true));
        assert_eq!(status_is_found("404"), Ok(false));
        assert_eq!(status_is_found("403"), Err(t!("update-rate-limited")));
        assert_eq!(status_is_found("429"), Err(t!("update-rate-limited")));
        assert_eq!(
            status_is_found("500"),
            Err(t!("update-github-did-not-answer", error = "HTTP 500"))
        );
    }

    #[test]
    fn latest_tag_comes_only_from_a_release_redirect() {
        let release = "302 https://github.com/bytesbay/pi-gpui/releases/tag/v0.2.30";
        assert_eq!(parse_latest_tag(release), Ok(Some("v0.2.30".into())));
        assert_eq!(
            parse_latest_tag(&release.replacen("302", "301", 1)),
            Ok(Some("v0.2.30".into()))
        );
        assert_eq!(parse_latest_tag("404"), Ok(None));
        assert_eq!(parse_latest_tag("403"), Err(t!("update-rate-limited")));
        assert_eq!(parse_latest_tag("429"), Err(t!("update-rate-limited")));
        assert_eq!(
            parse_latest_tag("302"),
            Err(t!("update-unexpected-answer", error = "HTTP 302"))
        );
        for answer in [
            "302 https://github.com/other/repo/releases/tag/v0.2.30",
            "302 https://github.com/bytesbay/pi-gpui/releases",
            "302 https://github.com/bytesbay/pi-gpui/releases/tag/",
            "302 https://github.com/bytesbay/pi-gpui/releases/tag/a/b",
            "200 ",
            "500",
        ] {
            assert!(parse_latest_tag(answer).is_err(), "{answer}");
        }
    }

    /// The names the release workflow gives its assets.
    #[test]
    fn asset_names_match_the_release() {
        let version = version("0.2.28");
        assert_eq!(
            asset_name("macos", version, "aarch64"),
            "Pi-GPUI-0.2.28-aarch64.zip"
        );
        assert_eq!(
            asset_name("macos", version, "x86_64"),
            "Pi-GPUI-0.2.28-x86_64.zip"
        );
        assert_eq!(
            asset_name("linux", version, "x86_64"),
            "pi-gpui-0.2.28-linux-x86_64.tar.gz"
        );
        assert_eq!(
            asset_name("windows", version, "x86_64"),
            "pi-gpui-0.2.28-x86_64-windows.zip"
        );
    }

    #[test]
    fn compat_file_decides_whether_a_release_fits_pi() {
        let compat =
            json!({ "app": "0.2.1", "pi": { "min": "1.5.0", "major": 1, "tested": "1.5" } });
        assert!(release_supports(&compat, version("1.5.2")));
        assert!(release_supports(&compat, version("1.7.0")));
        assert!(!release_supports(&compat, version("1.4.9")));
        assert!(!release_supports(&compat, version("2.0.0")));
        assert!(release_supports(&json!({}), version("1.4.0")));
    }
}

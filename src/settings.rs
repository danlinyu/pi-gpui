//! App settings, as in Zed: a JSON file (comments and trailing commas
//! allowed) is the source of truth. The app watches it and applies changes
//! as soon as it is saved, so a person, the Settings page or a pi agent can
//! all edit it. The Settings page rewrites only the value it changes and
//! keeps everything else, comments included.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gpui::{App, Global, Hsla, Pixels, SharedString, Task, px};
use serde_json::Value;

use crate::pi::Launch;
use crate::platform;
use crate::setups::{PiSetup, SetupKey};
use crate::ui::Theme;
use crate::ui::pi_gui_theme;
use crate::ui::user_theme::{self, UserTheme};

const THEME_SYSTEM: &str = "system";
const THEME_DARK: &str = "Ayu Dark";
const THEME_LIGHT: &str = "Ayu Light";
const DEFAULT_BUFFER_FONT: &str = "JetBrains Mono NL";
/// Ships with macOS; used when the configured code font is missing.
const FALLBACK_BUFFER_FONT: &str = "Menlo";
const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// The range of the text sizes, in pixels.
pub const MIN_FONT_SIZE: f32 = 8.;
pub const MAX_FONT_SIZE: f32 = 32.;
/// The range of `ui_font_scale`. The interface was looked at from end to end
/// at both bounds; widths do not scale (see `ui::scale`), so look at it again
/// before raising the maximum.
pub const MIN_UI_SCALE: f32 = 0.8;
pub const MAX_UI_SCALE: f32 = 2.0;

/// `content_max_width` when it is not set.
pub const DEFAULT_CONTENT_WIDTH: f32 = 820.;
/// The value of `content_max_width` that removes the limit.
pub const CONTENT_WIDTH_FULL: &str = "full";

const DEFAULT_FILE: &str = r#"// Pi GPUI settings.
//
// This file is the source of truth: the app applies changes as soon as it is
// saved, and the Settings page (⌘, or Ctrl+,) writes here too.
// Comments and trailing commas are allowed.
{
  // "system" follows the system light or dark mode with Ayu. Use the name of a
  // built-in palette ("Nord" for its dark variant), "system:nord", "light:nord",
  // "Ayu Dark", "Ayu Light", or the name of a theme in the themes folder.
  "theme": "system",

  // Language of the interface: "system" follows the languages of your system,
  // or a code: "en", "zh-CN", "uk", "be", "pl", "ru", "de", "es", "fr",
  // "pt-BR", "ja", or that of a file in the languages folder.
  "language": "system",

  // New versions of the app: "auto" downloads them in the background and
  // offers to restart, "ask" shows that there is one and downloads it when
  // you click, "off" does not look for them; Check for Updates still does,
  // and then asks. pi and its extensions are only updated when you click.
  // Off by default on custom workbench builds.
  "auto_update": "off",

  // pi setups: a pi of its own for some projects, for example one agent
  // folder (accounts, settings, extensions) per Claude subscription. A
  // project that is in no setup runs on the default pi. Settings edits the
  // name, the agent folder and the pi; "env" and "args" are set here.
  // "pi_setups": [
  //   { "name": "Work", "agent_dir": "~/.pi/work", "projects": ["~/code/acme"] },
  //   {
  //     "name": "Personal",
  //     "agent_dir": "~/.pi/personal",
  //     "executable": "/opt/pi/bin/pi",
  //     "env": { "HTTPS_PROXY": "http://proxy:3128" },
  //     "args": ["--no-mcp"],
  //     "projects": ["~/code/blog"]
  //   }
  // ],

  // Setups on other machines: pi runs there, reached with "ssh <host>" (a
  // name from ~/.ssh/config or user@address; signing in must work without a
  // password). The folders are on that machine, and pi goes on working when
  // the app is closed. "agent_dir", "executable", "env" and "args" work as
  // above, with paths of that machine.
  // "remote_setups": [
  //   { "name": "Server", "host": "me@example.com", "projects": ["~/code/site"] }
  // ],

  // Font of the interface. ".SystemUIFont" is the system font.
  "ui_font_family": ".SystemUIFont",

  // Text size of messages and answers, in pixels.
  "agent_font_size": 14,

  // When scrollbars show: "system" (on macOS as set in System Settings, on
  // Windows and Linux always), "always" or "never".
  "scrollbar": "system",

  // Highlight color for `@` file mentions in messages: "accent" (follows the
  // theme), "blue", "green", "amber", "purple", "red", or any `#rrggbb` color.
  "mention_color": "accent",

  // Where files opened from the Files panel open: "tabs" in the main tab bar
  // or "pane" in a pane of their own next to the main area.
  "file_tabs": "tabs",

  // What sends a message: "enter", "cmd-enter" ("ctrl-enter" works too and is
  // the same setting; Enter is a new line then), or "pi" for the keys in
  // keybindings.json of pi's agent folder.
  "send_key": "pi",

  // The bar at the bottom of the window with the model, its context and the
  // limits of the plan: "show" or "hide".
  "status_bar": "show",

  // Widest the messages and the message field get, in pixels, or "full" to
  // use the whole width of the window.
  "content_max_width": 820,

  // Size of the interface, from 0.8 to 2: 1.2 makes its text, icons and
  // rows a fifth bigger. Messages and code keep their own sizes
  // ("agent_font_size", "buffer_font_size").
  // "ui_font_scale": 1,

  // Font of code blocks, tool output and inline code, and text size of
  // code blocks and open files. JetBrains Mono NL comes with the app;
  // another font that is not installed falls back to Menlo.
  "buffer_font_family": "JetBrains Mono NL",
  "buffer_font_size": 12,

  // Show a desktop notification when an agent run finishes or needs input
  // while the window is not focused.
  "notify_on_complete": true,
}
"#;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: String,
    /// `"system"` or a language code such as `"uk"` (see `i18n`).
    pub language: String,
    pub ui_font_family: SharedString,
    pub agent_font_size: f32,
    /// Widest the transcript column gets; `None` is the whole window.
    pub content_max_width: Option<f32>,
    pub buffer_font_family: SharedString,
    pub buffer_font_size: f32,
    /// Multiplier of the interface: its text, icons and the rows and
    /// controls that hold them. Message and code text keep the sizes of
    /// `agent_font_size` and `buffer_font_size`. Applied by [`Self::ui_px`].
    pub ui_font_scale: f32,
    pub scrollbar: ScrollbarShow,
    pub mention_color: MentionColor,
    pub file_tabs: FileTabsPlacement,
    /// Show desktop notifications when a run finishes or asks a question while unfocused.
    pub notify_on_complete: bool,
    pub status_bar: StatusBar,
    pub send_key: SendKey,
    pub auto_update: AutoUpdate,
    /// Plugin settings: top-level `"<plugin id>.<key>"` values, checked
    /// against each plugin's declarations where they are used.
    pub plugin_values: serde_json::Map<String, Value>,
    /// How pi runs for the projects that do not use the default pi.
    pub pi_setups: Vec<PiSetup>,
    /// Setups on other machines; their projects are paths there.
    pub remote_setups: Vec<PiSetup>,
    /// What is wrong with entries of `pi_setups` and `remote_setups`.
    pub pi_setup_problems: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: THEME_SYSTEM.to_string(),
            language: crate::i18n::SYSTEM.to_string(),
            ui_font_family: ".SystemUIFont".into(),
            agent_font_size: 14.,
            content_max_width: Some(DEFAULT_CONTENT_WIDTH),
            buffer_font_family: DEFAULT_BUFFER_FONT.into(),
            buffer_font_size: 12.,
            ui_font_scale: 1.,
            scrollbar: ScrollbarShow::System,
            mention_color: MentionColor::Accent,
            file_tabs: FileTabsPlacement::Tabs,
            notify_on_complete: true,
            status_bar: StatusBar::Show,
            send_key: SendKey::Pi,
            auto_update: AutoUpdate::Off,
            plugin_values: serde_json::Map::new(),
            pi_setups: Vec::new(),
            remote_setups: Vec::new(),
            pi_setup_problems: Vec::new(),
        }
    }
}

impl Global for Settings {}

impl Settings {
    pub fn get(cx: &App) -> &Settings {
        cx.global::<Settings>()
    }

    /// Unknown or invalid values fall back to defaults one by one, so a typo
    /// in one setting does not reset the others.
    fn from_json(value: &Value) -> Self {
        let defaults = Self::default();
        let (pi_setups, mut pi_setup_problems) = crate::setups::parse(&value["pi_setups"]);
        let (remote_setups, problems) =
            crate::setups::parse_remote(&value["remote_setups"], &pi_setups);
        pi_setup_problems.extend(problems);
        let text = |key: &str, fallback: SharedString| {
            value[key]
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map_or(fallback, |text| SharedString::from(text.to_string()))
        };
        let size = |key: &str, fallback: f32| {
            value[key]
                .as_f64()
                .map(|size| (size as f32).clamp(MIN_FONT_SIZE, MAX_FONT_SIZE))
                .unwrap_or(fallback)
        };
        Self {
            // Any name: custom themes are looked up when the theme is applied.
            theme: value["theme"]
                .as_str()
                .map(str::trim)
                .filter(|theme| !theme.is_empty())
                .map_or(defaults.theme, str::to_string),
            // Any code: the languages are looked up when it is applied.
            language: text("language", defaults.language.into()).to_string(),
            ui_font_family: text("ui_font_family", defaults.ui_font_family),
            agent_font_size: size("agent_font_size", defaults.agent_font_size),
            content_max_width: match &value["content_max_width"] {
                Value::String(text) if text.trim().eq_ignore_ascii_case(CONTENT_WIDTH_FULL) => None,
                // Narrower than this the composer's controls no longer fit.
                Value::Number(width) => width
                    .as_f64()
                    .map(|width| (width as f32).clamp(400., 10_000.))
                    .or(defaults.content_max_width),
                _ => defaults.content_max_width,
            },
            buffer_font_family: text("buffer_font_family", defaults.buffer_font_family),
            buffer_font_size: size("buffer_font_size", defaults.buffer_font_size),
            ui_font_scale: value["ui_font_scale"]
                .as_f64()
                .map(|scale| (scale as f32).clamp(MIN_UI_SCALE, MAX_UI_SCALE))
                .unwrap_or(defaults.ui_font_scale),
            scrollbar: value["scrollbar"]
                .as_str()
                .and_then(ScrollbarShow::from_setting)
                .unwrap_or(defaults.scrollbar),
            mention_color: value["mention_color"]
                .as_str()
                .and_then(MentionColor::from_setting)
                .unwrap_or(defaults.mention_color),
            file_tabs: value["file_tabs"]
                .as_str()
                .and_then(FileTabsPlacement::from_setting)
                .unwrap_or(defaults.file_tabs),
            notify_on_complete: value["notify_on_complete"]
                .as_bool()
                .unwrap_or(defaults.notify_on_complete),
            status_bar: value["status_bar"]
                .as_str()
                .and_then(StatusBar::from_setting)
                .unwrap_or(defaults.status_bar),
            send_key: value["send_key"]
                .as_str()
                .and_then(SendKey::from_setting)
                .unwrap_or(defaults.send_key),
            auto_update: match &value["auto_update"] {
                Value::String(s) => AutoUpdate::from_setting(s).unwrap_or(defaults.auto_update),
                Value::Bool(true) => AutoUpdate::Auto,
                Value::Bool(false) => AutoUpdate::Off,
                _ => defaults.auto_update,
            },
            plugin_values: value
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(key, _)| key.contains('.'))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
            pi_setups,
            remote_setups,
            pi_setup_problems,
        }
    }

    /// The setup `project` runs on: its name, or `None` for the default one.
    pub fn setup_key(&self, project: &Path) -> SetupKey {
        let setups = if crate::remote_path::is_remote(project) {
            &self.remote_setups
        } else {
            &self.pi_setups
        };
        crate::setups::of_project(setups, project).map(|setup| setup.name.clone())
    }

    /// Every setup of `settings.json`, the local ones first.
    pub fn all_setups(&self) -> impl Iterator<Item = &PiSetup> {
        self.pi_setups.iter().chain(&self.remote_setups)
    }

    /// How the setup `key` runs pi. A setup that is gone from the file runs
    /// as the default one.
    pub fn launch(&self, key: &SetupKey) -> Launch {
        crate::setups::named(&self.pi_setups, key)
            .or_else(|| crate::setups::named(&self.remote_setups, key))
            .map(|setup| setup.launch.clone())
            .unwrap_or_default()
    }

    /// Line height for transcript text. Like `agent_font_size`, not scaled
    /// by `ui_font_scale`.
    pub fn agent_line_height(&self) -> f32 {
        (self.agent_font_size * 1.5).round()
    }

    /// Line height for code. Like `buffer_font_size`, not scaled by
    /// `ui_font_scale`.
    pub fn buffer_line_height(&self) -> f32 {
        (self.buffer_font_size * 1.618).round()
    }

    /// An interface size, written for scale 1, at `ui_font_scale`. The only
    /// place the scale is multiplied in; `ui::scale` says what goes through
    /// it. Render code calls it as `ui_px(value, cx)`.
    pub fn ui_px(&self, value: f32) -> Pixels {
        px(value * self.ui_font_scale)
    }
}

/// The scale one step of the Settings page's stepper away from `current`:
/// the next tenth above or below it, within the range. A scale typed into
/// the file between two tenths, like 1.25, goes to 1.3 or 1.2. In `f64`, so
/// that the file gets `1.1` and not the digits of an `f32`.
pub fn step_ui_scale(current: f32, up: bool) -> f64 {
    // An `f32` tenth is a hair off the real one: 1.1 is stored as 1.10000002.
    const SLACK: f64 = 1e-4;
    let tenths = f64::from(current) * 10.;
    let next = if up {
        (tenths + SLACK).floor() + 1.
    } else {
        (tenths - SLACK).ceil() - 1.
    };
    let (min, max) = (f64::from(MIN_UI_SCALE) * 10., f64::from(MAX_UI_SCALE) * 10.);
    next.clamp(min.round(), max.round()) / 10.
}

/// How the Settings page shows a scale: `1.2×`, or `1.25×` for one typed
/// into the file between two tenths.
pub fn ui_scale_label(scale: f32) -> String {
    let hundredths = (f64::from(scale) * 100.).round() as i64;
    if hundredths % 10 == 0 {
        format!("{:.1}\u{d7}", hundredths as f64 / 100.)
    } else {
        format!("{:.2}\u{d7}", hundredths as f64 / 100.)
    }
}

/// The settings file and its watcher.
pub struct SettingsFile {
    pub path: PathBuf,
    /// Why the last saved version could not be read; the previous settings
    /// stay in effect meanwhile.
    pub error: Option<String>,
    modified: Option<SystemTime>,
    _watch: Task<()>,
}

impl Global for SettingsFile {}

/// Custom themes from the themes folder, read again when a file in it changes.
pub struct UserThemes {
    pub directory: PathBuf,
    pub themes: Vec<UserTheme>,
    /// Files that could not be read as themes.
    pub errors: Vec<String>,
    /// Why the theme in the settings is not shown (e.g. no such theme).
    pub theme_error: Option<String>,
    /// File names and modification times at the last read.
    stamp: Vec<(PathBuf, Option<SystemTime>)>,
}

impl Global for UserThemes {}

impl UserThemes {
    fn stamp(directory: &std::path::Path) -> Vec<(PathBuf, Option<SystemTime>)> {
        let mut stamp: Vec<_> = std::fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| {
                let modified = entry.metadata().and_then(|meta| meta.modified()).ok();
                (entry.path(), modified)
            })
            .collect();
        stamp.sort();
        stamp
    }

    /// Reads the folder again if anything in it changed; true when it did.
    fn refresh(&mut self) -> bool {
        let stamp = Self::stamp(&self.directory);
        if stamp == self.stamp {
            return false;
        }
        self.stamp = stamp;
        (self.themes, self.errors) = user_theme::load_dir(&self.directory);
        for error in &self.errors {
            eprintln!("pi-gpui: theme not loaded: {error}");
        }
        true
    }
}

pub fn themes_directory() -> PathBuf {
    crate::sessions::app_data_directory()
        .unwrap_or_default()
        .join("themes")
}

/// Where the user's own languages are: `<code>.ftl` files (see `i18n`).
pub fn languages_directory() -> Option<PathBuf> {
    Some(crate::sessions::app_data_directory()?.join("languages"))
}

/// Writes a new theme file from the template; returns its path and name.
pub fn create_theme_file() -> Result<(PathBuf, String), String> {
    let directory = themes_directory();
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = (1..)
        .map(|number| {
            directory.join(if number == 1 {
                "my-theme.json".to_string()
            } else {
                format!("my-theme-{number}.json")
            })
        })
        .find(|path| !path.exists())
        .unwrap_or_default();
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .replace("my-theme", "My Theme")
        .replace('-', " ");
    let text = user_theme::TEMPLATE.replace("\"My Theme\"", &format!("\"{name}\""));
    std::fs::write(&path, text).map_err(|error| error.to_string())?;
    Ok((path, name))
}

pub fn path() -> PathBuf {
    crate::sessions::app_data_directory()
        .unwrap_or_default()
        .join("settings.json")
}

/// JetBrains Mono NL ships inside the app (SIL Open Font License 1.1, see
/// `assets/fonts/OFL.txt`), so the default code font works on every Mac.
fn load_bundled_fonts(cx: &mut App) {
    let fonts = vec![
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-Regular.ttf").as_slice(),
        ),
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-Bold.ttf").as_slice(),
        ),
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-Italic.ttf").as_slice(),
        ),
        std::borrow::Cow::Borrowed(
            include_bytes!("../assets/fonts/JetBrainsMonoNL-BoldItalic.ttf").as_slice(),
        ),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("pi-gpui: could not load the bundled fonts: {error}");
    }
}

/// Loads (or creates) the settings file, applies it and starts watching it.
pub fn init(cx: &mut App) {
    load_bundled_fonts(cx);
    let path = path();
    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(error) = std::fs::write(&path, DEFAULT_FILE) {
            eprintln!("pi-gpui: could not create {}: {error}", path.display());
        }
    }
    cx.set_global(Settings::default());
    let watch = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(POLL_INTERVAL).await;
            if cx.update(reload_if_changed).is_err() {
                return;
            }
        }
    });
    cx.set_global(SettingsFile {
        path,
        error: None,
        modified: None,
        _watch: watch,
    });
    let mut themes = UserThemes {
        directory: themes_directory(),
        themes: Vec::new(),
        errors: Vec::new(),
        theme_error: None,
        stamp: Vec::new(),
    };
    themes.refresh();
    cx.set_global(themes);
    let mut languages = crate::i18n::UserLanguages::new(languages_directory());
    languages.apply(&Settings::default().language);
    cx.set_global(languages);
    reload_if_changed(cx);
    apply_theme(cx);
}

/// Reads the file again although it did not change: what it means did (the
/// home folder of another machine became known).
pub fn reload(cx: &mut App) {
    cx.global_mut::<SettingsFile>().modified = None;
    reload_if_changed(cx);
}

fn reload_if_changed(cx: &mut App) {
    // A changed theme file shows at once when it is the theme in use.
    if cx.global_mut::<UserThemes>().refresh() {
        apply_theme(cx);
    }
    // A language file that was saved shows at once too.
    if cx.global::<crate::i18n::UserLanguages>().changed() {
        let language = Settings::get(cx).language.clone();
        cx.global_mut::<crate::i18n::UserLanguages>()
            .apply(&language);
        cx.refresh_windows();
    }
    let file = cx.global::<SettingsFile>();
    let modified = std::fs::metadata(&file.path)
        .and_then(|metadata| metadata.modified())
        .ok();
    if modified.is_some() && modified == file.modified {
        return;
    }
    let path = file.path.clone();
    let parsed = std::fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|text| parse(&text));
    let file = cx.global_mut::<SettingsFile>();
    file.modified = modified;
    match parsed {
        Ok(mut settings) => {
            file.error = None;
            // A code font that is not installed would fall back to a
            // proportional font; use Menlo instead.
            let installed = cx
                .text_system()
                .all_font_names()
                .iter()
                .any(|name| *name == settings.buffer_font_family.as_ref());
            if !installed {
                eprintln!(
                    "pi-gpui: code font \"{}\" is not installed; using {FALLBACK_BUFFER_FONT}",
                    settings.buffer_font_family
                );
                settings.buffer_font_family = FALLBACK_BUFFER_FONT.into();
            }
            let theme_changed = Settings::get(cx).theme != settings.theme;
            let language_changed = Settings::get(cx).language != settings.language;
            if *Settings::get(cx) != settings {
                if language_changed {
                    cx.global_mut::<crate::i18n::UserLanguages>()
                        .apply(&settings.language);
                }
                // Sessions are also looked for where each setup keeps them.
                crate::sessions::set_setup_launches(
                    settings
                        .all_setups()
                        .map(|setup| setup.launch.clone())
                        .collect(),
                );
                let hosts: Vec<String> = settings
                    .remote_setups
                    .iter()
                    .filter_map(|setup| setup.launch.host.clone())
                    .collect();
                crate::machine::keep_only(&hosts);
                cx.set_global(settings);
                if theme_changed {
                    apply_theme(cx);
                }
            }
        }
        Err(error) => {
            eprintln!("pi-gpui: {}: {error}", path.display());
            file.error = Some(error);
        }
    }
    cx.refresh_windows();
}

/// When scrollbars show (`"scrollbar"` in settings.json).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollbarShow {
    /// As the system does: on macOS the "Show scroll bars" preference, on
    /// Windows and Linux always.
    System,
    Always,
    Never,
}

impl ScrollbarShow {
    pub const OPTIONS: [Self; 3] = [Self::System, Self::Always, Self::Never];

    pub fn from_setting(text: &str) -> Option<Self> {
        Self::OPTIONS
            .into_iter()
            .find(|option| option.setting().eq_ignore_ascii_case(text.trim()))
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::System => t!("settings-scrollbar-system"),
            Self::Always => t!("settings-scrollbar-always"),
            Self::Never => t!("settings-scrollbar-never"),
        }
    }
}

/// Highlight color for `@` file mentions (`"mention_color"` in settings.json).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MentionColor {
    /// Follows the active theme's accent color.
    Accent,
    Blue,
    Green,
    Amber,
    Purple,
    Red,
    /// Any `#rgb`, `#rrggbb` or `#rrggbbaa` color written in `settings.json`.
    Custom(Hsla),
}

impl MentionColor {
    pub const PRESETS: [Self; 6] = [
        Self::Accent,
        Self::Blue,
        Self::Green,
        Self::Amber,
        Self::Purple,
        Self::Red,
    ];

    pub fn from_setting(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        if let Some(preset) = Self::PRESETS
            .into_iter()
            .find(|option| option.setting().eq_ignore_ascii_case(trimmed))
        {
            return Some(preset);
        }
        user_theme::parse_color_str(trimmed).map(|color| Self::Custom(Hsla::from(color)))
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Amber => "amber",
            Self::Purple => "purple",
            Self::Red => "red",
            Self::Custom(_) => "custom",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Accent => t!("settings-mention-color-accent"),
            Self::Blue => t!("settings-mention-color-blue"),
            Self::Green => t!("settings-mention-color-green"),
            Self::Amber => t!("settings-mention-color-amber"),
            Self::Purple => t!("settings-mention-color-purple"),
            Self::Red => t!("settings-mention-color-red"),
            Self::Custom(_) => String::new(),
        }
    }

    /// Resolves to a color readable on `theme`'s light or dark surfaces.
    pub fn resolve(self, theme: &Theme) -> Hsla {
        match self {
            Self::Accent => theme.colors.text_accent,
            Self::Blue => {
                if theme.is_dark() {
                    gpui::rgb(0x60a5fa).into()
                } else {
                    gpui::rgb(0x2563eb).into()
                }
            }
            Self::Green => theme.colors.success,
            Self::Amber => theme.colors.warning,
            Self::Purple => {
                if theme.is_dark() {
                    gpui::rgb(0xc084fc).into()
                } else {
                    gpui::rgb(0x7c3aed).into()
                }
            }
            Self::Red => theme.colors.error,
            Self::Custom(color) => color,
        }
    }
}

/// Where files opened from the Files panel go (`"file_tabs"` in settings.json).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileTabsPlacement {
    /// In the main tab bar, next to the sessions.
    Tabs,
    /// In a pane of their own, to the right of the main area.
    Pane,
}

impl FileTabsPlacement {
    pub const OPTIONS: [Self; 2] = [Self::Tabs, Self::Pane];

    pub fn from_setting(text: &str) -> Option<Self> {
        Self::OPTIONS
            .into_iter()
            .find(|option| option.setting().eq_ignore_ascii_case(text.trim()))
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::Tabs => "tabs",
            Self::Pane => "pane",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Tabs => t!("settings-file-tabs-tabs"),
            Self::Pane => t!("settings-file-tabs-pane"),
        }
    }
}

/// What sends a message (`"send_key"` in settings.json; `composer_keys.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendKey {
    /// The keys of pi's terminal.
    Pi,
    Enter,
    /// ⌘↩, Ctrl+Enter elsewhere. Enter is a new line.
    ModifierEnter,
}

impl SendKey {
    pub const OPTIONS: [Self; 3] = [Self::Pi, Self::Enter, Self::ModifierEnter];

    pub fn from_setting(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "pi" => Some(Self::Pi),
            "enter" => Some(Self::Enter),
            "cmd-enter" | "ctrl-enter" => Some(Self::ModifierEnter),
            _ => None,
        }
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::Enter => "enter",
            Self::ModifierEnter => "cmd-enter",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Pi => t!("settings-send-key-pi"),
            Self::Enter => "Enter".to_string(),
            Self::ModifierEnter => crate::keys::label("⌘↩"),
        }
    }
}

/// The bar at the bottom of the window (`"status_bar"` in settings.json).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusBar {
    Show,
    Hide,
}

impl StatusBar {
    pub const OPTIONS: [Self; 2] = [Self::Show, Self::Hide];

    pub fn from_setting(text: &str) -> Option<Self> {
        Self::OPTIONS
            .into_iter()
            .find(|option| option.setting().eq_ignore_ascii_case(text.trim()))
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Hide => "hide",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Show => t!("settings-status-bar-show"),
            Self::Hide => t!("settings-status-bar-hide"),
        }
    }
}

/// What the app does about new versions of itself (`"auto_update"` in
/// settings.json).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoUpdate {
    /// Checks in the background and downloads what it finds.
    Auto,
    /// Checks in the background; downloads when the user clicks.
    Ask,
    /// Checks only when the user asks for it; downloads when they click.
    Off,
}

impl AutoUpdate {
    pub const OPTIONS: [Self; 3] = [Self::Auto, Self::Ask, Self::Off];

    pub fn from_setting(text: &str) -> Option<Self> {
        Self::OPTIONS
            .into_iter()
            .find(|option| option.setting().eq_ignore_ascii_case(text.trim()))
    }

    pub fn setting(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Ask => "ask",
            Self::Off => "off",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Auto => t!("settings-auto-update-auto"),
            Self::Ask => t!("settings-auto-update-ask"),
            Self::Off => t!("settings-auto-update-off"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub const OPTIONS: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> String {
        match self {
            Self::System => t!("settings-mode-system"),
            Self::Light => t!("settings-mode-light"),
            Self::Dark => t!("settings-mode-dark"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltinTheme {
    pub preset: &'static str,
    pub mode: ThemeMode,
}

impl Default for BuiltinTheme {
    fn default() -> Self {
        Self {
            preset: "ayu",
            mode: ThemeMode::System,
        }
    }
}

impl BuiltinTheme {
    pub fn setting(self) -> String {
        match (self.preset, self.mode) {
            ("ayu", ThemeMode::System) => THEME_SYSTEM.into(),
            ("ayu", ThemeMode::Light) => THEME_LIGHT.into(),
            ("ayu", ThemeMode::Dark) => THEME_DARK.into(),
            (preset, ThemeMode::System) => format!("system:{preset}"),
            (preset, ThemeMode::Light) => format!("light:{preset}"),
            (preset, ThemeMode::Dark) => format!("dark:{preset}"),
        }
    }

    fn theme(self, system_is_dark: bool) -> Theme {
        let dark = match self.mode {
            ThemeMode::System => system_is_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        };
        if self.preset == "ayu" {
            Theme::ayu(dark)
        } else {
            pi_gui_theme::theme(self.preset, dark)
        }
    }
}

pub enum ThemeChoice<'a> {
    Builtin(BuiltinTheme),
    Custom(&'a UserTheme),
    Missing,
}

impl<'a> ThemeChoice<'a> {
    pub fn from_setting(name: &str, user_themes: &'a [UserTheme]) -> Self {
        let legacy_mode = match name {
            THEME_SYSTEM => Some(ThemeMode::System),
            THEME_LIGHT => Some(ThemeMode::Light),
            THEME_DARK => Some(ThemeMode::Dark),
            _ => None,
        };
        if let Some(mode) = legacy_mode {
            return Self::Builtin(BuiltinTheme {
                preset: "ayu",
                mode,
            });
        }

        if let Some((mode, preset)) = name.split_once(':') {
            let mode = match mode {
                "system" => Some(ThemeMode::System),
                "light" => Some(ThemeMode::Light),
                "dark" => Some(ThemeMode::Dark),
                _ => None,
            };
            if let (Some(mode), Some(preset)) = (mode, pi_gui_theme::preset_id(preset)) {
                return Self::Builtin(BuiltinTheme { preset, mode });
            }
        }

        if let Some(theme) = user_themes
            .iter()
            .find(|theme| theme.name.eq_ignore_ascii_case(name))
        {
            return Self::Custom(theme);
        }
        match pi_gui_theme::preset_id(name) {
            Some(preset) => Self::Builtin(BuiltinTheme {
                preset,
                mode: ThemeMode::Dark,
            }),
            None => Self::Missing,
        }
    }
}

/// Sets the theme global from the setting and the system appearance.
pub fn apply_theme(cx: &mut App) {
    apply_theme_for(cx.window_appearance(), cx);
}

/// Inside `observe_window_appearance` pass `window.appearance()`: asking the
/// platform again from that callback panics on X11 (its client is borrowed).
pub fn apply_theme_for(appearance: gpui::WindowAppearance, cx: &mut App) {
    let system_is_dark = matches!(
        appearance,
        gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
    );
    let name = Settings::get(cx).theme.clone();
    let (theme, theme_error) =
        match ThemeChoice::from_setting(&name, &cx.global::<UserThemes>().themes) {
            ThemeChoice::Builtin(theme) => (theme.theme(system_is_dark), None),
            ThemeChoice::Custom(theme) => (theme.theme(), None),
            ThemeChoice::Missing => (
                Theme::ayu(system_is_dark),
                Some(t!("settings-no-such-theme", name = name)),
            ),
        };
    cx.global_mut::<UserThemes>().theme_error = theme_error;
    platform::set_app_appearance(theme.is_dark());
    cx.set_global(theme);
    cx.refresh_windows();
}

/// Writes one setting into the file, keeping the rest of it as it is, and
/// applies it right away.
pub fn set(cx: &mut App, key: &str, value: Value) {
    let path = cx.global::<SettingsFile>().path.clone();
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| DEFAULT_FILE.to_string());
    let updated = set_top_level_value(&text, key, &value);
    if let Err(error) = std::fs::write(&path, updated) {
        cx.global_mut::<SettingsFile>().error = Some(t!("settings-could-not-save", error = error));
        cx.refresh_windows();
        return;
    }
    reload_if_changed(cx);
}

fn parse(text: &str) -> Result<Settings, String> {
    let value: Value =
        serde_json::from_str(&strip_jsonc(text)).map_err(|error| error.to_string())?;
    if !value.is_object() {
        return Err(t!("settings-not-an-object"));
    }
    Ok(Settings::from_json(&value))
}

/// JSON with comments and trailing commas → plain JSON. Positions of the
/// remaining characters are kept (comments become spaces), so parse errors
/// point at the right line.
pub fn strip_jsonc(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    let mut in_string = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            out.push(byte);
            if byte == b'\\' && index + 1 < bytes.len() {
                out.push(bytes[index + 1]);
                index += 2;
                continue;
            }
            in_string = byte != b'"';
            index += 1;
            continue;
        }
        match (byte, bytes.get(index + 1)) {
            (b'"', _) => {
                in_string = true;
                out.push(byte);
                index += 1;
            }
            (b'/', Some(b'/')) => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    out.push(b' ');
                    index += 1;
                }
            }
            (b'/', Some(b'*')) => {
                out.extend_from_slice(b"  ");
                index += 2;
                while index < bytes.len()
                    && !(bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/'))
                {
                    out.push(if bytes[index] == b'\n' { b'\n' } else { b' ' });
                    index += 1;
                }
                out.extend_from_slice(b"  ");
                index += 2;
            }
            (b',', _) => {
                // A trailing comma: the next meaningful character closes.
                let closes = matches!(next_meaningful(bytes, index + 1), Some(b'}' | b']'));
                out.push(if closes { b' ' } else { b',' });
                index += 1;
            }
            _ => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

/// The first character from `index` on that is neither white space nor in a
/// comment, so a trailing comma before a comment is still seen as trailing.
fn next_meaningful(bytes: &[u8], mut index: usize) -> Option<u8> {
    loop {
        match (bytes.get(index)?, bytes.get(index + 1)) {
            (byte, _) if byte.is_ascii_whitespace() => index += 1,
            (b'/', Some(b'/')) => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
            }
            (b'/', Some(b'*')) => {
                index += 2;
                while index < bytes.len()
                    && !(bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/'))
                {
                    index += 1;
                }
                index += 2;
            }
            (byte, _) => return Some(*byte),
        }
    }
}

/// Replaces the value of a top-level `key` in a JSONC document, or adds the
/// key before the closing brace. Everything else stays byte for byte.
fn set_top_level_value(text: &str, key: &str, value: &Value) -> String {
    let rendered = value.to_string();
    if let Some(span) = top_level_value_span(text, key) {
        return format!("{}{rendered}{}", &text[..span.start], &text[span.end..]);
    }
    // Not present: insert before the last closing brace.
    let stripped = strip_jsonc(text);
    let Some(close) = stripped.rfind('}') else {
        return format!("{{\n  \"{key}\": {rendered}\n}}\n");
    };
    let mut insert_at = stripped[..close].trim_end().len();
    // The stripped copy has a trailing comma as a space; it stays.
    if text.as_bytes().get(insert_at) == Some(&b',') {
        insert_at += 1;
    }
    let needs_comma = !text[..insert_at].ends_with(['{', ',']);
    // Right after the last value, so comments before the closing brace
    // stay. No trailing comma: versions up to 0.2.24 cannot read one that
    // is followed by a comment.
    format!(
        "{}{}\n  \"{key}\": {rendered}{}",
        &text[..insert_at],
        if needs_comma { "," } else { "" },
        &text[insert_at..]
    )
}

/// Byte range of the value of a top-level key, found on the comment-free
/// copy (same positions as the original).
fn top_level_value_span(text: &str, key: &str) -> Option<std::ops::Range<usize>> {
    let stripped = strip_jsonc(text);
    let bytes = stripped.as_bytes();
    let mut depth = 0usize;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b'"' => {
                let start = index + 1;
                let end = string_end(bytes, start)?;
                let is_key = depth == 1 && {
                    let mut after = end + 1;
                    while after < bytes.len() && bytes[after].is_ascii_whitespace() {
                        after += 1;
                    }
                    bytes.get(after) == Some(&b':')
                };
                if is_key && &stripped[start..end] == key {
                    let mut value_start = end + 1;
                    while bytes[value_start] != b':' {
                        value_start += 1;
                    }
                    value_start += 1;
                    while value_start < bytes.len() && bytes[value_start].is_ascii_whitespace() {
                        value_start += 1;
                    }
                    return Some(value_start..value_end(bytes, value_start)?);
                }
                index = end;
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn string_end(bytes: &[u8], mut index: usize) -> Option<usize> {
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'"' => return Some(index),
            _ => index += 1,
        }
    }
    None
}

/// End of a JSON value starting at `start` (string, number, literal, or a
/// nested object or array).
fn value_end(bytes: &[u8], start: usize) -> Option<usize> {
    match bytes.get(start)? {
        b'"' => string_end(bytes, start + 1).map(|end| end + 1),
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut index = start;
            while index < bytes.len() {
                match bytes[index] {
                    b'"' => index = string_end(bytes, index + 1)?,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(index + 1);
                        }
                    }
                    _ => {}
                }
                index += 1;
            }
            None
        }
        _ => {
            let mut index = start;
            while index < bytes.len()
                && !matches!(
                    bytes[index],
                    b',' | b'}' | b']' | b'\n' | b' ' | b'\t' | b'\r'
                )
            {
                index += 1;
            }
            Some(index)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn default_file_parses_to_defaults() {
        assert_eq!(parse(DEFAULT_FILE), Ok(Settings::default()));
    }

    #[test]
    fn builtin_palettes_round_trip_with_each_mode() {
        for (preset, _) in pi_gui_theme::presets() {
            for mode in ThemeMode::OPTIONS {
                let choice = BuiltinTheme { preset, mode };
                let ThemeChoice::Builtin(parsed) =
                    ThemeChoice::from_setting(&choice.setting(), &[])
                else {
                    panic!("could not read the setting for {choice:?}");
                };
                assert_eq!(parsed, choice);
                for system_is_dark in [false, true] {
                    let expected_dark =
                        mode == ThemeMode::Dark || mode == ThemeMode::System && system_is_dark;
                    assert_eq!(parsed.theme(system_is_dark).is_dark(), expected_dark);
                }
            }
        }
    }

    #[test]
    fn builtin_themes_accept_old_ayu_settings_and_named_presets() {
        for (value, preset, mode) in [
            ("system", "ayu", ThemeMode::System),
            ("Ayu Light", "ayu", ThemeMode::Light),
            ("Ayu Dark", "ayu", ThemeMode::Dark),
            ("Nord", "nord", ThemeMode::Dark),
            ("system:nord", "nord", ThemeMode::System),
            ("light:Tokyo Night", "tokyo-night", ThemeMode::Light),
        ] {
            let ThemeChoice::Builtin(choice) = ThemeChoice::from_setting(value, &[]) else {
                panic!("could not read theme {value}");
            };
            assert_eq!(choice, BuiltinTheme { preset, mode });
        }
        assert!(matches!(
            ThemeChoice::from_setting("system:missing", &[]),
            ThemeChoice::Missing
        ));
    }

    #[test]
    fn invalid_values_fall_back_one_by_one() {
        let settings =
            parse(r#"{ "theme": 7, "agent_font_size": 16, "buffer_font_size": "big" }"#).unwrap();
        assert_eq!(settings.theme, THEME_SYSTEM);
        assert_eq!(settings.agent_font_size, 16.);
        assert_eq!(settings.buffer_font_size, 12.);
        assert!(parse("{ broken").is_err());
    }

    #[test]
    fn interface_sizes_follow_the_scale_and_text_sizes_do_not() {
        let at = |scale: f32| Settings {
            ui_font_scale: scale,
            ..Settings::default()
        };
        assert_eq!(at(1.).ui_px(28.), px(28.));
        assert_eq!(at(2.).ui_px(28.), px(56.));
        assert_eq!(at(0.8).ui_px(20.), px(16.));
        // The message and code sizes have their own steppers.
        assert_eq!(at(2.).agent_font_size, at(1.).agent_font_size);
        assert_eq!(at(2.).agent_line_height(), at(1.).agent_line_height());
        assert_eq!(at(2.).buffer_font_size, at(1.).buffer_font_size);
        assert_eq!(at(2.).buffer_line_height(), at(1.).buffer_line_height());
    }

    #[test]
    fn the_scale_stepper_moves_by_clean_tenths() {
        // What `ui_font_scale` holds after the file says `text`.
        let read = |text: &str| {
            parse(&format!(r#"{{ "ui_font_scale": {text} }}"#))
                .unwrap()
                .ui_font_scale
        };
        // What the stepper writes into the file.
        let written = |scale: f32, up: bool| json!(step_ui_scale(scale, up)).to_string();

        // Every step up from the bottom and back down, each read back from
        // the file as the app does.
        let mut scale = read("0.8");
        for tenths in 9..=20 {
            let text = written(scale, true);
            assert_eq!(text, format!("{}.{}", tenths / 10, tenths % 10));
            scale = read(&text);
        }
        for tenths in (8..=19).rev() {
            let text = written(scale, false);
            assert_eq!(text, format!("{}.{}", tenths / 10, tenths % 10));
            scale = read(&text);
        }
        // The ends of the range stay where they are.
        assert_eq!(written(read("2"), true), "2.0");
        assert_eq!(written(read("0.8"), false), "0.8");
        // A scale typed between two tenths goes to the nearest one each way.
        assert_eq!(written(read("1.25"), true), "1.3");
        assert_eq!(written(read("1.25"), false), "1.2");
        assert_eq!(written(read("1.04"), false), "1.0");
    }

    #[test]
    fn the_scale_is_shown_as_typed() {
        assert_eq!(ui_scale_label(1.), "1.0\u{d7}");
        assert_eq!(ui_scale_label(1.1), "1.1\u{d7}");
        assert_eq!(ui_scale_label(1.25), "1.25\u{d7}");
        assert_eq!(ui_scale_label(2.), "2.0\u{d7}");
    }

    #[test]
    fn ui_font_scale_is_read_and_clamped() {
        assert_eq!(
            parse(r#"{ "ui_font_scale": 1.4 }"#).unwrap().ui_font_scale,
            1.4
        );
        assert_eq!(
            parse(r#"{ "ui_font_scale": 9 }"#).unwrap().ui_font_scale,
            MAX_UI_SCALE
        );
        assert_eq!(
            parse(r#"{ "ui_font_scale": 0 }"#).unwrap().ui_font_scale,
            MIN_UI_SCALE
        );
        assert_eq!(parse("{}").unwrap().ui_font_scale, 1.);
    }

    #[test]
    fn file_tabs_setting_is_tabs_or_pane() {
        let placement = |text: &str| parse(text).unwrap().file_tabs;
        assert_eq!(placement("{}"), FileTabsPlacement::Tabs);
        assert_eq!(
            placement(r#"{ "file_tabs": "tabs" }"#),
            FileTabsPlacement::Tabs
        );
        assert_eq!(
            placement(r#"{ "file_tabs": "pane" }"#),
            FileTabsPlacement::Pane
        );
        assert_eq!(
            placement(r#"{ "file_tabs": " Pane " }"#),
            FileTabsPlacement::Pane
        );
        assert_eq!(
            placement(r#"{ "file_tabs": "split" }"#),
            FileTabsPlacement::Tabs
        );
        assert_eq!(placement(r#"{ "file_tabs": 3 }"#), FileTabsPlacement::Tabs);

        let updated = set_top_level_value(
            DEFAULT_FILE,
            "file_tabs",
            &json!(FileTabsPlacement::Pane.setting()),
        );
        assert_eq!(parse(&updated).unwrap().file_tabs, FileTabsPlacement::Pane);
    }

    #[test]
    fn auto_update_setting_is_auto_ask_or_off() {
        let setting = |text: &str| parse(text).unwrap().auto_update;
        assert_eq!(setting("{}"), AutoUpdate::Off);
        for option in AutoUpdate::OPTIONS {
            let text = set_top_level_value(DEFAULT_FILE, "auto_update", &json!(option.setting()));
            assert_eq!(setting(&text), option);
        }
        assert_eq!(setting(r#"{ "auto_update": " Ask " }"#), AutoUpdate::Ask);
        assert_eq!(setting(r#"{ "auto_update": "never" }"#), AutoUpdate::Off);
    }

    #[test]
    fn content_width_is_pixels_or_full() {
        let width = |text: &str| parse(text).unwrap().content_max_width;
        assert_eq!(width("{}"), Some(DEFAULT_CONTENT_WIDTH));
        assert_eq!(width(r#"{ "content_max_width": 1200 }"#), Some(1200.));
        assert_eq!(width(r#"{ "content_max_width": "full" }"#), None);
        assert_eq!(width(r#"{ "content_max_width": 10 }"#), Some(400.));
        assert_eq!(
            width(r#"{ "content_max_width": "wide" }"#),
            Some(DEFAULT_CONTENT_WIDTH)
        );
    }

    #[test]
    fn setting_a_value_keeps_comments_and_other_keys() {
        let updated = set_top_level_value(DEFAULT_FILE, "theme", &json!("Ayu Light"));
        assert!(updated.contains(r#""theme": "Ayu Light""#));
        assert!(updated.contains("// \"system\" follows the system"));
        assert_eq!(parse(&updated).unwrap().theme, THEME_LIGHT);

        let sized = set_top_level_value(&updated, "agent_font_size", &json!(16));
        assert_eq!(parse(&sized).unwrap().agent_font_size, 16.);
        assert_eq!(sized.len(), updated.len());
    }

    #[test]
    fn without_pi_setups_every_project_runs_on_the_default_pi() {
        let settings = parse(DEFAULT_FILE).unwrap();
        assert!(settings.pi_setups.is_empty() && settings.pi_setup_problems.is_empty());
        for project in ["/code/acme", "/", "relative/path"] {
            assert_eq!(settings.setup_key(Path::new(project)), None);
        }
        assert_eq!(settings.launch(&None), Launch::default());
    }

    #[test]
    fn a_project_whose_setup_is_gone_runs_on_the_default_pi() {
        let with = parse(r#"{ "pi_setups": [ { "name": "Work", "agent_dir": "/a", "projects": ["/code/acme"] } ] }"#)
            .unwrap();
        let key = with.setup_key(Path::new("/code/acme"));
        assert_eq!(key, Some("Work".into()));
        assert_eq!(
            with.launch(&key).agent_dir.as_deref(),
            Some(Path::new("/a"))
        );
        // The setup was deleted from the file; the app may still hold its name.
        let without = parse("{}").unwrap();
        assert_eq!(without.setup_key(Path::new("/code/acme")), None);
        assert_eq!(without.launch(&key), Launch::default());
    }

    /// Whether versions up to 0.2.24 can read `text`: they took a comma for
    /// a trailing one only when nothing but white space came before the
    /// closing bracket, so the app must not write one before a comment.
    fn readable_by_0_2_24(text: &str) -> bool {
        let stripped = strip_jsonc(text);
        // Commas that the parser drops, and not those inside line comments.
        let dropped = |index: usize| {
            let line = text[..index].rfind('\n').map_or(0, |end| end + 1);
            let in_comment = text[line..index]
                .match_indices("//")
                .any(|(start, _)| stripped.as_bytes()[line + start] == b' ');
            stripped.as_bytes()[index] == b' ' && !in_comment
        };
        (0..text.len())
            .filter(|index| text.as_bytes()[*index] == b',' && dropped(*index))
            .all(|index| {
                matches!(
                    text[index + 1..].trim_start().as_bytes().first(),
                    Some(b'}' | b']')
                )
            })
    }

    #[test]
    fn a_trailing_comma_before_a_comment_is_read() {
        let text = "{\n  \"theme\": \"Nord\",\n  // more later\n  /* or not */\n}\n";
        assert_eq!(parse(text).unwrap().theme, "Nord");
        assert!(!readable_by_0_2_24(text));
    }

    #[test]
    fn other_settings_and_pi_setups_are_written_without_touching_each_other() {
        let setups =
            json!([{ "name": "Work", "agent_dir": "~/.pi/work", "projects": ["/code/acme"] }]);
        // Added to the default file: the comments, the commented-out example
        // and the other values stay.
        let added = set_top_level_value(DEFAULT_FILE, "pi_setups", &setups);
        assert!(added.contains("// \"system\" follows the system"));
        assert!(added.contains("//   { \"name\": \"Work\", \"agent_dir\": \"~/.pi/work\""));
        assert!(readable_by_0_2_24(DEFAULT_FILE) && readable_by_0_2_24(&added));
        let parsed = parse(&added).unwrap();
        assert_eq!(parsed.pi_setups.len(), 1);
        assert_eq!(
            Settings {
                pi_setups: Vec::new(),
                remote_setups: Vec::new(),
                ..parsed
            },
            Settings::default()
        );

        // Changing the theme or the language leaves pi_setups byte for byte.
        let value_of =
            |text: &str| text[top_level_value_span(text, "pi_setups").unwrap()].to_string();
        let themed = set_top_level_value(&added, "theme", &json!("Ayu Light"));
        let translated = set_top_level_value(&themed, "language", &json!("uk"));
        assert_eq!(value_of(&translated), value_of(&added));
        assert_eq!(parse(&translated).unwrap().pi_setups, parsed.pi_setups);

        // Changing pi_setups changes nothing outside its value.
        let span = top_level_value_span(&translated, "pi_setups").unwrap();
        let moved = set_top_level_value(&translated, "pi_setups", &json!([]));
        let new_span = top_level_value_span(&moved, "pi_setups").unwrap();
        assert_eq!(&moved[..new_span.start], &translated[..span.start]);
        assert_eq!(&moved[new_span.end..], &translated[span.end..]);
        assert_eq!(&moved[new_span], "[]");
        assert!(readable_by_0_2_24(&translated) && readable_by_0_2_24(&moved));

        // A file written by hand keeps its own comments too.
        let text = "{\n  // mine\n  \"pi_setups\": [ /* none yet */ ],\n  \"theme\": \"Nord\" // dark\n}\n";
        let themed = set_top_level_value(text, "theme", &json!("Ayu Dark"));
        assert!(themed.contains("[ /* none yet */ ]") && themed.contains("// dark"));
        let replaced = set_top_level_value(text, "pi_setups", &setups);
        assert!(readable_by_0_2_24(&replaced));
        assert!(replaced.contains("// mine") && replaced.contains("\"Nord\" // dark"));
        assert_eq!(parse(&replaced).unwrap().pi_setups.len(), 1);
    }

    #[test]
    fn adding_a_key_keeps_the_comments_before_the_closing_brace() {
        for text in [
            "{\n  \"theme\": \"Nord\"\n  // my note\n}\n",
            "{\n  \"theme\": \"Nord\",\n  // my note\n}\n",
        ] {
            let added = set_top_level_value(text, "language", &json!("uk"));
            assert!(added.contains("// my note"), "{added}");
            assert!(readable_by_0_2_24(&added), "{added}");
            let settings = parse(&added).unwrap();
            assert_eq!(
                (settings.theme.as_str(), settings.language.as_str()),
                ("Nord", "uk")
            );
        }
    }

    #[test]
    fn missing_keys_are_added_and_nested_keys_ignored() {
        let text = "{\n  // note\n  \"nested\": { \"theme\": \"x\" }\n}\n";
        let updated = set_top_level_value(text, "theme", &json!("Ayu Dark"));
        let value: Value = serde_json::from_str(&strip_jsonc(&updated)).unwrap();
        assert_eq!(value["theme"], "Ayu Dark");
        assert_eq!(value["nested"]["theme"], "x");
        assert!(updated.contains("// note"));
    }

    #[test]
    fn mention_color_parses_presets_hex_and_falls_back_to_accent() {
        assert_eq!(
            MentionColor::from_setting("green"),
            Some(MentionColor::Green)
        );
        assert_eq!(
            MentionColor::from_setting("AMBER"),
            Some(MentionColor::Amber)
        );
        assert_eq!(
            MentionColor::from_setting("#06b6d4"),
            Some(MentionColor::Custom(Hsla::from(gpui::rgb(0x06b6d4))))
        );
        assert_eq!(MentionColor::from_setting("not-a-color"), None);
        assert_eq!(
            parse(r#"{ "mention_color": "not-a-color" }"#)
                .unwrap()
                .mention_color,
            MentionColor::Accent
        );
        assert_eq!(
            parse(r#"{ "mention_color": "purple" }"#)
                .unwrap()
                .mention_color,
            MentionColor::Purple
        );
    }

    #[test]
    fn behavior_booleans_parse_and_fall_back_to_defaults() {
        let parsed = parse(r#"{ "auto_update": true, "notify_on_complete": false }"#).unwrap();
        assert_eq!(parsed.auto_update, AutoUpdate::Auto);
        assert!(!parsed.notify_on_complete);

        let fallback = parse(r#"{ "auto_update": "yes", "notify_on_complete": 1 }"#).unwrap();
        assert_eq!(fallback.auto_update, AutoUpdate::Off);
        assert!(fallback.notify_on_complete);
    }
}

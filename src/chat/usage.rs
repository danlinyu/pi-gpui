//! Context, prompt cache, plan limits and token totals for the usage popover
//! next to the model chip.
//!
//! Sources, all owned by pi:
//! - RPC `get_session_stats`: context tokens and window, totals, cost;
//! - pi's settings files (read only): when automatic compaction starts;
//! - the app's bridge extension (`extensions/pi-gpui-bridge.ts`), which
//!   publishes the rest through `setStatus`: the last turn's tokens, the
//!   prompt cache lifetime, whether the provider bills a subscription, and
//!   plan limits from provider response headers;
//! - any pi extension that reports plan limits under [`LIMITS_KEY`] (see
//!   `docs/PLUGINS.md`). The app itself never asks a provider: that takes the
//!   person's login;
//! - sections of their own that extensions add under [`SECTION_KEY`].

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

/// The `setStatus` key the bridge publishes under.
pub(super) const STATUS_KEY: &str = "pi-gpui:usage";
/// The `setStatus` key other extensions report plan limits under.
pub(super) const LIMITS_KEY: &str = "pi-gpui:limits";
/// Other extensions add a section to the popover under this and a name of
/// their own.
pub(super) const SECTION_KEY: &str = "pi-gpui:section:";
/// The popover is for a glance: what does not fit is left out.
const SECTION_ROWS: usize = 12;
const DEFAULT_RESERVE_TOKENS: u64 = 16_384;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Stats {
    /// `None` right after a compaction, until the model answers again.
    pub context_tokens: Option<u64>,
    pub context_window: Option<u64>,
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub cost: f64,
}

impl Stats {
    pub fn from_session_stats(data: &Value) -> Self {
        let tokens = |key: &str| data["tokens"][key].as_u64().unwrap_or_default();
        Self {
            context_tokens: data["contextUsage"]["tokens"].as_u64(),
            context_window: data["contextUsage"]["contextWindow"].as_u64(),
            input: tokens("input"),
            output: tokens("output"),
            cache_read: tokens("cacheRead"),
            cache_write: tokens("cacheWrite"),
            cost: data["cost"].as_f64().unwrap_or_default(),
        }
    }

    /// Share of the context window in use, 0 to 1.
    pub fn context_fraction(&self) -> Option<f32> {
        let (tokens, window) = (self.context_tokens?, self.context_window?);
        (window > 0).then(|| (tokens as f32 / window as f32).clamp(0., 1.))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Turn {
    pub input: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

impl Turn {
    /// Share of the prompt served from the cache.
    pub fn cached_fraction(&self) -> Option<f32> {
        let prompt = self.input + self.cache_read + self.cache_write;
        (prompt > 0).then(|| self.cache_read as f32 / prompt as f32)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlanLimit {
    pub window_minutes: u64,
    pub used_percent: f32,
    /// Unix milliseconds.
    pub resets_at: Option<u64>,
    /// The provider's own name for it, such as "Premium".
    pub label: Option<String>,
}

impl PlanLimit {
    fn parse(value: &Value) -> Option<Self> {
        let label = value["label"].as_str().map(str::trim);
        Some(Self {
            window_minutes: value["windowMinutes"].as_u64()?,
            used_percent: value["usedPercent"].as_f64()?.clamp(0., 100.) as f32,
            resets_at: value["resetsAt"].as_u64(),
            label: label.filter(|label| !label.is_empty()).map(str::to_string),
        })
    }

    fn parse_list(value: &Value) -> Vec<Self> {
        let list = value.as_array().into_iter().flatten();
        list.filter_map(Self::parse).collect()
    }

    /// "weekly limit"
    pub fn name(&self) -> String {
        self.label
            .clone()
            .unwrap_or_else(|| limit_name(self.window_minutes))
    }

    /// "Weekly", for the bar at the bottom.
    pub fn short_name(&self) -> String {
        self.label
            .clone()
            .unwrap_or_else(|| short_limit_name(self.window_minutes))
    }
}

/// Plan limits an extension reports, and whose they are.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Reported {
    pub provider: String,
    pub limits: Vec<PlanLimit>,
}

impl Reported {
    pub fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        Some(Self {
            provider: value["provider"].as_str()?.to_string(),
            limits: PlanLimit::parse_list(&value["limits"]),
        })
    }
}

/// A section an extension adds to the popover.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Section {
    pub title: String,
    /// What it is and its value, which can be empty.
    pub rows: Vec<(String, String)>,
}

impl Section {
    /// `None` without a title or anything to show under it.
    pub fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let line = |value: &Value| match value {
            Value::String(text) => text.split_whitespace().collect::<Vec<_>>().join(" "),
            Value::Number(number) => number.to_string(),
            _ => String::new(),
        };
        let title = line(&value["title"]);
        let rows: Vec<_> = value["rows"]
            .as_array()?
            .iter()
            .map(|row| (line(&row["label"]), line(&row["value"])))
            .filter(|(label, _)| !label.is_empty())
            .take(SECTION_ROWS)
            .collect();
        (!title.is_empty() && !rows.is_empty()).then_some(Self { title, rows })
    }
}

/// What the bridge extension reports.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Extra {
    pub subscription: bool,
    pub local: bool,
    pub last_turn: Option<Turn>,
    /// Prompt cache lifetime the model declares.
    pub cache_seconds: Option<u64>,
    /// Unix milliseconds of the last request that touched the cache.
    pub cache_touched_at: Option<u64>,
    pub limits: Vec<PlanLimit>,
}

impl Extra {
    pub fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let turn = &value["lastTurn"];
        Some(Self {
            subscription: value["subscription"].as_bool().unwrap_or(false),
            local: value["local"].as_bool().unwrap_or(false),
            last_turn: turn.is_object().then(|| Turn {
                input: turn["input"].as_u64().unwrap_or_default(),
                cache_read: turn["cacheRead"].as_u64().unwrap_or_default(),
                cache_write: turn["cacheWrite"].as_u64().unwrap_or_default(),
            }),
            cache_seconds: value["cacheSeconds"].as_u64(),
            cache_touched_at: value["cacheTouchedAt"].as_u64(),
            limits: PlanLimit::parse_list(&value["limits"]),
        })
    }

    /// Time left before the prompt cache lapses, if known.
    pub fn cache_left(&self, now_ms: u64) -> Option<Duration> {
        let expires = self.cache_touched_at? + self.cache_seconds? * 1000;
        Some(Duration::from_millis(expires.saturating_sub(now_ms)))
    }
}

pub(super) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// Free tokens below which pi compacts automatically for this model, or
/// `None` when automatic compaction is off. Mirrors pi's settings lookup:
/// the project file overrides the global one; `modelOverrides` apply per
/// `provider/model`.
pub(super) fn compaction_reserve(
    workspace: &Path,
    launch: &crate::pi::Launch,
    provider: &str,
    model: &str,
) -> Option<u64> {
    let read = |path: PathBuf| -> Value {
        crate::place::read(&path, 1024 * 1024)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .map(|settings| settings["compaction"].clone())
            .unwrap_or(Value::Null)
    };
    let agent_dir = launch.agent_directory();
    let global = agent_dir.map_or(Value::Null, |dir| read(dir.join("settings.json")));
    let project = read(workspace.join(".pi/settings.json"));
    let layers = [&project, &global];

    let enabled = layers
        .iter()
        .find_map(|layer| layer["enabled"].as_bool())
        .unwrap_or(true);
    if !enabled {
        return None;
    }
    let key = format!("{provider}/{model}");
    let overridden = layers
        .iter()
        .find_map(|layer| layer["modelOverrides"][&key]["reserveTokens"].as_u64());
    let ordinary = layers
        .iter()
        .find_map(|layer| layer["reserveTokens"].as_u64());
    Some(overridden.or(ordinary).unwrap_or(DEFAULT_RESERVE_TOKENS))
}

/// "4 min", "3 hr 25 min", "3 d 16 h".
pub(super) fn format_until(duration: Duration) -> String {
    let minutes = duration.as_secs() / 60;
    match minutes {
        0 => t!("until-under-a-minute"),
        1..60 => t!("until-minutes", minutes = minutes),
        60..1440 => t!("until-hours", hours = minutes / 60, minutes = minutes % 60),
        _ => t!(
            "until-days",
            days = minutes / 1440,
            hours = minutes / 60 % 24
        ),
    }
}

/// "1:10" (minutes and seconds) for the cache countdown.
pub(super) fn format_countdown(duration: Duration) -> String {
    let seconds = duration.as_secs();
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// Whether a provider's name clearly identifies a local inference runtime.
pub(super) fn is_local_provider_name(provider: &str) -> bool {
    let lower = provider.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "local"
            | "ollama"
            | "lmstudio"
            | "lm-studio"
            | "llamacpp"
            | "llama-cpp"
            | "llama.cpp"
            | "vllm"
            | "sglang"
            | "mlx"
    ) || lower.ends_with("-local")
        || lower.ends_with("_local")
        || lower.starts_with("local-")
        || lower.starts_with("local_")
}

/// Whether `url` points at a loopback or private LAN inference server.
pub(super) fn is_local_endpoint(url: &str) -> bool {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    let authority = without_scheme.split('/').next().unwrap_or("");
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = if let Some(rest) = authority.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    }
    .to_ascii_lowercase();

    if matches!(host.as_str(), "localhost" | "0.0.0.0" | "::1")
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || host.ends_with(".local")
        || host.ends_with(".localhost")
        || host.ends_with(".lan")
    {
        return true;
    }
    if let Some(rest) = host.strip_prefix("172.")
        && let Some(octet) = rest.split('.').next().and_then(|s| s.parse::<u8>().ok())
        && (16..=31).contains(&octet)
    {
        return true;
    }
    false
}

/// "5-hour limit", "weekly limit", "monthly limit".
pub(super) fn limit_name(window_minutes: u64) -> String {
    match window_minutes {
        40_320..=44_640 => t!("limit-monthly"),
        10_080 => t!("limit-weekly"),
        1_440 => t!("limit-daily"),
        0 => t!("limit-quota"),
        minutes if minutes % 60 == 0 => t!("limit-hours", hours = minutes / 60),
        minutes => t!("limit-minutes", minutes = minutes),
    }
}

/// Compact window label for the bottom status bar ("5h", "Weekly", "Monthly").
pub(super) fn short_limit_name(window_minutes: u64) -> String {
    match window_minutes {
        40_320..=44_640 => t!("status-limit-monthly"),
        10_080 => t!("status-limit-weekly"),
        1_440 => t!("status-limit-daily"),
        0 => t!("status-limit-quota"),
        minutes if minutes % 60 == 0 => t!("status-limit-hours", hours = minutes / 60),
        minutes => t!("until-minutes", minutes = minutes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stats_and_bridge_report_parse() {
        let stats = Stats::from_session_stats(&json!({
            "tokens": { "input": 509_000, "output": 493_000, "cacheRead": 155_000_000, "cacheWrite": 7_900_000 },
            "cost": 12.5,
            "contextUsage": { "tokens": 328_000, "contextWindow": 1_000_000, "percent": 32.8 }
        }));
        assert_eq!(stats.context_fraction(), Some(0.328));
        assert_eq!(stats.cache_read, 155_000_000);

        let extra = Extra::parse(
            &json!({
                "subscription": true,
                "lastTurn": { "input": 10, "output": 5, "cacheRead": 990, "cacheWrite": 0 },
                "cacheSeconds": 300,
                "cacheTouchedAt": 1_000_000,
                "limits": [{ "windowMinutes": 300, "usedPercent": 36.0, "resetsAt": 2_000_000 }]
            })
            .to_string(),
        )
        .expect("valid report");
        assert!(extra.subscription);
        assert_eq!(
            extra.last_turn.as_ref().and_then(Turn::cached_fraction),
            Some(0.99)
        );
        assert_eq!(extra.cache_left(1_230_000), Some(Duration::from_secs(70)));
        assert_eq!(extra.cache_left(9_000_000), Some(Duration::ZERO));
        assert_eq!(extra.limits[0].window_minutes, 300);
    }

    #[test]
    fn limits_from_an_extension_parse() {
        let reported = Reported::parse(
            r#"{ "provider": "openrouter", "limits": [
                { "windowMinutes": 0, "usedPercent": 140, "label": " Credits " },
                { "windowMinutes": 300, "usedPercent": 12.5 },
                { "usedPercent": 3 }
            ] }"#,
        )
        .expect("valid report");
        assert_eq!(reported.provider, "openrouter");
        let names: Vec<_> = reported.limits.iter().map(PlanLimit::short_name).collect();
        assert_eq!(names, ["Credits", "5h"]);
        assert_eq!(reported.limits[0].used_percent, 100.);
        assert_eq!(Reported::parse("Limits: 5%"), None);
    }

    #[test]
    fn a_section_from_an_extension_parses() {
        let section = Section::parse(
            r#"{ "title": " Claude\nMax ", "rows": [
                { "label": "Extra usage", "value": "$12.40 of $50" },
                { "label": "Seats", "value": 3 },
                { "label": "Paused" },
                { "value": "no label" }
            ] }"#,
        )
        .expect("valid section");
        assert_eq!(section.title, "Claude Max");
        let row = |label: &str, value: &str| (label.to_string(), value.to_string());
        assert_eq!(
            section.rows,
            [
                row("Extra usage", "$12.40 of $50"),
                row("Seats", "3"),
                row("Paused", "")
            ]
        );

        let many = vec![serde_json::json!({ "label": "x" }); 40];
        let long = serde_json::json!({ "title": "Long", "rows": many }).to_string();
        assert_eq!(Section::parse(&long).unwrap().rows.len(), SECTION_ROWS);

        assert_eq!(Section::parse(r#"{ "title": "Empty", "rows": [] }"#), None);
        assert_eq!(Section::parse(r#"{ "rows": [{ "label": "x" }] }"#), None);
        assert_eq!(Section::parse("Claude: 5%"), None);
    }

    #[test]
    fn durations_and_limit_names_read_naturally() {
        assert_eq!(format_countdown(Duration::from_secs(70)), "1:10");
        assert_eq!(
            format_until(Duration::from_secs(3 * 3600 + 25 * 60)),
            "3 hr 25 min"
        );
        assert_eq!(
            format_until(Duration::from_secs(3 * 86_400 + 16 * 3600)),
            "3 d 16 h"
        );
        assert_eq!(limit_name(300), "5-hour limit");
        assert_eq!(limit_name(10_080), "weekly limit");
        assert_eq!(limit_name(43_200), "monthly limit");
        assert_eq!(limit_name(0), "quota limit");
        assert_eq!(short_limit_name(300), "5h");
        assert_eq!(short_limit_name(10_080), "Weekly");
        assert_eq!(short_limit_name(43_200), "Monthly");
        assert_eq!(short_limit_name(0), "Quota");
    }

    #[test]
    fn compaction_settings_layer_project_over_global() {
        let workspace = std::env::temp_dir().join(format!("pi-gpui-usage-{}", std::process::id()));
        std::fs::create_dir_all(workspace.join(".pi")).unwrap();
        std::fs::write(
            workspace.join(".pi/settings.json"),
            json!({ "compaction": { "reserveTokens": 50_000, "modelOverrides": { "a/big": { "reserveTokens": 400_000 } } } })
                .to_string(),
        )
        .unwrap();
        assert_eq!(
            compaction_reserve(&workspace, &Default::default(), "a", "big"),
            Some(400_000)
        );
        assert_eq!(
            compaction_reserve(&workspace, &Default::default(), "a", "small"),
            Some(50_000)
        );
        std::fs::write(
            workspace.join(".pi/settings.json"),
            json!({ "compaction": { "enabled": false } }).to_string(),
        )
        .unwrap();
        assert_eq!(
            compaction_reserve(&workspace, &Default::default(), "a", "big"),
            None
        );
        let _ = std::fs::remove_dir_all(&workspace);
    }

    #[test]
    fn detects_local_endpoints_and_providers() {
        assert!(is_local_endpoint("http://127.0.0.1:8004/v1"));
        assert!(is_local_endpoint("http://localhost:11434/v1"));
        assert!(is_local_endpoint("http://[::1]:8080/v1"));
        assert!(is_local_endpoint("http://192.168.1.42:8000/v1"));
        assert!(is_local_endpoint("http://10.0.0.5:8080/v1"));
        assert!(is_local_endpoint("http://172.16.0.9:8000/v1"));
        assert!(is_local_endpoint("http://spark04.local:8004/v1"));
        assert!(!is_local_endpoint("https://api.anthropic.com/v1"));
        assert!(!is_local_endpoint("https://api.openai.com/v1"));
        assert!(!is_local_endpoint("http://172.32.0.1:8000/v1"));

        assert!(is_local_provider_name("qwen4-local"));
        assert!(is_local_provider_name("ollama"));
        assert!(is_local_provider_name("lm-studio"));
        assert!(!is_local_provider_name("anthropic"));
        assert!(!is_local_provider_name("openai"));
    }
}

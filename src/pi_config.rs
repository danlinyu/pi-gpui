//! Read-only discovery of pi extensions, skills, prompt templates, MCP servers,
//! and custom/local model providers (with live localhost reachability probes).
//!
//! All filesystem scanning and subprocess probes run on a background thread.
//! Secrets such as `apiKey` fields are never read or retained.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use serde_json::Value;

use crate::pi::{Installation, Launch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceScope {
    Global,
    Project,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionItem {
    pub name: String,
    pub source: String,
    pub version: Option<String>,
    pub path: Option<PathBuf>,
    pub scope: ResourceScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillItem {
    pub name: String,
    pub description: Option<String>,
    pub path: PathBuf,
    pub scope: ResourceScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptItem {
    pub name: String,
    pub description: Option<String>,
    pub path: PathBuf,
    pub scope: ResourceScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpServerItem {
    pub name: String,
    pub target: String,
    pub transport: String,
    pub exposure: Option<String>,
    pub status: Option<String>,
    pub tool_count: Option<usize>,
    pub scope: ResourceScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomModelItem {
    pub id: String,
    pub name: String,
    pub context_window: Option<u64>,
    pub max_tokens: Option<u64>,
    pub reasoning: bool,
    pub vision: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndpointStatus {
    Online {
        latency_ms: u64,
        served_models: Option<usize>,
    },
    Offline,
    Remote,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomProviderItem {
    pub name: String,
    pub base_url: Option<String>,
    pub api: Option<String>,
    pub status: EndpointStatus,
    pub models: Vec<CustomModelItem>,
}

#[derive(Clone, Debug, Default)]
pub struct PiResources {
    pub agent_dir: PathBuf,
    pub extensions: Vec<ExtensionItem>,
    pub skills: Vec<SkillItem>,
    pub prompts: Vec<PromptItem>,
    pub mcp_servers: Vec<McpServerItem>,
    pub custom_providers: Vec<CustomProviderItem>,
}

/// Scans `agent_dir`, optional `workspace/.pi`, and probes local model servers.
/// Blocking: always run on a background thread.
pub fn load(installation: Option<&Installation>, workspace: Option<&Path>) -> PiResources {
    let agent_dir = installation
        .and_then(|install| install.launch.agent_directory())
        .or_else(|| Launch::default().agent_directory())
        .unwrap_or_else(|| PathBuf::from(".pi/agent"));

    let mut extensions = Vec::new();
    if let Some(install) = installation {
        extensions.extend(load_pi_packages(install));
    }
    extensions.extend(scan_extensions(
        &agent_dir.join("extensions"),
        ResourceScope::Global,
    ));
    if let Some(ws) = workspace {
        extensions.extend(scan_extensions(
            &ws.join(".pi/extensions"),
            ResourceScope::Project,
        ));
    }

    let mut skills = scan_skills(&agent_dir.join("skills"), ResourceScope::Global);
    if let Some(ws) = workspace {
        skills.extend(scan_skills(&ws.join(".pi/skills"), ResourceScope::Project));
    }
    skills.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut prompts = scan_prompts(&agent_dir.join("prompts"), ResourceScope::Global);
    if let Some(ws) = workspace {
        prompts.extend(scan_prompts(
            &ws.join(".pi/prompts"),
            ResourceScope::Project,
        ));
    }
    prompts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut mcp_servers = parse_mcp_file(&agent_dir.join("mcp.json"), ResourceScope::Global);
    if let Some(ws) = workspace {
        mcp_servers.extend(parse_mcp_file(
            &ws.join(".pi/mcp.json"),
            ResourceScope::Project,
        ));
    }
    if !mcp_servers.is_empty()
        && let Some(install) = installation
    {
        enrich_mcp_status(install, workspace, &mut mcp_servers);
    }

    let mut custom_providers = parse_models_file(&agent_dir.join("models.json"));
    for provider in &mut custom_providers {
        if let Some(url) = &provider.base_url {
            provider.status = if is_local_url(url) {
                probe_local_endpoint(url)
            } else {
                EndpointStatus::Remote
            };
        }
    }

    PiResources {
        agent_dir,
        extensions,
        skills,
        prompts,
        mcp_servers,
        custom_providers,
    }
}

/// Formats token counts compactly (`1M`, `128k`, `32k`).
pub fn format_context(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        let m = tokens as f64 / 1_048_576.0;
        if (m - m.round()).abs() < 0.05 {
            format!("{}M", m.round() as u64)
        } else {
            format!("{:.1}M", tokens as f64 / 1_000_000.0)
        }
    } else if tokens >= 1_000 {
        let k = tokens as f64 / 1_024.0;
        if (k - k.round()).abs() < 0.05 && tokens.is_multiple_of(1024) {
            format!("{}k", k.round() as u64)
        } else {
            format!("{}k", tokens / 1_000)
        }
    } else {
        tokens.to_string()
    }
}

fn load_pi_packages(installation: &Installation) -> Vec<ExtensionItem> {
    let mut cmd = installation.command();
    cmd.arg("list").stdin(Stdio::null());
    crate::platform::hide_console(&mut cmd);
    let Ok(output) = cmd.output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    parse_pi_list(&String::from_utf8_lossy(&output.stdout))
}

pub(crate) fn parse_pi_list(text: &str) -> Vec<ExtensionItem> {
    let mut items = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let source = line.trim();
        let is_source = line.starts_with("  ") && !line.starts_with("    ") && !source.is_empty();
        if !is_source {
            continue;
        }
        let path = lines
            .peek()
            .filter(|next| next.starts_with("    "))
            .map(|next| PathBuf::from(next.trim()));
        if path.is_some() {
            lines.next();
        }
        let version = path.as_deref().and_then(read_package_version);
        let name = source
            .strip_prefix("npm:")
            .or_else(|| source.strip_prefix("git:"))
            .unwrap_or(source)
            .to_string();
        items.push(ExtensionItem {
            name,
            source: source.to_string(),
            version,
            path,
            scope: ResourceScope::Global,
        });
    }
    items
}

fn read_package_version(dir: &Path) -> Option<String> {
    let bytes = fs::read(dir.join("package.json")).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    value["version"].as_str().map(str::to_string)
}

fn scan_extensions(dir: &Path, scope: ResourceScope) -> Vec<ExtensionItem> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let is_extension = path.is_dir()
            || path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| matches!(ext, "ts" | "js" | "mjs" | "cjs"));
        if !is_extension {
            continue;
        }
        let version = path.is_dir().then(|| read_package_version(&path)).flatten();
        items.push(ExtensionItem {
            name: name.clone(),
            source: path.display().to_string(),
            version,
            path: Some(path),
            scope,
        });
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

fn scan_skills(dir: &Path, scope: ResourceScope) -> Vec<SkillItem> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let fallback_name = entry.file_name().to_string_lossy().into_owned();
        if fallback_name.starts_with('.') {
            continue;
        }
        let skill_file = if path.is_dir() {
            let candidate = path.join("SKILL.md");
            if candidate.is_file() {
                candidate
            } else {
                continue;
            }
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            path
        } else {
            continue;
        };
        let content = fs::read_to_string(&skill_file).unwrap_or_default();
        let (name, description) = parse_frontmatter(&content);
        let name = name.unwrap_or_else(|| {
            fallback_name
                .strip_suffix(".md")
                .unwrap_or(&fallback_name)
                .to_string()
        });
        items.push(SkillItem {
            name,
            description,
            path: skill_file,
            scope,
        });
    }
    items
}

fn scan_prompts(dir: &Path, scope: ResourceScope) -> Vec<PromptItem> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if !path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            continue;
        }
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if stem.is_empty() || stem.starts_with('.') {
            continue;
        }
        let content = fs::read_to_string(&path).unwrap_or_default();
        let (fm_name, fm_desc) = parse_frontmatter(&content);
        let description = fm_desc.or_else(|| first_content_line(&content));
        items.push(PromptItem {
            name: fm_name.unwrap_or(stem),
            description,
            path,
            scope,
        });
    }
    items
}

pub(crate) fn parse_frontmatter(content: &str) -> (Option<String>, Option<String>) {
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        return (None, None);
    }
    let mut name = None;
    let mut description = None;
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim().trim_matches('"').trim_matches('\'').trim();
            if value.is_empty() {
                continue;
            }
            match key {
                "name" => name = Some(value.to_string()),
                "description" => description = Some(value.to_string()),
                _ => {}
            }
        }
    }
    (name, description)
}

fn first_content_line(content: &str) -> Option<String> {
    let mut lines = content.lines();
    if lines.clone().next().map(str::trim) == Some("---") {
        lines.next();
        for line in lines.by_ref() {
            if line.trim() == "---" {
                break;
            }
        }
    }
    lines
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|line| !line.is_empty())
}

fn parse_mcp_file(path: &Path, scope: ResourceScope) -> Vec<McpServerItem> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    parse_mcp_json(&value, scope)
}

pub(crate) fn parse_mcp_json(value: &Value, scope: ResourceScope) -> Vec<McpServerItem> {
    let map = value
        .get("mcpServers")
        .and_then(Value::as_object)
        .or_else(|| value.get("servers").and_then(Value::as_object))
        .or_else(|| value.as_object());
    let Some(map) = map else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for (name, config) in map {
        let Some(obj) = config.as_object() else {
            continue;
        };
        let (transport, target) = if let Some(url) = obj.get("url").and_then(Value::as_str) {
            ("http".to_string(), url.to_string())
        } else if let Some(cmd) = obj.get("command").and_then(Value::as_str) {
            let args: Vec<&str> = obj
                .get("args")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let full = if args.is_empty() {
                cmd.to_string()
            } else {
                format!("{cmd} {}", args.join(" "))
            };
            ("stdio".to_string(), full)
        } else {
            continue;
        };
        let exposure = obj
            .get("exposure")
            .and_then(Value::as_str)
            .map(str::to_string);
        items.push(McpServerItem {
            name: name.clone(),
            target,
            transport,
            exposure,
            status: None,
            tool_count: None,
            scope,
        });
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

fn enrich_mcp_status(
    installation: &Installation,
    workspace: Option<&Path>,
    servers: &mut [McpServerItem],
) {
    let mut cmd = installation.command();
    if let Some(ws) = workspace {
        cmd.current_dir(ws);
    }
    cmd.args(["mcp", "list", "--json"]).stdin(Stdio::null());
    crate::platform::hide_console(&mut cmd);
    let Ok(output) = cmd.output() else {
        return;
    };
    let Ok(value) = serde_json::from_slice::<Value>(&output.stdout) else {
        return;
    };
    let entries = value
        .as_array()
        .or_else(|| value.get("servers").and_then(Value::as_array));
    let Some(entries) = entries else {
        return;
    };
    for entry in entries {
        let Some(name) = entry["name"].as_str() else {
            continue;
        };
        if let Some(item) = servers.iter_mut().find(|server| server.name == name) {
            item.status = entry["state"]
                .as_str()
                .or_else(|| entry["status"].as_str())
                .map(str::to_string);
            item.tool_count = entry["tools"]
                .as_array()
                .map(Vec::len)
                .or_else(|| entry["toolCount"].as_u64().map(|n| n as usize));
        }
    }
}

fn parse_models_file(path: &Path) -> Vec<CustomProviderItem> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    parse_models_json(&value)
}

pub(crate) fn parse_models_json(value: &Value) -> Vec<CustomProviderItem> {
    let Some(providers) = value.get("providers").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for (name, config) in providers {
        let base_url = config["baseUrl"].as_str().map(str::to_string);
        let api = config["api"].as_str().map(str::to_string);
        let models = config["models"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|model| {
                let id = model["id"].as_str()?.to_string();
                let display = model["name"].as_str().unwrap_or(&id).to_string();
                let vision = model["input"]
                    .as_array()
                    .is_some_and(|inputs| inputs.iter().any(|v| v.as_str() == Some("image")));
                Some(CustomModelItem {
                    id,
                    name: display,
                    context_window: model["contextWindow"].as_u64(),
                    max_tokens: model["maxTokens"].as_u64(),
                    reasoning: model["reasoning"].as_bool().unwrap_or(false),
                    vision,
                })
            })
            .collect();
        items.push(CustomProviderItem {
            name: name.clone(),
            base_url,
            api,
            status: EndpointStatus::Remote,
            models,
        });
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

/// True when `url` points to a loopback address (`127.0.0.1`, `localhost`, `::1`).
pub(crate) fn is_local_url(url: &str) -> bool {
    let rest = url
        .trim()
        .strip_prefix("http://")
        .or_else(|| url.trim().strip_prefix("https://"))
        .unwrap_or(url.trim());
    let authority = rest.split('/').next().unwrap_or(rest);
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or(bracketed)
    } else {
        authority.split(':').next().unwrap_or(authority)
    };
    matches!(
        host.to_ascii_lowercase().as_str(),
        "127.0.0.1" | "localhost" | "::1" | "0.0.0.0"
    )
}

fn probe_local_endpoint(base_url: &str) -> EndpointStatus {
    let trimmed = base_url.trim_end_matches('/');
    let models_url = format!("{trimmed}/models");
    let start = Instant::now();
    if let Some(body) = curl_get_local(&models_url) {
        let latency_ms = start.elapsed().as_millis() as u64;
        let served_models = serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|json| {
                json["data"]
                    .as_array()
                    .or_else(|| json["models"].as_array())
                    .map(Vec::len)
            });
        return EndpointStatus::Online {
            latency_ms,
            served_models,
        };
    }
    // Fallback for servers whose `/health` endpoint sits at the server root.
    if let Some(root) = trimmed.strip_suffix("/v1") {
        let health_url = format!("{root}/health");
        let start = Instant::now();
        if curl_get_local(&health_url).is_some() {
            return EndpointStatus::Online {
                latency_ms: start.elapsed().as_millis() as u64,
                served_models: None,
            };
        }
    }
    EndpointStatus::Offline
}

fn curl_get_local(url: &str) -> Option<Vec<u8>> {
    let mut cmd = Command::new("curl");
    cmd.args(["-fsS", "--max-time", "2", "--connect-timeout", "1", url])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    crate::platform::hide_console(&mut cmd);
    let output = cmd.output().ok()?;
    output.status.success().then_some(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_models_json_without_reading_secrets() {
        let raw = json!({
            "providers": {
                "qwen4-local": {
                    "baseUrl": "http://127.0.0.1:8004/v1",
                    "api": "openai-completions",
                    "apiKey": "secret-not-stored",
                    "models": [
                        {
                            "id": "qwen4-35b",
                            "name": "Qwen4 35B Q8",
                            "reasoning": true,
                            "input": ["text", "image"],
                            "contextWindow": 1048576,
                            "maxTokens": 32768
                        }
                    ]
                }
            }
        });
        let providers = parse_models_json(&raw);
        assert_eq!(providers.len(), 1);
        assert_eq!(providers[0].name, "qwen4-local");
        assert_eq!(
            providers[0].base_url.as_deref(),
            Some("http://127.0.0.1:8004/v1")
        );
        assert_eq!(providers[0].models.len(), 1);
        assert!(providers[0].models[0].reasoning);
        assert!(providers[0].models[0].vision);
        assert_eq!(providers[0].models[0].context_window, Some(1_048_576));
        assert_eq!(format_context(1_048_576), "1M");
        assert_eq!(format_context(32_768), "32k");
    }

    #[test]
    fn identifies_local_urls_safely() {
        assert!(is_local_url("http://127.0.0.1:8004/v1"));
        assert!(is_local_url("http://localhost:11434/v1"));
        assert!(is_local_url("http://[::1]:8080/v1"));
        assert!(!is_local_url("https://api.openai.com/v1"));
        assert!(!is_local_url("https://localhost.example.com/v1"));
    }

    #[test]
    fn parses_mcp_json_stdio_and_http() {
        let raw = json!({
            "mcpServers": {
                "github": {
                    "url": "https://mcp.example.com/sse",
                    "exposure": "deferred"
                },
                "sqlite": {
                    "command": "uvx",
                    "args": ["mcp-server-sqlite", "--db", "test.db"]
                }
            }
        });
        let servers = parse_mcp_json(&raw, ResourceScope::Global);
        assert_eq!(servers.len(), 2);
        assert_eq!(servers[0].name, "github");
        assert_eq!(servers[0].transport, "http");
        assert_eq!(servers[0].exposure.as_deref(), Some("deferred"));
        assert_eq!(servers[1].name, "sqlite");
        assert_eq!(servers[1].transport, "stdio");
        assert_eq!(servers[1].target, "uvx mcp-server-sqlite --db test.db");
    }

    #[test]
    fn parses_skill_frontmatter_and_pi_list() {
        let md = "---\nname: manuscript-review\ndescription: \"Peer review helper\"\n---\n# Body\n";
        assert_eq!(
            parse_frontmatter(md),
            (
                Some("manuscript-review".to_string()),
                Some("Peer review helper".to_string())
            )
        );
        let list = "Installed packages:\n  npm:pi-subagents\n    /tmp/node_modules/pi-subagents\n";
        let pkgs = parse_pi_list(list);
        assert_eq!(pkgs.len(), 1);
        assert_eq!(pkgs[0].name, "pi-subagents");
        assert_eq!(
            pkgs[0].path,
            Some(PathBuf::from("/tmp/node_modules/pi-subagents"))
        );
    }
}

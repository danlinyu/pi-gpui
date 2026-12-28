//! Search across pi's session files (⌘⇧F). The search itself is shared with
//! the host (`crates/host/src/search.rs`), which runs it for remote projects.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use pi_gpui_host::search::{Hit, SessionHits};
use regex::Regex;
use serde_json::Value;

pub use pi_gpui_host::search::{LINES_PER_SESSION, MAX_MATCHES, Query, Results, Role};

use crate::{machine, place, remote_path};

/// The query as an expression, with the app's own words for the errors.
pub fn compile(query: &Query) -> Result<Option<Regex>, String> {
    query.compile().map_err(|error| {
        if error.is_empty() {
            t!("search-regex-too-big")
        } else {
            error
        }
    })
}

/// Searches every session of `workspaces`, those of other machines on the
/// machines. Checks `cancel` between files.
pub fn search(
    workspaces: &[PathBuf],
    query: &Query,
    regex: &Regex,
    cancel: &AtomicBool,
) -> Results {
    let mut here = Vec::new();
    let mut elsewhere: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for workspace in workspaces {
        match remote_path::host(workspace) {
            Some(host) => elsewhere
                .entry(host.to_string())
                .or_default()
                .push(workspace.clone()),
            None => here.push(workspace.clone()),
        }
    }
    // A slow machine must not make the others wait one after another.
    let mut found: Vec<Results> = std::thread::scope(|scope| {
        let searches: Vec<_> = elsewhere
            .iter()
            .map(|(host, workspaces)| scope.spawn(|| search_there(host, workspaces, query, cancel)))
            .collect();
        let local = pi_gpui_host::search::search(
            &here,
            &crate::sessions::launches(),
            regex,
            &crate::attachments::display_text,
            cancel,
        );
        let there = searches.into_iter().filter_map(|search| search.join().ok());
        std::iter::once(local).chain(there).collect()
    });
    let mut results = Results::default();
    for part in &mut found {
        results.sessions.append(&mut part.sessions);
        results.matches += part.matches;
        results.truncated |= part.truncated;
    }
    if found.len() > 1 {
        results
            .sessions
            .sort_by_key(|session| std::cmp::Reverse(session.modified));
    }
    for session in &mut results.sessions {
        if session.title.is_empty() {
            session.title = t!("search-untitled-session");
        }
    }
    results
}

/// Nothing from a machine without a connection: the sidebar says so already.
fn search_there(host: &str, workspaces: &[PathBuf], query: &Query, cancel: &AtomicBool) -> Results {
    let mut request = crate::sessions::request_there(host, workspaces);
    request["text"] = query.text.clone().into();
    request["case_sensitive"] = query.case_sensitive.into();
    request["whole_word"] = query.whole_word.into();
    request["regex"] = query.regex.into();
    let answer = machine::get(host).request_until(
        "sessions.search",
        request,
        Duration::from_secs(60),
        Some(cancel),
    );
    let Ok(answer) = answer else {
        return Results::default();
    };
    let path = |value: &Value| Some(remote_path::join(host, value.as_str()?));
    let hit = |hit: &Value| {
        let excerpt = hit["excerpt"].as_str()?.to_string();
        let ranges = hit["ranges"].as_array()?.iter().filter_map(|range| {
            let range = range[0].as_u64()? as usize..range[1].as_u64()? as usize;
            // Slicing with it must not panic, whatever came over the wire.
            excerpt.get(range.clone()).map(|_| range)
        });
        Some(Hit {
            role: if hit["user"] == true {
                Role::User
            } else {
                Role::Assistant
            },
            ranges: ranges.collect(),
            line: hit["line"].as_str()?.to_string(),
            excerpt: excerpt.clone(),
        })
    };
    let sessions = answer["sessions"].as_array().into_iter().flatten();
    Results {
        sessions: sessions
            .filter_map(|session| {
                Some(SessionHits {
                    workspace: path(&session["workspace"])?,
                    path: path(&session["path"])?,
                    title: session["title"].as_str()?.to_string(),
                    modified: place::time(&session["modified"])?,
                    hits: session["hits"].as_array()?.iter().filter_map(hit).collect(),
                    matches: session["matches"].as_u64()? as usize,
                })
            })
            .collect(),
        matches: answer["matches"].as_u64().unwrap_or(0) as usize,
        truncated: answer["truncated"] == true,
    }
}

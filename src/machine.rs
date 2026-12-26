//! Other machines that run pi for the app, reached with the system's `ssh`.
//!
//! One connection per machine carries everything: requests about files and
//! sessions, and the streams of all pi processes there. On the other side
//! `pi-gpui-host` (crates/host) owns the processes, so they outlive the
//! connection. This module connects, puts the program there when it is
//! missing, connects again after a loss and makes sure that no line is lost
//! or sent twice.
//!
//! Nothing here touches gpui. Requests block: call them from a background
//! task.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self as std_mpsc, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use futures::SinkExt as _;
use futures::channel::mpsc;
use pi_gpui_host::VERSION;
use pi_gpui_host::protocol::{Frame, GREETING, PROTOCOL};
use serde_json::{Value, json};

use crate::jsonl::{Ending, JsonlMessage, LinkChange};

/// ssh gives up on a silent server on its own; this also covers a login
/// shell on the other side that hangs.
const GREETING_TIMEOUT: Duration = Duration::from_secs(40);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(120);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(45);
/// Waits between attempts to connect; the last one repeats.
const RETRY_AFTER: [u64; 6] = [1, 2, 4, 8, 15, 30];
/// A server that refuses the login is left alone for long: some lock out an
/// address that keeps trying.
const RETRY_REFUSED_AFTER: Duration = Duration::from_secs(15 * 60);
const EVENT_QUEUE_CAPACITY: usize = 1024;

/// The app is quitting: its pi processes elsewhere go on without it.
static QUITTING: AtomicBool = AtomicBool::new(false);

pub fn quitting() {
    QUITTING.store(true, Ordering::Relaxed);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Connecting,
    /// The host program is being copied to the machine.
    Installing,
    Connected,
    /// Not connected; tries again by itself.
    Lost(String),
}

/// What the pi of a session does, also one this app has not opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    pub running: bool,
    /// An extension waits for an answer.
    pub asks: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// The host's word for what went wrong, `offline` without a connection.
    pub code: String,
    pub message: String,
}

impl Failure {
    fn offline(message: impl Into<String>) -> Self {
        Self {
            code: "offline".into(),
            message: message.into(),
        }
    }

    pub fn is_offline(&self) -> bool {
        self.code == "offline"
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

type Answer = Result<Value, Failure>;

/// Who gets the answer to a request.
enum Waiter {
    Caller(std_mpsc::Sender<Answer>),
    Hello,
    /// A pi was started or shown again; its number in this app.
    Shown(u64),
    Nobody,
}

/// A pi on the machine, as this app knows it.
struct RemotePi {
    start: Value,
    /// Its number on the machine, once started.
    there: Option<u64>,
    events: std_mpsc::Sender<JsonlMessage>,
    /// The last output line that arrived.
    received: u64,
    /// Input the machine has not confirmed, oldest first.
    unconfirmed: VecDeque<(u64, String)>,
    last_input: u64,
    /// The connection was lost since the last event.
    lost: bool,
    /// It ran before this app came to it.
    found: bool,
    /// Its tab is closed: it goes on alone once it has all its input.
    leaving: bool,
}

#[derive(Default)]
struct State {
    link: Option<Link>,
    /// Frames for ssh's stdin; `None` without a connection.
    outbox: Option<std_mpsc::Sender<String>>,
    /// The handshake is done: requests and pi input may go out.
    ready: bool,
    waiting: HashMap<u64, Waiter>,
    last_id: u64,
    pis: HashMap<u64, RemotePi>,
    /// Closed while offline: told to stop as soon as there is a connection.
    to_stop: Vec<u64>,
    /// What the machine told about itself: `home`, `os`, `arch`.
    facts: Value,
    /// What every pi there does, by session file.
    overview: HashMap<PathBuf, Activity>,
    watchers: Vec<mpsc::UnboundedSender<()>>,
    ssh: Option<u32>,
    retry_now: bool,
    /// The last attempt was refused; only a person asks again soon.
    refused: bool,
    forgotten: bool,
}

pub struct Machine {
    host: String,
    state: Mutex<State>,
    changed: Condvar,
}

static MACHINES: OnceLock<Mutex<HashMap<String, Arc<Machine>>>> = OnceLock::new();

fn machines() -> MutexGuard<'static, HashMap<String, Arc<Machine>>> {
    MACHINES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The machine called `host` (as in `ssh <host>`); the first call starts
/// connecting to it.
pub fn get(host: &str) -> Arc<Machine> {
    machines()
        .entry(host.to_string())
        .or_insert_with(|| {
            let machine = Arc::new(Machine {
                host: host.to_string(),
                state: Mutex::new(State {
                    link: Some(Link::Connecting),
                    ..State::default()
                }),
                changed: Condvar::new(),
            });
            thread::spawn({
                let machine = machine.clone();
                move || machine.stay_connected()
            });
            machine
        })
        .clone()
}

/// `~/x` with the home folder of a machine that has been reached, any other
/// path as it is. Connects to nothing.
pub fn expand_home(host: &str, path: &str) -> PathBuf {
    let rest = path
        .strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with('/'));
    let home = || {
        let machine = machines().get(host).cloned()?;
        machine.home()
    };
    match rest.and_then(|rest| Some((rest, home()?))) {
        Some((rest, home)) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(path),
    }
}

/// Closes the connections to machines that no setup names any more.
pub fn keep_only(hosts: &[String]) {
    machines().retain(|host, machine| {
        let kept = hosts.contains(host);
        if !kept {
            let mut state = machine.lock();
            state.forgotten = true;
            state.outbox = None;
            drop(state);
            machine.changed.notify_all();
        }
        kept
    });
}

impl Machine {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn link(&self) -> Link {
        self.lock().link.clone().unwrap_or(Link::Connecting)
    }

    /// The home folder there, for `~`; known after the first connection.
    pub fn home(&self) -> Option<PathBuf> {
        self.lock().facts["home"].as_str().map(PathBuf::from)
    }

    /// What the pi of a session there does; `None` without one, or when
    /// nobody can tell.
    pub fn activity(&self, session: &std::path::Path) -> Option<Activity> {
        let state = self.lock();
        state
            .ready
            .then(|| state.overview.get(session).copied())
            .flatten()
    }

    /// What every pi there does, by session file.
    pub fn activities(&self) -> HashMap<PathBuf, Activity> {
        let state = self.lock();
        if state.ready {
            state.overview.clone()
        } else {
            HashMap::new()
        }
    }

    /// Ends the pi of a session, whoever shows it. Blocking.
    pub fn stop_session(&self, session: &std::path::Path) -> Result<(), Failure> {
        let answer = self.request("pi.list", json!({}))?;
        for pi in answer["pis"].as_array().into_iter().flatten() {
            let same = pi["session"].as_str().map(std::path::Path::new) == Some(session);
            if same && pi["ended"].is_null() {
                self.request("pi.stop", json!({ "pi": pi["pi"] }))?;
            }
        }
        Ok(())
    }

    /// Ends the pi processes in `folders` that do nothing and are on nobody's
    /// screen, so they can start again fresh. Returns their folders and
    /// sessions; one nobody has said anything in is not worth it. Blocking.
    pub fn stop_idle(&self, folders: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
        let Ok(answer) = self.request("pi.list", json!({})) else {
            return Vec::new();
        };
        let mut stopped = Vec::new();
        for pi in answer["pis"].as_array().into_iter().flatten() {
            let Some(cwd) = pi["cwd"].as_str().map(PathBuf::from) else {
                continue;
            };
            let idle = pi["ended"].is_null()
                && pi["running"] == false
                && pi["attached"] == false
                && pi["questions"] == 0;
            if !idle || !folders.contains(&cwd) {
                continue;
            }
            let ended = self.request("pi.stop", json!({ "pi": pi["pi"] })).is_ok();
            // Hosts before this field listed only what had a session.
            let saved = pi["saved"] != false;
            if let Some(session) = pi["session"].as_str()
                && ended
                && saved
            {
                stopped.push((cwd, PathBuf::from(session)));
            }
        }
        stopped
    }

    /// Puts the host program of this app in the place of an older one, which
    /// is left alone as long as any pi runs under it. Only for a reload the
    /// person asked for, after `stop_idle`: sessions with a tab here start
    /// again by themselves, and nothing else may be running. Blocking.
    pub fn replace_host(&self) {
        if self.lock().facts["version"].as_str() == Some(VERSION) {
            return;
        }
        // The ones `stop_idle` stopped take a moment to end.
        let ended_by = Instant::now() + Duration::from_secs(8);
        loop {
            let Ok(answer) = self.request("pi.list", json!({})) else {
                return;
            };
            let on: Vec<&Value> = answer["pis"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|pi| pi["ended"].is_null())
                .collect();
            let works = |pi: &&Value| pi["running"] == true || pi["questions"].as_u64() > Some(0);
            if on.iter().any(works) {
                return;
            }
            if on.iter().all(|pi| pi["attached"] == true) {
                break;
            }
            if Instant::now() > ended_by {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        // The host refuses too when another app shows one of them.
        if self.request("shutdown", json!({})).is_err() {
            return;
        }
        eprintln!("pi-gpui: {}: replacing the host", self.host);
        let until = Instant::now() + Duration::from_secs(30);
        let mut state = self.lock();
        // The old one says goodbye first; asking too early would reach it.
        let mut left = !state.ready;
        while !(left && state.ready) {
            state.retry_now |= !state.ready;
            let rest = until.saturating_duration_since(Instant::now());
            if rest.is_zero() {
                return;
            }
            state = self
                .changed
                .wait_timeout(state, rest.min(Duration::from_millis(200)))
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .0;
            left |= !state.ready;
        }
    }

    /// Gets a word whenever `link` or an `activity` changes.
    pub fn watch(&self) -> mpsc::UnboundedReceiver<()> {
        let (sender, receiver) = mpsc::unbounded();
        self.lock().watchers.push(sender);
        receiver
    }

    /// Ends the wait before the next attempt.
    pub fn retry(&self) {
        self.lock().retry_now = true;
        self.changed.notify_all();
    }

    /// The same when nobody asked for it, for example because the window came
    /// to the front.
    pub fn retry_unless_refused(&self) {
        if !self.lock().refused {
            self.retry();
        }
    }

    fn set_link(&self, state: &mut State, link: Link) {
        if state.link.as_ref() != Some(&link) {
            eprintln!("pi-gpui: {}: {link:?}", self.host);
            state.link = Some(link);
            state
                .watchers
                .retain(|watcher| watcher.unbounded_send(()).is_ok());
        }
        self.changed.notify_all();
    }

    pub fn request(&self, method: &str, params: Value) -> Answer {
        self.request_until(method, params, REQUEST_TIMEOUT, None)
    }

    /// Asks the machine and waits for the answer. While the app connects for
    /// the first time the request waits too; without a connection it fails at
    /// once, so panels say so instead of loading for ever.
    pub fn request_until(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        cancel: Option<&AtomicBool>,
    ) -> Answer {
        let deadline = Instant::now() + timeout;
        let (sender, receiver) = std_mpsc::channel();
        let id = {
            let mut state = self.lock();
            while !state.ready {
                if let Some(Link::Lost(reason)) = &state.link {
                    return Err(Failure::offline(reason.clone()));
                }
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() || state.forgotten {
                    return Err(Failure::offline(t!("machine-no-answer", host = self.host)));
                }
                state = self
                    .changed
                    .wait_timeout(state, left)
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .0;
            }
            send_request(&mut state, method, params, Waiter::Caller(sender))
        };
        loop {
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(answer) => return answer,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(Failure::offline(t!("machine-lost", host = self.host)));
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
            let cancelled = cancel.is_some_and(|cancel| cancel.load(Ordering::Relaxed));
            if cancelled || Instant::now() > deadline {
                let mut state = self.lock();
                state.waiting.remove(&id);
                if state.ready {
                    send_request(&mut state, "cancel", json!({ "id": id }), Waiter::Nobody);
                }
                return Err(Failure {
                    code: if cancelled { "cancelled" } else { "timeout" }.into(),
                    message: t!("machine-no-answer", host = self.host),
                });
            }
        }
    }

    /// Puts a file there and returns its path. Big ones go in parts, so pi's
    /// streams pass in between.
    pub fn upload(&self, name: &str, contents: &[u8]) -> Result<String, Failure> {
        const PART: usize = 512 * 1024;
        let mut path: Option<String> = None;
        let mut parts = contents.chunks(PART);
        loop {
            let part = match parts.next() {
                Some(part) => part,
                None if path.is_none() => &[],
                None => return path.ok_or_else(|| Failure::offline("")),
            };
            let encoded = pi_gpui_host::base64::encode(part);
            let answer = self.request(
                "fs.put",
                json!({ "name": name, "path": path, "base64": encoded }),
            )?;
            path = answer["path"].as_str().map(str::to_string);
        }
    }

    /// A small file of the app's own (an extension for pi). It has one place
    /// there however often the app starts.
    pub fn keep(&self, name: &str, contents: &str) -> Result<String, Failure> {
        let encoded = pi_gpui_host::base64::encode(contents.as_bytes());
        let answer = self.request(
            "fs.put",
            json!({ "name": name, "base64": encoded, "keep": true }),
        )?;
        Ok(answer["path"].as_str().unwrap_or_default().to_string())
    }

    /// Starts a pi, or shows the one that still runs for this session.
    /// Returns at once; without a connection it starts when there is one.
    /// `prepare` makes the request on a background thread, where it may
    /// upload files; it is asked again when the connection was lost meanwhile.
    pub fn start_pi(
        self: &Arc<Self>,
        prepare: impl Fn(&Machine) -> Result<Value, Failure> + Send + 'static,
    ) -> (RemoteProcess, mpsc::Receiver<JsonlMessage>) {
        let (sender, receiver) = mpsc::channel(EVENT_QUEUE_CAPACITY);
        let (events, forwarded) = std_mpsc::channel::<JsonlMessage>();
        // The connection is read by one thread for all pi processes. A window
        // that is behind may hold up its own events, not the others'.
        thread::spawn(move || {
            let mut sender = sender;
            for event in forwarded {
                if futures::executor::block_on(sender.send(event)).is_err() {
                    return;
                }
            }
        });
        let id = {
            let mut state = self.lock();
            state.last_id += 1;
            let id = state.last_id;
            state.pis.insert(
                id,
                RemotePi {
                    start: Value::Null,
                    there: None,
                    events,
                    received: 0,
                    unconfirmed: VecDeque::new(),
                    last_input: 0,
                    lost: false,
                    found: false,
                    leaving: false,
                },
            );
            id
        };
        let machine = self.clone();
        thread::spawn(move || {
            let prepared = loop {
                // Wait for a connection as long as the session is open.
                {
                    let mut state = machine.lock();
                    while !state.ready {
                        if !state.pis.contains_key(&id) || state.forgotten {
                            return;
                        }
                        if let Some(Link::Lost(reason)) = state.link.clone() {
                            tell_lost(&mut state, id, &reason);
                        }
                        state = machine.wait(state);
                    }
                }
                match prepare(&machine) {
                    // Lost in the middle of it: once more from the start.
                    Err(failure) if failure.is_offline() => {
                        thread::sleep(Duration::from_millis(200));
                    }
                    prepared => break prepared,
                }
            };
            let mut state = machine.lock();
            match prepared {
                Ok(mut start) => {
                    start["key"] = unique_key().into();
                    let Some(pi) = state.pis.get_mut(&id) else {
                        return;
                    };
                    pi.start = start.clone();
                    if state.ready {
                        send_request(&mut state, "pi.start", start, Waiter::Shown(id));
                    }
                }
                Err(failure) => end_pi(&mut state, id, failure.message),
            }
        });
        let process = RemoteProcess {
            machine: self.clone(),
            id,
        };
        (process, receiver)
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.changed
            .wait(state)
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn stay_connected(&self) {
        let mut failures = 0;
        loop {
            let started = Instant::now();
            let reason = match self.connect() {
                Ok(connection) => self.serve(connection),
                Err(reason) => reason,
            };
            // A connection that lasted resets the waiting.
            if started.elapsed() > Duration::from_secs(60) {
                failures = 0;
            }
            let mut state = self.lock();
            self.disconnected(&mut state, reason);
            if state.forgotten || QUITTING.load(Ordering::Relaxed) {
                return;
            }
            let pause = if state.refused {
                RETRY_REFUSED_AFTER
            } else {
                Duration::from_secs(RETRY_AFTER[failures.min(RETRY_AFTER.len() - 1)])
            };
            failures += 1;
            let until = Instant::now() + pause;
            while !std::mem::take(&mut state.retry_now) && !state.forgotten {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                state = self
                    .changed
                    .wait_timeout(state, left)
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .0;
            }
            if state.forgotten {
                return;
            }
        }
    }

    fn disconnected(&self, state: &mut State, reason: String) {
        state.outbox = None;
        state.ready = false;
        state.ssh = None;
        // Dropping the senders fails the requests of everyone who waits.
        state.waiting.clear();
        let ids: Vec<u64> = state.pis.keys().copied().collect();
        for id in ids {
            tell_lost(state, id, &reason);
        }
        self.set_link(state, Link::Lost(reason));
    }

    /// Opens the connection up to the greeting, putting the host program on
    /// the machine when it is not there.
    fn connect(&self) -> Result<Connection, String> {
        let link = |link| self.set_link(&mut self.lock(), link);
        self.lock().refused = false;
        // A first attempt and every retry look the same to the person.
        link(Link::Connecting);
        match Connection::open(&self.host) {
            Ok(connection) => Ok(connection),
            Err(Refusal::Missing) => {
                link(Link::Installing);
                install(&self.host)?;
                Connection::open(&self.host).map_err(|refusal| match refusal {
                    Refusal::Missing => t!("machine-install-failed", host = self.host),
                    Refusal::Failed(reason) => reason,
                })
            }
            Err(Refusal::Failed(reason)) => {
                let host = &self.host;
                self.lock().refused = reason == t!("machine-no-login", host = host)
                    || reason == t!("machine-unknown-host-key", host = host);
                Err(reason)
            }
        }
    }

    /// Reads the connection until it ends and returns why.
    fn serve(&self, connection: Connection) -> String {
        let Connection {
            mut child,
            lines,
            stderr,
        } = connection;
        let Some(mut stdin) = child.stdin.take() else {
            return t!("machine-lost", host = self.host);
        };
        let (outbox, frames) = std_mpsc::channel::<String>();
        thread::spawn(move || {
            for frame in frames {
                if stdin
                    .write_all(frame.as_bytes())
                    .and_then(|()| stdin.flush())
                    .is_err()
                {
                    return;
                }
            }
            // Dropping stdin ends ssh.
        });
        {
            let mut state = self.lock();
            if state.forgotten {
                let _ = child.kill();
                let _ = child.wait();
                return String::new();
            }
            state.ssh = Some(child.id());
            state.outbox = Some(outbox);
            send_request(&mut state, "hello", json!({}), Waiter::Hello);
        }
        for line in lines {
            let Some(frame) = Frame::parse(&line) else {
                continue;
            };
            if !self.frame_arrived(frame) {
                break;
            }
        }
        self.lock().outbox = None;
        let _ = child.kill();
        let _ = child.wait();
        let said = stderr
            .recv_timeout(Duration::from_secs(1))
            .unwrap_or_default();
        last_words(&said).unwrap_or_else(|| t!("machine-lost", host = self.host))
    }

    /// Returns false to close the connection.
    fn frame_arrived(&self, frame: Frame) -> bool {
        let mut state = self.lock();
        match frame {
            Frame::Response(json) => {
                let Ok(answer) = serde_json::from_str::<Value>(json) else {
                    return true;
                };
                let Some(waiter) = answer["id"]
                    .as_u64()
                    .and_then(|id| state.waiting.remove(&id))
                else {
                    return true;
                };
                let result = match answer["error"].as_str() {
                    Some(error) => Err(Failure {
                        code: answer["code"].as_str().unwrap_or_default().to_string(),
                        message: error.to_string(),
                    }),
                    None => Ok(answer["ok"].clone()),
                };
                match waiter {
                    Waiter::Caller(caller) => drop(caller.send(result)),
                    Waiter::Hello => return self.introduced(&mut state, result),
                    Waiter::Shown(id) => {
                        shown(&mut state, id, result);
                        let_go(&mut state);
                    }
                    Waiter::Nobody => {}
                }
            }
            Frame::Output { pi, number, line } => {
                let Some(id) = known_as(&state, pi) else {
                    return true;
                };
                let Some(process) = state.pis.get_mut(&id) else {
                    return true;
                };
                if number > process.received {
                    process.received = number;
                    let event = match serde_json::from_str::<Value>(line) {
                        Ok(record) => JsonlMessage::Record(record),
                        Err(_) => JsonlMessage::Malformed(line.to_string()),
                    };
                    let _ = process.events.send(event);
                }
                let number = process.received;
                send(&mut state, &Frame::Received { pi, number });
            }
            Frame::Overview(json) => {
                let pis: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
                state.overview = pis
                    .iter()
                    .filter_map(|pi| {
                        let activity = Activity {
                            running: pi["running"] == true,
                            asks: pi["asks"] == true,
                        };
                        Some((PathBuf::from(pi["session"].as_str()?), activity))
                    })
                    .collect();
                state
                    .watchers
                    .retain(|watcher| watcher.unbounded_send(()).is_ok());
            }
            Frame::Received { pi, number } => {
                if let Some(id) = known_as(&state, pi)
                    && let Some(process) = state.pis.get_mut(&id)
                {
                    confirm(process, number);
                }
                let_go(&mut state);
            }
            Frame::Ended { pi, details } => {
                if let Some(id) = known_as(&state, pi)
                    && let Some(process) = state.pis.remove(&id)
                {
                    let details: Value = serde_json::from_str(details).unwrap_or_default();
                    let _ = process.events.send(ended(&details));
                }
            }
            _ => {}
        }
        true
    }

    /// The machine said hello: take over from an old host when no pi runs
    /// under it, then show every pi of this app again.
    fn introduced(&self, state: &mut State, hello: Answer) -> bool {
        let Ok(facts) = hello else {
            return false;
        };
        // Idle ones count: a session goes on until a person stops it.
        let has_work = facts["pis"]
            .as_array()
            .is_some_and(|pis| pis.iter().any(|pi| pi["ended"].is_null()));
        if facts["version"].as_str() != Some(VERSION) && !has_work {
            eprintln!(
                "pi-gpui: {}: replacing the host {}",
                self.host, facts["version"]
            );
            send_request(state, "shutdown", json!({}), Waiter::Nobody);
            state.retry_now = true;
            // The connection ends with the old daemon; the next one starts
            // the new program.
            return true;
        }
        state.facts = facts;
        state.ready = true;
        for pi in std::mem::take(&mut state.to_stop) {
            send_request(state, "pi.stop", json!({ "pi": pi }), Waiter::Nobody);
        }
        let ids: Vec<u64> = state.pis.keys().copied().collect();
        for id in ids {
            let pi = &state.pis[&id];
            let (method, params) = match pi.there {
                Some(there) => ("pi.attach", json!({ "pi": there, "from": pi.received })),
                // Still being prepared; that thread sends the start.
                None if pi.start.is_null() => continue,
                None => ("pi.start", pi.start.clone()),
            };
            send_request(state, method, params, Waiter::Shown(id));
        }
        self.set_link(state, Link::Connected);
        true
    }
}

fn unique_key() -> String {
    use std::hash::{BuildHasher as _, RandomState};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // RandomState is seeded by the system; two apps never agree by chance.
    let random = RandomState::new().hash_one(COUNTER.fetch_add(1, Ordering::Relaxed));
    format!("{:x}-{random:016x}", std::process::id())
}

fn send(state: &mut State, frame: &Frame) {
    if let Some(outbox) = &state.outbox {
        let _ = outbox.send(frame.to_line());
    }
}

fn send_request(state: &mut State, method: &str, params: Value, waiter: Waiter) -> u64 {
    state.last_id += 1;
    let id = state.last_id;
    state.waiting.insert(id, waiter);
    let request = json!({ "id": id, "method": method, "params": params }).to_string();
    send(state, &Frame::Request(&request));
    id
}

/// Lets go of the pi processes whose tabs are closed, as soon as they have
/// their input.
fn let_go(state: &mut State) {
    // A session that is being opened again may turn out to be one of them;
    // letting go now would take it away from its new tab.
    let opening = state
        .pis
        .values()
        .any(|pi| !pi.leaving && pi.there.is_none() && !pi.start.is_null());
    if opening {
        return;
    }
    let gone: Vec<(u64, u64)> = state
        .pis
        .iter()
        .filter(|(_, pi)| pi.leaving && pi.unconfirmed.is_empty())
        .filter_map(|(id, pi)| Some((*id, pi.there?)))
        .collect();
    for (id, there) in gone {
        state.pis.remove(&id);
        // Without a connection the machine knows already.
        if state.ready {
            send_request(state, "pi.leave", json!({ "pi": there }), Waiter::Nobody);
        }
    }
}

fn known_as(state: &State, there: u64) -> Option<u64> {
    state
        .pis
        .iter()
        .find(|(_, pi)| pi.there == Some(there))
        .map(|(id, _)| *id)
}

fn confirm(pi: &mut RemotePi, number: u64) {
    while pi
        .unconfirmed
        .front()
        .is_some_and(|(first, _)| *first <= number)
    {
        pi.unconfirmed.pop_front();
    }
}

fn tell_lost(state: &mut State, id: u64, reason: &str) {
    if let Some(pi) = state.pis.get_mut(&id)
        && !std::mem::replace(&mut pi.lost, true)
    {
        let _ = pi
            .events
            .send(JsonlMessage::Link(LinkChange::Lost(reason.to_string())));
    }
}

fn end_pi(state: &mut State, id: u64, reason: String) {
    if let Some(pi) = state.pis.remove(&id) {
        let _ = pi.events.send(JsonlMessage::Exited {
            status: None,
            stderr_tail: reason,
        });
    }
}

/// It ended while nobody here could hear of it.
fn gone(state: &mut State, id: u64) {
    if let Some(pi) = state.pis.remove(&id) {
        let _ = pi.events.send(JsonlMessage::Link(LinkChange::Gone));
    }
}

fn ended(details: &Value) -> JsonlMessage {
    let code = details["status"]["code"].as_i64().map(|code| code as i32);
    let text = if details["reason"] == "taken" {
        Some(t!("machine-pi-taken"))
    } else {
        let signal = details["status"]["signal"].as_i64();
        code.map(|code| format!("exit status: {code}"))
            .or_else(|| signal.map(|signal| format!("signal: {signal}")))
    };
    JsonlMessage::Exited {
        status: text.map(|text| Ending { code, text }),
        stderr_tail: details["stderr"].as_str().unwrap_or_default().to_string(),
    }
}

/// A pi was started, taken over, or shown again after a lost connection.
fn shown(state: &mut State, id: u64, answer: Answer) {
    let answer = match answer {
        Ok(answer) => answer,
        Err(failure) => {
            // The server was restarted, or pi was idle for too long.
            let known = state.pis.get(&id).is_some_and(|pi| pi.there.is_some());
            if known && failure.code == "gone" {
                return gone(state, id);
            }
            return end_pi(state, id, failure.message);
        }
    };
    let Some(there) = answer["pi"].as_u64() else {
        return end_pi(state, id, t!("machine-pi-gone"));
    };
    // Opened again before the closed tab let go of it. One of the two keeps
    // the pi, with the input of both, numbered once.
    let twin = state
        .pis
        .iter()
        .find(|(other, pi)| **other != id && pi.there == Some(there))
        .map(|(other, pi)| (*other, pi.leaving));
    let mut before = None;
    match twin {
        Some((twin, true)) => before = state.pis.remove(&twin),
        Some((twin, false)) if state.pis.get(&id).is_some_and(|pi| pi.leaving) => {
            let lines = state.pis.remove(&id).map(|pi| pi.unconfirmed);
            for (_, line) in lines.into_iter().flatten() {
                let Some(pi) = state.pis.get_mut(&twin) else {
                    break;
                };
                pi.last_input += 1;
                let number = pi.last_input;
                pi.unconfirmed.push_back((number, line.clone()));
                let line = &line;
                let pi = there;
                send(state, &Frame::Input { pi, number, line });
            }
            return;
        }
        _ => {}
    }
    let Some(pi) = state.pis.get_mut(&id) else {
        // Closed in the meantime.
        send_request(state, "pi.stop", json!({ "pi": there }), Waiter::Nobody);
        return;
    };
    let accepted = answer["accepted"].as_u64().unwrap_or(0);
    let again = pi.there == Some(there);
    if again && !answer["ended"].is_null() {
        return gone(state, id);
    }
    if again {
        confirm(pi, accepted);
    } else {
        pi.there = Some(there);
        pi.found = answer["existing"] == true;
        // Lines typed before the start continue the numbers of a pi that
        // was already running.
        let known = before.as_ref().map_or(0, |before| before.last_input);
        let first = accepted.max(known);
        for (number, _) in &mut pi.unconfirmed {
            *number += first;
        }
        pi.last_input += first;
        for line in before.into_iter().flat_map(|pi| pi.unconfirmed).rev() {
            pi.unconfirmed.push_front(line);
        }
    }
    let missed = again && answer["missed"] == true;
    if missed || !again {
        pi.received = answer["newest"].as_u64().unwrap_or(0);
    }
    if std::mem::take(&mut pi.lost) {
        let _ = pi.events.send(JsonlMessage::Link(if missed {
            LinkChange::Missed
        } else {
            LinkChange::Back
        }));
    }
    for record in answer["current"].as_array().into_iter().flatten() {
        let _ = pi.events.send(JsonlMessage::Record(record.clone()));
    }
    let frames: Vec<String> = pi
        .unconfirmed
        .iter()
        .map(|(number, line)| {
            Frame::Input {
                pi: there,
                number: *number,
                line,
            }
            .to_line()
        })
        .collect();
    if let Some(outbox) = &state.outbox {
        for frame in frames {
            let _ = outbox.send(frame);
        }
    }
}

/// A pi on another machine; what `JsonlProcess` holds instead of a child.
pub struct RemoteProcess {
    machine: Arc<Machine>,
    id: u64,
}

impl RemoteProcess {
    pub fn send(&self, line: String) -> Result<(), String> {
        let mut state = self.machine.lock();
        let ready = state.ready;
        let Some(pi) = state.pis.get_mut(&self.id) else {
            return Err(t!("pi-process-stopped"));
        };
        pi.last_input += 1;
        let number = pi.last_input;
        pi.unconfirmed.push_back((number, line.clone()));
        if ready && let Some(there) = pi.there {
            send(
                &mut state,
                &Frame::Input {
                    pi: there,
                    number,
                    line: &line,
                },
            );
        }
        Ok(())
    }
}

impl RemoteProcess {
    /// After a short visit (a rename): a pi that was there before goes on,
    /// one that was started for the visit ends.
    pub fn leave(self) {
        let mut state = self.machine.lock();
        let found = state.pis.get(&self.id).filter(|pi| pi.found);
        if let Some(there) = found.and_then(|pi| pi.there) {
            state.pis.remove(&self.id);
            if state.ready {
                send_request(
                    &mut state,
                    "pi.leave",
                    json!({ "pi": there }),
                    Waiter::Nobody,
                );
            }
        }
        // Otherwise dropping `self` stops it.
    }

    /// Closes the tab but not the session: this pi goes on without the app,
    /// also with what was typed a moment ago.
    pub fn go_on(self) {
        let mut state = self.machine.lock();
        if let Some(pi) = state.pis.get_mut(&self.id) {
            pi.leaving = true;
        }
        let_go(&mut state);
    }
}

impl Drop for RemoteProcess {
    fn drop(&mut self) {
        if QUITTING.load(Ordering::Relaxed) {
            return;
        }
        let mut state = self.machine.lock();
        if state.pis.get(&self.id).is_some_and(|pi| pi.leaving) {
            return;
        }
        let Some(there) = state.pis.remove(&self.id).and_then(|pi| pi.there) else {
            // Not started yet: `shown` stops it when the answer comes.
            drop(state);
            self.machine.changed.notify_all();
            return;
        };
        if state.ready {
            send_request(
                &mut state,
                "pi.stop",
                json!({ "pi": there }),
                Waiter::Nobody,
            );
        } else {
            state.to_stop.push(there);
        }
    }
}

struct Connection {
    child: Child,
    lines: Box<dyn Iterator<Item = String> + Send>,
    /// What ssh printed, once it has ended.
    stderr: std_mpsc::Receiver<String>,
}

enum Refusal {
    /// ssh works, the host program is not there.
    Missing,
    Failed(String),
}

/// `ssh` with what every call needs. The person's own configuration decides
/// about the address, the key and jump hosts.
fn ssh(host: &str) -> Command {
    let mut command = Command::new(ssh_program());
    command.args([
        "-T",
        // Never wait for a password nobody can see the question of.
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=15",
        // Notice a dead network within half a minute.
        "-o",
        "ServerAliveInterval=10",
        "-o",
        "ServerAliveCountMax=3",
        "-o",
        "Compression=yes",
    ]);
    // `--` keeps a name like `-oProxyCommand=…` from being read as an option.
    command.args(["--", host]);
    crate::platform::hide_console(&mut command);
    command
}

fn ssh_program() -> std::ffi::OsString {
    #[cfg(all(test, unix))]
    if let Some(stand_in) = tests::STAND_IN.get() {
        return stand_in.into();
    }
    // Debug builds can be pointed at a stand-in or another ssh.
    std::env::var_os("PI_GPUI_SSH")
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| "ssh".into())
}

impl Connection {
    fn open(host: &str) -> Result<Self, Refusal> {
        let mut child = ssh(host)
            // Plain enough for every login shell, fish and csh too.
            .arg(format!(
                "exec ~/.pi-gpui/bin/pi-gpui-host-{VERSION} connect"
            ))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Refusal::Failed(t!("machine-no-ssh", error = error)))?;
        let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(Refusal::Failed("no pipes to ssh".into()));
        };
        let (stderr_sender, stderr_text) = std_mpsc::channel();
        thread::spawn(move || {
            let mut text = Vec::new();
            let _ = stderr.by_ref().take(64 * 1024).read_to_end(&mut text);
            let _ = stderr_sender.send(String::from_utf8_lossy(&text).into_owned());
            let _ = std::io::copy(&mut stderr, &mut std::io::sink());
        });
        // Read on a thread, so a login that hangs can be given up on.
        let (line_sender, lines) = std_mpsc::sync_channel::<String>(256);
        thread::spawn(move || {
            let mut reader = BufReader::with_capacity(64 * 1024, stdout);
            let mut line = Vec::new();
            loop {
                line.clear();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => return,
                    Ok(_) => {}
                }
                // Cut off by the end of the connection: it comes again.
                if line.pop() != Some(b'\n') {
                    return;
                }
                let line = String::from_utf8_lossy(&line).into_owned();
                if line_sender.send(line).is_err() {
                    return;
                }
            }
        });
        let deadline = Instant::now() + GREETING_TIMEOUT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match lines.recv_timeout(left) {
                Ok(line) => {
                    // What the shell there prints comes first.
                    let Some(greeting) = line.strip_prefix(GREETING) else {
                        continue;
                    };
                    let protocol = greeting.split_whitespace().next();
                    if protocol != Some(PROTOCOL.to_string().as_str()) {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(Refusal::Failed(t!("machine-other-version", host = host)));
                    }
                    return Ok(Self {
                        child,
                        lines: Box::new(lines.into_iter()),
                        stderr: stderr_text,
                    });
                }
                Err(RecvTimeoutError::Timeout) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Refusal::Failed(t!("machine-no-answer", host = host)));
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        let status = child.wait().ok().and_then(|status| status.code());
        let said = stderr_text
            .recv_timeout(Duration::from_secs(1))
            .unwrap_or_default();
        // 127: no such command; 126: it is there but cannot run (another
        // system's program, an upload that was cut off). 255 is ssh itself.
        Err(match status {
            Some(126 | 127) => Refusal::Missing,
            Some(255) | None => Refusal::Failed(explain(host, &said)),
            _ if said.contains("No such file") || said.contains("not found") => Refusal::Missing,
            _ => Refusal::Failed(explain(host, &said)),
        })
    }
}

fn last_words(stderr: &str) -> Option<String> {
    stderr
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// ssh's own words, with what to do about the two everyone meets.
fn explain(host: &str, stderr: &str) -> String {
    if stderr.contains("Host key verification failed") {
        return t!("machine-unknown-host-key", host = host);
    }
    if stderr.contains("Permission denied") {
        return t!("machine-no-login", host = host);
    }
    last_words(stderr).unwrap_or_else(|| t!("machine-lost", host = host))
}

/// Runs one command there with `input` as its stdin.
fn run_there(host: &str, script: &str, input: Vec<u8>) -> Result<String, String> {
    // `sh -c '…'` reads the same in every login shell.
    let quoted = format!("sh -c '{}'", script.replace('\'', r"'\''"));
    let mut child = ssh(host)
        .arg(quoted)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| t!("machine-no-ssh", error = error))?;
    let stdin = child.stdin.take();
    thread::spawn(move || {
        if let Some(mut stdin) = stdin {
            let _ = stdin.write_all(&input);
        }
    });
    let pid = child.id();
    let (sender, receiver) = std_mpsc::channel();
    thread::spawn(move || drop(sender.send(child.wait_with_output())));
    let output = match receiver.recv_timeout(COMMAND_TIMEOUT) {
        Ok(output) => output.map_err(|error| error.to_string())?,
        Err(_) => {
            eprintln!("pi-gpui: ssh {pid} to {host} does not answer");
            return Err(t!("machine-no-answer", host = host));
        }
    };
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(explain(host, &String::from_utf8_lossy(&output.stderr)))
    }
}

/// The local command that runs pi with a terminal on the machine, for the
/// sign-in, which asks questions.
pub fn terminal(
    host: &str,
    installation: &crate::pi::Installation,
    arguments: &[std::ffi::OsString],
) -> (PathBuf, Vec<std::ffi::OsString>) {
    let quote = |text: &str| format!("'{}'", text.replace('\'', r"'\''"));
    let beside = installation
        .executable
        .parent()
        .unwrap_or(&installation.executable);
    let path = get(host).lock().facts["path"]
        .as_str()
        .unwrap_or("/usr/local/bin:/usr/bin:/bin")
        .to_string();
    let mut script = format!(
        "exec env {}",
        quote(&format!("PATH={}:{path}", beside.display()))
    );
    // Everyone on both computers can read a command line, and a setup may
    // have keys in its variables: only what the sign-in needs.
    let needed = |name: &str| {
        let name = name.to_ascii_uppercase();
        name == "PI_CODING_AGENT_DIR" || name == "NODE_EXTRA_CA_CERTS" || name.ends_with("_PROXY")
    };
    for (name, value) in installation.variables_there() {
        if !needed(&name) {
            continue;
        }
        let value = value.as_str().unwrap_or_default().to_string();
        script += &format!(" {}", quote(&format!("{name}={value}")));
    }
    script += " TERM=xterm-256color NO_COLOR=1 ";
    script += &quote(&installation.executable.display().to_string());
    for argument in arguments {
        script += &format!(" {}", quote(&argument.to_string_lossy()));
    }
    let mut command = vec!["-tt".into()];
    command.extend(
        ssh(host)
            .get_args()
            .skip(1)
            .map(|argument| argument.to_os_string()),
    );
    command.push(format!("sh -c {}", quote(&script)).into());
    let program = PathBuf::from(ssh_program());
    // The pseudo-terminal wants a full path.
    let program = crate::pi::find_on_path(&program.to_string_lossy()).unwrap_or(program);
    (program, command)
}

/// Copies the host program to the machine.
fn install(host: &str) -> Result<(), String> {
    // The shell may print a banner first, so the answer is marked.
    let system = run_there(
        host,
        "echo pi-gpui-system $(uname -s) $(uname -m)",
        Vec::new(),
    )?;
    let system = system
        .lines()
        .find_map(|line| line.split_once("pi-gpui-system "))
        .map(|(_, system)| system.trim().to_string())
        .unwrap_or_default();
    let target = target(&system)
        .ok_or_else(|| t!("machine-unknown-system", host = host, system = system))?;
    let program = host_program(target)
        .and_then(|path| std::fs::read(path).ok())
        .ok_or_else(|| t!("machine-program-missing", target = target))?;
    eprintln!("pi-gpui: {host}: installing the host {VERSION} for {target}");
    let length = program.len();
    // Moved into place complete: a cut connection leaves no broken program.
    // Programs of versions nobody used for a month go.
    let script = format!(
        "umask 077 && mkdir -p ~/.pi-gpui/bin && cd ~/.pi-gpui/bin && new=.new-$$ && \
         cat > $new && [ $(wc -c < $new) -eq {length} ] && chmod 700 $new && \
         mv $new pi-gpui-host-{VERSION} && \
         find . -name \"pi-gpui-host-*\" ! -name \"pi-gpui-host-{VERSION}\" -mtime +30 -exec rm -f {{}} \\;"
    );
    run_there(host, &script, program).map(drop)
}

/// The build for what `uname -s -m` says.
fn target(system: &str) -> Option<&'static str> {
    Some(match system {
        "Darwin arm64" => "aarch64-apple-darwin",
        "Darwin x86_64" => "x86_64-apple-darwin",
        "Linux x86_64" | "Linux amd64" => "x86_64-unknown-linux-musl",
        "Linux aarch64" | "Linux arm64" => "aarch64-unknown-linux-musl",
        _ => return None,
    })
}

/// The host programs come with the app: `Contents/Resources/host` on macOS,
/// `share/pi-gpui/host` elsewhere. Development builds take what
/// `script/host-programs.sh` made.
fn host_program(target: &str) -> Option<PathBuf> {
    #[cfg(all(test, unix))]
    if let Some(program) = tests::host_program() {
        return Some(program);
    }
    let name = format!("pi-gpui-host-{target}");
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?;
    [
        std::env::var_os("PI_GPUI_HOST_PROGRAMS").map(PathBuf::from),
        Some(directory.join("../Resources/host")),
        Some(directory.join("../share/pi-gpui/host")),
        cfg!(debug_assertions)
            .then(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/host-programs")),
    ]
    .into_iter()
    .flatten()
    .map(|directory| directory.join(&name))
    .find(|path| path.is_file())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use futures::StreamExt as _;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;

    /// Runs the command here instead of on a server, in a home of its own
    /// named by the host: what sshd does, without a network.
    const SSH: &str = r#"#!/bin/sh
while [ "$1" != "--" ]; do shift; done
shift
export HOME="$(dirname "$0")/$1"; shift
if [ -f "$HOME/refused" ]; then echo "me@host: Permission denied (publickey)." >&2; exit 255; fi
echo "Welcome to the test server"
unset PI_GPUI_HOST_DIR
export SHELL=/bin/sh PI_GPUI_HOST_IDLE_DAEMON_MS=3000 PI_GPUI_HOST_IDLE_PI_MS=6000
echo $$ >> "$HOME/ssh-pids"
exec /bin/sh -c "$*"
"#;

    const PI: &str = r#"#!/bin/sh
while read -r line; do
  echo "$line" >> "$HOME/got"
  case "$line" in
    *work*) n=1; while [ $n -le 30 ]; do echo '{"type":"step","n":'$n'}'; n=$((n+1)); sleep 0.05; done;;
    *echo*) echo '{"type":"echo"}';;
  esac
done
"#;

    pub static STAND_IN: OnceLock<PathBuf> = OnceLock::new();

    /// Built next to this test by `cargo test --workspace`.
    pub fn host_program() -> Option<PathBuf> {
        let test = std::env::current_exe().ok()?;
        let program = test.parent()?.parent()?.join("pi-gpui-host");
        program.is_file().then_some(program)
    }

    /// A home folder for `host`, or `None` when only this package is tested.
    fn server(host: &str) -> Option<PathBuf> {
        if host_program().is_none() {
            eprintln!("skipped: pi-gpui-host is not built (cargo test --workspace)");
            return None;
        }
        let ssh = STAND_IN.get_or_init(|| {
            let root = PathBuf::from(format!("/tmp/pgm-{}", std::process::id()));
            std::fs::create_dir_all(&root).unwrap();
            let ssh = root.join("ssh");
            std::fs::write(&ssh, SSH).unwrap();
            std::fs::set_permissions(&ssh, std::fs::Permissions::from_mode(0o755)).unwrap();
            ssh
        });
        let home = ssh.parent()?.join(host);
        std::fs::create_dir_all(&home).unwrap();
        let pi = home.join("pi");
        std::fs::write(&pi, PI).unwrap();
        std::fs::set_permissions(&pi, std::fs::Permissions::from_mode(0o755)).unwrap();
        Some(home)
    }

    fn cut(home: &Path) {
        let pids = std::fs::read_to_string(home.join("ssh-pids")).unwrap();
        for pid in pids.lines() {
            let _ = Command::new("kill")
                .args(["-9", pid])
                .stderr(Stdio::null())
                .status();
        }
    }

    fn next(events: &mut mpsc::Receiver<JsonlMessage>) -> JsonlMessage {
        futures::executor::block_on(events.next()).expect("an event")
    }

    fn start(machine: &Arc<Machine>, home: &Path) -> (RemoteProcess, mpsc::Receiver<JsonlMessage>) {
        let (program, cwd) = (home.join("pi"), home.to_path_buf());
        machine.start_pi(move |_| Ok(json!({ "program": &program, "cwd": &cwd, "args": [] })))
    }

    #[test]
    fn installs_itself_and_answers() {
        let Some(home) = server("fresh") else { return };
        let machine = get("fresh");
        let answer = machine
            .request("fs.stat", json!({ "path": "~/pi" }))
            .unwrap();
        assert_eq!(answer["kind"], "file");
        assert_eq!(machine.link(), Link::Connected);
        assert_eq!(machine.home(), Some(home.clone()));
        let program = home.join(format!(".pi-gpui/bin/pi-gpui-host-{VERSION}"));
        assert!(program.is_file());

        // Through the layer the panels use.
        let project = crate::remote_path::join("fresh", &home);
        std::fs::write(home.join("a.txt"), "hello").unwrap();
        let file = project.join("a.txt");
        assert_eq!(crate::place::read(&file, 100).unwrap(), b"hello");
        assert_eq!(crate::place::read_from(&file, 1, 3).unwrap(), b"ell");
        assert_eq!(crate::place::metadata(&file).unwrap().len, 5);
        let missing = crate::place::metadata(&project.join("no")).unwrap_err();
        assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
        let entries = crate::place::read_dir(&project).unwrap();
        let entry = entries.iter().find(|entry| entry.name == "a.txt").unwrap();
        assert_eq!(entry.path, file);

        let big: Vec<u8> = (0..1_300_000u32).map(|index| (index % 251) as u8).collect();
        let there = machine.upload("big one.bin", &big).unwrap();
        assert_eq!(std::fs::read(&there).unwrap(), big);
        let there = crate::remote_path::join("fresh", there);
        assert_eq!(crate::place::read(&there, 10_000_000).unwrap(), big);
    }

    #[test]
    fn a_lost_connection_loses_nothing() {
        let Some(home) = server("flaky") else { return };
        let machine = get("flaky");
        let (process, mut events) = start(&machine, &home);
        // Before there is even a connection.
        process.send(r#"{"type":"work"}"#.into()).unwrap();
        let (mut steps, mut lost, mut back) = (Vec::new(), 0, 0);
        while steps.len() < 30 {
            match next(&mut events) {
                JsonlMessage::Record(record) => {
                    steps.push(record["n"].as_u64().unwrap());
                    if steps.len() == 5 || steps.len() == 20 {
                        cut(&home);
                        // Typed while nobody listens.
                        process
                            .send(format!(r#"{{"type":"note{}"}}"#, steps.len()))
                            .unwrap();
                    }
                }
                JsonlMessage::Link(LinkChange::Lost(_)) => lost += 1,
                JsonlMessage::Link(LinkChange::Back) => back += 1,
                _ => panic!("something else"),
            }
        }
        assert_eq!(steps, (1..=30).collect::<Vec<u64>>());
        assert!(lost >= 1 && lost == back, "{lost} {back}");
        process.send(r#"{"type":"echo"}"#.into()).unwrap();
        while !matches!(next(&mut events), JsonlMessage::Record(record) if record["type"] == "echo")
        {
        }
        let got = std::fs::read_to_string(home.join("got")).unwrap();
        let kinds: Vec<&str> = got.lines().map(|line| &line[9..line.len() - 2]).collect();
        assert_eq!(kinds, ["work", "note5", "note20", "echo"]);
    }

    #[test]
    fn a_closed_tab_lets_pi_go_on() {
        let Some(home) = server("leaving") else {
            return;
        };
        let machine = get("leaving");
        let pis = || {
            let pis = machine.request("pi.list", json!({})).unwrap()["pis"].clone();
            let alive = |pi: &&Value| pi["ended"].is_null();
            pis.as_array()
                .unwrap()
                .iter()
                .filter(alive)
                .cloned()
                .collect::<Vec<_>>()
        };
        let session = "/tmp/leaving.jsonl";
        let open = || {
            let (program, cwd) = (home.join("pi"), home.clone());
            machine.start_pi(move |_| {
                Ok(json!({ "program": &program, "cwd": &cwd, "args": [], "session": session }))
            })
        };
        // Typed and closed at once, before there is even a connection.
        let (process, _events) = open();
        process.send(r#"{"type":"work"}"#.into()).unwrap();
        process.go_on();
        let got = || std::fs::read_to_string(home.join("got")).unwrap_or_default();
        while !got().contains("work") {
            thread::sleep(Duration::from_millis(20));
        }
        while pis()[0]["attached"] == true {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(pis().len(), 1);
        let number = pis()[0]["pi"].clone();

        // Closed and opened again in the same moment: the new tab has it.
        for _ in 0..5 {
            let (process, _) = open();
            process.send(r#"{"type":"note"}"#.into()).unwrap();
            process.go_on();
        }
        let (process, mut events) = open();
        process.send(r#"{"type":"echo"}"#.into()).unwrap();
        while !matches!(next(&mut events), JsonlMessage::Record(record) if record["type"] == "echo")
        {
        }
        assert_eq!(got().matches("note").count(), 5);
        assert_eq!(pis().len(), 1);
        assert_eq!(pis()[0]["pi"], number);
        assert_eq!(pis()[0]["attached"], true);

        process.go_on();
        machine.stop_session(Path::new(session)).unwrap();
        while !pis().is_empty() {
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn a_closed_session_stops_and_a_dead_server_says_so() {
        let Some(home) = server("closing") else {
            return;
        };
        let machine = get("closing");
        let (process, mut events) = start(&machine, &home);
        process.send(r#"{"type":"echo"}"#.into()).unwrap();
        assert!(matches!(next(&mut events), JsonlMessage::Record(_)));
        let alive = || {
            let pis = machine.request("pi.list", json!({})).unwrap()["pis"].clone();
            pis.as_array()
                .unwrap()
                .iter()
                .filter(|pi| pi["ended"].is_null())
                .count()
        };
        assert_eq!(alive(), 1);
        drop(process);
        while alive() > 0 {
            thread::sleep(Duration::from_millis(20));
        }

        // The whole machine restarts: pi is gone and nobody may pretend.
        let (process, mut events) = start(&machine, &home);
        process.send(r#"{"type":"echo"}"#.into()).unwrap();
        assert!(matches!(next(&mut events), JsonlMessage::Record(_)));
        let parent = machine
            .request(
                "exec",
                json!({ "program": "/bin/sh", "args": ["-c", "ps -o ppid= -p $$"] }),
            )
            .unwrap();
        let daemon = parent["stdout"].as_str().unwrap().trim().to_string();
        Command::new("kill").args(["-9", &daemon]).status().unwrap();
        loop {
            match next(&mut events) {
                JsonlMessage::Link(LinkChange::Lost(_)) => {}
                JsonlMessage::Link(LinkChange::Gone) => break,
                _ => panic!("something else"),
            }
        }
        assert!(process.send("{}".into()).is_err());
    }

    /// The laptop slept and the host stopped the idle pi meanwhile.
    #[test]
    fn a_pi_that_ended_while_away_is_gone() {
        let Some(home) = server("sleeping") else {
            return;
        };
        let machine = get("sleeping");
        let (process, mut events) = start(&machine, &home);
        process.send(r#"{"type":"echo"}"#.into()).unwrap();
        assert!(matches!(next(&mut events), JsonlMessage::Record(_)));
        std::fs::write(home.join("refused"), "").unwrap();
        cut(&home);
        assert!(matches!(
            next(&mut events),
            JsonlMessage::Link(LinkChange::Lost(_))
        ));
        let pi = home.join("pi").display().to_string();
        Command::new("pkill").args(["-f", &pi]).status().unwrap();
        // Time for the host to notice; else it still counts as running.
        thread::sleep(Duration::from_secs(1));
        std::fs::remove_file(home.join("refused")).unwrap();
        machine.retry();
        assert!(matches!(
            next(&mut events),
            JsonlMessage::Link(LinkChange::Gone)
        ));
        assert!(process.send("{}".into()).is_err());
    }

    #[test]
    fn a_refused_login_says_what_to_do() {
        let Some(home) = server("refused") else {
            return;
        };
        std::fs::write(home.join("refused"), "").unwrap();
        let machine = get("refused");
        let failure = machine.request("hello", json!({})).unwrap_err();
        assert!(failure.is_offline());
        assert_eq!(failure.message, t!("machine-no-login", host = "refused"));
        // It works as soon as the key does.
        std::fs::remove_file(home.join("refused")).unwrap();
        machine.retry();
        let connected = || machine.request("hello", json!({})).is_ok();
        let started = Instant::now();
        while !connected() {
            assert!(started.elapsed() < Duration::from_secs(20));
            thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn systems_have_their_program() {
        assert_eq!(target("Darwin arm64"), Some("aarch64-apple-darwin"));
        assert_eq!(target("Linux x86_64"), Some("x86_64-unknown-linux-musl"));
        assert_eq!(target("Linux armv7l"), None);
        assert_eq!(target("FreeBSD amd64"), None);
    }
}

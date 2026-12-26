//! The host's daemon: owns the pi processes and answers the app.
//!
//! It keeps nothing of its own. Sessions, accounts and settings are pi's; the
//! daemon only holds processes, the lines the app has not received yet and
//! the questions nobody has answered.
//!
//! Threads: one per connection for reading and one for writing, three per pi
//! (stdin, stdout, stderr), one per running request, one that tidies up. They
//! all share one `State` behind a mutex and wait on one condition variable,
//! so an idle daemon does nothing at all.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::{CommandExt as _, ExitStatusExt as _};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::VERSION;
use crate::files;
use crate::protocol::{Frame, GREETING, PROTOCOL};

const STDERR_TAIL_LINES: usize = 40;
/// How much one connection writes before it looks at the state again.
const BATCH_BYTES: usize = 1 << 20;
/// Lines longer than this are not looked into for the session or a question.
const LOOKED_INTO_BYTES: usize = 256 * 1024;
/// Requests of one connection that run at the same time.
const PARALLEL_REQUESTS: usize = 8;
/// An unfinished answer longer than this is shown to a new app from here on
/// only; its complete text comes with its end.
const MAX_ANSWER_BYTES: usize = 4 * 1024 * 1024;

/// The limits, apart so tests can shorten them.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Output kept per pi for an app that is away or behind.
    pub kept_bytes: usize,
    /// A new session nobody has said anything in is given up after this. Any
    /// other pi runs until a person stops it.
    pub idle_pi: Duration,
    /// The daemon ends after this long without a pi and a connection.
    pub idle_daemon: Duration,
    /// Between a closed stdin and a kill.
    pub grace: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            kept_bytes: 8 * 1024 * 1024,
            idle_pi: Duration::from_secs(30 * 60),
            idle_daemon: Duration::from_secs(10 * 60),
            grace: Duration::from_secs(3),
        }
    }
}

struct Connection {
    /// Frames ready to be written, apart from pi output.
    replies: VecDeque<String>,
    /// Running searches by request id, to cancel them.
    running: HashMap<u64, Arc<AtomicBool>>,
    /// Requests that run now.
    busy: usize,
    /// The overview this connection was sent last.
    overview: String,
    closed: bool,
}

struct Pi {
    /// Chosen by the app for this start, so asking twice starts one pi.
    key: Option<String>,
    cwd: String,
    /// The session file, as pi reports it.
    session: Option<String>,
    /// `None` once pi has been asked to stop.
    input: Option<mpsc::Sender<String>>,
    child: Arc<Mutex<Child>>,
    /// Output not acknowledged yet, with its numbers.
    output: VecDeque<(u64, String)>,
    output_bytes: usize,
    /// The number of the newest output line.
    newest: u64,
    /// The connection that shows this pi and the last line it was sent.
    shown_by: Option<u64>,
    sent: u64,
    /// The newest input line passed to pi.
    accepted: u64,
    running: bool,
    /// Questions of extensions that wait for an answer, oldest first.
    questions: Vec<(String, String)>,
    /// The lines of the answer pi is writing. Its stream has only additions,
    /// so an app that comes in the middle needs them from the start.
    answer: Vec<String>,
    answer_bytes: usize,
    ended: Option<Value>,
    /// The app closed the session: nobody will ask how it ended.
    closed: bool,
    /// Since when nobody has used it.
    idle_since: Instant,
}

impl Pi {
    fn unsent_bytes(&self) -> usize {
        self.output
            .iter()
            .rev()
            .take_while(|(number, _)| *number > self.sent)
            .map(|(_, line)| line.len())
            .sum()
    }

    /// Forgets the oldest lines beyond the limit; lines the app is still to
    /// be sent stay (reading pi's output waits instead).
    fn trim(&mut self, limit: usize) {
        while self.output_bytes > limit
            && let Some((number, line)) = self.output.front()
            && (self.shown_by.is_none() || *number <= self.sent)
        {
            self.output_bytes -= line.len();
            self.output.pop_front();
        }
    }

    fn acknowledge(&mut self, number: u64) {
        while let Some((first, line)) = self.output.front()
            && *first <= number
        {
            self.output_bytes -= line.len();
            self.output.pop_front();
        }
    }

    fn describe(&self, id: u64) -> Value {
        json!({
            "pi": id,
            "cwd": self.cwd,
            "session": self.session,
            "running": self.running,
            "questions": self.questions.len(),
            "attached": self.shown_by.is_some(),
            "ended": self.ended,
        })
    }

    /// Learns from a line of pi's output what the app will want to know when
    /// it comes back.
    fn look_into(&mut self, line: &str) {
        if line.starts_with("{\"type\":\"message_") {
            self.follow_answer(line);
            return;
        }
        const MARKS: [&str; 6] = [
            "\"agent_start\"",
            "\"agent_settled\"",
            "\"compaction_start\"",
            "\"compaction_end\"",
            "\"extension_ui_request\"",
            "\"sessionFile\"",
        ];
        if line.len() > LOOKED_INTO_BYTES || !MARKS.iter().any(|mark| line.contains(mark)) {
            return;
        }
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            return;
        };
        match record["type"].as_str() {
            Some("agent_start" | "compaction_start") => self.running = true,
            Some("agent_settled" | "compaction_end") => {
                self.running = false;
                self.idle_since = Instant::now();
            }
            Some("extension_ui_request") => {
                let asks = matches!(
                    record["method"].as_str(),
                    Some("select" | "confirm" | "input" | "editor")
                );
                if let Some(id) = record["id"].as_str()
                    && asks
                {
                    self.questions.push((id.to_string(), line.to_string()));
                }
            }
            Some("response") => {
                if let Some(file) = record["data"]["sessionFile"].as_str() {
                    self.session = Some(file.to_string());
                }
            }
            _ => {}
        }
    }

    fn follow_answer(&mut self, line: &str) {
        if line.starts_with("{\"type\":\"message_update\"") {
            // An answer that began before this program looked has no start.
            if !self.answer.is_empty() && self.answer_bytes < MAX_ANSWER_BYTES {
                self.answer_bytes += line.len();
                self.answer.push(line.to_string());
            }
            return;
        }
        self.answer.clear();
        self.answer_bytes = 0;
        let begins = line.starts_with("{\"type\":\"message_start\"")
            && serde_json::from_str::<Value>(line)
                .is_ok_and(|record| record["message"]["role"] == "assistant");
        if begins {
            self.answer_bytes = line.len();
            self.answer.push(line.to_string());
        }
    }

    fn answered(&mut self, line: &str) {
        if self.questions.is_empty() || !line.contains("\"extension_ui_response\"") {
            return;
        }
        if let Ok(record) = serde_json::from_str::<Value>(line)
            && record["type"] == "extension_ui_response"
            && let Some(id) = record["id"].as_str()
        {
            self.questions.retain(|(known, _)| known != id);
        }
    }
}

#[derive(Default)]
struct State {
    connections: HashMap<u64, Connection>,
    pis: BTreeMap<u64, Pi>,
    last_id: u64,
    /// Since when there has been no pi and no connection.
    unused_since: Option<Instant>,
}

impl State {
    fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    fn reply(&mut self, connection: u64, frame: &Frame) {
        if let Some(connection) = self.connections.get_mut(&connection) {
            connection.replies.push_back(frame.to_line());
        }
    }
}

struct Daemon {
    state: Mutex<State>,
    changed: Condvar,
    limits: Limits,
    socket: PathBuf,
}

impl Daemon {
    /// A panic in one request must not take the pi processes down with it.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn wait<'a>(&self, guard: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.changed
            .wait(guard)
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Serves `listener` until the daemon has been unused for a while.
pub fn serve(listener: UnixListener, socket: PathBuf, limits: Limits) {
    let daemon = Arc::new(Daemon {
        state: Mutex::new(State {
            unused_since: Some(Instant::now()),
            ..State::default()
        }),
        changed: Condvar::new(),
        limits,
        socket,
    });
    thread::spawn({
        let daemon = daemon.clone();
        move || tidy_up(&daemon)
    });
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let daemon = daemon.clone();
                thread::spawn(move || connection(&daemon, stream));
            }
            Err(error) => {
                eprintln!("could not accept a connection: {error}");
                thread::sleep(Duration::from_millis(200));
            }
        }
    }
}

fn connection(daemon: &Arc<Daemon>, stream: UnixStream) {
    let Ok(writer) = stream.try_clone() else {
        return;
    };
    let id = {
        let mut state = daemon.lock();
        let id = state.next_id();
        state.unused_since = None;
        state.connections.insert(
            id,
            Connection {
                replies: VecDeque::from([format!("{GREETING} {PROTOCOL} {VERSION}\n")]),
                running: HashMap::new(),
                busy: 0,
                overview: String::new(),
                closed: false,
            },
        );
        id
    };
    let writing = thread::spawn({
        let daemon = daemon.clone();
        move || write_frames(&daemon, id, writer)
    });

    let mut reader = BufReader::new(&stream);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            // Cut off in the middle: the app sends it again.
            Ok(_) if line.last() != Some(&b'\n') => break,
            Ok(_) => {}
        }
        line.pop();
        let Ok(text) = std::str::from_utf8(&line) else {
            continue;
        };
        match Frame::parse(text) {
            Some(Frame::Request(request)) => request_arrived(daemon, id, request),
            Some(Frame::Input { pi, number, line }) => input_arrived(daemon, id, pi, number, line),
            Some(Frame::Received { pi, number }) => {
                let mut state = daemon.lock();
                if let Some(pi) = state.pis.get_mut(&pi)
                    && pi.shown_by == Some(id)
                {
                    pi.acknowledge(number);
                }
            }
            _ => {}
        }
    }

    let _ = stream.shutdown(std::net::Shutdown::Both);
    let mut state = daemon.lock();
    if let Some(connection) = state.connections.get_mut(&id) {
        connection.closed = true;
        for cancel in connection.running.values() {
            cancel.store(true, Ordering::Relaxed);
        }
    }
    for pi in state.pis.values_mut() {
        if pi.shown_by == Some(id) {
            pi.shown_by = None;
            pi.idle_since = Instant::now();
        }
    }
    drop(state);
    daemon.changed.notify_all();
    let _ = writing.join();
    daemon.lock().connections.remove(&id);
    daemon.changed.notify_all();
}

/// Writes the replies and the output of the pi processes this connection
/// shows, taking turns so a chatty pi does not hold up the others.
fn write_frames(daemon: &Daemon, id: u64, mut stream: UnixStream) {
    loop {
        let mut batch = String::new();
        let mut told = Vec::new();
        {
            let mut state = daemon.lock();
            loop {
                let State {
                    connections, pis, ..
                } = &mut *state;
                let Some(connection) = connections.get_mut(&id).filter(|open| !open.closed) else {
                    return;
                };
                for reply in connection.replies.drain(..) {
                    batch.push_str(&reply);
                }
                let shown = pis.values().filter(|pi| pi.shown_by == Some(id)).count();
                let share = BATCH_BYTES / shown.max(1);
                for (number, pi) in pis.iter_mut().filter(|(_, pi)| pi.shown_by == Some(id)) {
                    let mut written = 0;
                    let sent = pi.sent;
                    for (line_number, line) in
                        pi.output.iter().skip_while(|(line, _)| *line <= sent)
                    {
                        if written > share {
                            break;
                        }
                        let frame = Frame::Output {
                            pi: *number,
                            number: *line_number,
                            line,
                        };
                        batch.push_str(&frame.to_line());
                        written += line.len();
                        pi.sent = *line_number;
                    }
                    if pi.sent == pi.newest
                        && let Some(details) = &pi.ended
                    {
                        let details = details.to_string();
                        batch.push_str(
                            &Frame::Ended {
                                pi: *number,
                                details: &details,
                            }
                            .to_line(),
                        );
                        told.push(*number);
                    }
                }
                // The app knows how it ended; nothing is left to say.
                for pi in told.drain(..) {
                    pis.remove(&pi);
                }
                let overview = overview(pis);
                if overview != connection.overview {
                    batch.push_str(&Frame::Overview(&overview).to_line());
                    connection.overview = overview;
                }
                if !batch.is_empty() {
                    break;
                }
                state = daemon.wait(state);
            }
        }
        // Lines that wait to be read from pi may go on now.
        daemon.changed.notify_all();
        if stream.write_all(batch.as_bytes()).is_err() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
            return;
        }
    }
}

/// What an app shows about the sessions it has not opened.
fn overview(pis: &BTreeMap<u64, Pi>) -> String {
    let pis: Vec<Value> = pis
        .values()
        .filter(|pi| pi.ended.is_none() && pi.input.is_some() && pi.session.is_some())
        .map(|pi| {
            json!({
                "session": pi.session,
                "running": pi.running,
                "asks": !pi.questions.is_empty(),
            })
        })
        .collect();
    Value::Array(pis).to_string()
}

fn input_arrived(daemon: &Daemon, connection: u64, id: u64, number: u64, line: &str) {
    let mut state = daemon.lock();
    let Some(pi) = state.pis.get_mut(&id) else {
        return;
    };
    // Only the connection that shows a pi talks to it.
    if pi.shown_by != Some(connection) {
        return;
    }
    // A number that skips one means lines are missing: not acknowledged, the
    // app sends again from the last acknowledged one.
    if number == pi.accepted + 1 {
        pi.accepted = number;
        pi.idle_since = Instant::now();
        pi.answered(line);
        if let Some(input) = &pi.input {
            let _ = input.send(line.to_string());
        }
    }
    let received = Frame::Received {
        pi: id,
        number: pi.accepted,
    };
    state.reply(connection, &received);
    drop(state);
    daemon.changed.notify_all();
}

fn request_arrived(daemon: &Arc<Daemon>, connection: u64, request: &str) {
    let Ok(request) = serde_json::from_str::<Value>(request) else {
        return;
    };
    let Some(id) = request["id"].as_u64() else {
        return;
    };
    let method = request["method"].as_str().unwrap_or_default().to_string();
    let params = request["params"].clone();
    // These only touch the state: no thread, and never behind slow requests.
    let quick = match method.as_str() {
        "hello" => Some(Ok(hello(daemon))),
        "pi.list" => Some(Ok(list(daemon))),
        "pi.attach" => match attach(daemon, connection, id, &params) {
            Ok(()) => return,
            Err(failure) => Some(Err(failure)),
        },
        "pi.stop" => Some(stop(daemon, &params)),
        "pi.leave" => Some(leave(daemon, connection, &params)),
        "cancel" => {
            let state = daemon.lock();
            if let Some(cancel) = params["id"].as_u64().and_then(|id| {
                state
                    .connections
                    .get(&connection)
                    .and_then(|connection| connection.running.get(&id))
            }) {
                cancel.store(true, Ordering::Relaxed);
            }
            Some(Ok(json!({})))
        }
        "shutdown" => Some(shut_down(daemon, connection)),
        _ => None,
    };
    if let Some(answer) = quick {
        respond(daemon, connection, id, answer);
        return;
    }

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut state = daemon.lock();
        // Reading stops while enough requests run: the pipe fills and the
        // app waits instead of the server starting threads without end.
        while state
            .connections
            .get(&connection)
            .is_some_and(|connection| connection.busy >= PARALLEL_REQUESTS)
        {
            state = daemon.wait(state);
        }
        let Some(connection) = state.connections.get_mut(&connection) else {
            return;
        };
        connection.busy += 1;
        connection.running.insert(id, cancel.clone());
    }
    let daemon = daemon.clone();
    thread::spawn(move || {
        let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if method == "pi.start" {
                start(&daemon, connection, id, &params).map(|()| None)
            } else if method == "fs.trash" {
                close_session(&daemon, &params)?;
                files::answer(&method, &params, &cancel).map(Some)
            } else {
                files::answer(&method, &params, &cancel).map(Some)
            }
        }))
        .unwrap_or_else(|_| Err(Failure::new("internal", "the request crashed")));
        {
            let mut state = daemon.lock();
            if let Some(connection) = state.connections.get_mut(&connection) {
                connection.busy -= 1;
                connection.running.remove(&id);
            }
        }
        match answer {
            // Answered already, before the first line of that pi.
            Ok(None) => {}
            Ok(Some(value)) => respond(&daemon, connection, id, Ok(value)),
            Err(failure) => respond(&daemon, connection, id, Err(failure)),
        }
    });
}

/// Why a request failed: a code for the app and a text for the person.
#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
}

impl Failure {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        let code = match error.kind() {
            std::io::ErrorKind::NotFound => "not_found",
            std::io::ErrorKind::PermissionDenied => "denied",
            _ => "io",
        };
        Self::new(code, error.to_string())
    }
}

fn respond(daemon: &Daemon, connection: u64, id: u64, answer: Result<Value, Failure>) {
    let answer = match answer {
        Ok(value) => json!({ "id": id, "ok": value }),
        Err(failure) => json!({ "id": id, "error": failure.message, "code": failure.code }),
    };
    daemon
        .lock()
        .reply(connection, &Frame::Response(&answer.to_string()));
    daemon.changed.notify_all();
}

fn hello(daemon: &Daemon) -> Value {
    json!({
        "version": VERSION,
        "protocol": PROTOCOL,
        "home": std::env::var("HOME").ok(),
        "path": std::env::var("PATH").ok(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "pis": list(daemon)["pis"],
    })
}

fn list(daemon: &Daemon) -> Value {
    let state = daemon.lock();
    let mut pis: Vec<Value> = state.pis.iter().map(|(id, pi)| pi.describe(*id)).collect();
    drop(state);
    for pi in &mut pis {
        pi["saved"] = is_saved(pi["session"].as_str()).into();
    }
    json!({ "pis": pis })
}

/// pi writes the file of a session with its first messages. Without one there
/// is nothing to come back to.
fn is_saved(session: Option<&str>) -> bool {
    session.is_some_and(|session| std::path::Path::new(session).exists())
}

/// Ends the daemon so a newer version can take over. Idle pi processes end
/// with it, their sessions are saved. Refused while one works, asks or is on
/// a screen: replacing the program must never cost anyone their work.
fn shut_down(daemon: &Arc<Daemon>, connection: u64) -> Result<Value, Failure> {
    let idle: Vec<u64> = {
        let state = daemon.lock();
        let alive = || state.pis.iter().filter(|(_, pi)| pi.ended.is_none());
        let in_use = alive().any(|(_, pi)| {
            pi.running
                || !pi.questions.is_empty()
                || pi.shown_by.is_some_and(|other| other != connection)
        });
        if in_use {
            return Err(Failure::new("busy", "pi is still working here"));
        }
        alive().map(|(id, _)| *id).collect()
    };
    // The socket goes first, so a new daemon can bind while this one ends.
    let _ = std::fs::remove_file(&daemon.socket);
    for id in idle {
        stop_pi(daemon, id);
    }
    let daemon = daemon.clone();
    thread::spawn(move || {
        let deadline = Instant::now() + daemon.limits.grace + Duration::from_secs(2);
        while Instant::now() < deadline && daemon.lock().pis.values().any(|pi| pi.ended.is_none()) {
            thread::sleep(Duration::from_millis(20));
        }
        // Time for the answer to be written.
        thread::sleep(Duration::from_millis(200));
        std::process::exit(0);
    });
    Ok(json!({}))
}

fn text_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|text| text.as_str().map(str::to_string))
        .collect()
}

/// Starts pi, or hands over the one that already has the session open: a
/// session must never have two writers. Answers `request` itself, like
/// `attach`.
fn start(
    daemon: &Arc<Daemon>,
    connection: u64,
    request: u64,
    params: &Value,
) -> Result<(), Failure> {
    let session = params["session"].as_str().map(str::to_string);
    let key = params["key"].as_str().map(str::to_string);
    let held = {
        let mut state = daemon.lock();
        loop {
            let same = state.pis.iter().find(|(_, pi)| {
                pi.ended.is_none()
                    && ((key.is_some() && pi.key == key)
                        || (session.is_some() && pi.session == session))
            });
            match same {
                None => break None,
                Some((id, pi)) if pi.input.is_some() => break Some(*id),
                // It is closing (a reload): let it finish writing first.
                Some(_) => state = daemon.wait(state),
            }
        }
    };
    if let Some(id) = held {
        return attach(daemon, connection, request, &json!({ "pi": id }));
    }
    let cwd = files::path(&params["cwd"])?;
    if !cwd.is_dir() {
        return Err(Failure::new(
            "not_found",
            format!("{}: no such folder", cwd.display()),
        ));
    }
    let program = files::path(&params["program"])?;
    let mut command = Command::new(&program);
    command
        .args(text_list(&params["args"]))
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Its own group, so stopping it reaches the commands it runs.
        .process_group(0);
    files::set_environment(&mut command, &program, &params["env"]);
    let mut child = command
        .spawn()
        .map_err(|error| Failure::new("spawn", format!("{}: {error}", program.display())))?;
    let (Some(stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err(Failure::new("spawn", "no pipes to the process"));
    };
    let child = Arc::new(Mutex::new(child));
    let (input, lines) = mpsc::channel::<String>();
    thread::spawn(move || {
        let mut stdin = stdin;
        for line in lines {
            let written = stdin
                .write_all(line.as_bytes())
                .and_then(|()| stdin.write_all(b"\n"))
                .and_then(|()| stdin.flush());
            if written.is_err() {
                return;
            }
        }
        // The sender is gone: a closed stdin asks pi to shut down.
    });
    let id = {
        let mut state = daemon.lock();
        let id = state.next_id();
        state.unused_since = None;
        // The app may be gone already; then nobody shows this pi yet.
        let shown_by = state
            .connections
            .get(&connection)
            .is_some_and(|connection| !connection.closed)
            .then_some(connection);
        state.pis.insert(
            id,
            Pi {
                key,
                cwd: cwd.display().to_string(),
                session,
                input: Some(input),
                child: child.clone(),
                output: VecDeque::new(),
                output_bytes: 0,
                newest: 0,
                shown_by,
                sent: 0,
                accepted: 0,
                running: false,
                questions: Vec::new(),
                answer: Vec::new(),
                answer_bytes: 0,
                ended: None,
                closed: false,
                idle_since: Instant::now(),
            },
        );
        let answer = json!({ "id": request, "ok": {
            "pi": id, "accepted": 0, "newest": 0, "existing": false, "current": [],
        } });
        state.reply(connection, &Frame::Response(&answer.to_string()));
        id
    };
    daemon.changed.notify_all();
    let errors = thread::spawn(move || last_lines(stderr));
    let daemon = daemon.clone();
    thread::spawn(move || {
        read_output(&daemon, id, stdout);
        let status = child
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .wait();
        // A command pi left running can hold stderr open for long; the last
        // words of pi itself are there by now.
        let mut stderr = String::new();
        for _ in 0..10 {
            if errors.is_finished() {
                stderr = errors.join().unwrap_or_default();
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let status = status.map_or(
            Value::Null,
            |status| json!({ "code": status.code(), "signal": status.signal() }),
        );
        let mut state = daemon.lock();
        if let Some(pi) = state.pis.get_mut(&id) {
            pi.input = None;
            pi.running = false;
            pi.questions.clear();
            pi.answer.clear();
            pi.idle_since = Instant::now();
            pi.ended = Some(json!({ "reason": "exited", "status": status, "stderr": stderr }));
        }
        drop(state);
        daemon.changed.notify_all();
    });
    Ok(())
}

fn last_lines(stderr: impl Read) -> String {
    let mut tail: VecDeque<String> = VecDeque::new();
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if tail.len() == STDERR_TAIL_LINES {
            tail.pop_front();
        }
        tail.push_back(String::from_utf8_lossy(&line).trim_end().to_string());
    }
    Vec::from(tail).join("\n")
}

fn read_output(daemon: &Daemon, id: u64, stdout: impl Read) {
    let mut reader = BufReader::with_capacity(64 * 1024, stdout);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match reader.read_until(b'\n', &mut bytes) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        while matches!(bytes.last(), Some(b'\n' | b'\r')) {
            bytes.pop();
        }
        if bytes.is_empty() {
            continue;
        }
        let line = String::from_utf8_lossy(&bytes).into_owned();
        let mut state = daemon.lock();
        // The app is behind: stop reading, so pi slows down instead of the
        // server filling its memory. Nobody there: keep the newest lines.
        while state
            .pis
            .get(&id)
            .is_some_and(|pi| pi.shown_by.is_some() && pi.unsent_bytes() > daemon.limits.kept_bytes)
        {
            state = daemon.wait(state);
        }
        let Some(pi) = state.pis.get_mut(&id) else {
            return;
        };
        pi.look_into(&line);
        pi.newest += 1;
        pi.output_bytes += line.len();
        pi.output.push_back((pi.newest, line));
        pi.trim(daemon.limits.kept_bytes);
        drop(state);
        daemon.changed.notify_all();
    }
}

/// Shows a pi on this connection. `from` is the last output line the app has;
/// without it the app starts over (it was restarted) and gets only what
/// happens from now on, with the questions that still wait.
///
/// The answer to `request` is queued under the same lock: a line of this pi
/// that went out before it would reach an app that does not know the pi yet.
fn attach(daemon: &Daemon, connection: u64, request: u64, params: &Value) -> Result<(), Failure> {
    let id = params["pi"].as_u64().unwrap_or_default();
    let mut state = daemon.lock();
    let Some(pi) = state.pis.get_mut(&id) else {
        return Err(Failure::new("gone", "that pi is not running any more"));
    };
    let first_kept = pi.output.front().map_or(pi.newest + 1, |(first, _)| *first);
    let from = params["from"].as_u64();
    let missed = match from {
        // Lines in between were dropped, or the app speaks of another pi.
        Some(from) => from + 1 < first_kept || from > pi.newest,
        None => true,
    };
    pi.sent = match from {
        Some(from) if !missed => {
            pi.acknowledge(from);
            from
        }
        _ => {
            pi.output.clear();
            pi.output_bytes = 0;
            pi.newest
        }
    };
    let before = pi.shown_by.replace(connection);
    pi.idle_since = Instant::now();
    let mut answer = pi.describe(id);
    answer["accepted"] = pi.accepted.into();
    answer["newest"] = pi.sent.into();
    answer["existing"] = true.into();
    answer["missed"] = missed.into();
    // What the app cannot read from the session file.
    let mut current: Vec<&String> = Vec::new();
    if missed {
        current.extend(&pi.answer);
        current.extend(pi.questions.iter().map(|(_, line)| line));
    }
    answer["current"] = current
        .iter()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect::<Vec<_>>()
        .into();
    if let Some(before) = before
        && before != connection
    {
        let details = json!({ "reason": "taken" }).to_string();
        state.reply(
            before,
            &Frame::Ended {
                pi: id,
                details: &details,
            },
        );
    }
    let answer = json!({ "id": request, "ok": answer });
    state.reply(connection, &Frame::Response(&answer.to_string()));
    drop(state);
    daemon.changed.notify_all();
    Ok(())
}

fn stop(daemon: &Daemon, params: &Value) -> Result<Value, Failure> {
    let id = params["pi"].as_u64().unwrap_or_default();
    if let Some(pi) = daemon.lock().pis.get_mut(&id) {
        pi.closed = true;
    }
    stop_pi(daemon, id);
    Ok(json!({}))
}

/// The app looks away but does not close the session.
fn leave(daemon: &Daemon, connection: u64, params: &Value) -> Result<Value, Failure> {
    let id = params["pi"].as_u64().unwrap_or_default();
    if let Some(pi) = daemon.lock().pis.get_mut(&id)
        && pi.shown_by == Some(connection)
    {
        pi.shown_by = None;
        pi.idle_since = Instant::now();
    }
    Ok(json!({}))
}

/// Before a session file goes to the trash: no pi may write it any more, and
/// one that works keeps its session.
fn close_session(daemon: &Daemon, params: &Value) -> Result<(), Failure> {
    let session = params["path"].as_str();
    let mut state = daemon.lock();
    loop {
        let holder = state
            .pis
            .iter()
            .find(|(_, pi)| pi.ended.is_none() && pi.session.as_deref() == session)
            .map(|(id, pi)| (*id, pi.running, pi.input.is_some()));
        match holder {
            None => return Ok(()),
            Some((_, true, true)) => {
                return Err(Failure::new("busy", "pi is working in this session"));
            }
            Some((id, _, true)) => {
                drop(state);
                stop_pi(daemon, id);
                state = daemon.lock();
            }
            Some((_, _, false)) => state = daemon.wait(state),
        }
    }
}

/// Closes pi's stdin, which asks it to finish, and kills it with everything
/// it started when it does not.
fn stop_pi(daemon: &Daemon, id: u64) {
    let child = {
        let mut state = daemon.lock();
        let Some(pi) = state.pis.get_mut(&id) else {
            return;
        };
        pi.input = None;
        pi.child.clone()
    };
    let grace = daemon.limits.grace;
    thread::spawn(move || {
        let deadline = Instant::now() + grace;
        loop {
            let mut child = child
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            match child.try_wait() {
                Ok(None) if Instant::now() < deadline => {}
                Ok(None) => {
                    let group = child.id() as libc::pid_t;
                    // SAFETY: plain system call; the child has not been
                    // waited for, so its id still names its group.
                    unsafe { libc::kill(-group, libc::SIGKILL) };
                    return;
                }
                _ => return,
            }
            drop(child);
            thread::sleep(Duration::from_millis(50));
        }
    });
}

/// Stops new sessions that were left empty, and the daemon when it has
/// nothing to keep. A pi with a session is never stopped for being idle: it
/// may wait for a schedule, a timer or the person. Sleeps in between, so an
/// idle server wakes this up twice a minute and nothing else.
fn tidy_up(daemon: &Daemon) {
    let limits = daemon.limits;
    let pause = (limits.idle_pi.min(limits.idle_daemon) / 4)
        .clamp(Duration::from_millis(50), Duration::from_secs(30));
    loop {
        thread::sleep(pause);
        let mut idle = Vec::new();
        {
            let mut state = daemon.lock();
            state.pis.retain(|_, pi| {
                pi.ended.is_none()
                    || pi.shown_by.is_some()
                    || (!pi.closed && pi.idle_since.elapsed() < limits.idle_pi)
            });
            for (id, pi) in &state.pis {
                if pi.ended.is_none()
                    && pi.input.is_some()
                    && pi.shown_by.is_none()
                    && !pi.running
                    && pi.questions.is_empty()
                    && pi.idle_since.elapsed() >= limits.idle_pi
                {
                    idle.push((*id, pi.session.clone()));
                }
            }
            let used = !state.connections.is_empty() || !state.pis.is_empty();
            if used {
                state.unused_since = None;
            } else {
                let since = *state.unused_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= limits.idle_daemon {
                    let _ = std::fs::remove_file(&daemon.socket);
                    std::process::exit(0);
                }
            }
        }
        for (id, session) in idle {
            if !is_saved(session.as_deref()) {
                stop_pi(daemon, id);
            }
        }
    }
}

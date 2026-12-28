//! The real program with a stand-in for pi: what happens to the work when
//! the connection goes away is the reason the host exists.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use pi_gpui_host::protocol::Frame;
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(20);

/// Reads commands like pi, writes what it got to `got`, and answers.
const FAKE_PI: &str = r#"#!/bin/sh
echo "$$" > "$DIR/pid"
[ -n "$SESSION" ] && echo '{"type":"response","command":"get_state","data":{"sessionFile":"'$SESSION'"}}'
while read -r line; do
  echo "$line" >> "$DIR/got"
  case "$line" in
    *work*) echo '{"type":"agent_start"}'; n=1
      while [ $n -le 20 ]; do echo '{"type":"step","n":'$n'}'; n=$((n+1)); sleep 0.05; done
      echo '{"type":"agent_settled"}';;
    *talk*) echo '{"type":"message_start","message":{"role":"user"}}'
      echo '{"type":"message_update","n":0}'
      echo '{"type":"message_start","message":{"role":"assistant"}}'
      echo '{"type":"message_update","n":1}'; echo '{"type":"message_update","n":2}';;
    *quiet*) echo '{"type":"message_end","message":{"role":"assistant"}}';;
    *long*) echo '{"type":"agent_start"}';;
    *burst*) awk 'BEGIN { for (i = 1; i <= 4000; i++) printf "{\"type\":\"step\",\"n\":%d,\"pad\":\"%0200d\"}\n", i, 0 }';;
    *ask*) echo '{"type":"extension_ui_request","id":"q1","method":"confirm","title":"Sure?"}'
      echo '{"type":"extension_ui_request","id":"n1","method":"notify","message":"hi"}';;
    *hang*) trap '' TERM; sleep 300 & echo $! > "$DIR/child"; wait; sleep 300;;
    *fail*) echo "it broke" >&2; exit 3;;
  esac
done
"#;

struct Server {
    directory: PathBuf,
    settings: Vec<(&'static str, String)>,
}

impl Server {
    fn new(settings: &[(&'static str, u64)]) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        // Short: a socket path has room for about 100 characters.
        let directory = PathBuf::from(format!(
            "/tmp/pgh-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(directory.join("project")).unwrap();
        let directory = directory.canonicalize().unwrap();
        let pi = directory.join("pi");
        std::fs::write(&pi, FAKE_PI).unwrap();
        std::fs::set_permissions(&pi, std::fs::Permissions::from_mode(0o755)).unwrap();
        Self {
            directory,
            settings: settings
                .iter()
                .map(|(name, value)| (*name, value.to_string()))
                .collect(),
        }
    }

    fn connect(&self) -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_pi-gpui-host"))
            .arg("connect")
            .env("HOME", &self.directory)
            .env("SHELL", "/bin/sh")
            .env("PI_GPUI_HOST_DIR", self.directory.join("h"))
            // So no daemon outlives its test by long.
            .env("PI_GPUI_HOST_IDLE_DAEMON_MS", "2000")
            .env("PI_GPUI_HOST_IDLE_PI_MS", "4000")
            .envs(self.settings.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (sender, lines) = channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    return;
                }
            }
        });
        let greeting = lines.recv_timeout(WAIT).expect("a greeting");
        assert!(greeting.starts_with("pi-gpui-host 1 "), "{greeting}");
        Client {
            stdin: child.stdin.take(),
            child,
            lines,
            kept: Vec::new(),
            last_id: 0,
        }
    }

    fn pi(&self, session: Option<&str>) -> Value {
        json!({
            "program": self.directory.join("pi"),
            "cwd": self.directory.join("project"),
            "args": [],
            "session": session,
            "env": { "DIR": self.directory, "SESSION": session.unwrap_or_default() },
        })
    }

    fn got(&self) -> Vec<String> {
        std::fs::read_to_string(self.directory.join("got"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    fn number(&self, file: &str) -> i32 {
        until(|| {
            std::fs::read_to_string(self.directory.join(file))
                .ok()?
                .trim()
                .parse()
                .ok()
        })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = Command::new("pkill")
            .args(["-9", "-f", &format!("{}/", self.directory.display())])
            .status();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    /// Frames read while waiting for something else.
    kept: Vec<String>,
    last_id: u64,
}

impl Client {
    fn send(&mut self, frame: &Frame) {
        self.stdin
            .as_mut()
            .unwrap()
            .write_all(frame.to_line().as_bytes())
            .unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> u64 {
        self.last_id += 1;
        let request = json!({ "id": self.last_id, "method": method, "params": params });
        self.send(&Frame::Request(&request.to_string()));
        self.last_id
    }

    fn answer(&mut self, id: u64) -> Value {
        let line = self.find(|frame| match frame {
            Frame::Response(json) => {
                serde_json::from_str::<Value>(json).unwrap()["id"].as_u64() == Some(id)
            }
            _ => false,
        });
        serde_json::from_str(&line[2..]).unwrap()
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.request(method, params);
        let answer = self.answer(id);
        assert!(answer["error"].is_null(), "{method}: {answer}");
        answer["ok"].clone()
    }

    fn refused(&mut self, method: &str, params: Value) -> String {
        let id = self.request(method, params);
        let answer = self.answer(id);
        answer["code"].as_str().unwrap_or("accepted").to_string()
    }

    fn input(&mut self, pi: u64, number: u64, line: &str) {
        self.send(&Frame::Input { pi, number, line });
    }

    /// The first frame that fits; the others stay in order.
    fn find(&mut self, fits: impl Fn(&Frame) -> bool) -> String {
        let deadline = Instant::now() + WAIT;
        let mut position = 0;
        loop {
            while position < self.kept.len() {
                if Frame::parse(&self.kept[position]).is_some_and(|frame| fits(&frame)) {
                    return self.kept.remove(position);
                }
                position += 1;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => self.kept.push(line),
                Err(_) => panic!("nothing fits among {:?}", self.kept),
            }
        }
    }

    /// Output lines of `pi` up to and with the first one containing `text`.
    fn output_until(&mut self, pi: u64, text: &str) -> Vec<(u64, String)> {
        let mut found = Vec::new();
        loop {
            let line =
                self.find(|frame| matches!(frame, Frame::Output { pi: from, .. } if *from == pi));
            let Some(Frame::Output { number, line, .. }) = Frame::parse(&line) else {
                unreachable!()
            };
            found.push((number, line.to_string()));
            if line.contains(text) {
                return found;
            }
        }
    }

    /// The network goes away: no goodbye.
    fn cut(mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn until<T>(mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(Instant::now() < deadline, "waited too long");
        thread::sleep(Duration::from_millis(20));
    }
}

fn alive(pid: i32) -> bool {
    let output = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&output.stdout).trim().to_string();
    !state.is_empty() && !state.starts_with('Z')
}

#[test]
fn work_goes_on_while_the_app_is_away() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(Some("/s/a.jsonl")))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"work"}"#);
    let before = client.output_until(pi, "\"n\":4}");
    let last = before.last().unwrap().0;
    client.cut();

    // Everything between the cut and now arrives once and in order.
    thread::sleep(Duration::from_millis(300));
    let mut client = server.connect();
    let shown = client.ask("pi.attach", json!({ "pi": pi, "from": last }));
    assert_eq!(shown["missed"], false);
    assert_eq!(shown["accepted"], 1);
    assert_eq!(shown["session"], "/s/a.jsonl");
    let after = client.output_until(pi, "agent_settled");
    let numbers: Vec<u64> = before
        .iter()
        .chain(&after)
        .map(|(number, _)| *number)
        .collect();
    assert_eq!(numbers, (1..=numbers.len() as u64).collect::<Vec<_>>());
    let steps = before
        .iter()
        .chain(&after)
        .filter(|(_, line)| line.contains("step"))
        .count();
    assert_eq!(steps, 20);
}

#[test]
fn a_line_sent_twice_reaches_pi_once() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"first"}"#);
    // The acknowledgement got lost, so the app sends again, with the next one.
    client.input(pi, 1, r#"{"type":"first"}"#);
    client.input(pi, 2, r#"{"type":"second"}"#);
    // Four is missing its predecessor and must wait.
    client.input(pi, 4, r#"{"type":"fourth"}"#);
    client.input(pi, 3, r#"{"type":"third"}"#);
    client.input(pi, 4, r#"{"type":"fourth"}"#);
    client.find(|frame| *frame == Frame::Received { pi, number: 4 });
    let got = until(|| Some(server.got()).filter(|got| got.len() >= 4));
    let kinds: Vec<&str> = got.iter().map(|line| &line[9..line.len() - 2]).collect();
    assert_eq!(kinds, ["first", "second", "third", "fourth"]);
}

#[test]
fn output_nobody_could_keep_is_reported_as_missed() {
    let server = Server::new(&[("PI_GPUI_HOST_KEPT_BYTES", 50_000)]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"long"}"#);
    client.output_until(pi, "agent_start");
    client.input(pi, 2, r#"{"type":"nothing"}"#);
    client.find(|frame| *frame == Frame::Received { pi, number: 2 });
    client.input(pi, 3, r#"{"type":"burst"}"#);
    client.find(|frame| *frame == Frame::Received { pi, number: 3 });
    client.cut();
    thread::sleep(Duration::from_millis(1500));

    let mut client = server.connect();
    let shown = client.ask("pi.attach", json!({ "pi": pi, "from": 1 }));
    assert_eq!(shown["missed"], true);
    assert_eq!(shown["running"], true);
    // From here on it is a normal stream again.
    client.input(pi, 4, r#"{"type":"ask"}"#);
    client.output_until(pi, "extension_ui_request");
}

#[test]
fn a_slow_app_gets_every_line() {
    let server = Server::new(&[("PI_GPUI_HOST_KEPT_BYTES", 50_000)]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"burst"}"#);
    let lines = client.output_until(pi, "\"n\":4000,");
    assert_eq!(lines.len(), 4000);
}

#[test]
fn a_session_has_one_pi_and_one_window() {
    let server = Server::new(&[]);
    let mut first = server.connect();
    let pi = first.ask("pi.start", server.pi(Some("/s/one.jsonl")))["pi"]
        .as_u64()
        .unwrap();
    let mut second = server.connect();
    let shown = second.ask("pi.start", server.pi(Some("/s/one.jsonl")));
    assert_eq!(shown["pi"].as_u64(), Some(pi));
    assert_eq!(shown["existing"], true);
    let ended = first.find(|frame| matches!(frame, Frame::Ended { .. }));
    assert!(ended.contains("taken"), "{ended}");
    // The first window has nothing to say to this pi any more.
    first.input(pi, 1, r#"{"type":"from the first"}"#);
    second.input(pi, 1, r#"{"type":"from the second"}"#);
    second.find(|frame| *frame == Frame::Received { pi, number: 1 });
    let got = until(|| Some(server.got()).filter(|got| !got.is_empty()));
    assert_eq!(got, [r#"{"type":"from the second"}"#]);
}

#[test]
fn a_reload_waits_for_the_old_pi() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let start = server.pi(Some("/s/r.jsonl"));
    let old = client.ask("pi.start", start.clone())["pi"]
        .as_u64()
        .unwrap();
    let pid = server.number("pid");
    client.request("pi.stop", json!({ "pi": old }));
    let shown = client.ask("pi.start", start);
    assert_eq!(shown["existing"], false);
    assert_ne!(shown["pi"].as_u64(), Some(old));
    assert!(!alive(pid));
}

#[test]
fn a_new_app_gets_the_answer_in_progress() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"talk"}"#);
    client.output_until(pi, "\"n\":2}");
    client.cut();
    let mut client = server.connect();
    let shown = client.ask("pi.attach", json!({ "pi": pi }));
    let kinds: Vec<&Value> = shown["current"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| &line["n"])
        .collect();
    assert_eq!(kinds, [&Value::Null, &json!(1), &json!(2)]);
    client.input(pi, 2, r#"{"type":"quiet"}"#);
    client.output_until(pi, "message_end");
    assert_eq!(
        client.ask("pi.attach", json!({ "pi": pi }))["current"],
        json!([])
    );
}

/// An extension may ask something the moment pi starts.
#[test]
fn the_answer_to_a_start_comes_before_its_output() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    for number in 0..20 {
        let session = format!("/s/{number}.jsonl");
        let id = client.request("pi.start", server.pi(Some(&session)));
        let first = client.find(|frame| match frame {
            Frame::Response(_) => true,
            Frame::Output { line, .. } => line.contains(&session),
            _ => false,
        });
        assert!(first.starts_with(&format!("R {{\"id\":{id},")), "{first}");
        client.find(|frame| matches!(frame, Frame::Output { .. }));
    }
}

#[test]
fn every_app_sees_what_the_sessions_do() {
    let server = Server::new(&[]);
    let mut worker = server.connect();
    let mut watcher = server.connect();
    let sees = |client: &mut Client, running: bool, asks: bool| {
        client.find(|frame| {
            let Frame::Overview(json) = frame else {
                return false;
            };
            let pis: Value = serde_json::from_str(json).unwrap();
            pis == json!([{ "session": "/s/o.jsonl", "running": running, "asks": asks }])
        });
    };
    let pi = worker.ask("pi.start", server.pi(Some("/s/o.jsonl")))["pi"]
        .as_u64()
        .unwrap();
    sees(&mut watcher, false, false);
    worker.input(pi, 1, r#"{"type":"work"}"#);
    sees(&mut watcher, true, false);
    sees(&mut watcher, false, false);
    worker.input(pi, 2, r#"{"type":"ask"}"#);
    sees(&mut watcher, false, true);
    // Looking away is not closing.
    worker.ask("pi.leave", json!({ "pi": pi }));
    assert_eq!(
        worker.ask("pi.list", json!({}))["pis"][0]["attached"],
        false
    );
    worker.ask("pi.stop", json!({ "pi": pi }));
    watcher.find(|frame| *frame == Frame::Overview("[]"));
}

#[test]
fn a_session_in_use_does_not_go_to_the_trash() {
    let server = Server::new(&[]);
    let session = server.directory.join("w.jsonl");
    std::fs::write(&session, "").unwrap();
    let name = session.to_str().unwrap();
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(Some(name)))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"long"}"#);
    client.output_until(pi, "agent_start");
    assert_eq!(client.refused("fs.trash", json!({ "path": name })), "busy");
    assert!(session.exists());
    client.input(pi, 2, r#"{"type":"work"}"#);
    client.output_until(pi, "agent_settled");
    let pid = server.number("pid");
    client.ask("fs.trash", json!({ "path": name }));
    assert!(!session.exists() && !alive(pid));
}

#[test]
fn the_same_start_twice_is_one_pi() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let mut start = server.pi(None);
    start["key"] = "k1".into();
    let first = client.ask("pi.start", start.clone())["pi"].as_u64();
    client.cut();
    let mut client = server.connect();
    let again = client.ask("pi.start", start);
    assert_eq!(again["pi"].as_u64(), first);
    assert_eq!(
        client.ask("pi.list", json!({}))["pis"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn two_starts_at_once_make_one_pi() {
    let server = Server::new(&[]);
    let mut first = server.connect();
    let mut second = server.connect();
    let start = server.pi(Some("/s/one.jsonl"));
    // Both ask before either reads an answer, so both reach the daemon.
    let one = first.request("pi.start", start.clone());
    let two = second.request("pi.start", start);
    let first_answer = first.answer(one);
    let second_answer = second.answer(two);
    assert!(first_answer["error"].is_null(), "{first_answer}");
    assert!(second_answer["error"].is_null(), "{second_answer}");
    let pi = first_answer["ok"]["pi"].as_u64().unwrap();
    assert_eq!(second_answer["ok"]["pi"].as_u64(), Some(pi));
    let existing = [
        first_answer["ok"]["existing"].as_bool(),
        second_answer["ok"]["existing"].as_bool(),
    ];
    assert!(existing.contains(&Some(false)), "{existing:?}");
    assert!(existing.contains(&Some(true)), "{existing:?}");
    let pis = first.ask("pi.list", json!({}))["pis"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(pis.len(), 1);
    assert_eq!(pis[0]["pi"].as_u64(), Some(pi));
}

#[test]
fn an_open_question_waits_for_the_app() {
    let server = Server::new(&[("PI_GPUI_HOST_IDLE_PI_MS", 300)]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"ask"}"#);
    client.output_until(pi, "notify");
    client.cut();
    // Much longer than an idle pi may live.
    thread::sleep(Duration::from_millis(1200));

    // The app was restarted: it does not know any numbers.
    let mut client = server.connect();
    let pis = client.ask("hello", json!({}))["pis"].clone();
    assert_eq!(pis[0]["questions"], 1);
    let shown = client.ask("pi.attach", json!({ "pi": pi }));
    assert_eq!(shown["current"].as_array().unwrap().len(), 1);
    assert_eq!(shown["current"][0]["id"], "q1");
    client.input(
        pi,
        2,
        r#"{"type":"extension_ui_response","id":"q1","confirmed":true}"#,
    );
    client.find(|frame| *frame == Frame::Received { pi, number: 2 });
    assert_eq!(client.ask("pi.list", json!({}))["pis"][0]["questions"], 0);
}

#[test]
fn closing_a_session_stops_what_it_started() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"hang"}"#);
    let (main, child) = (server.number("pid"), server.number("child"));
    assert!(alive(main) && alive(child));
    client.ask("pi.stop", json!({ "pi": pi }));
    until(|| (!alive(main) && !alive(child)).then_some(()));
    client.find(|frame| matches!(frame, Frame::Ended { .. }));
}

#[test]
fn a_pi_that_fails_says_why() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"fail"}"#);
    let ended = client.find(|frame| matches!(frame, Frame::Ended { .. }));
    let Some(Frame::Ended { details, .. }) = Frame::parse(&ended) else {
        unreachable!()
    };
    let details: Value = serde_json::from_str(details).unwrap();
    assert_eq!(details["reason"], "exited");
    assert_eq!(details["status"]["code"], 3);
    assert_eq!(details["stderr"], "it broke");
}

#[test]
fn an_idle_session_goes_on_without_the_app() {
    let server = Server::new(&[
        ("PI_GPUI_HOST_IDLE_PI_MS", 300),
        ("PI_GPUI_HOST_IDLE_DAEMON_MS", 300),
    ]);
    let session = server.directory.join("session.jsonl");
    std::fs::write(&session, "{}").unwrap();
    let session = session.display().to_string();
    let mut client = server.connect();
    client.ask("pi.start", server.pi(Some(&session)));
    let pid = server.number("pid");
    client.cut();
    // Many times longer than anything idle is kept.
    thread::sleep(Duration::from_millis(2500));
    assert!(alive(pid), "only a person stops a session");
    let mut client = server.connect();
    let pis = client.ask("pi.list", json!({}));
    assert_eq!(pis["pis"][0]["saved"], true);
    assert_eq!(server.number("pid"), pid);
    client.ask("pi.stop", json!({ "pi": pis["pis"][0]["pi"] }));
    until(|| (!alive(pid)).then_some(()));
}

#[test]
fn an_empty_session_ends_and_work_does_not() {
    let server = Server::new(&[
        ("PI_GPUI_HOST_IDLE_PI_MS", 400),
        ("PI_GPUI_HOST_IDLE_DAEMON_MS", 400),
    ]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(pi, 1, r#"{"type":"long"}"#);
    client.output_until(pi, "agent_start");
    let pid = server.number("pid");
    client.cut();
    thread::sleep(Duration::from_millis(1500));
    assert!(alive(pid), "a working pi must live on");

    let mut client = server.connect();
    client.ask("pi.stop", json!({ "pi": pi }));
    until(|| (!alive(pid)).then_some(()));
    std::fs::remove_file(server.directory.join("pid")).unwrap();
    let idle = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    client.input(idle, 1, r#"{"type":"nothing"}"#);
    client.find(|frame| {
        *frame
            == Frame::Received {
                pi: idle,
                number: 1,
            }
    });
    let pid = server.number("pid");
    // Idle, but on screen.
    thread::sleep(Duration::from_millis(1200));
    assert!(alive(pid), "a shown pi must live on");
    client.cut();
    until(|| (!alive(pid)).then_some(()));
    let socket = server.directory.join("h/host-p1.sock");
    until(|| (!socket.exists()).then_some(()));
}

#[test]
fn many_windows_start_one_daemon() {
    let server = Server::new(&[]);
    let mut clients: Vec<Client> = thread::scope(|scope| {
        let starting: Vec<_> = (0..6).map(|_| scope.spawn(|| server.connect())).collect();
        starting
            .into_iter()
            .map(|client| client.join().unwrap())
            .collect()
    });
    let pi = clients[0].ask("pi.start", server.pi(None))["pi"].as_u64();
    for client in &mut clients {
        assert_eq!(
            client.ask("pi.list", json!({}))["pis"][0]["pi"].as_u64(),
            pi
        );
    }
}

#[test]
fn a_crashed_daemon_is_replaced() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let answer = client.ask(
        "exec",
        json!({ "program": "/bin/sh", "args": ["-c", "ps -o ppid= -p $$"] }),
    );
    let daemon: i32 = answer["stdout"].as_str().unwrap().trim().parse().unwrap();
    Command::new("kill")
        .args(["-9", &daemon.to_string()])
        .status()
        .unwrap();
    // The connection ends by itself, so the app notices.
    until(|| client.child.try_wait().unwrap());
    let mut client = server.connect();
    assert_eq!(client.ask("hello", json!({}))["pis"], json!([]));
}

#[test]
fn a_daemon_is_replaced_only_when_nobody_needs_it() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    // On the screen of another app.
    let mut newer = server.connect();
    assert_eq!(newer.refused("shutdown", json!({})), "busy");
    client.input(pi, 1, r#"{"type":"long"}"#);
    client.output_until(pi, "agent_start");
    let pid = server.number("pid");
    client.cut();
    // Nobody looks, but it works.
    until(|| {
        let pis = newer.ask("pi.list", json!({}));
        (pis["pis"][0]["attached"] == false).then_some(())
    });
    assert_eq!(newer.refused("shutdown", json!({})), "busy");
    newer.ask("pi.attach", json!({ "pi": pi }));
    newer.input(pi, 2, r#"{"type":"work"}"#);
    newer.output_until(pi, "agent_settled");
    assert!(alive(pid));
    newer.ask("shutdown", json!({}));
    until(|| newer.child.try_wait().unwrap());
    assert!(!alive(pid));
    assert_eq!(server.connect().ask("hello", json!({}))["pis"], json!([]));
}

#[test]
fn slow_requests_do_not_hold_up_pi() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let pi = client.ask("pi.start", server.pi(None))["pi"]
        .as_u64()
        .unwrap();
    let slow = client.request("exec", json!({ "program": "/bin/sleep", "args": ["30"] }));
    let started = Instant::now();
    client.input(pi, 1, r#"{"type":"long"}"#);
    client.output_until(pi, "agent_start");
    client.ask("fs.stat", json!({ "path": "/" }));
    assert!(started.elapsed() < Duration::from_secs(5));
    client.ask("cancel", json!({ "id": slow }));
    assert_eq!(client.answer(slow)["code"], "cancelled");
}

#[test]
fn files_and_programs() {
    let server = Server::new(&[]);
    let mut client = server.connect();
    let project = server.directory.join("project");
    std::fs::write(project.join("ї file.txt"), "привіт\n").unwrap();
    std::fs::write(project.join("raw.bin"), [0u8, 255, 1]).unwrap();
    std::fs::create_dir(project.join("sub")).unwrap();
    std::os::unix::fs::symlink(project.join("sub"), project.join("linked")).unwrap();

    let listed = client.ask("fs.list", json!({ "path": project }));
    let mut names: Vec<(String, bool)> = listed["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (entry["name"].as_str().unwrap().into(), entry["dir"] == true))
        .collect();
    names.sort();
    let expected = [
        ("linked", true),
        ("raw.bin", false),
        ("sub", true),
        ("ї file.txt", false),
    ];
    assert_eq!(names, expected.map(|(name, dir)| (name.to_string(), dir)));

    let read = client.ask("fs.read", json!({ "path": "~/project/ї file.txt" }));
    assert_eq!(read["text"], "привіт\n");
    let read = client.ask("fs.read", json!({ "path": project.join("raw.bin") }));
    assert_eq!(read["base64"], "AP8B");
    assert_eq!(
        client.refused("fs.read", json!({ "path": project })),
        "not_a_file"
    );
    assert_eq!(
        client.refused("fs.read", json!({ "path": "/dev/zero" })),
        "not_a_file"
    );
    assert_eq!(
        client.refused("fs.read", json!({ "path": "a/b" })),
        "bad_path"
    );
    assert_eq!(
        client.refused("fs.stat", json!({ "path": project.join("no") })),
        "not_found"
    );
    assert_eq!(client.refused("fs.fly", json!({})), "unknown_method");

    let first = client.ask(
        "fs.put",
        json!({ "name": "../../a b.png", "base64": "cGk=" }),
    );
    let file = first["path"].as_str().unwrap().to_string();
    assert!(
        file.ends_with("/a b.png") && file.contains("/uploads/"),
        "{file}"
    );
    client.ask("fs.put", json!({ "path": file, "base64": "cGk=" }));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "pipi");
    let kept = json!({ "name": "x.ts", "base64": "cGk=", "keep": true });
    let once = client.ask("fs.put", kept.clone());
    assert_eq!(client.ask("fs.put", kept), once);
    assert_eq!(
        std::fs::read_to_string(once["path"].as_str().unwrap()).unwrap(),
        "pi"
    );
    let outside = project.join("raw.bin");
    assert_eq!(
        client.refused("fs.put", json!({ "path": outside, "base64": "cGk=" })),
        "denied"
    );

    let run = client.ask(
        "exec",
        json!({ "program": "sh", "args": ["-c", "pwd; echo $X; exit 4"], "cwd": project, "env": { "X": "y z" } }),
    );
    assert_eq!(run["code"], 4);
    assert_eq!(run["stdout"], format!("{}\ny z\n", project.display()));
    let late = json!({ "program": "sleep", "args": ["9"], "timeout": 100 });
    assert_eq!(client.refused("exec", late), "timeout");
    assert_eq!(
        client.refused("exec", json!({ "program": "no-such-program" })),
        "not_found"
    );
}

#[test]
fn sessions_are_listed_searched_and_trashed() {
    let server = Server::new(&[]);
    let project = server.directory.join("project");
    let write = |folder: &Path, name: &str, text: &str| {
        std::fs::create_dir_all(folder).unwrap();
        let header = json!({ "type": "session", "cwd": project });
        let message = json!({ "type": "message", "message": { "role": "user", "content": text } });
        std::fs::write(folder.join(name), format!("{header}\n{message}\n")).unwrap();
        folder.join(name)
    };
    let default = write(
        &server.directory.join(".pi/agent/sessions"),
        "a.jsonl",
        "fix the parser",
    );
    write(
        &server.directory.join(".pi2/agent/sessions"),
        "b.jsonl",
        "write the docs",
    );

    let mut client = server.connect();
    let params = json!({
        "workspaces": [project], "launches": [{ "agent_dir": "~/.pi2/agent" }], "limit": 10,
    });
    let listed = client.ask("sessions.list", params.clone());
    let mut titles: Vec<&str> = listed["workspaces"][0]["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|session| session["title"].as_str().unwrap())
        .collect();
    titles.sort_unstable();
    assert_eq!(titles, ["fix the parser", "write the docs"]);

    let mut query = params.clone();
    query["text"] = "PARSER".into();
    let found = client.ask("sessions.search", query);
    assert_eq!(found["matches"], 1);
    assert_eq!(found["sessions"][0]["hits"][0]["ranges"], json!([[8, 14]]));

    assert_eq!(
        client.refused("fs.trash", json!({ "path": project })),
        "denied"
    );
    client.ask("fs.trash", json!({ "path": default }));
    assert!(!default.exists());
    let left = client.ask("sessions.list", params);
    assert_eq!(
        left["workspaces"][0]["sessions"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn only_the_user_can_reach_the_socket() {
    let server = Server::new(&[]);
    std::fs::create_dir(server.directory.join("h")).unwrap();
    let loose = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(server.directory.join("h"), loose).unwrap();
    let _client = server.connect();
    let mode = |path: &str| {
        let metadata = std::fs::metadata(server.directory.join(path)).unwrap();
        metadata.permissions().mode() & 0o777
    };
    assert_eq!(mode("h"), 0o700);
    assert_eq!(mode("h/host-p1.sock"), 0o600);
}

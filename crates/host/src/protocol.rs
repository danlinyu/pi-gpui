//! Lines between the app and the host, over ssh's stdin and stdout.
//!
//! One connection carries everything: requests and the streams of all pi
//! processes. A frame is one line, its first letter says what it is. pi's own
//! JSON goes through untouched, so it is neither parsed nor escaped twice.
//!
//! | Frame | Direction | Meaning |
//! |---|---|---|
//! | `Q {json}` | app → host | a request: `id`, `method`, `params` |
//! | `R {json}` | host → app | its answer: `id` and `ok`, or `error` with `code` |
//! | `I <pi> <n> <line>` | app → host | line `n` for pi's stdin |
//! | `O <pi> <n> <line>` | host → app | line `n` of pi's stdout |
//! | `A <pi> <n>` | both | lines up to `n` have arrived |
//! | `S [json]` | host → app | every pi there and what it does, after each change |
//! | `E <pi> {json}` | host → app | that pi is gone: `reason` `exited` (`status`, `stderr`) or `taken` |
//!
//! The numbers make a lost connection harmless. The app sends lines again
//! until they are acknowledged, and the host ignores numbers it already
//! passed on, so pi never gets a prompt twice.

/// Part of the socket's name. Raised only when the two could misunderstand
/// each other; new methods are added without raising it.
pub const PROTOCOL: u32 = 1;

/// The first line of a connection. Everything before it is what the server's
/// shell printed (a banner, a motd) and is skipped.
pub const GREETING: &str = "pi-gpui-host";

#[derive(Debug, PartialEq, Eq)]
pub enum Frame<'a> {
    Request(&'a str),
    Response(&'a str),
    Input { pi: u64, number: u64, line: &'a str },
    Output { pi: u64, number: u64, line: &'a str },
    Received { pi: u64, number: u64 },
    Ended { pi: u64, details: &'a str },
    Overview(&'a str),
}

impl<'a> Frame<'a> {
    pub fn parse(line: &'a str) -> Option<Self> {
        let (kind, rest) = line.split_once(' ')?;
        Some(match kind {
            "Q" => Frame::Request(rest),
            "R" => Frame::Response(rest),
            "S" => Frame::Overview(rest),
            "I" | "O" => {
                let (pi, rest) = rest.split_once(' ')?;
                let (number, line) = rest.split_once(' ')?;
                let (pi, number) = (pi.parse().ok()?, number.parse().ok()?);
                if kind == "I" {
                    Frame::Input { pi, number, line }
                } else {
                    Frame::Output { pi, number, line }
                }
            }
            "A" => {
                let (pi, number) = rest.split_once(' ')?;
                Frame::Received {
                    pi: pi.parse().ok()?,
                    number: number.parse().ok()?,
                }
            }
            "E" => {
                let (pi, details) = rest.split_once(' ')?;
                Frame::Ended {
                    pi: pi.parse().ok()?,
                    details,
                }
            }
            _ => return None,
        })
    }

    /// The frame as a line, with its line feed.
    pub fn to_line(&self) -> String {
        match self {
            Frame::Request(json) => format!("Q {json}\n"),
            Frame::Response(json) => format!("R {json}\n"),
            Frame::Overview(json) => format!("S {json}\n"),
            Frame::Input { pi, number, line } => format!("I {pi} {number} {line}\n"),
            Frame::Output { pi, number, line } => format!("O {pi} {number} {line}\n"),
            Frame::Received { pi, number } => format!("A {pi} {number}\n"),
            Frame::Ended { pi, details } => format!("E {pi} {details}\n"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip() {
        for frame in [
            Frame::Request(r#"{"id":1}"#),
            Frame::Response(r#"{"id":1,"ok":{}}"#),
            Frame::Input {
                pi: 3,
                number: 9,
                line: r#"{"message":"a  b "}"#,
            },
            Frame::Output {
                pi: 3,
                number: 9,
                line: "not json, kept as it is",
            },
            Frame::Received { pi: 3, number: 9 },
            Frame::Overview(r#"[{"pi":3}]"#),
            Frame::Ended {
                pi: 3,
                details: r#"{"reason":"taken"}"#,
            },
        ] {
            let line = frame.to_line();
            assert_eq!(Frame::parse(line.trim_end_matches('\n')), Some(frame));
        }
    }

    #[test]
    fn noise_is_not_a_frame() {
        for line in ["", "Q", "Welcome to Ubuntu", "I 1 x {}", "O 1", "A 1 -2"] {
            assert_eq!(Frame::parse(line), None, "{line}");
        }
    }
}

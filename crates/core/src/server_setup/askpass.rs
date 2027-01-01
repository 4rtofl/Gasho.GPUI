// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What `ssh` asks the person (whether a machine's fingerprint is right, a password), asked in the app.
//!
//! `ssh` runs the program `SSH_ASKPASS` names with the question as its argument, and reads the answer from its output. That
//! program is this app again ([`answer_if_asked`]), which asks the one that runs `ssh` over a [`Channel`]: a socket on
//! this machine alone, open while that one `ssh` runs. The environment tells the socket and a token to ask with, never an
//! answer: a password is in no argument, environment nor file.

use std::hash::{BuildHasher, RandomState};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

/// Names the channel to ask on: its port and its token.
pub const CHANNEL: &str = "GASHO_SSH_ASKPASS";

/// How long a question that has begun to come is waited for.
const ASKED_WITHIN: Duration = Duration::from_secs(2);
/// A question is no longer than this: ssh's are a few lines.
const LONGEST: u64 = 16 * 1024;

/// Run by `ssh` to ask something, asks it and writes the answer: what to end with. `None` when `ssh` did not run it.
pub fn answer_if_asked() -> Option<u8> {
    let channel = std::env::var(CHANNEL).ok()?;
    let prompt = std::env::args_os().nth(1).unwrap_or_default();
    let Some(answer) = ask(&channel, &prompt.to_string_lossy()) else {
        return Some(1);
    };
    let mut out = io::stdout().lock();
    let written = writeln!(out, "{answer}").and_then(|()| out.flush());
    Some(if written.is_ok() { 0 } else { 1 })
}

fn ask(channel: &str, prompt: &str) -> Option<String> {
    let (port, token) = channel.split_once(' ')?;
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port.parse().ok()?)).ok()?;
    stream.write_all(format!("{token}\n{prompt}\0").as_bytes()).ok()?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer).ok()?;
    answer.strip_prefix('y').map(str::to_owned)
}

/// Where the questions of one `ssh` come.
pub struct Channel {
    listener: TcpListener,
    token: String,
}

impl Channel {
    pub fn open() -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        // The standard library seeds it from the OS's random numbers: no other user of this machine can tell it.
        let random = RandomState::new();
        let token = format!("{:016x}{:016x}", random.hash_one(0_u8), random.hash_one(1_u8));
        Ok(Self { listener, token })
    }

    /// The value of [`CHANNEL`].
    pub fn address(&self) -> io::Result<String> {
        Ok(format!("{} {}", self.listener.local_addr()?.port(), self.token))
    }

    /// The question that has come, if one has. One that does not know the token is not answered.
    pub fn question(&self) -> Option<Question> {
        let (mut stream, _) = self.listener.accept().ok()?;
        // Windows and macOS give it the listener's.
        stream.set_nonblocking(false).ok()?;
        stream.set_read_timeout(Some(ASKED_WITHIN)).ok()?;
        let mut asked = Vec::new();
        let mut byte = [0];
        let mut reader = io::BufReader::new(Read::by_ref(&mut stream)).take(LONGEST);
        while reader.read(&mut byte).ok()? == 1 && byte != [0] {
            asked.push(byte[0]);
        }
        drop(reader);
        let asked = String::from_utf8_lossy(&asked);
        let prompt = asked.strip_prefix(&self.token)?.strip_prefix('\n')?.to_owned();
        Some(Question { prompt, stream })
    }
}

/// What `ssh` waits for.
pub struct Question {
    pub prompt: String,
    stream: TcpStream,
}

impl Question {
    /// Answers it, or with `None` says that there is no answer.
    pub fn answer(mut self, answer: Option<&str>) {
        // One who no longer waits has gone.
        let _ = match answer {
            Some(answer) => self.stream.write_all(format!("y{answer}").as_bytes()),
            None => self.stream.write_all(b"n"),
        };
    }
}

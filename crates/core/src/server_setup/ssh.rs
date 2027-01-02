// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `ssh` and the `ssh-keygen` of this machine. They connect as the person's own do, with the keys of ssh-agent and
//! `~/.ssh/config`; what `ssh` asks comes here ([`super::askpass`]), and goes to the person as an [`Ask`].

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read, Write};
use std::net::{IpAddr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::askpass::{CHANNEL, Channel};
use super::hosts::Resolved;

/// How often a running `ssh` is looked at.
#[cfg(not(target_family = "wasm"))]
const LOOK_EVERY: Duration = Duration::from_millis(15);
/// How long the last of what an `ssh` wrote is waited for once it has ended: what it started may hold its output open.
const LAST_WORDS: Duration = Duration::from_secs(2);

/// Runs what waits for an `ssh` on a thread of its own. The web has one thread and no `ssh`: `work` is dropped there, and
/// whoever listens for its end hears that it is gone.
pub fn aside(work: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_family = "wasm"))]
    std::thread::spawn(work);
    #[cfg(target_family = "wasm")]
    drop(work);
}

/// Waits until a running `ssh` is to be looked at again: none runs on the web.
fn a_moment() {
    #[cfg(not(target_family = "wasm"))]
    std::thread::sleep(LOOK_EVERY);
}

/// What every `ssh` is run with. Questions come to the app (also where the person's config has BatchMode), a machine not
/// met before is asked about whatever that config says, and nothing of it that is for a terminal is done: no port is
/// forwarded, no command of its own is run, no connection is left shared behind. A connection that went dead ends in a
/// minute.
const OPTIONS: [&str; 11] = [
    "BatchMode=no",
    "StrictHostKeyChecking=ask",
    "NumberOfPasswordPrompts=3",
    "ConnectTimeout=15",
    "ServerAliveInterval=15",
    "ServerAliveCountMax=4",
    "ClearAllForwardings=yes",
    "ControlMaster=no",
    "RemoteCommand=none",
    "PermitLocalCommand=no",
    "ForwardAgent=no",
];

/// What a machine prints of itself. It is in braces so that sh reads it whole before running any of it.
const PROBE: &str = r#"{
kernel=$(uname -s 2>/dev/null)
echo "kernel=$kernel"
case "$kernel" in
  Darwin) echo "name=macOS $(sw_vers -productVersion 2>/dev/null)" ;;
  Linux)
    if [ -r /etc/os-release ]; then
      name=$(. /etc/os-release 2>/dev/null; printf '%s %s' "${NAME:-Linux}" "${VERSION_ID:-}")
    fi
    echo "name=${name:-Linux}" ;;
esac
}
"#;

/// A password the person wrote: shown in no message.
#[derive(Clone, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    pub fn new(password: impl Into<String>) -> Self {
        Self(password.into())
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(…)")
    }
}

/// What ssh connects to: what it is given, and as whom and at which port where that is not the config's to say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub user: Option<String>,
    pub port: Option<u16>,
}

/// What ssh asks the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// A machine not met before shows this fingerprint (`SHA256:…`).
    Fingerprint(String),
    /// `again`: the one written before was not right.
    Password { again: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The fingerprint is the machine's.
    Trust,
    Password(Password),
    /// The person does not go on.
    GiveUp,
}

/// Why a machine was not connected to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// The person did not go on.
    GivenUp,
    /// It takes no key of this machine, and asks for no password.
    Refused,
    /// Nothing answers there, or not as a machine to log in to, with what ssh said.
    Unreachable(String),
}

/// What a question of ssh's asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prompt {
    Fingerprint(String),
    Password,
    /// What is not asked of the person: a key's passphrase, a code of a second factor.
    Other,
}

impl Prompt {
    /// ssh writes its questions in English whatever the language.
    pub fn read(prompt: &str) -> Self {
        if prompt.contains("(yes/no") {
            let print = (prompt.split_whitespace())
                .map(|word| word.trim_end_matches('.'))
                .find(|word| word.starts_with("SHA256:"));
            return print.map_or(Self::Other, |print| Self::Fingerprint(print.to_owned()));
        }
        if prompt.trim_end().to_ascii_lowercase().ends_with("password:") {
            return Self::Password;
        }
        Self::Other
    }
}

/// Whether the fingerprint the person was told, as they wrote it, is `shown`: with or without the `SHA256:` before it.
pub fn same_fingerprint(written: &str, shown: &str) -> bool {
    let bare = |print: &str| -> String {
        let print = print.trim();
        print.strip_prefix("SHA256:").unwrap_or(print).to_owned()
    };
    !bare(written).is_empty() && bare(written) == bare(shown)
}

/// The programs, and what the person has answered them since the app was opened: kept in memory alone.
#[derive(Clone)]
pub struct Ssh {
    pub program: PathBuf,
    pub keygen: PathBuf,
    /// The config ssh reads (`-F`): `~/.ssh/config` when `None`.
    pub config: Option<PathBuf>,
    /// What ssh asks with: this app.
    pub askpass: PathBuf,
    /// The addresses a host is connected to at from here, without ssh: what connects to gasho-hub there.
    pub addresses: fn(&str) -> Vec<IpAddr>,
    met: Arc<Mutex<Met>>,
    /// The person gave up on what it runs.
    stopped: Arc<AtomicBool>,
}

/// Ends what the [`Ssh`] it is of runs as it goes ([`Ssh::stoppable`]).
pub struct Running(Arc<AtomicBool>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Met {
    /// By ssh's question, which names the user and the machine: a way through another machine asks for two.
    passwords: HashMap<String, Password>,
    /// Those the person trusted, each with the machine it was shown for, for a config that writes them nowhere. Another
    /// machine that shows the same one is asked about.
    fingerprints: HashSet<(String, String)>,
}

impl Met {
    /// `password` was not right for `prompt`: another given meanwhile stays.
    fn forget(&mut self, prompt: &str, password: &Password) {
        if self.passwords.get(prompt) == Some(password) {
            self.passwords.remove(prompt);
        }
    }
}

/// What came of one `ssh`.
struct Ended {
    ok: bool,
    out: String,
    err: String,
    given_up: bool,
    asked_password: bool,
}

impl Ended {
    /// The last it said.
    fn why(&self) -> String {
        last_line(&self.err)
            .or_else(|| last_line(&self.out))
            .unwrap_or_default()
    }
}

/// The questions of one `ssh`.
struct Turn {
    /// The passwords given in it, by the question.
    given: HashMap<String, Password>,
    asked_password: bool,
    /// The one before ended with the password written refused.
    again: bool,
}

impl Ssh {
    pub fn new(askpass: PathBuf) -> Self {
        Self {
            program: "ssh".into(),
            keygen: "ssh-keygen".into(),
            config: None,
            askpass,
            addresses,
            met: Arc::default(),
            stopped: Arc::default(),
        }
    }

    /// The same programs and answers, and what ends whatever this one runs as it is dropped.
    pub fn stoppable(&self) -> (Self, Running) {
        let stopped = Arc::<AtomicBool>::default();
        let ssh = Self {
            stopped: stopped.clone(),
            ..self.clone()
        };
        (ssh, Running(stopped))
    }

    fn met(&self) -> MutexGuard<'_, Met> {
        self.met.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn command(&self, to: &Target) -> Command {
        let mut command = command(&self.program);
        if let Some(config) = &self.config {
            command.arg("-F").arg(config);
        }
        if let Some(user) = &to.user {
            command.arg("-l").arg(user);
        }
        if let Some(port) = to.port {
            command.arg("-p").arg(port.to_string());
        }
        command
    }

    /// What ssh would connect to for `to`, from its config: it connects to nothing.
    pub fn resolve(&self, to: &Target) -> Option<Resolved> {
        let output = (self.command(to))
            .args(["-G", "--", &to.name])
            .stdin(Stdio::null())
            .output()
            .ok()?;
        (output.status.success()).then(|| Resolved::parse(&String::from_utf8_lossy(&output.stdout)))
    }

    /// Whether `file` (a known_hosts) has a key of the host `name`.
    pub fn is_known(&self, name: &str, file: &Path) -> bool {
        file.is_file()
            && command(&self.keygen)
                .args(["-F", name, "-f"])
                .arg(file)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
    }

    /// Connects to `to` and reads what it runs ("Ubuntu 24.04"). What ssh asks meanwhile goes to `ask`, which may wait for
    /// the person; a password that was not right is asked for again.
    pub fn connect(&self, to: &Target, mut ask: impl FnMut(Ask) -> Answer) -> Result<String, Trouble> {
        let mut again = false;
        loop {
            let ended =
                (self.talk(to, &["sh", "-s"], PROBE, again, &mut ask, &mut |_| {})).map_err(Trouble::Unreachable)?;
            if ended.given_up {
                return Err(Trouble::GivenUp);
            }
            if let Some(os) = read_probe(&ended) {
                return Ok(os);
            }
            if !ended.err.contains("Permission denied (") {
                return Err(Trouble::Unreachable(ended.why()));
            }
            if !ended.asked_password {
                return Err(Trouble::Refused);
            }
            again = true;
        }
    }

    /// Runs `script` with sh on `to`, given on its standard input, and answers ssh with what the person answered before:
    /// what the script printed, or why it failed.
    pub fn run(&self, to: &Target, script: &str) -> Result<String, String> {
        self.run_command(to, &["sh", "-s"], script)
    }

    /// [`Self::run`], with what the script printed where it failed too. `hears` is given all it has printed so far, each time
    /// it printed more while it runs.
    pub fn run_heard(&self, to: &Target, script: &str, hears: &mut dyn FnMut(&str)) -> (String, Result<(), String>) {
        match self.talk(to, &["sh", "-s"], script, false, &mut |_| Answer::GiveUp, hears) {
            Ok(ended) => {
                let came = if ended.ok { Ok(()) } else { Err(ended.why()) };
                (ended.out, came)
            }
            Err(why) => (String::new(), Err(why)),
        }
    }

    /// Runs the command of these words on `to`, as its login shell reads them, as [`Self::run`] does a script.
    pub fn run_command(&self, to: &Target, words: &[&str], input: &str) -> Result<String, String> {
        let ended = self.talk(to, words, input, false, &mut |_| Answer::GiveUp, &mut |_| {})?;
        if ended.ok { Ok(ended.out) } else { Err(ended.why()) }
    }

    fn talk(
        &self,
        to: &Target,
        words: &[&str],
        input: &str,
        again: bool,
        ask: &mut dyn FnMut(Ask) -> Answer,
        hears: &mut dyn FnMut(&str),
    ) -> Result<Ended, String> {
        let said = |e: io::Error| e.to_string();
        let channel = Channel::open().map_err(said)?;
        let mut command = self.command(to);
        for option in OPTIONS {
            command.args(["-o", option]);
        }
        command
            .args(["-T", "--", &to.name])
            .args(words)
            .env("SSH_ASKPASS", &self.askpass)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env(CHANNEL, channel.address().map_err(said)?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // An ssh before 8.4 knows no SSH_ASKPASS_REQUIRE, and asks with SSH_ASKPASS where there is a display.
        if std::env::var_os("DISPLAY").is_none() {
            command.env("DISPLAY", ":0");
        }
        let mut child = command.spawn().map_err(said)?;
        if let Some(mut stdin) = child.stdin.take() {
            let input = input.to_owned();
            // One that ends before reading it all closes the pipe, and its end says why.
            aside(move || {
                stdin.write_all(input.as_bytes()).ok();
            });
        }
        let out = Words::of(child.stdout.take());
        let err = Words::of(child.stderr.take());
        let mut turn = Turn {
            given: HashMap::new(),
            asked_password: false,
            again,
        };
        let mut heard = 0;
        let status = loop {
            if self.stopped.load(Ordering::Relaxed) {
                end(&mut child);
                break None;
            }
            if let Some(question) = channel.question() {
                match self.reply(&question.prompt, &mut turn, ask) {
                    Ok(answer) => question.answer(answer.as_deref()),
                    Err(GivenUp) => {
                        end(&mut child);
                        break None;
                    }
                }
                continue;
            }
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => {
                    if let Some(more) = out.more_than(&mut heard) {
                        hears(&more);
                    }
                    a_moment();
                }
                Err(e) => {
                    end(&mut child);
                    return Err(e.to_string());
                }
            }
        };
        let ended = Ended {
            ok: status.is_some_and(|status| status.success()),
            out: out.all(),
            err: err.all(),
            given_up: status.is_none(),
            asked_password: turn.asked_password,
        };
        if !ended.given_up {
            let mut met = self.met();
            if ended.err.contains("Permission denied (") {
                for (prompt, password) in &turn.given {
                    met.forget(prompt, password);
                }
            } else {
                // Right, whatever came of the command.
                met.passwords.extend(turn.given);
            }
        }
        Ok(ended)
    }

    /// What ssh is answered, if it is answered anything.
    fn reply(
        &self,
        prompt: &str,
        turn: &mut Turn,
        ask: &mut dyn FnMut(Ask) -> Answer,
    ) -> Result<Option<String>, GivenUp> {
        match Prompt::read(prompt) {
            Prompt::Fingerprint(print) => {
                // "The authenticity of host '[nas]:2222 ([192.0.2.40]:2222)' can't be established."
                let machine = prompt.split('\'').nth(1).unwrap_or(prompt).to_owned();
                let shown = (machine, print);
                if !self.met().fingerprints.contains(&shown) {
                    let Answer::Trust = ask(Ask::Fingerprint(shown.1.clone())) else {
                        return Err(GivenUp);
                    };
                    self.met().fingerprints.insert(shown);
                }
                Ok(Some("yes".to_owned()))
            }
            Prompt::Password => {
                turn.asked_password = true;
                let refused = turn.given.remove(prompt);
                // Right before, it may have been changed on the machine since: it is given once. It stays for the other ssh
                // that runs meanwhile.
                let known = match &refused {
                    None => self.met().passwords.get(prompt).cloned(),
                    Some(refused) => {
                        self.met().forget(prompt, refused);
                        None
                    }
                };
                let password = match known {
                    Some(password) => password,
                    None => {
                        let again = refused.is_some() || std::mem::take(&mut turn.again);
                        let Answer::Password(password) = ask(Ask::Password { again }) else {
                            return Err(GivenUp);
                        };
                        password
                    }
                };
                turn.given.insert(prompt.to_owned(), password.clone());
                Ok(Some(password.0))
            }
            Prompt::Other => Ok(None),
        }
    }
}

/// The addresses `host` has, or is: none where it has none. It waits for the network.
fn addresses(host: &str) -> Vec<IpAddr> {
    let found = (host, 0).to_socket_addrs().ok();
    found.into_iter().flatten().map(|address| address.ip()).collect()
}

/// The person does not go on.
struct GivenUp;

/// A command for `program`. On Windows, it opens no console window of its own.
pub(super) fn command(program: impl AsRef<OsStr>) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn end(child: &mut Child) {
    child.kill().ok();
    child.wait().ok();
}

/// What a program writes, read as it comes.
struct Words {
    read: Arc<Mutex<Vec<u8>>>,
    ended: Receiver<()>,
}

impl Words {
    fn of(pipe: Option<impl Read + Send + 'static>) -> Self {
        let read = Arc::new(Mutex::new(Vec::new()));
        let (done, ended) = mpsc::channel();
        if let Some(mut pipe) = pipe {
            let read = read.clone();
            aside(move || {
                let mut some = [0; 4096];
                while let Ok(n @ 1..) = pipe.read(&mut some) {
                    read.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .extend_from_slice(&some[..n]);
                }
                done.send(()).ok();
            });
        }
        Self { read, ended }
    }

    /// All there is so far, where that is more than `heard` bytes, which it then is.
    fn more_than(&self, heard: &mut usize) -> Option<String> {
        let read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        let more = read.len() > *heard;
        *heard = read.len();
        more.then(|| String::from_utf8_lossy(&read).into_owned())
    }

    /// All of it, once the program has ended.
    fn all(self) -> String {
        self.ended.recv_timeout(LAST_WORDS).ok();
        let read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&read).into_owned()
    }
}

/// The last line of `text` that says something.
fn last_line(text: &str) -> Option<String> {
    (text.lines().map(str::trim).rev())
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

/// What [`PROBE`] told. Windows has no sh: its shells say that they do not know `'sh'`, in quotes whatever their language;
/// the sh of Git for Windows, if it is there, says that its kernel is MINGW, MSYS or CYGWIN.
fn read_probe(ended: &Ended) -> Option<String> {
    let value = |key: &str| {
        (ended.out.lines())
            .find_map(|line| line.trim().strip_prefix(key)?.strip_prefix('='))
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    let kernel = value("kernel").unwrap_or_default();
    let windows = ["MINGW", "MSYS", "CYGWIN"].iter().any(|name| kernel.starts_with(name));
    if windows || (!ended.ok && ended.err.contains("'sh'")) {
        return Some("Windows".to_owned());
    }
    if !ended.ok || kernel.is_empty() {
        return None;
    }
    Some(value("name").unwrap_or(kernel).replace(" GNU/Linux", ""))
}

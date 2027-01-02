// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What goes on the machines, and in what order: gasho-hub on the relay, then a gasho-daemon on each machine and this app,
//! each registered with that gasho-hub by a code of its own. The machines are worked on at once. What is registered is done
//! once the relay itself says that it knows it ([`check_registered`]): another gasho-hub may answer at the address.
//!
//! [`Install`] says what may begin ([`Install::start`]) and is told how it ended ([`Install::ended`]); each [`Work`] is
//! run on a thread of its own. Gasho's install.sh are those Gasho.Installer runs.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, PoisonError};

use super::hosts::Place;
use super::machines::System;
use super::ssh::Ssh;
use crate::i18n;

/// Where Gasho's releases are.
pub(super) const RELEASES: &str = "https://gasho.4rtofl.org";
/// The port gasho-hub listens on.
pub const HUB_PORT: u16 = 7742;

/// Turns on lingering for the user where it may: without it, the services end as the ssh connection does. Where only an
/// administrator may, it fails with what they are to run.
pub(super) const LINGER: &str = r#"if [ "$(uname -s)" = Linux ] && command -v loginctl >/dev/null 2>&1; then
  u=$(id -un)
  if [ "$(loginctl show-user "$u" -p Linger --value 2>/dev/null)" != yes ]; then
    loginctl enable-linger "$u" >/dev/null 2>&1
    [ "$(loginctl show-user "$u" -p Linger --value 2>/dev/null)" = yes ] || { echo "sudo loginctl enable-linger $u" >&2; exit 1; }
  fi
fi
"#;

/// Whether the machine's gasho-hub runs: install.sh would update it and start it again, which is the person's to do.
const HUB_RUNS: &str =
    r#"[ -x "$HOME/.local/bin/gasho-hub" ] && curl -fs -o /dev/null --max-time 5 http://127.0.0.1:7742/api/health"#;

/// Has the gasho-hub about to be installed take connections from Tailscale too: by itself it takes those of the LAN alone,
/// and it reads this as it starts. One that is there already, and what its hub.env says of it, stay as they are.
const TAKE_TAILSCALE: &str = r#"hub_env=${GASHO_HUB_ENV:-${XDG_CONFIG_HOME:-$HOME/.config}/gasho/hub.env}
if [ "$hub_env" != off ] && [ ! -e "$HOME/.local/bin/gasho-hub" ] &&
  ! curl -s -o /dev/null --max-time 5 http://127.0.0.1:7742/api/health &&
  ! grep -Eqs '^[[:space:]]*(export[[:space:]]+)?GASHO_ALLOW_NETS[[:space:]]*=' "$hub_env"; then
  mkdir -p "$(dirname "$hub_env")" || exit 1
  # A last line without its end is ended first.
  if [ -s "$hub_env" ] && [ -n "$(tail -c 1 "$hub_env")" ]; then echo >>"$hub_env" || exit 1; fi
  echo 'GASHO_ALLOW_NETS=lan,tailscale' >>"$hub_env" || exit 1
fi
"#;

/// Waits for the gasho-hub just started to answer: the app and the gasho-daemon register with it next.
const HUB_ANSWERS: &str = r#"i=0
until curl -fsS -o /dev/null http://127.0.0.1:7742/api/health; do
  i=$((i + 1))
  [ "$i" -lt 30 ] || exit 1
  sleep 1
done
"#;

/// Asks once whether the gasho-hub of a Windows answers, in words that cmd and PowerShell both read.
const HUB_ANSWERS_WINDOWS: [&str; 7] = [
    "curl.exe",
    "-fsS",
    "-o",
    "NUL",
    "--max-time",
    "5",
    "http://127.0.0.1:7742/api/health",
];

/// Stopped or not, the gasho-daemon runs after this. launchd may have let the agent go, and is then given it again.
pub(super) const START_AGAIN: &str = r#"{
if [ "$(uname -s)" = Darwin ]; then
  user="gui/$(id -u)"
  launchctl kickstart -k "$user/local.gasho.daemon" 2>/dev/null ||
    launchctl bootstrap "$user" "$HOME/Library/LaunchAgents/local.gasho.daemon.plist"
else
  systemctl --user restart gasho-daemon
fi
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// gasho-hub.
    Relay,
    /// This app, registered with it. Its machine is the relay, which makes the code.
    App,
    /// gasho-daemon.
    Daemon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Waiting,
    Running,
    Done,
    /// With why, as the machine said it.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub machine: u64,
    pub part: Part,
    pub state: State,
}

/// What a [`Work`] came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Installed,
    /// gasho-daemon is registered as the machine of this id ([`crate::state::MachineInfo::id`]).
    Registered(String),
    /// The code to register this app with, at this address. The job ends once the app is registered.
    Code {
        server: String,
        code: String,
    },
}

/// A job to run.
#[derive(Debug, Clone)]
pub struct Work {
    pub machine: u64,
    pub part: Part,
    place: Place,
    relay: Place,
    /// Where ssh reaches the machines that tell whether the relay is connected to over Tailscale.
    reached: Vec<String>,
}

/// The installation of one setup.
#[derive(Debug, Clone)]
pub struct Install {
    relay: (u64, Place),
    workers: Vec<(u64, Place)>,
    jobs: Vec<Job>,
    registered: HashMap<u64, String>,
}

impl Install {
    /// gasho-hub on `relay`, and a gasho-daemon on each of `workers`.
    pub fn new(relay: (u64, Place), workers: Vec<(u64, Place)>) -> Self {
        let job = |machine, part| Job {
            machine,
            part,
            state: State::Waiting,
        };
        let mut jobs = vec![job(relay.0, Part::Relay), job(relay.0, Part::App)];
        jobs.extend(workers.iter().map(|(id, _)| job(*id, Part::Daemon)));
        Self {
            relay,
            workers,
            jobs,
            registered: HashMap::new(),
        }
    }

    /// Nothing to install: the machines whose gasho-daemons gasho-hub knows, each with its id there and its name.
    pub fn of_registered(machines: impl IntoIterator<Item = (u64, String, String)>) -> Self {
        let (mut workers, mut registered) = (Vec::new(), HashMap::new());
        for (machine, id, name) in machines {
            registered.insert(machine, id);
            workers.push((
                machine,
                Place {
                    name: Some(name),
                    ..Place::default()
                },
            ));
        }
        Self {
            relay: (0, Place::default()),
            workers,
            jobs: Vec::new(),
            registered,
        }
    }

    pub fn jobs(&self) -> &[Job] {
        &self.jobs
    }

    /// The machines that take a gasho-daemon, by what they are called.
    pub fn workers(&self) -> impl Iterator<Item = (u64, &str)> {
        self.workers.iter().map(|(id, place)| (*id, place.shown()))
    }

    pub fn relay(&self) -> &Place {
        &self.relay.1
    }

    /// What a machine is called.
    pub fn name(&self, machine: u64) -> &str {
        let found = self.workers.iter().find(|(id, _)| *id == machine);
        found.map_or(&self.relay.1, |(_, place)| place).shown()
    }

    /// The id gasho-hub knows a machine by, once its gasho-daemon is registered.
    pub fn registered(&self, machine: u64) -> Option<&str> {
        self.registered.get(&machine).map(String::as_str)
    }

    fn state(&self, part: Part) -> Option<&State> {
        self.jobs.iter().find(|job| job.part == part).map(|job| &job.state)
    }

    /// What may begin now, and has with this: nothing registers before gasho-hub runs.
    pub fn start(&mut self) -> Vec<Work> {
        let up = self.state(Part::Relay) == Some(&State::Done);
        let relay = &self.relay.1.host;
        let reached: Vec<String> = if is_loopback(relay) {
            // This device, which the other machines reach on the network that it reaches them on.
            self.workers.iter().map(|(_, place)| place.host.clone()).collect()
        } else {
            vec![relay.clone()]
        };
        let mut works = Vec::new();
        for job in &mut self.jobs {
            if job.state != State::Waiting || (job.part != Part::Relay && !up) {
                continue;
            }
            job.state = State::Running;
            let place = self.workers.iter().find(|(id, _)| *id == job.machine);
            works.push(Work {
                machine: job.machine,
                part: job.part,
                place: place.map_or(&self.relay.1, |(_, place)| place).clone(),
                relay: self.relay.1.clone(),
                reached: reached.clone(),
            });
        }
        works
    }

    /// Takes how a job ended. An [`Outcome::Code`] leaves it running, until [`Self::app_registered`].
    pub fn ended(&mut self, machine: u64, part: Part, ended: Result<Outcome, String>) {
        let state = match ended {
            Ok(Outcome::Code { .. }) => return,
            Ok(Outcome::Registered(id)) => {
                self.registered.insert(machine, id);
                State::Done
            }
            Ok(Outcome::Installed) => State::Done,
            Err(why) => State::Failed(why),
        };
        for job in &mut self.jobs {
            if job.machine == machine && job.part == part {
                job.state = state.clone();
            }
        }
    }

    pub fn app_registered(&mut self, ended: Result<(), String>) {
        self.ended(self.relay.0, Part::App, ended.map(|()| Outcome::Installed));
    }

    /// Lets what failed begin again: what is done stays as it is.
    pub fn again(&mut self) {
        for job in &mut self.jobs {
            if matches!(job.state, State::Failed(_)) {
                job.state = State::Waiting;
            }
        }
    }

    pub fn failed(&self) -> impl Iterator<Item = (&Job, &str)> {
        self.jobs.iter().filter_map(|job| match &job.state {
            State::Failed(why) => Some((job, why.as_str())),
            _ => None,
        })
    }

    pub fn is_done(&self) -> bool {
        self.jobs.iter().all(|job| job.state == State::Done)
    }
}

/// Says `reached` where anything answers at `server`, with the status it answers with and the address it is at: the
/// registration tells of the rest. A machine with no curl to ask with says it too, as the script that follows tells that it
/// lacks it.
fn reaches(server: &str) -> String {
    let health = quote(&format!("{server}/api/health"));
    format!(
        "if ! command -v curl >/dev/null 2>&1; then echo reached\n\
         elif at=$(curl -sS -o /dev/null --max-time 10 -w '%{{http_code}} %{{remote_ip}}' {health}); then\n  \
         echo \"reached $at\"\nfi\n"
    )
}

/// That `place` connects to the gasho-hub at `server`, on `host`: tried from there.
fn try_from(ssh: &Ssh, place: &Place, server: &str, host: &str) -> Result<(), String> {
    let said = ssh.run(&place.target(), &reaches(server))?;
    let (_, at) = said.rsplit_once("reached").ok_or_else(|| unreachable_relay(host))?;
    let mut at = at.split_whitespace();
    let refused = at.next() == Some("403");
    let address = at.next().and_then(|address| address.parse().ok());
    if refused && address.is_some_and(is_tailscale) {
        return Err(shut_out(host));
    }
    Ok(())
}

/// Stops the gasho-daemon just installed and removes its registration, the one of `id` alone. launchd's agent is loaded
/// again at the next login, where it finds no registration; `launchctl disable` would keep it from being installed anew.
/// Where the installation failed before there was a service, there is none to stop.
fn forget(id: &str) -> String {
    let id = quote(id);
    format!(
        r#"{{
stopped=0
if [ "$(uname -s)" = Darwin ]; then
  agent="gui/$(id -u)/local.gasho.daemon"
  launchctl bootout "$agent" >/dev/null 2>&1
  i=0
  while launchctl print "$agent" >/dev/null 2>&1; do
    i=$((i + 1))
    [ "$i" -lt 50 ] || {{ stopped=1; break; }}
    sleep 0.2
  done
else
  systemctl --user disable --now gasho-daemon ||
    [ "$(systemctl --user show -p LoadState --value gasho-daemon 2>/dev/null)" = not-found ] || stopped=1
fi
f=${{GASHO_DAEMON_CONFIG:-$HOME/.config/gasho/daemon.json}}
if grep -qF -- {id} "$f" 2>/dev/null; then rm -f -- "$f" || stopped=1; fi
exit "$stopped"
}}
"#
    )
}

/// The relay's gasho-hub is asked one thing at a time: `gasho-hub pair` writes its code into the database all of them open.
static ASKING: Mutex<()> = Mutex::new(());

/// What the gasho-hub on `relay` says to `words`, asked on that machine over ssh.
fn ask_hub(ssh: &Ssh, relay: &Place, words: &[&str]) -> Result<String, String> {
    let _one_at_a_time = ASKING.lock().unwrap_or_else(PoisonError::into_inner);
    if System::of(&relay.os) == System::Windows {
        return ssh.run_command(&relay.target(), &[&["gasho-hub"][..], words].concat(), "");
    }
    let words = words.join(" ");
    let script = format!("{{\n\"$HOME/.local/bin/gasho-hub\" {words} </dev/null\n}}\n");
    ssh.run(&relay.target(), &script)
}

/// That the gasho-hub on `relay` knows the device `id`, which was registered at `server`. It is asked on the relay itself:
/// whatever answers at `server` knows the device, the relay or not.
pub fn check_registered(ssh: &Ssh, relay: &Place, id: &str, server: &str) -> Result<(), String> {
    let devices = ask_hub(ssh, relay, &["devices"])?;
    // `<id>  <kind>  <name>  (last seen: …)`
    (devices.lines().any(|line| line.split_whitespace().next() == Some(id)))
        .then_some(())
        .ok_or_else(|| i18n::text_with("setup-relay-another", [("server", server.into())]))
}

impl Work {
    /// Runs it: it waits for ssh and the network.
    pub fn run(&self, ssh: &Ssh) -> Result<Outcome, String> {
        match self.part {
            Part::Relay if System::of(&self.relay.os) == System::Windows => {
                // The person installs it. That it makes codes tells that it is on the PATH, and not that it runs.
                let asked = ssh.run_command(&self.relay.target(), &HUB_ANSWERS_WINDOWS, "");
                asked.map_err(|_| {
                    i18n::text_with("setup-relay-windows-off", [("machine", self.relay.shown().into())])
                })?;
                self.code(ssh, "machine").map(|_| Outcome::Installed)
            }
            Part::Relay => {
                let tailscale = self.reached.iter().any(|host| is_on_tailscale(ssh, host));
                let before = if tailscale { TAKE_TAILSCALE } else { "" };
                let install = fetch_and_run("hub", before, "", "");
                let script = format!("{{\nif ! {{ {HUB_RUNS}; }}; then\n{install}fi\n{LINGER}{HUB_ANSWERS}}}\n");
                ssh.run(&self.relay.target(), &script).map(|_| Outcome::Installed)
            }
            Part::App => Ok(Outcome::Code {
                code: self.code(ssh, "browser")?,
                server: address(&self.relay.host),
            }),
            Part::Daemon => {
                let server = self.server(ssh)?;
                let code = self.code(ssh, "machine")?;
                let (id, came) = install_daemon(ssh, &self.place, &server, &code, |_| {})?;
                match check_registered(ssh, &self.relay, &id, &server) {
                    Ok(()) => came.map(|()| Outcome::Registered(id)),
                    Err(why) => Err(take_back(ssh, &self.place, &id, why)),
                }
            }
        }
    }

    /// A code of the relay's gasho-hub, for a `kind` ("machine", "browser"): good for one registration, for 10 minutes.
    fn code(&self, ssh: &Ssh, kind: &str) -> Result<String, String> {
        let said = ask_hub(ssh, &self.relay, &["pair", "--kind", kind])?;
        parse_code(&said).ok_or_else(|| last_of(&said))
    }

    /// Where the gasho-daemon of this work reaches the relay: it is tried from there, before anything is registered.
    fn server(&self, ssh: &Ssh) -> Result<String, String> {
        if self.place.is_at(&self.relay.host, self.relay.port) {
            return Ok(address("127.0.0.1"));
        }
        let mut host = self.relay.host.clone();
        if is_loopback(&host) {
            // The relay is this device, whose address is the one the machine sees ssh come from.
            let said = ssh.run(&self.place.target(), "echo \"$SSH_CONNECTION\"\n")?;
            host = (said.split_whitespace().next())
                .filter(|address| !is_loopback(address))
                .ok_or_else(|| unreachable_relay(&host))?
                .to_owned();
        }
        let server = address(&host);
        try_from(ssh, &self.place, &server, &host)?;
        Ok(server)
    }
}

/// Installs a gasho-daemon on `place`, registered with the gasho-hub at `server` by `code`: the id it is known by there.
/// It is registered from there on, even where the script failed at what comes after (its service, lingering), which is
/// told beside it. `registered` is told the id as soon as it is known: one that was there before is waited for until the
/// new version's trial ends, a minute after it connected.
fn install_daemon(
    ssh: &Ssh,
    place: &Place,
    server: &str,
    code: &str,
    registered: impl FnOnce(&str),
) -> Result<(String, Result<(), String>), String> {
    let env = format!("GASHO_CODE={}", quote(code));
    let args = format!("--server {} --name {}", quote(server), quote(place.shown()));
    let script = format!("{{\n{}{LINGER}}}\n", fetch_and_run("daemon", "", &env, &args));
    let mut registered = Some(registered);
    let mut hears = |said: &str| {
        // The last line may be half of one.
        let lines = said.rfind('\n').map_or("", |end| &said[..end]);
        if registered.is_some()
            && let Some(id) = registered_id(lines)
            && let Some(registered) = registered.take()
        {
            registered(&id);
        }
    };
    let (said, came) = ssh.run_heard(&place.target(), &script, &mut hears);
    match registered_id(&said) {
        Some(id) => {
            hears(&said);
            Ok((id, came))
        }
        None => Err(came.err().unwrap_or_else(|| last_of(&said))),
    }
}

/// Stops the gasho-daemon just installed, registered as `id` with another gasho-hub than the person's: whoever that is
/// runs agents on the machine until it is stopped. `why` it is, with what is left to the person where it cannot be.
pub fn take_back(ssh: &Ssh, place: &Place, id: &str, why: String) -> String {
    match ssh.run(&place.target(), &forget(id)) {
        Ok(_) => why,
        Err(_) => {
            let machine = [("machine", place.shown().into())];
            format!("{why}\n{}", i18n::text_with("setup-daemon-left", machine))
        }
    }
}

/// A gasho-daemon that [`take_in`] registered.
#[derive(Debug, PartialEq, Eq)]
pub struct TakenIn {
    /// What it is known by at the gasho-hub.
    pub id: String,
    /// The address it reached that gasho-hub at.
    pub server: String,
    /// Why it was not installed whole, though it is registered.
    pub came: Result<(), String>,
}

/// Installs a gasho-daemon on `place`, one more machine of the gasho-hub this app is registered with at `server`, by a
/// `code` of that gasho-hub. That this gasho-hub knows its id is the caller's to check, however the rest came, and
/// [`take_back`] where it does not. `registered` is told that id before the rest is waited for.
pub fn take_in(
    ssh: &Ssh,
    place: &Place,
    server: &str,
    code: &str,
    registered: impl FnOnce(&str),
) -> Result<TakenIn, String> {
    let server = reached_from(ssh, place, server)?;
    let (id, came) = install_daemon(ssh, place, &server, code, registered)?;
    Ok(TakenIn { id, server, came })
}

/// Where `place` reaches the gasho-hub that this device reaches at `server`: tried from there.
fn reached_from(ssh: &Ssh, place: &Place, server: &str) -> Result<String, String> {
    let mut at = url::Url::parse(server).map_err(|e| e.to_string())?;
    let host = at.host_str().unwrap_or_default().trim_matches(['[', ']']).to_owned();
    if is_loopback(&host) && !is_loopback(&place.host) {
        // gasho-hub is on this device, whose address is the one the machine sees ssh come from: none of its own where the
        // machine is this device too.
        let said = ssh.run(&place.target(), "echo \"$SSH_CONNECTION\"\n")?;
        if let Some(address) = said.split_whitespace().next().filter(|address| !is_loopback(address)) {
            let address: IpAddr = address.parse().map_err(|_| unreachable_relay(&host))?;
            at.set_ip_host(address).map_err(|()| unreachable_relay(&host))?;
        }
    }
    let server = at.as_str().trim_end_matches('/').to_owned();
    try_from(ssh, place, &server, at.host_str().unwrap_or_default())?;
    Ok(server)
}

/// Starts the gasho-daemon of `place` again, as its install.sh has the system run it.
pub fn start_again(ssh: &Ssh, place: &Place) -> Result<(), String> {
    ssh.run(&place.target(), START_AGAIN).map(|_| ())
}

/// That the relay cannot be connected to at `host`.
pub fn unreachable_relay(host: &str) -> String {
    i18n::text_with("setup-relay-unreachable", [("host", host.into())])
}

/// That the relay, connected to at `host`, takes no connection from Tailscale, and what to write there so that it does.
pub fn shut_out(host: &str) -> String {
    i18n::text_with("setup-relay-shut-out", [("host", host.into())])
}

/// Whether what connects to `host` from here does so over Tailscale.
pub fn is_on_tailscale(ssh: &Ssh, host: &str) -> bool {
    (ssh.addresses)(host).into_iter().any(is_tailscale)
}

/// Whether the address is one Tailscale gives: 100.64.0.0/10 and fd7a:115c:a1e0::/48, which gasho-hub calls `tailscale`.
fn is_tailscale(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip & Ipv4Addr::new(255, 192, 0, 0) == Ipv4Addr::new(100, 64, 0, 0),
        IpAddr::V6(ip) => ip & Ipv6Addr::from_bits(!0 << 80) == Ipv6Addr::new(0xfd7a, 0x115c, 0xa1e0, 0, 0, 0, 0, 0),
    }
}

fn is_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || (host.parse::<IpAddr>()).is_ok_and(|ip| ip.to_canonical().is_loopback())
}

/// gasho-hub's address on `host`, with an IPv6 address in brackets.
pub fn address(host: &str) -> String {
    if host.contains(':') {
        format!("http://[{host}]:{HUB_PORT}")
    } else {
        format!("http://{host}:{HUB_PORT}")
    }
}

/// `value` in single quotes, for sh.
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// The part of a script that fetches the install.sh of `what`, runs `before` and then it with `env` and `args` (for sh,
/// quoted). The file is fetched whole before it runs: `curl … | sh` would run an empty script, and succeed, when the fetch
/// fails. The script it goes in is in braces so that sh reads that whole before it runs any of it, and what it runs reads
/// none of it.
fn fetch_and_run(what: &str, before: &str, env: &str, args: &str) -> String {
    let url = format!("{RELEASES}/{what}/install.sh");
    format!(
        "f=$(mktemp) || exit 1\ntrap 'rm -f \"$f\"' EXIT\n\
         curl -fsSL '{url}' -o \"$f\" || {{ echo \"could not fetch {url}\" >&2; exit 1; }}\n\
         {before}{env} sh \"$f\" {args} </dev/null || exit $?\n"
    )
}

/// The code in what `gasho-hub pair` prints: `registration code: ABCD-EF23`.
fn parse_code(said: &str) -> Option<String> {
    (said.lines())
        .find_map(|line| line.trim().strip_prefix("registration code:"))
        .map(|code| code.trim().to_owned())
        .filter(|code| !code.is_empty())
}

/// The id in what gasho-daemon prints as it registers: `registered "<name>" (<id>) with <server>`, where the name may have
/// anything in it.
fn registered_id(said: &str) -> Option<String> {
    said.lines().rev().find_map(|line| {
        let (before, _) = line.trim().strip_prefix("registered \"")?.rsplit_once(") with ")?;
        Some(before.rsplit_once("\" (")?.1.to_owned())
    })
}

/// The last line of what a program said where it did not say what was asked of it.
fn last_of(said: &str) -> String {
    let last = said.lines().rev().find(|line| !line.trim().is_empty());
    last.unwrap_or_default().trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_gasho_prints_is_read() {
        assert_eq!(
            parse_code("gasho-hub 1.40.0\nregistration code: ABCD-EF23\nit is good for 10 minutes\n").as_deref(),
            Some("ABCD-EF23")
        );
        assert_eq!(parse_code("registration code: \n"), None);
        assert_eq!(
            registered_id("registered \"a\" (b) with c\" (m-1) with http://192.168.1.20:7742\nstarted\n").as_deref(),
            Some("m-1")
        );
    }

    #[test]
    fn an_address_of_tailscale_is_told_as_gasho_hub_tells_it() {
        let is = |ip: &str| is_tailscale(ip.parse().unwrap());
        for ip in [
            "100.64.0.0",
            "100.127.255.255",
            "::ffff:100.101.102.103",
            "fd7a:115c:a1e0::1",
            "fd7a:115c:a1e0:ffff:ffff:ffff:ffff:ffff",
        ] {
            assert!(is(ip), "{ip}");
        }
        for ip in [
            "100.63.255.255",
            "100.128.0.0",
            "192.168.1.20",
            "127.0.0.1",
            "fd7a:115c:a1e1::1",
            "::1",
        ] {
            assert!(!is(ip), "{ip}");
        }
    }

    #[test]
    fn the_scripts_quote_what_they_are_given() {
        assert_eq!(quote("it's"), r"'it'\''s'");
        assert_eq!(address("fd00::1"), "http://[fd00::1]:7742");
        assert!(is_loopback("127.0.0.1") && is_loopback("LOCALHOST") && !is_loopback("192.168.1.20"));
    }
}

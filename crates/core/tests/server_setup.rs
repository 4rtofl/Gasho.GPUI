// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The server setup over an `ssh` made up here (4rtofl/Gasho.GPUI#1236): it connects to nothing, asks as the real one
//! does, and runs each script in a home of its own with a made-up curl. Nothing of the person's `~/.ssh` is read.

#![cfg(all(feature = "canary", unix))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use gasho_gpui_core::i18n;
use gasho_gpui_core::server_setup::hosts::{self, Place};
use gasho_gpui_core::server_setup::install::{self, Install, Outcome, Part, State, TakenIn};
use gasho_gpui_core::server_setup::kept::{self, KeptMachines};
use gasho_gpui_core::server_setup::machines::{Edited, Fault, Machines, System};
use gasho_gpui_core::server_setup::software::{At, Card, Product, Software};
use gasho_gpui_core::server_setup::ssh::{Answer, Ask, Password, Prompt, Ssh, Target, Trouble, same_fingerprint};
use gasho_gpui_core::state::SetupTool;
use gasho_gpui_test_support::temp_dir;

const PRINT: &str = "SHA256:n4Q1dXk7uV0mZr8sYbT2LhEw9cJf3GpA6iKoRz5NvUe";
const SECRET: &str = "made-up-for-the-test";

/// Machines on Tailscale, and the name the first has there.
const RELAY: &str = "100.101.102.103";
const WORKER: &str = "100.101.102.104";
const NAMED: &str = "relay.tail0000.ts.net";

/// The made-up `ssh`. What each machine is, is in `machines/<name>`.
const SSH: &str = r#"#!/usr/bin/env bash
dir=$(cd "$(dirname "$0")" && pwd)
printf '%s\n' "$*" >>"$dir/args.log"
env >>"$dir/env.log"
user=dev port=22 show=
while :; do
  case "$1" in
    -F|-o) shift 2 ;;
    -l) user=$2; shift 2 ;;
    -p) port=$2; shift 2 ;;
    -G) show=1; shift ;;
    -T) shift ;;
    --) shift; break ;;
    *) echo "unknown option: $1" >&2; exit 255 ;;
  esac
done
name=$1; shift
if [ -n "$show" ]; then
  host=$name
  [ "$name" = build ] && host=192.168.1.20
  printf 'user %s\nhostname %s\nport %s\nuserknownhostsfile %s\n' "$user" "$host" "$port" "$dir/known_hosts"
  exit 0
fi
known=1 auth=key os=Linux down=
. "$dir/machines/$name" 2>/dev/null || down=1
if [ -n "$down" ]; then
  echo "ssh: connect to host $name port $port: Connection refused" >&2; exit 255
fi
if [ "$known" = 0 ] && [ ! -e "$dir/trusted-$name" ]; then
  answer=$("$SSH_ASKPASS" "The authenticity of host '$name ($name)' can't be established.
ED25519 key fingerprint is SHA256:n4Q1dXk7uV0mZr8sYbT2LhEw9cJf3GpA6iKoRz5NvUe.
This key is not known by any other names.
Are you sure you want to continue connecting (yes/no/[fingerprint])? ")
  if [ "$answer" != yes ]; then echo "Host key verification failed." >&2; exit 255; fi
  : >"$dir/trusted-$name"
fi
case "$auth" in
  refused) echo "$user@$name: Permission denied (publickey)." >&2; exit 255 ;;
  password)
    for _ in 1 2 3; do
      answer=$("$SSH_ASKPASS" "$user@$name's password: ") || answer=
      [ "$answer" = "$(cat "$dir/secret")" ] && break
      answer=
      echo "Permission denied, please try again." >&2
    done
    if [ -z "$answer" ]; then echo "$user@$name: Permission denied (publickey,password)." >&2; exit 255; fi ;;
esac
export HOME="$dir/home/$name" PATH="$dir/bin:$PATH" MACHINE="$name" MACHINE_OS="$os" SETUP_DIR="$dir"
mkdir -p "$HOME"
if [ "$os" = Windows ]; then
  cat >/dev/null
  if [ "$1" = sh ]; then
    echo "'sh' is not recognized as an internal or external command," >&2
    echo "operable program or batch file." >&2
    exit 1
  fi
fi
exec "$@"
"#;

/// Asks as this app does when `ssh` runs it, in bash: the app itself is in `tests/server_setup.rs` of the workspace.
const ASKPASS: &str = r#"#!/usr/bin/env bash
set -- "$1" $GASHO_SSH_ASKPASS
exec 3<>"/dev/tcp/127.0.0.1/$2" || exit 1
printf '%s\n%s\0' "$3" "$1" >&3
answer=$(cat <&3)
case "$answer" in y*) printf '%s\n' "${answer#y}" ;; *) exit 1 ;; esac
"#;

/// gasho's install.sh, and gasho-hub's own answer as it runs. One of `fails-<machine>` cannot fetch gasho-daemon's, and
/// the gasho-hub of `stopped-<machine>` runs once it is installed again, and one of `cut-off-<machine>` reaches no other machine. A gasho-hub at an address of Tailscale's takes the connections its
/// machine's hub.env has it take.
const CURL: &str = r#"#!/usr/bin/env bash
for url in "$@"; do case "$url" in http*) break ;; esac; done
case "$url" in
  http://127.0.0.1:7742/api/health) [ -e "$HOME/.local/bin/gasho-hub" ] && [ ! -e "$SETUP_DIR/stopped-$MACHINE" ] ;;
  */api/health)
    [ ! -e "$SETUP_DIR/cut-off-$MACHINE" ] || exit 7
    at=${url#http://}; at=${at%%:*}; ip=$at status=200
    [ "$at" != relay.tail0000.ts.net ] || ip=100.101.102.103
    case "$ip" in
      100.*) grep -q 'GASHO_ALLOW_NETS=.*tailscale' "$SETUP_DIR/home/$at/.config/gasho/hub.env" 2>/dev/null || status=403 ;;
    esac
    printf '%s %s' "$status" "$ip" ;;
  https://gasho.4rtofl.org/hub/install.sh) cp "$SETUP_DIR/hub.sh" "${!#}" ;;
  https://gasho.4rtofl.org/daemon/install.sh)
    if [ -e "$SETUP_DIR/fails-$MACHINE" ]; then echo "curl: (6) Could not resolve host" >&2; exit 6; fi
    cp "$SETUP_DIR/daemon.sh" "${!#}" ;;
  *) echo "curl: $url" >&2; exit 22 ;;
esac
"#;

/// gasho-hub reads its settings as it starts, which this does.
const HUB_INSTALL: &str = r#"mkdir -p "$HOME/.local/bin"
cp "$SETUP_DIR/bin/gasho-hub" "$HOME/.local/bin/gasho-hub"
echo "$MACHINE" >>"$SETUP_DIR/hubs.log"
rm -f "$SETUP_DIR/stopped-$MACHINE"
cp "$HOME/.config/gasho/hub.env" "$SETUP_DIR/starts-with" 2>/dev/null || :
"#;

const HUB: &str = r#"#!/usr/bin/env bash
if [ "$*" = devices ]; then
  : >>"$SETUP_DIR/devices.log"
  while read -r id; do echo "$id  machine  $id  (last seen: never)"; done <"$SETUP_DIR/devices.log"
  exit
fi
[ "$1 $2" = "pair --kind" ] || exit 2
echo "$3" >>"$SETUP_DIR/codes.log"
echo "registration code: CODE-$(wc -l <"$SETUP_DIR/codes.log" | tr -d ' ')"
"#;

/// One of `elsewhere-<machine>` is registered with another gasho-hub than the relay's, and one of `breaks-<machine>` fails
/// once it is registered, before there is a service. One of `on-trial-<machine>` waits for its new version's trial to end
/// after that.
const DAEMON_INSTALL: &str = r#"[ "$1" = --server ] && [ "$3" = --name ] && [ -n "$GASHO_CODE" ] || exit 2
echo "$MACHINE $2 $GASHO_CODE" >>"$SETUP_DIR/daemons.log"
[ -e "$SETUP_DIR/elsewhere-$MACHINE" ] || echo "m-$MACHINE" >>"$SETUP_DIR/devices.log"
mkdir -p "$HOME/.config/gasho"
echo "{\"machineId\": \"m-$MACHINE\"}" >"$HOME/.config/gasho/daemon.json"
echo "registered \"$4\" (m-$MACHINE) with $2"
if [ -e "$SETUP_DIR/breaks-$MACHINE" ]; then echo "could not write the service" >&2; exit 1; fi
while [ -e "$SETUP_DIR/on-trial-$MACHINE" ]; do sleep 0.05; done
"#;

/// `loginctl`, which leaves lingering of `no-linger-<machine>` to an administrator.
const LOGINS: &str = r#"#!/usr/bin/env bash
if [ -e "$SETUP_DIR/no-linger-$MACHINE" ]; then echo no; else echo yes; fi
"#;

/// `systemctl` and `launchctl`, which know of no service once it is stopped, nor of any on `breaks-<machine>`. One of
/// `goes-on-<machine>` stops none.
const SERVICES: &str = r#"#!/usr/bin/env bash
echo "$MACHINE $(basename "$0") $*" >>"$SETUP_DIR/services.log"
if [ "$1" = --user ] && [ -e "$SETUP_DIR/breaks-$MACHINE" ]; then
  [ "$2" = show ] || exit 1
  echo not-found
  exit
fi
[ "$1" != print ] || [ -e "$SETUP_DIR/goes-on-$MACHINE" ] || exit 1
[ "$1" != --user ] || [ ! -e "$SETUP_DIR/goes-on-$MACHINE" ]
"#;

struct Lan {
    dir: PathBuf,
    ssh: Ssh,
}

impl Drop for Lan {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}

impl Lan {
    /// The machines, each by its name and what it is.
    fn new(machines: &[(&str, &str)]) -> Self {
        let dir = temp_dir("server-setup").canonicalize().unwrap();
        fs::create_dir(dir.join("machines")).unwrap();
        fs::create_dir(dir.join("bin")).unwrap();
        for (name, is) in machines {
            fs::write(dir.join("machines").join(name), is).unwrap();
        }
        let program = |name: &str, text: &str| {
            let path = dir.join(name);
            fs::write(&path, text).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            path
        };
        let mut ssh = Ssh::new(program("askpass", ASKPASS));
        ssh.program = program("ssh", SSH);
        ssh.keygen = program("ssh-keygen", "#!/bin/sh\ngrep -q \"^$2 \" \"$4\"\n");
        ssh.config = Some(dir.join("config"));
        ssh.addresses = |host| match host {
            NAMED => vec![RELAY.parse().unwrap()],
            _ => host.parse().into_iter().collect(),
        };
        program("bin/curl", CURL);
        program("bin/curl.exe", CURL);
        program("bin/gasho-hub", HUB);
        program("bin/uname", "#!/bin/sh\necho \"$MACHINE_OS\"\n");
        program("bin/sw_vers", "#!/bin/sh\necho 26.1\n");
        program("bin/loginctl", LOGINS);
        program("bin/systemctl", SERVICES);
        program("bin/launchctl", SERVICES);
        program("hub.sh", HUB_INSTALL);
        program("daemon.sh", DAEMON_INSTALL);
        fs::write(dir.join("secret"), SECRET).unwrap();
        Self { dir, ssh }
    }

    fn connect(&self, name: &str, ask: impl FnMut(Ask) -> Answer) -> Result<String, Trouble> {
        self.ssh.connect(&place(name, "").target(), ask)
    }

    fn lines(&self, file: &str) -> Vec<String> {
        let text = fs::read_to_string(self.dir.join(file)).unwrap_or_default();
        text.lines().map(str::to_owned).collect()
    }

    fn hub_env(&self, machine: &str) -> PathBuf {
        self.dir.join("home").join(machine).join(".config/gasho/hub.env")
    }

    /// Has hub.env be there before the setup.
    fn write_hub_env(&self, machine: &str, text: &str) {
        let file = self.hub_env(machine);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// Has gasho-hub be there before the setup.
    fn put_hub(&self, machine: &str) {
        let bin = self.dir.join("home").join(machine).join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::copy(self.dir.join("bin/gasho-hub"), bin.join("gasho-hub")).unwrap();
    }
}

fn place(name: &str, os: &str) -> Place {
    Place {
        name: None,
        ssh: name.to_owned(),
        user: "dev".to_owned(),
        host: name.to_owned(),
        port: 22,
        os: os.to_owned(),
        device: None,
    }
}

fn nothing_asked(ask: Ask) -> Answer {
    panic!("asked {ask:?}")
}

/// The list with each of `machines` added, by its name and what it runs.
fn added(machines: &[(&str, &str)]) -> (Machines, Vec<u64>) {
    let mut list = Machines::default();
    let ids = (machines.iter())
        .map(|(name, os)| list.joined(place(name, ""), (*os).to_owned(), false))
        .collect();
    (list, ids)
}

/// Runs what may run until nothing more may, each job on a thread of its own, as the screen does. This app is
/// registered with every code it is given.
fn run(install: &mut Install, ssh: &Ssh) -> Vec<(String, String)> {
    let (ends, ended) = mpsc::channel();
    let (mut running, mut codes) = (0, Vec::new());
    loop {
        for work in install.start() {
            running += 1;
            let (ssh, ends) = (ssh.clone(), ends.clone());
            std::thread::spawn(move || ends.send((work.machine, work.part, work.run(&ssh))));
        }
        if running == 0 {
            return codes;
        }
        let (machine, part, end) = ended.recv().unwrap();
        running -= 1;
        if let Ok(Outcome::Code { server, code }) = &end {
            codes.push((server.clone(), code.clone()));
            install.app_registered(Ok(()));
        }
        install.ended(machine, part, end);
    }
}

// 完了の条件 3
#[test]
fn a_machine_that_takes_a_key_is_connected_to_without_a_question() {
    let lan = Lan::new(&[("build-01", ""), ("studio", "os=Darwin")]);
    assert!(lan.connect("build-01", nothing_asked).is_ok());
    assert_eq!(lan.connect("studio", nothing_asked).as_deref(), Ok("macOS 26.1"));
}

// 完了の条件 4
#[test]
fn a_machine_not_met_before_is_trusted_by_the_person_alone() {
    let lan = Lan::new(&[("nas", "known=0")]);
    let mut asked = Vec::new();
    let refused = lan.connect("nas", |ask| {
        asked.push(ask);
        Answer::GiveUp
    });
    assert_eq!(refused, Err(Trouble::GivenUp));
    assert_eq!(asked, [Ask::Fingerprint(PRINT.to_owned())]);
    assert!(!lan.dir.join("trusted-nas").exists(), "ssh was not told yes");

    assert!(lan.connect("nas", |_| Answer::Trust).is_ok());
    assert!(lan.connect("nas", nothing_asked).is_ok(), "it is known from then on");
}

// 完了の条件 4: two machines with one key (a copy of a disk) are two machines.
#[test]
fn a_machine_trusted_does_not_trust_another_that_shows_the_same_fingerprint() {
    let lan = Lan::new(&[("nas", "known=0"), ("copy", "known=0")]);
    assert!(lan.connect("nas", |_| Answer::Trust).is_ok());
    let mut asked = Vec::new();
    let refused = lan.connect("copy", |ask| {
        asked.push(ask);
        Answer::GiveUp
    });
    assert_eq!(refused, Err(Trouble::GivenUp));
    assert_eq!(asked, [Ask::Fingerprint(PRINT.to_owned())]);
    assert!(!lan.dir.join("trusted-copy").exists(), "ssh was not told yes");

    // A config that writes the keys nowhere: the machine trusted is not asked about again.
    fs::remove_file(lan.dir.join("trusted-nas")).unwrap();
    assert!(lan.connect("nas", nothing_asked).is_ok());
}

// 完了の条件 5
#[test]
fn a_fingerprint_written_is_the_one_shown_or_not() {
    assert!(same_fingerprint(PRINT, PRINT));
    assert!(same_fingerprint(&format!("  {} ", &PRINT["SHA256:".len()..]), PRINT));
    for other in ["", "SHA256:", "yes", &PRINT[..PRINT.len() - 1], &PRINT.to_lowercase()] {
        assert!(!same_fingerprint(other, PRINT), "{other:?}");
    }
}

// 完了の条件 6
#[test]
fn a_machine_that_takes_no_password_asks_for_none() {
    let lan = Lan::new(&[("gpu-01", "auth=refused")]);
    assert_eq!(lan.connect("gpu-01", nothing_asked), Err(Trouble::Refused));
}

#[test]
fn a_password_that_is_not_right_is_asked_for_again_and_a_right_one_is_not() {
    let lan = Lan::new(&[("studio", "auth=password")]);
    let mut again = Vec::new();
    let connected = lan.connect("studio", |ask| {
        let Ask::Password { again: this } = ask else {
            panic!("{ask:?}")
        };
        again.push(this);
        // More than one ssh asks for.
        Answer::Password(Password::new(if again.len() == 5 { SECRET } else { "wrong" }))
    });
    assert!(connected.is_ok(), "{connected:?}");
    assert_eq!(again, [false, true, true, true, true]);
    let said = lan.ssh.run(&place("studio", "").target(), "echo here\n");
    assert_eq!(said.as_deref(), Ok("here\n"), "what was answered is kept for the setup");
}

#[test]
fn a_password_is_there_for_each_ssh_that_runs_at_once() {
    let lan = Lan::new(&[("studio", "auth=password")]);
    let to = place("studio", "").target();
    let password = |_| Answer::Password(Password::new(SECRET));
    lan.connect("studio", password).unwrap();
    std::thread::scope(|scope| {
        let runs: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| lan.ssh.run(&to, "sleep 0.2; echo here\n")))
            .collect();
        for run in runs {
            assert_eq!(run.join().unwrap().as_deref(), Ok("here\n"));
        }
    });
}

#[test]
fn a_password_changed_on_the_machine_since_is_asked_for_again() {
    let lan = Lan::new(&[("studio", "auth=password")]);
    let password = |_| Answer::Password(Password::new(SECRET));
    lan.connect("studio", password).unwrap();
    fs::write(lan.dir.join("secret"), "another").unwrap();
    let mut asked = 0;
    let connected = lan.connect("studio", |ask| {
        asked += 1;
        assert!(matches!(ask, Ask::Password { .. }), "{ask:?}");
        Answer::Password(Password::new("another"))
    });
    assert!(connected.is_ok(), "{connected:?}");
    assert_eq!(asked, 1);
}

#[test]
fn an_ssh_that_is_not_waited_for_any_more_ends() {
    let lan = Lan::new(&[("build-01", "")]);
    let (ssh, running) = lan.ssh.stoppable();
    let to = place("build-01", "").target();
    let (ends, ended) = mpsc::channel();
    std::thread::spawn(move || ends.send(ssh.run(&to, "exec sleep 60\n")));
    std::thread::sleep(std::time::Duration::from_millis(200));
    drop(running);
    let came = ended.recv_timeout(std::time::Duration::from_secs(10));
    assert!(matches!(came, Ok(Err(_))), "{came:?}");
}

#[test]
fn a_machine_that_does_not_answer_says_so() {
    let lan = Lan::new(&[]);
    let Err(Trouble::Unreachable(why)) = lan.connect("gone", nothing_asked) else {
        panic!("it is not there")
    };
    assert_eq!(why, "ssh: connect to host gone port 22: Connection refused");
}

#[test]
fn what_ssh_asks_is_told_apart() {
    assert_eq!(Prompt::read("dev@nas's password: "), Prompt::Password);
    assert_eq!(Prompt::read("(dev@nas) Password: "), Prompt::Password);
    for other in [
        "Enter passphrase for key '/home/dev/.ssh/id_ed25519': ",
        "(dev@nas) Verification code: ",
        "",
    ] {
        assert_eq!(Prompt::read(other), Prompt::Other, "{other:?}");
    }
}

// 完了の条件 7
#[test]
fn both_machines_and_the_app_are_registered_with_the_relay() {
    let lan = Lan::new(&[("build-01", ""), ("studio", "os=Darwin auth=password")]);
    let password = |_| Answer::Password(Password::new(SECRET));
    lan.connect("studio", password).unwrap();
    let (list, ids) = added(&[("build-01", "Ubuntu 24.04"), ("studio", "macOS 26.1")]);
    let relay = list.relay().unwrap();
    assert_eq!(relay.id, ids[0]);
    let workers = list.workers().iter().map(|m| (m.id, m.place.clone())).collect();
    let mut install = Install::new((relay.id, relay.place.clone()), workers);
    let codes = run(&mut install, &lan.ssh);
    assert!(install.is_done(), "{:?}", install.jobs());
    assert_eq!(lan.lines("hubs.log"), ["build-01"]);
    assert_eq!(codes.len(), 1);
    assert_eq!(codes[0].0, "http://build-01:7742");
    let mut kinds = lan.lines("codes.log");
    kinds.sort();
    assert_eq!(kinds, ["browser", "machine", "machine"]);
    let mut daemons: Vec<String> = (lan.lines("daemons.log").iter())
        .map(|line| line.rsplit_once(' ').unwrap().0.to_owned())
        .collect();
    daemons.sort();
    assert_eq!(
        daemons,
        ["build-01 http://127.0.0.1:7742", "studio http://build-01:7742"]
    );
    assert_eq!(install.registered(ids[0]), Some("m-build-01"));
    assert_eq!(install.registered(ids[1]), Some("m-studio"));
}

// 完了の条件 8
#[test]
fn one_machine_that_fails_leaves_the_other_and_is_tried_again_alone() {
    let lan = Lan::new(&[("build-01", ""), ("gpu-01", "")]);
    fs::write(lan.dir.join("fails-gpu-01"), "").unwrap();
    let machines = [
        (1, place("build-01", "Ubuntu 24.04")),
        (2, place("gpu-01", "Ubuntu 22.04")),
    ];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    let why = "could not fetch https://gasho.4rtofl.org/daemon/install.sh".to_owned();
    assert_eq!(failed(&install), [(2, Part::Daemon, why)]);
    assert_eq!(install.jobs().iter().filter(|job| job.state == State::Done).count(), 3);

    fs::remove_file(lan.dir.join("fails-gpu-01")).unwrap();
    install.again();
    run(&mut install, &lan.ssh);
    assert!(install.is_done());
    assert_eq!(lan.lines("hubs.log").len(), 1, "gasho-hub is not installed again");
    let daemons = lan.lines("daemons.log");
    assert_eq!(daemons.iter().filter(|line| line.starts_with("build-01")).count(), 1);
}

// 完了の条件 9
#[test]
fn the_relay_recommended_is_linux_rather_than_windows() {
    let (list, ids) = added(&[
        ("desk", "Windows"),
        ("studio", "macOS 26.1"),
        ("build-01", "Ubuntu 24.04"),
    ]);
    assert_eq!(list.recommended().map(|m| m.id), Some(ids[2]));
    let (list, ids) = added(&[("desk", "Windows"), ("studio", "macOS 26.1")]);
    assert_eq!(list.recommended().map(|m| m.id), Some(ids[1]));
}

#[test]
fn the_relay_the_person_picks_is_kept() {
    let (mut list, ids) = added(&[("build-01", "Ubuntu 24.04"), ("desk", "Windows")]);
    list.pick_relay(ids[1]);
    assert_eq!(list.relay().map(|m| m.id), Some(ids[1]));
    let found: Vec<u64> = list.relays("DES").iter().map(|m| m.id).collect();
    assert_eq!(found, [ids[1]]);
    let only = list.joined(place("relay", ""), "Debian 13".to_owned(), true);
    assert_eq!(list.relay().map(|m| m.id), Some(only), "one added for the relay is it");
    assert!(list.workers().iter().all(|m| m.id != only));
    assert!(list.shown().all(|m| m.id != only));
    list.leave(only);
    assert_eq!(list.relay().map(|m| m.id), Some(ids[0]));
}

// 完了の条件 10, and 4rtofl/Gasho.GPUI#1274's 5
#[test]
fn gasho_hub_is_not_installed_on_windows() {
    let lan = Lan::new(&[("desk", "os=Windows"), ("build-01", "")]);
    lan.put_hub("desk");
    assert_eq!(lan.connect("desk", nothing_asked).as_deref(), Ok("Windows"));
    let (mut list, ids) = added(&[("desk", "Windows"), ("build-01", "Ubuntu 24.04")]);
    list.pick_relay(ids[0]);
    assert!(list.leaves_windows_out());
    let workers: Vec<_> = list.workers().iter().map(|m| (m.id, m.place.clone())).collect();
    assert_eq!(workers.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [ids[1]]);
    let mut install = Install::new((ids[0], list.relay().unwrap().place.clone()), workers);
    run(&mut install, &lan.ssh);
    assert!(install.is_done(), "{:?}", install.jobs());
    assert!(lan.lines("hubs.log").is_empty(), "the person installs it");
}

// 4rtofl/Gasho.GPUI#1274's 5: `gasho-hub pair` makes a code without a gasho-hub that runs.
#[test]
fn a_relay_on_windows_is_gone_on_with_once_its_gasho_hub_runs() {
    let lan = Lan::new(&[("desk", "os=Windows"), ("build-01", "")]);
    let relay = (1, place("desk", "Windows"));
    let mut install = Install::new(relay, vec![(2, place("build-01", "Ubuntu 24.04"))]);
    assert_eq!(run(&mut install, &lan.ssh), []);
    let why = i18n::text_with("setup-relay-windows-off", [("machine", "desk".into())]);
    assert_eq!(failed(&install), [(1, Part::Relay, why)]);
    assert!(lan.lines("codes.log").is_empty(), "nothing was registered");
    assert!(lan.lines("daemons.log").is_empty());

    lan.put_hub("desk");
    install.again();
    assert_eq!(run(&mut install, &lan.ssh).len(), 1);
    assert!(install.is_done(), "{:?}", install.jobs());
}

fn tool(json: &str) -> SetupTool {
    serde_json::from_str(json).unwrap()
}

fn failed(install: &Install) -> Vec<(u64, Part, String)> {
    (install.failed())
        .map(|(job, why)| (job.machine, job.part, why.to_owned()))
        .collect()
}

// 完了の条件 16
#[test]
fn a_gasho_daemon_the_relay_does_not_know_is_stopped_and_not_done() {
    let lan = Lan::new(&[("build-01", ""), ("gpu-01", ""), ("studio", "os=Darwin")]);
    for machine in ["gpu-01", "studio"] {
        fs::write(lan.dir.join(format!("elsewhere-{machine}")), "").unwrap();
    }
    let registration = |machine: &str| lan.dir.join("home").join(machine).join(".config/gasho/daemon.json");
    let machines = [
        (1, place("build-01", "Ubuntu 24.04")),
        (2, place("gpu-01", "Ubuntu 22.04")),
        (3, place("studio", "macOS 26.1")),
    ];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    let why = i18n::text_with("setup-relay-another", [("server", "http://build-01:7742".into())]);
    assert_eq!(
        failed(&install),
        [(2, Part::Daemon, why.clone()), (3, Part::Daemon, why)]
    );
    assert_eq!(install.registered(1), Some("m-build-01"));
    assert_eq!((install.registered(2), install.registered(3)), (None, None));
    assert!(registration("build-01").exists());
    assert!(!registration("gpu-01").exists() && !registration("studio").exists());
    let services = lan.lines("services.log");
    assert!(services.contains(&"gpu-01 systemctl --user disable --now gasho-daemon".to_owned()));
    assert!(
        services
            .iter()
            .any(|line| line.starts_with("studio launchctl bootout gui/"))
    );
    assert!(
        !services.iter().any(|line| line.starts_with("build-01")),
        "{services:?}"
    );

    fs::remove_file(lan.dir.join("elsewhere-gpu-01")).unwrap();
    fs::remove_file(lan.dir.join("elsewhere-studio")).unwrap();
    install.again();
    run(&mut install, &lan.ssh);
    assert!(install.is_done(), "{:?}", install.jobs());
}

// 完了の条件 16: the script goes on after the registration, and what it fails at then is not what matters.
#[test]
fn a_gasho_daemon_the_relay_does_not_know_is_stopped_though_the_script_failed_after_it() {
    let lan = Lan::new(&[("build-01", ""), ("gpu-01", ""), ("nas", ""), ("studio", "os=Darwin")]);
    for file in [
        "elsewhere-gpu-01",
        "no-linger-gpu-01",
        "elsewhere-nas",
        "breaks-nas",
        "elsewhere-studio",
        "breaks-studio",
    ] {
        fs::write(lan.dir.join(file), "").unwrap();
    }
    let machines = [
        (1, place("build-01", "Ubuntu 24.04")),
        (2, place("gpu-01", "Ubuntu 22.04")),
        (3, place("nas", "Debian 13")),
        (4, place("studio", "macOS 26.1")),
    ];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    let why = i18n::text_with("setup-relay-another", [("server", "http://build-01:7742".into())]);
    assert_eq!(
        failed(&install),
        [2, 3, 4].map(|machine| (machine, Part::Daemon, why.clone()))
    );
    let services = lan.lines("services.log");
    for machine in ["gpu-01", "nas", "studio"] {
        let registration = lan.dir.join("home").join(machine).join(".config/gasho/daemon.json");
        assert!(!registration.exists(), "{machine}");
        assert!(services.iter().any(|line| line.starts_with(machine)), "{services:?}");
    }
}

#[test]
fn lingering_an_administrator_is_to_allow_is_told_and_gone_on_from() {
    let lan = Lan::new(&[("build-01", ""), ("gpu-01", "")]);
    let refuses = lan.dir.join("no-linger-gpu-01");
    fs::write(&refuses, "").unwrap();
    let machines = [
        (1, place("build-01", "Ubuntu 24.04")),
        (2, place("gpu-01", "Ubuntu 22.04")),
    ];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    let told = failed(&install);
    assert!(
        matches!(&told[..], [(2, Part::Daemon, why)] if why.starts_with("sudo loginctl enable-linger ")),
        "{told:?}"
    );
    assert_eq!(install.registered(2), None, "it is not done");
    assert!(lan.dir.join("home/gpu-01/.config/gasho/daemon.json").exists());
    assert_eq!(
        lan.lines("services.log"),
        [""; 0],
        "it is the relay's: nothing is stopped"
    );

    fs::remove_file(refuses).unwrap();
    install.again();
    run(&mut install, &lan.ssh);
    assert!(install.is_done(), "{:?}", install.jobs());
    assert_eq!(install.registered(2), Some("m-gpu-01"));
}

#[test]
fn a_gasho_daemon_that_could_not_be_stopped_is_told_of() {
    let lan = Lan::new(&[("build-01", ""), ("gpu-01", "")]);
    for file in ["elsewhere-gpu-01", "goes-on-gpu-01"] {
        fs::write(lan.dir.join(file), "").unwrap();
    }
    let machines = [
        (1, place("build-01", "Ubuntu 24.04")),
        (2, place("gpu-01", "Ubuntu 22.04")),
    ];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    let another = i18n::text_with("setup-relay-another", [("server", "http://build-01:7742".into())]);
    let left = i18n::text_with("setup-daemon-left", [("machine", "gpu-01".into())]);
    assert_eq!(failed(&install), [(2, Part::Daemon, format!("{another}\n{left}"))]);
    let registration = lan.dir.join("home/gpu-01/.config/gasho/daemon.json");
    assert!(!registration.exists(), "it registers nowhere as it starts again");
}

// 完了の条件 17: what the app asks before it keeps its registration.
#[test]
fn the_relay_itself_tells_whether_it_knows_a_device() {
    let lan = Lan::new(&[("build-01", ""), ("desk", "os=Windows")]);
    let server = "http://192.168.1.20:7742";
    let check = |relay: &Place, id: &str| install::check_registered(&lan.ssh, relay, id, server);
    let (linux, windows) = (place("build-01", "Ubuntu 24.04"), place("desk", "Windows"));
    lan.put_hub("build-01");
    fs::write(lan.dir.join("devices.log"), "dev-1\ndev-22\n").unwrap();
    let another = i18n::text_with("setup-relay-another", [("server", server.into())]);
    for relay in [&linux, &windows] {
        assert_eq!(check(relay, "dev-22"), Ok(()));
        assert_eq!(check(relay, "dev-2"), Err(another.clone()), "the whole id is its own");
    }
    let gone = check(&place("gone", ""), "dev-1");
    assert!(
        gone.is_err_and(|why| why.contains("Connection refused")),
        "not known is not confirmed"
    );
}

// 完了の条件 18
#[test]
fn nothing_is_registered_from_a_machine_that_does_not_reach_the_relay() {
    let lan = Lan::new(&[
        ("build-01", ""),
        (
            "studio",
            "os=Darwin; export SSH_CONNECTION='127.0.0.1 50000 127.0.0.1 22'",
        ),
        ("gpu-01", "export SSH_CONNECTION='192.168.1.5 50000 192.168.1.52 22'"),
    ]);
    fs::write(lan.dir.join("cut-off-gpu-01"), "").unwrap();
    // This device, which another machine does not reach at the address the app has of it.
    let here = Place {
        host: "127.0.0.1".to_owned(),
        ..place("build-01", "Ubuntu 24.04")
    };
    let machines = [
        (1, here.clone()),
        (2, place("studio", "macOS 26.1")),
        (3, place("gpu-01", "Ubuntu 22.04")),
    ];
    let mut install = Install::new((1, here), machines.to_vec());
    run(&mut install, &lan.ssh);
    assert_eq!(
        failed(&install),
        [
            (2, Part::Daemon, install::unreachable_relay("127.0.0.1")),
            (3, Part::Daemon, install::unreachable_relay("192.168.1.5")),
        ]
    );
    let daemons = lan.lines("daemons.log");
    assert!(daemons.iter().all(|line| line.starts_with("build-01 ")), "{daemons:?}");
    let codes = lan.lines("codes.log");
    assert_eq!(
        codes.iter().filter(|kind| *kind == "machine").count(),
        1,
        "no code is made for them"
    );

    // One on the network that the machine is cut off from.
    let machines = [
        (1, place("build-01", "Ubuntu 24.04")),
        (3, place("gpu-01", "Ubuntu 22.04")),
    ];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    assert_eq!(
        failed(&install),
        [(3, Part::Daemon, install::unreachable_relay("build-01"))]
    );
}

/// gasho-hub on `relay`, and a gasho-daemon on it and on `worker`.
fn set_up(lan: &Lan, relay: &str, worker: &str) -> Install {
    let machines = [(1, place(relay, "Ubuntu 24.04")), (2, place(worker, "Ubuntu 22.04"))];
    let mut install = Install::new(machines[0].clone(), machines.to_vec());
    run(&mut install, &lan.ssh);
    install
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 1
#[test]
fn a_relay_on_tailscale_takes_connections_from_there_as_it_starts() {
    for (relay, before, after) in [
        (RELAY, None, "GASHO_ALLOW_NETS=lan,tailscale\n"),
        // The name leads to it.
        (NAMED, None, "GASHO_ALLOW_NETS=lan,tailscale\n"),
        // What is there stays, and its last line is a line of its own.
        (
            RELAY,
            Some("# GASHO_ALLOW_NETS=lan\nGASHO_LATEST_CHECK=off"),
            "# GASHO_ALLOW_NETS=lan\nGASHO_LATEST_CHECK=off\nGASHO_ALLOW_NETS=lan,tailscale\n",
        ),
    ] {
        let lan = Lan::new(&[(relay, ""), (WORKER, "")]);
        if let Some(before) = before {
            lan.write_hub_env(relay, before);
        }
        let install = set_up(&lan, relay, WORKER);
        assert!(install.is_done(), "{relay}: {:?}", install.jobs());
        assert_eq!(fs::read_to_string(lan.hub_env(relay)).unwrap(), after);
        assert_eq!(fs::read_to_string(lan.dir.join("starts-with")).unwrap(), after);
        assert!(!lan.hub_env(WORKER).exists(), "gasho-daemon has nothing of it");
    }
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 1: this device is the relay, and the machine reaches it over Tailscale.
#[test]
fn this_device_as_the_relay_takes_connections_from_a_machine_on_tailscale() {
    let lan = Lan::new(&[("127.0.0.1", ""), (WORKER, ""), ("192.168.1.52", "")]);
    let relay = (1, place("127.0.0.1", "Ubuntu 24.04"));
    for (worker, written) in [("192.168.1.52", false), (WORKER, true)] {
        let mut install = Install::new(relay.clone(), vec![(2, place(worker, "Ubuntu 22.04"))]);
        run(&mut install, &lan.ssh);
        assert_eq!(lan.hub_env("127.0.0.1").exists(), written, "{worker}");
        fs::remove_file(lan.dir.join("home/127.0.0.1/.local/bin/gasho-hub")).unwrap();
    }
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 2
#[test]
fn a_relay_on_the_lan_is_left_as_it_takes_connections() {
    for relay in ["192.168.1.20", "build-01"] {
        let lan = Lan::new(&[(relay, ""), ("192.168.1.52", "")]);
        let install = set_up(&lan, relay, "192.168.1.52");
        assert!(install.is_done(), "{relay}: {:?}", install.jobs());
        assert!(!lan.hub_env(relay).exists());
    }
    let lan = Lan::new(&[("192.168.1.20", ""), ("192.168.1.52", "")]);
    lan.write_hub_env("192.168.1.20", "GASHO_LATEST_CHECK=off\n");
    assert!(set_up(&lan, "192.168.1.20", "192.168.1.52").is_done());
    assert_eq!(
        fs::read_to_string(lan.hub_env("192.168.1.20")).unwrap(),
        "GASHO_LATEST_CHECK=off\n"
    );
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 3
#[test]
fn what_a_relay_was_set_to_take_stays_and_what_it_lacks_is_told() {
    let why = install::shut_out(RELAY);
    assert!(
        why.contains(RELAY) && why.contains("GASHO_ALLOW_NETS=lan,tailscale"),
        "{why}"
    );
    for (set, enough) in [
        ("GASHO_ALLOW_NETS=lan\n", false),
        ("GASHO_ALLOW_NETS=\n", false),
        ("  export GASHO_ALLOW_NETS = 192.168.1.0/24", false),
        ("GASHO_ALLOW_NETS=tailscale\n", true),
    ] {
        let lan = Lan::new(&[(RELAY, ""), (WORKER, "")]);
        lan.write_hub_env(RELAY, set);
        let mut install = set_up(&lan, RELAY, WORKER);
        assert_eq!(fs::read_to_string(lan.hub_env(RELAY)).unwrap(), set);
        if enough {
            assert!(install.is_done(), "{set}: {:?}", install.jobs());
            continue;
        }
        assert_eq!(failed(&install), [(2, Part::Daemon, why.clone())], "{set}");
        let codes = lan.lines("codes.log");
        assert_eq!(codes.iter().filter(|kind| *kind == "machine").count(), 1, "{set}");

        // Once the person has written it, what failed goes on.
        lan.write_hub_env(RELAY, "GASHO_ALLOW_NETS=lan,tailscale\n");
        install.again();
        run(&mut install, &lan.ssh);
        assert!(install.is_done(), "{set}: {:?}", install.jobs());
    }
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 3: it would take the connections only once started again, which is the person's to do.
#[test]
fn a_relay_that_was_there_is_told_of_and_not_changed() {
    let lan = Lan::new(&[(RELAY, ""), (WORKER, "")]);
    lan.put_hub(RELAY);
    let install = set_up(&lan, RELAY, WORKER);
    assert!(!lan.hub_env(RELAY).exists());
    assert_eq!(failed(&install), [(2, Part::Daemon, install::shut_out(RELAY))]);
    assert!(
        lan.lines("hubs.log").is_empty(),
        "install.sh would update it, and start it again"
    );
}

// 4rtofl/Gasho.GPUI#1262: on the LAN too, and one that does not run is started by install.sh.
#[test]
fn a_relay_that_runs_is_not_installed_again() {
    for stopped in [false, true] {
        let lan = Lan::new(&[("192.168.1.20", ""), ("192.168.1.52", "")]);
        lan.put_hub("192.168.1.20");
        if stopped {
            fs::write(lan.dir.join("stopped-192.168.1.20"), "").unwrap();
        }
        let install = set_up(&lan, "192.168.1.20", "192.168.1.52");
        assert!(install.is_done(), "{:?}", install.jobs());
        assert_eq!(lan.lines("hubs.log").len(), usize::from(stopped));
    }
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 3: 設定 › 端末 adds a machine to the relay there is.
#[test]
fn one_more_machine_is_told_that_the_relay_takes_nothing_from_tailscale() {
    let lan = Lan::new(&[(WORKER, "")]);
    let server = format!("http://{RELAY}:7742");
    let take = || install::take_in(&lan.ssh, &place(WORKER, "Ubuntu 22.04"), &server, "ABCD-EF23", |_| {});
    assert_eq!(take(), Err(install::shut_out(RELAY)));
    assert!(lan.lines("daemons.log").is_empty());
    lan.write_hub_env(RELAY, "GASHO_ALLOW_NETS=lan,tailscale\n");
    assert_eq!(take().map(|taken| taken.id).as_deref(), Ok("m-100.101.102.104"));
}

// 完了の条件 11
#[test]
fn nothing_is_asked_for_before_its_terms_are_agreed_to() {
    let mut software = Software::new([(1, "build-01"), (2, "studio")]);
    software.told(1, vec![tool(r#"{"id":"codex","installed":false}"#)]);
    software.told(2, vec![tool(r#"{"id":"codex","installed":false}"#)]);
    let terms = software.terms(Product::Codex, None).unwrap();
    assert_eq!(terms.machines, [1, 2]);
    assert!(!terms.product.terms().is_empty());
    assert!(software.take_wanted(1).is_empty() && software.take_wanted(2).is_empty());
    assert_eq!(software.card(Product::Codex), Card::Missing);

    software.install(terms.agree());
    assert_eq!(software.take_wanted(1), [Product::Codex], "what was agreed to alone");
    assert_eq!(software.card(Product::Codex), Card::Waiting);
    assert_eq!(software.card(Product::Claude), Card::Missing);
}

#[test]
fn what_is_asked_for_waits_for_the_machine_to_tell_what_it_has() {
    let mut software = Software::new([(1, "build-01")]);
    software.install(software.terms(Product::Claude, None).unwrap().agree());
    assert!(software.take_wanted(1).is_empty());
    software.told(
        1,
        vec![tool(
            r#"{"id":"claude","installed":true,"login":"loginRequired","canLogin":true}"#,
        )],
    );
    assert!(software.take_wanted(1).is_empty(), "it is there already");
    assert_eq!(software.card(Product::Claude), Card::Login);
    assert!(software.can_login(1, Product::Claude) && software.has_agent());
}

#[test]
fn the_cards_follow_the_machines() {
    let mut software = Software::new([(1, "build-01"), (2, "studio")]);
    let all = |state: &str| tool(&format!(r#"{{"id":"qwen","installed":false,"install":{state}}}"#));
    software.told(1, vec![all(r#"{"state":"downloading"}"#)]);
    software.told(2, vec![all(r#"{"state":"failed","error":"no space"}"#)]);
    assert_eq!(software.card(Product::Qwen), Card::Running);
    software.told_one(1, tool(r#"{"id":"qwen","installed":true,"login":"available"}"#));
    assert_eq!(software.card(Product::Qwen), Card::Failed);
    let at: Vec<At> = software.on(Product::Qwen).map(|(_, _, at)| at).collect();
    assert_eq!(at, [At::Done, At::Failed("no space".to_owned())]);
    software.again(Product::Qwen);
    assert_eq!(software.take_wanted(2), [Product::Qwen]);
    software.answered(2, Product::Qwen, Some("offline".to_owned()));
    software.told_one(2, tool(r#"{"id":"qwen","installed":false}"#));
    assert_eq!(software.card(Product::Qwen), Card::Failed);

    software.told_one(
        1,
        tool(r#"{"id":"git","installed":false,"manualCommand":"sudo apt-get install -y git"}"#),
    );
    assert_eq!(software.manual(Product::Git), [1]);
    software.told_one(1, tool(r#"{"id":"git","installed":true,"identity":{"name":"Dev"}}"#));
    assert_eq!(software.owes(Product::Git), [1]);
}

// 完了の条件 13
#[test]
fn the_password_is_left_nowhere() {
    let lan = Lan::new(&[("studio", "auth=password"), ("nas", "auth=password known=0")]);
    let mut list = Machines::default();
    for name in ["studio", "nas"] {
        let os = lan.connect(name, |ask| match ask {
            Ask::Fingerprint(_) => Answer::Trust,
            Ask::Password { .. } => Answer::Password(Password::new(SECRET)),
        });
        list.joined(place(name, ""), os.unwrap(), false);
    }
    let config = lan.dir.join("gasho").join("gpui-canary.json");
    kept::save(&config, list.kept()).unwrap();
    assert!(!config.exists(), "the app is as new as it was");
    assert_eq!(kept::load(&config).len(), 2);
    assert_eq!(
        fs::metadata(kept::path(&config)).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let machines: Vec<_> = list.workers().iter().map(|m| (m.id, m.place.clone())).collect();
    let mut install = Install::new(machines[0].clone(), machines);
    run(&mut install, &lan.ssh);
    assert!(install.is_done(), "{:?}", install.jobs());

    // Every file: the settings, the arguments and the environment ssh was run with, what the scripts left. The made-up
    // machines' own is where they look up what is right.
    let mut looked_at = 0;
    each_file(&lan.dir, &mut |path| {
        if path != lan.dir.join("secret") {
            looked_at += 1;
            let text = String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned();
            assert!(!text.contains(SECRET), "{}", path.display());
        }
    });
    assert!(looked_at > 12 && !lan.lines("args.log").is_empty() && !lan.lines("env.log").is_empty());
    assert_eq!(format!("{:?}", Password::new(SECRET)), "Password(…)");
}

fn each_file(dir: &Path, look: &mut dyn FnMut(&Path)) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            each_file(&path, look)
        } else {
            look(&path)
        }
    }
}

#[test]
fn the_machines_met_before_are_listed() {
    let lan = Lan::new(&[]);
    let home = lan.dir.join("home");
    fs::create_dir(&home).unwrap();
    fs::write(
        lan.dir.join("config"),
        "Host build\n  HostName 192.168.1.20\nHost *.lan never-met\n",
    )
    .unwrap();
    let met = "192.168.1.20 ssh-ed25519 A\nstudio.local ssh-ed25519 A\n[nas]:2222 ssh-ed25519 A\n\
               github.com ssh-ed25519 A\n|1|a|b ssh-ed25519 A\n";
    fs::write(lan.dir.join("known_hosts"), met).unwrap();
    let known = hosts::known(&lan.ssh, &home);
    let listed: Vec<_> = known.iter().map(|place| (place.shown(), place.address())).collect();
    assert_eq!(
        listed,
        [
            ("build", "dev@192.168.1.20".to_owned()),
            ("studio.local", "dev@studio.local".to_owned()),
            ("nas", "dev@nas:2222".to_owned()),
        ]
    );
    assert_eq!(
        known[0].target(),
        Target {
            name: "build".to_owned(),
            user: Some("dev".to_owned()),
            port: Some(22)
        }
    );
}

#[test]
fn what_the_person_writes_of_a_machine_is_checked() {
    let (mut list, ids) = added(&[("build-01", "Ubuntu 24.04"), ("studio", "macOS 26.1")]);
    assert_eq!(list.write("", "nas", ""), Err(Fault::NoNameOrHost));
    assert_eq!(list.write("nas", "dev@", ""), Err(Fault::NoNameOrHost));
    assert_eq!(
        list.write("nas", "-oProxyCommand=x", ""),
        Err(Fault::NoNameOrHost),
        "no option of ssh's"
    );
    for port in ["0", "65536", "+22", "ssh"] {
        assert_eq!(list.write("nas", "nas", port), Err(Fault::Port), "{port}");
    }
    assert_eq!(
        list.write("b", "build-01", ""),
        Err(Fault::Added("build-01".to_owned()))
    );
    let written = list.write(" nas ", "admin@192.168.1.50", "2222").unwrap();
    assert_eq!((written.name.as_str(), written.host.as_str()), ("nas", "192.168.1.50"));
    assert_eq!((written.user.as_deref(), written.port), (Some("admin"), Some(2222)));

    let id = ids[0];
    assert_eq!(list.edit(id, "b", "", "build-01", "22"), Err(Fault::NoUserOrHost));
    assert_eq!(
        list.edit(id, "b", "dev", "studio", "22"),
        Err(Fault::Listed("studio".to_owned()))
    );
    assert_eq!(
        list.edit(id, "b", "dev", "build-01", "22"),
        Ok(Edited { rejoin: false })
    );
    assert!(list.get(id).unwrap().added && list.get(id).unwrap().place.shown() == "b");
    assert_eq!(
        list.edit(id, "b", "root", "build-01", "22"),
        Ok(Edited { rejoin: true })
    );
    assert!(!list.get(id).unwrap().added, "it is connected to again");
    assert_eq!(list.get(id).unwrap().system(), System::Linux);
}

// 端末の画面（4rtofl/Gasho.Epic#2165）から、つないでいる中継サーバーにマシンを足す。
#[test]
fn one_more_machine_is_registered_with_the_relay_this_app_is_on() {
    let lan = Lan::new(&[
        ("gpu-01", "export SSH_CONNECTION='192.168.1.5 50000 192.168.1.52 22'"),
        ("studio", "os=Darwin"),
    ]);
    let linux = place("gpu-01", "Ubuntu 22.04");
    let take = |place: &Place, server: &str| install::take_in(&lan.ssh, place, server, "ABCD-EF23", |_| {});
    // This device, which another machine reaches at the address it sees ssh come from, at the same port.
    let here = take(&linux, "http://127.0.0.1:8742");
    let taken = |id: &str, server: &str, came: Result<(), String>| {
        let (id, server) = (id.to_owned(), server.to_owned());
        Ok(TakenIn { id, server, came })
    };
    assert_eq!(here, taken("m-gpu-01", "http://192.168.1.5:8742", Ok(())));
    let far = take(&place("studio", "macOS 26.1"), "https://gasho.example");
    assert_eq!(far, taken("m-studio", "https://gasho.example", Ok(())));
    assert_eq!(
        lan.lines("daemons.log"),
        [
            "gpu-01 http://192.168.1.5:8742 ABCD-EF23",
            "studio https://gasho.example ABCD-EF23"
        ]
    );
    assert!(lan.lines("hubs.log").is_empty() && lan.lines("codes.log").is_empty());

    // Where the script failed after the registration, the id is told all the same: whom it registered with is to check.
    let breaks = lan.dir.join("breaks-gpu-01");
    fs::write(&breaks, "").unwrap();
    let broken = take(&linux, "http://192.168.1.20:7742");
    let why = Err("could not write the service".to_owned());
    assert_eq!(broken, taken("m-gpu-01", "http://192.168.1.20:7742", why));
    fs::remove_file(breaks).unwrap();

    // One that gasho-hub turns out not to know is stopped again.
    assert_eq!(install::take_back(&lan.ssh, &linux, "m-gpu-01", "why".into()), "why");
    assert!(!lan.dir.join("home/gpu-01/.config/gasho/daemon.json").exists());
    fs::write(lan.dir.join("cut-off-gpu-01"), "").unwrap();
    assert_eq!(
        take(&linux, "http://192.168.1.20:7742"),
        Err(install::unreachable_relay("192.168.1.20"))
    );
}

// gasho-daemon は登録したあと、新しい版の試用の終わりを待つ。画面は、待たずに同じマシンの行と突き合わせる。
#[test]
fn what_a_machine_is_registered_as_is_told_before_its_install_ends() {
    let lan = Lan::new(&[("gpu-01", "")]);
    let on_trial = lan.dir.join("on-trial-gpu-01");
    fs::write(&on_trial, "").unwrap();
    let (tells, told) = mpsc::channel();
    let ssh = lan.ssh.clone();
    let installs = thread::spawn(move || {
        let tell = |id: &str| tells.send(id.to_owned()).unwrap();
        install::take_in(
            &ssh,
            &place("gpu-01", "Ubuntu 22.04"),
            "http://192.168.1.20:7742",
            "ABCD-EF23",
            tell,
        )
    });
    let id = told.recv_timeout(Duration::from_secs(10));
    let went_on = !installs.is_finished();
    fs::remove_file(on_trial).unwrap();
    assert_eq!(id.as_deref(), Ok("m-gpu-01"));
    assert!(went_on, "it was told while the install went on");
    assert_eq!(installs.join().unwrap().unwrap().id, "m-gpu-01");
    assert!(told.recv().is_err(), "it is told once");
}

#[test]
fn a_gasho_daemon_is_started_again_as_its_system_runs_it() {
    let lan = Lan::new(&[("gpu-01", ""), ("studio", "os=Darwin")]);
    install::start_again(&lan.ssh, &place("gpu-01", "Ubuntu 22.04")).unwrap();
    install::start_again(&lan.ssh, &place("studio", "macOS 26.1")).unwrap();
    let services = lan.lines("services.log");
    assert_eq!(services[0], "gpu-01 systemctl --user restart gasho-daemon");
    assert!(
        services[1].starts_with("studio launchctl kickstart -k gui/"),
        "{services:?}"
    );
    assert!(install::start_again(&lan.ssh, &place("gone", "")).is_err());
}

#[test]
fn how_a_machine_of_gasho_is_connected_to_is_kept_with_the_id_it_is_known_by() {
    let (mut list, ids) = added(&[("gpu-01", "Ubuntu 22.04"), ("studio", "macOS 26.1")]);
    list.leave(ids[0]);
    list.registered(ids[0], "m-gpu-01");
    // Connected to again, it is still that one.
    list.joined(place("gpu-01", ""), "Ubuntu 24.04".to_owned(), false);
    list.leave(ids[0]);
    assert_eq!(list.of_device("m-gpu-01").map(|m| m.id), Some(ids[0]));

    assert_eq!(list.rewrite(ids[0], "GPU", "ops@192.168.1.52", "2222"), Ok(()));
    let place = &list.of_device("m-gpu-01").unwrap().place;
    assert_eq!(place.address(), "ops@192.168.1.52:2222");
    assert_eq!((place.ssh.as_str(), place.shown()), ("192.168.1.52", "GPU"));
    assert_eq!(list.rewrite(ids[0], "", "x", ""), Err(Fault::NoNameOrHost));
    assert_eq!(list.rewrite(ids[0], "GPU", "x", "no"), Err(Fault::Port));

    let dir = temp_dir("machines-kept");
    let config = dir.join("gpui-canary.json");
    kept::save(&config, list.kept()).unwrap();
    let again = Machines::new(kept::load(&config));
    assert_eq!(
        again.of_device("m-gpu-01").map(|m| m.place.address()),
        Some("ops@192.168.1.52:2222".into())
    );
    fs::remove_dir_all(dir).ok();
    // Registered anew elsewhere, the id is that machine's alone.
    list.registered(ids[1], "m-gpu-01");
    assert_eq!(list.of_device("m-gpu-01").map(|m| m.id), Some(ids[1]));
}

/// The names of the machines kept beside the settings at `config`, each with the id it is known by.
fn known_as(config: &Path) -> Vec<(String, Option<String>)> {
    let kept = kept::load(config).into_iter();
    kept.map(|place| (place.host, place.device)).collect()
}

#[test]
fn two_lists_open_at_a_time_lose_nothing_of_each_other() {
    let dir = temp_dir("machines-two-lists");
    let config = dir.join("gpui-canary.json");
    let add = |list: &mut KeptMachines, name: &str| {
        list.change(|list| list.joined(place(name, ""), "Ubuntu 24.04".to_owned(), false))
    };
    let known = |name: &str, device: Option<&str>| (name.to_owned(), device.map(str::to_owned));
    let (mut one, mut other) = (KeptMachines::open(&config), KeptMachines::open(&config));
    let desk = add(&mut one, "desk");
    let nas = add(&mut other, "nas");
    one.change(|list| list.registered(desk, "m-desk"));
    assert_eq!(known_as(&config), [known("desk", Some("m-desk")), known("nas", None)]);

    // The same machine in the other list does not take the id it is known by away.
    let same = add(&mut other, "desk");
    assert_eq!(other.of_device("m-desk").map(|m| m.id), Some(same));
    assert_eq!(known_as(&config), [known("desk", Some("m-desk")), known("nas", None)]);

    // Moved in one of them, it does not come back from the other at the address of before, and is the one it was there.
    let moved = other.change(|list| list.rewrite(same, "desk", "dev@desk-2", ""));
    assert_eq!(moved, Ok(()));
    one.read();
    assert_eq!(
        one.of_device("m-desk").map(|m| (m.id, m.place.host.as_str())),
        Some((desk, "desk-2"))
    );
    add(&mut one, "gpu-01");
    let all = [
        known("desk-2", Some("m-desk")),
        known("nas", None),
        known("gpu-01", None),
    ];
    assert_eq!(known_as(&config), all);

    // What is only picked, or is known from the config of ssh alone, is not kept.
    other.change(|list| list.pick_relay(nas));
    other.change(|list| list.know(vec![place("met-before", "")]));
    assert_eq!(known_as(&config), all);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_list_whose_file_cannot_be_read_any_more_is_kept_whole() {
    let dir = temp_dir("machines-file-gone");
    let config = dir.join("gpui-canary.json");
    let mut list = KeptMachines::open(&config);
    for name in ["desk", "nas"] {
        fs::remove_file(kept::path(&config)).ok();
        list.change(|list| list.joined(place(name, ""), "Ubuntu 24.04".to_owned(), false));
    }
    assert_eq!(known_as(&config).len(), 2);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn the_software_of_machines_that_come_and_go_is_kept_for_those_that_stay() {
    let mut software = Software::default();
    software.follow([(1, "build-01"), (2, "studio")]);
    assert_eq!(software.at(1, Product::Git), None, "it has not told yet");
    software.told(
        1,
        vec![tool(r#"{"id":"git","installed":true}"#), tool(r#"{"id":"codex"}"#)],
    );
    software.follow([(3, "gpu-01"), (1, "build")]);
    assert_eq!(software.at(1, Product::Git), Some(At::Login));
    assert_eq!(software.at(1, Product::Codex), Some(At::Missing));
    assert_eq!(software.at(2, Product::Git), None);
    assert_eq!(
        software.terms(Product::Codex, Some(1)).map(|terms| terms.machines),
        Some(vec![1])
    );
}

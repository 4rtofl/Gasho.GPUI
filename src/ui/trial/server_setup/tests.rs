// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The screens of the server setup (4rtofl/Gasho.GPUI#1236): when it shows, what it asks as an `ssh` made up here asks it,
//! what it shows before anything is installed, and the way to a server the person has. What it does to the machines is
//! tested in `crates/core/tests/server_setup.rs`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gasho_gpui::server_setup::machines::Machines;
use gasho_gpui::server_setup::software::At;
use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::*;
use crate::ui::anim::set_motion_reduced;
use crate::ui::connection_tests::{connected, hub, online, register, saved, to_register, unregistered};
use crate::ui::parts::{run_until, window_for_test};
use crate::ui::reconnect::tests::end;
use crate::ui::sidebar::heading::tests::connect_to;
use crate::ui::test_hub::{Reply, Server, temp_dir};
use crate::ui::tests::{hub_event, root_for_test};

const PRINT: &str = "SHA256:n4Q1dXk7uV0mZr8sYbT2LhEw9cJf3GpA6iKoRz5NvUe";
const SECRET: &str = "made-up-for-the-test";

/// An `ssh` that connects to nothing: the machine `new` was not met before, `locked` takes no key nor password, `secret`
/// takes the password, `gone` does not answer, and any other takes a key.
const SSH: &str = r#"#!/usr/bin/env bash
show=
while [ "$1" != -- ]; do [ "$1" = -G ] && show=1; shift; done
shift; name=$1; shift
if [ -n "$show" ]; then printf 'user dev\nhostname %s\nport 22\n' "$name"; exit 0; fi
case "$name" in
  new)
    answer=$("$SSH_ASKPASS" "The authenticity of host 'new (new)' can't be established.
ED25519 key fingerprint is SHA256:n4Q1dXk7uV0mZr8sYbT2LhEw9cJf3GpA6iKoRz5NvUe.
This key is not known by any other names.
Are you sure you want to continue connecting (yes/no/[fingerprint])? ")
    if [ "$answer" != yes ]; then echo "Host key verification failed." >&2; exit 255; fi ;;
  locked) echo "dev@locked: Permission denied (publickey)." >&2; exit 255 ;;
  gone) echo "ssh: connect to host gone port 22: Connection refused" >&2; exit 255 ;;
  secret)
    for _ in 1 2 3; do
      answer=$("$SSH_ASKPASS" "dev@secret's password: ") || answer=
      [ "$answer" = made-up-for-the-test ] && break
      answer=
      echo "Permission denied, please try again." >&2
    done
    [ -n "$answer" ] || { echo "dev@secret: Permission denied (publickey,password)." >&2; exit 255; } ;;
esac
exec "$@"
"#;

/// Asks as this app does when `ssh` runs it: the app itself is in `tests/server_setup.rs`.
const ASKPASS: &str = r#"#!/usr/bin/env bash
set -- "$1" $GASHO_SSH_ASKPASS
exec 3<>"/dev/tcp/127.0.0.1/$2" || exit 1
printf '%s\n%s\0' "$3" "$1" >&3
answer=$(cat <&3)
case "$answer" in y*) printf '%s\n' "${answer#y}" ;; *) exit 1 ;; esac
"#;

pub(super) fn program(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

pub(super) fn setup_of(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<Setup> {
    root.read_with(cx, |root, _| root.setup.view.clone())
        .expect("the setup is there")
}

pub(super) fn is_drawn(selector: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.debug_bounds(selector).is_some()
}

#[track_caller]
pub(super) fn press(selector: &'static str, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(at.center(), Modifiers::none());
    cx.run_until_parked();
}

/// The app opened with nothing saved, with the made-up ssh and a home with nothing in it.
pub(super) fn first_run(app: &mut TestAppContext) -> (Entity<Root>, Entity<Setup>, &mut VisualTestContext, PathBuf) {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx, dir) = unregistered(app);
    cx.simulate_resize(size(px(1200.), px(900.)));
    let setup = setup_of(&root, cx);
    setup.update(cx, |setup, _| {
        setup.ssh.program = program(&dir, "ssh", SSH);
        setup.ssh.askpass = program(&dir, "askpass", ASKPASS);
        setup.home = Some(dir.join("home"));
    });
    (root, setup, cx, dir)
}

/// 「マシンを追加」, with `host` written in it and 「追加」 pressed.
fn add(setup: &Entity<Setup>, host: &str, cx: &mut VisualTestContext) {
    press("setup-machine-add", cx);
    setup.update(cx, |setup, cx| {
        Setup::write(&setup.fields.name, host, cx);
        Setup::write(&setup.fields.host, host, cx);
    });
    press("setup-add", cx);
}

pub(super) fn until_drawn(selector: &'static str, cx: &mut VisualTestContext) {
    run_until(cx, |cx| cx.debug_bounds(selector).is_some());
}

fn added(setup: &Entity<Setup>, cx: &mut VisualTestContext) -> Vec<String> {
    setup.read_with(cx, |setup, _| {
        let machines = setup.machines.shown().filter(|machine| machine.added);
        machines.map(|machine| machine.place.host.clone()).collect()
    })
}

fn nothing_goes_on(setup: &Entity<Setup>, cx: &mut VisualTestContext) {
    run_until(cx, |cx| setup.read_with(cx, |setup, _| setup.joining.is_none()));
}

#[gpui::test]
fn a_device_with_nothing_saved_opens_on_the_setup(app: &mut TestAppContext) {
    let (root, _, cx, dir) = first_run(app);
    assert!(is_drawn("setup-start", cx));
    assert!(!is_drawn("auth-card", cx), "nothing to register at yet");
    press("setup-start", cx);
    assert!(is_drawn("setup-servers", cx));
    press("setup-servers", cx);
    assert!(is_drawn("setup-next", cx));
    end(&root, cx, dir);
}

#[gpui::test]
fn a_registered_device_opens_as_ever(app: &mut TestAppContext) {
    let (root, cx, dir, _socket, _sockets) = connected(app, hub);
    assert!(!is_drawn("setup", cx));
    root.read_with(cx, |root, _| assert!(root.setup.view.is_none()));
    end(&root, cx, dir);
}

#[gpui::test]
fn a_registration_taken_away_is_registered_again_without_the_setup(app: &mut TestAppContext) {
    use crate::ui::reconnect::tests::started;
    use crate::ui::test_hub::{Reply, Request};

    let refuses = |request: &Request| match request.path.as_str() {
        "/api/me" => Reply::json(401, r#"{"error":"this browser is not registered"}"#),
        _ => hub(request),
    };
    let server = Server::start(refuses);
    let (root, cx, dir) = started(app, &server.url);
    run_until(cx, |cx| to_register(&root, cx));
    assert!(is_drawn("auth-card", cx));
    assert!(!is_drawn("setup", cx));
    end(&root, cx, dir);
}

#[gpui::test]
fn a_machine_not_met_before_is_added_by_yes_alone(app: &mut TestAppContext) {
    let (root, setup, cx, dir) = first_run(app);
    setup.update(cx, |setup, cx| setup.go(Page::Machines, cx));
    add(&setup, "new", cx);
    until_drawn("setup-print", cx);
    setup.read_with(cx, |setup, _| {
        let stage = setup.joining.as_ref().map(|joining| joining.stage.clone());
        let print = PRINT.to_owned();
        assert_eq!(stage, Some(Stage::Trust { print, written: false }));
    });
    press("setup-trust-no", cx);
    nothing_goes_on(&setup, cx);
    assert!(!is_drawn("setup-print", cx), "the dialog is closed");
    assert_eq!(added(&setup, cx), Vec::<String>::new());

    add(&setup, "new", cx);
    until_drawn("setup-print", cx);
    press("setup-trust-yes", cx);
    nothing_goes_on(&setup, cx);
    assert_eq!(added(&setup, cx), ["new"]);
    end(&root, cx, dir);
}

#[gpui::test]
fn a_fingerprint_that_differs_adds_no_machine(app: &mut TestAppContext) {
    let (root, setup, cx, dir) = first_run(app);
    setup.update(cx, |setup, cx| setup.go(Page::Machines, cx));
    add(&setup, "new", cx);
    until_drawn("setup-print", cx);
    press("setup-print-write", cx);
    let write = |print: &str, cx: &mut VisualTestContext| {
        setup.update(cx, |setup, cx| Setup::write(&setup.fields.print, print, cx));
        press("setup-print-match", cx);
    };
    write("", cx);
    assert!(is_drawn("setup-wrong", cx), "none was written");
    write("SHA256:0000000000000000000000000000000000000000000", cx);
    assert!(is_drawn("setup-wrong", cx));
    setup.read_with(cx, |setup, _| {
        assert_eq!(setup.wrong.as_deref(), Some(&*i18n::text("setup-print-differs")));
        assert!(setup.ssh_waits(), "ssh was told nothing");
    });
    assert_eq!(added(&setup, cx), Vec::<String>::new());
    write(PRINT, cx);
    nothing_goes_on(&setup, cx);
    assert_eq!(added(&setup, cx), ["new"]);
    end(&root, cx, dir);
}

#[gpui::test]
fn a_machine_that_takes_no_password_says_what_to_do(app: &mut TestAppContext) {
    let (root, setup, cx, dir) = first_run(app);
    setup.update(cx, |setup, cx| setup.go(Page::Machines, cx));
    add(&setup, "locked", cx);
    until_drawn("setup-join-again", cx);
    assert!(!is_drawn("setup-field-password", cx));
    press("setup-cancel", cx);
    nothing_goes_on(&setup, cx);
    assert_eq!(added(&setup, cx), Vec::<String>::new());
    end(&root, cx, dir);
}

#[gpui::test]
fn a_password_leaves_its_field_as_it_is_sent(app: &mut TestAppContext) {
    let (root, setup, cx, dir) = first_run(app);
    setup.update(cx, |setup, cx| setup.go(Page::Machines, cx));
    add(&setup, "secret", cx);
    until_drawn("setup-field-password", cx);
    let write = |password: &str, cx: &mut VisualTestContext| {
        setup.update(cx, |setup, cx| Setup::write(&setup.fields.password, password, cx));
        press("setup-connect", cx);
        setup.read_with(cx, |setup, cx| assert_eq!(setup.fields.password.read(cx).text(), ""));
    };
    write("not-it", cx);
    run_until(cx, |cx| setup.read_with(cx, |setup, _| setup.wrong.is_some()));
    write(SECRET, cx);
    nothing_goes_on(&setup, cx);
    assert_eq!(added(&setup, cx), ["secret"]);
    for file in fs::read_dir(&dir).unwrap().map(|file| file.unwrap().path()) {
        if file.is_file() && !file.ends_with("ssh") {
            let kept = fs::read_to_string(&file).unwrap();
            assert!(!kept.contains(SECRET), "{}", file.display());
        }
    }
    end(&root, cx, dir);
}

#[gpui::test]
fn a_machine_that_does_not_answer_leaves_what_was_written_to_be_put_right(app: &mut TestAppContext) {
    let (root, setup, cx, dir) = first_run(app);
    setup.update(cx, |setup, cx| setup.go(Page::Machines, cx));
    add(&setup, "gone", cx);
    until_drawn("setup-wrong", cx);
    setup.read_with(cx, |setup, cx| {
        assert!(matches!(setup.dialog, Some(Dialog::Add { .. })));
        assert_eq!(setup.fields.host.read(cx).text(), "gone");
    });
    end(&root, cx, dir);
}

pub(super) fn place(host: &str, os: &str) -> Place {
    Place {
        ssh: host.into(),
        host: host.into(),
        user: "dev".into(),
        port: hosts::PORT,
        os: os.into(),
        ..Place::default()
    }
}

// 4rtofl/Gasho.GPUI#1274, 5
#[gpui::test]
fn windows_as_the_relay_shows_the_way_to_the_exe_and_waits_for_it_to_run(app: &mut TestAppContext) {
    let (root, setup, cx, dir) = first_run(app);
    setup.update(cx, |setup, cx| {
        setup.go(Page::Machines, cx);
        for (host, os) in [("build", "Ubuntu 24.04"), ("desk", "Windows 11")] {
            let add = |list: &mut Machines| list.joined(place(host, os), os.into(), false);
            setup.machines.change(add);
        }
        cx.notify();
    });
    press("setup-next", cx);
    assert!(!is_drawn("setup-relay-windows", cx), "Linux is the one recommended");
    // The list opens over the dialog, whose buttons it covers.
    press("setup-relay-picker", cx);
    press("setup-relay-2", cx);
    assert!(!is_drawn("setup-relays", cx));
    assert!(is_drawn("setup-relay-windows", cx));
    press("setup-relay-exe", cx);
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://github.com/4rtofl/Gasho.Hub/releases/latest/download/gasho-hub-windows-x64.exe")
    );
    // Nothing answers over this ssh: what is not there is told, and nothing goes on by itself.
    setup.update(cx, |setup, _| {
        setup.ssh.program = program(&dir, "no-hub", "#!/bin/sh\nexit 7\n")
    });
    press("setup-install", cx);
    setup.read_with(cx, |setup, _| {
        let install = setup.install.as_ref().expect("it goes on");
        assert_eq!(install.relay().host, "desk");
        let workers = setup.machines.workers();
        assert_eq!(workers.iter().map(|m| &*m.place.host).collect::<Vec<_>>(), ["build"]);
    });
    let failed = |setup: &Setup| (setup.install.as_ref()).is_some_and(|install| install.failed().count() > 0);
    run_until(cx, |cx| setup.read_with(cx, |setup, _| failed(setup)));
    setup.read_with(cx, |setup, _| {
        let install = setup.install.as_ref().unwrap();
        let failed: Vec<_> = install.failed().map(|(job, why)| (job.part, why.to_owned())).collect();
        let why = i18n::text_with("setup-relay-windows-off", [("machine", "desk".into())]);
        assert_eq!(failed, [(Part::Relay, why)]);
    });
    end(&root, cx, dir);
}

/// What is sent to the Gasho server of the software.
pub(super) const KINDS: [&str; 4] = ["setup.get", "setup.install", "setup.git", "setup.github.login"];

pub(super) fn tool(id: &str, installed: bool, login: Option<&str>) -> Value {
    json!({"id": id, "installed": installed, "login": login, "canLogin": id != "qwen"})
}

/// Gasho is installed: the page of the software is next, of the machine m1.
pub(super) fn installed_on_m1(setup: &mut Setup) {
    let build = (1, place("build", "Ubuntu 24.04"));
    let mut install = Install::new(build.clone(), vec![build]);
    install.start();
    install.ended(1, Part::Relay, Ok(Outcome::Installed));
    install.start();
    install.app_registered(Ok(()));
    install.ended(1, Part::Daemon, Ok(Outcome::Registered("m1".into())));
    setup.software = Software::new(install.workers());
    setup.install = Some(install);
    setup.page = Page::Software;
}

/// The page of the software, with gasho-daemon on the machine m1, and what is sent to the Gasho server.
fn software(
    app: &mut TestAppContext,
) -> (
    Entity<Root>,
    Entity<Setup>,
    &mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.simulate_resize(size(px(1200.), px(900.)));
    let sent = root.update(cx, |root, cx| connect_to(root, KINDS.to_vec(), cx));
    let setup = root.update(cx, |root, cx| {
        let of = cx.weak_entity();
        let setup = cx.new(|cx| Setup::new(of, temp_dir("setup-software").join("gpui.json"), None, cx));
        setup.update(cx, |setup, _| installed_on_m1(setup));
        root.setup.view = Some(setup.clone());
        setup
    });
    let machine = json!({"id": "m1", "name": "build", "connected": true, "canSetUpTools": true, "sessions": []});
    tell(&root, json!({"type": "snapshot", "machines": [machine]}), cx);
    (root, setup, cx, sent)
}

pub(super) fn tell(root: &Entity<Root>, message: Value, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.ws_event(hub_event(message), cx));
    cx.run_until_parked();
}

#[track_caller]
fn next(sent: &impl Fn() -> Option<Value>, kind: &str) -> Value {
    let wire = sent().unwrap_or_else(|| panic!("{kind} is sent"));
    assert_eq!(wire["type"], kind, "{wire}");
    wire
}

pub(super) fn answer(root: &Entity<Root>, to: &Value, result: Value, cx: &mut VisualTestContext) {
    let answer = json!({"type": "command.result", "requestId": to["requestId"], "machine": "m1", "result": result});
    tell(root, answer, cx);
}

#[gpui::test]
fn nothing_goes_in_before_its_terms_are_agreed_to(app: &mut TestAppContext) {
    let (root, setup, cx, sent) = software(app);
    let asked = next(&sent, "setup.get");
    let tools: Vec<Value> = Product::ALL
        .iter()
        .map(|product| tool(product.id(), false, None))
        .collect();
    answer(&root, &asked, json!({"ok": true, "setupTools": tools}), cx);
    press("setup-act-codex", cx);
    assert!(is_drawn("setup-agree", cx), "the terms come first");
    press("setup-cancel", cx);
    press("setup-act-claude", cx);
    setup.read_with(cx, |setup, _| {
        for product in Product::ALL {
            assert_eq!(setup.software.lacks(product), [1], "{product:?}");
        }
    });
    press("setup-agree", cx);
    // The first asked for is the one agreed to: Codex was not.
    let install = next(&sent, "setup.install");
    assert_eq!(
        (&install["tool"], &install["termsAccepted"]),
        (&json!("claude"), &json!(true))
    );
}

#[gpui::test]
fn qwen_code_is_logged_in_to_at_the_terminal(app: &mut TestAppContext) {
    let (root, setup, cx, sent) = software(app);
    let asked = next(&sent, "setup.get");
    let tools = json!([tool("qwen", true, Some("loginRequired"))]);
    answer(&root, &asked, json!({"ok": true, "setupTools": tools}), cx);
    setup.read_with(cx, |setup, _| {
        let at: Vec<_> = setup.software.on(Product::Qwen).map(|(_, _, at)| at).collect();
        assert_eq!(at, [At::Login]);
    });
    press("setup-act-qwen", cx);
    assert!(is_drawn("setup-at-terminal", cx));
    press("setup-terminal-done", cx);
    assert!(!is_drawn("setup-at-terminal", cx));
    next(&sent, "setup.get");
}

#[gpui::test]
fn gasho_opens_once_an_agent_is_there(app: &mut TestAppContext) {
    let (root, setup, cx, sent) = software(app);
    let asked = next(&sent, "setup.get");
    press("setup-open", cx);
    assert!(is_drawn("setup", cx), "no agent is there");
    let tools = json!([tool("claude", true, Some("available"))]);
    answer(&root, &asked, json!({"ok": true, "setupTools": tools}), cx);
    setup.read_with(cx, |setup, _| assert!(setup.may_open()));
    press("setup-open", cx);
    assert!(!is_drawn("setup", cx));
    root.read_with(cx, |root, _| assert!(root.setup.view.is_none()));
}

#[gpui::test]
fn a_server_the_person_has_is_registered_with_on_the_form_as_ever(app: &mut TestAppContext) {
    let (server, sockets) = Server::start_hub(hub);
    let (root, setup, cx, dir) = first_run(app);
    press("setup-start", cx);
    press("setup-have-server", cx);
    assert!(is_drawn("setup-field-relay", cx));
    setup.update(cx, |setup, cx| Setup::write(&setup.fields.relay, &server.url, cx));
    press("setup-hub-next", cx);
    until_drawn("auth-card", cx);
    root.read_with(cx, |root, cx| {
        assert!(matches!(root.screen, Screen::Pair));
        assert_eq!(root.value(URL, cx), server.url);
    });
    register(&root, &server.url, cx);
    let mut socket = sockets.recv_timeout(Duration::from_secs(5)).unwrap();
    run_until(cx, |cx| online(&root, cx));
    socket.tell(&json!({"type": "snapshot", "machines": []}));
    run_until(cx, |cx| root.read_with(cx, |root, _| root.setup.view.is_none()));
    assert!(!is_drawn("setup", cx));
    assert!(saved(&dir).device.is_some());
    end(&root, cx, dir);
}

// 完了の条件 17
#[gpui::test]
fn the_app_keeps_a_registration_the_relay_knows_alone(app: &mut TestAppContext) {
    let (server, _sockets) = Server::start_hub(hub);
    let (root, setup, cx, dir) = first_run(app);
    // The relay, which says what devices it knows.
    let relay = program(&dir, "relay", "#!/bin/sh\ncat >/dev/null\ncat \"${0%/*}/devices\"\n");
    let registers = |cx: &mut VisualTestContext| {
        setup.update(cx, |setup, cx| {
            let install = setup.install.as_mut().unwrap();
            install.again();
            install.start();
            setup.job_ended(
                Ended {
                    machine: 1,
                    part: Part::App,
                    came: Ok(Outcome::Code {
                        server: server.url.clone(),
                        code: "ABCDEF23".into(),
                    }),
                },
                cx,
            );
        });
    };
    setup.update(cx, |setup, cx| {
        setup.ssh.program = relay;
        let build = (1, place("build", "Ubuntu 24.04"));
        let mut install = Install::new(build.clone(), vec![build]);
        install.start();
        install.ended(1, Part::Relay, Ok(Outcome::Installed));
        setup.install = Some(install);
        setup.go(Page::Software, cx);
    });
    let app_is = |setup: &Setup| {
        let mut jobs = setup.install.iter().flat_map(Install::jobs);
        jobs.find(|job| job.part == Part::App).map(|job| job.state.clone())
    };

    fs::write(dir.join("devices"), "another  browser  desk  (last seen: never)\n").unwrap();
    registers(cx);
    let why = i18n::text_with("setup-relay-another", [("server", server.url.clone().into())]);
    run_until(cx, |cx| {
        setup.read_with(cx, |setup, _| {
            app_is(setup) == Some(install::State::Failed(why.clone()))
        })
    });
    let kept = config::load(&dir.join("gpui.json")).unwrap();
    assert!(
        kept.is_none_or(|config| config.device.is_none()),
        "nothing is kept of it"
    );
    assert!(server.routes().contains(&"POST /api/logout".to_owned()));
    assert!(to_register(&root, cx));
    assert!(is_drawn("setup-core-again", cx));

    fs::write(dir.join("devices"), "dev2  browser  desk  (last seen: never)\n").unwrap();
    registers(cx);
    run_until(cx, |cx| online(&root, cx));
    setup.read_with(cx, |setup, _| assert_eq!(app_is(setup), Some(install::State::Done)));
    assert!(saved(&dir).device.is_some());
    end(&root, cx, dir);
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 3
#[gpui::test]
fn a_relay_that_takes_nothing_from_tailscale_says_what_to_write(app: &mut TestAppContext) {
    let server = Server::start(|_| Reply::json(403, "forbidden"));
    let (root, setup, cx, dir) = first_run(app);
    for (host, told) in [("100.101.102.103", true), ("192.168.1.20", false)] {
        setup.update(cx, |setup, cx| {
            let relay = (1, place(host, "Ubuntu 24.04"));
            let mut install = Install::new(relay.clone(), vec![relay]);
            install.start();
            install.ended(1, Part::Relay, Ok(Outcome::Installed));
            install.ended(1, Part::Daemon, Ok(Outcome::Registered("m-1".into())));
            install.start();
            setup.install = Some(install);
            setup.go(Page::Software, cx);
            let came = Ok(Outcome::Code {
                server: server.url.clone(),
                code: "ABCDEF23".into(),
            });
            let (machine, part) = (1, Part::App);
            setup.job_ended(Ended { machine, part, came }, cx);
        });
        let failed = |setup: &Setup| -> Option<String> {
            let install = setup.install.as_ref()?;
            install.failed().next().map(|(_, why)| why.to_owned())
        };
        run_until(cx, |cx| setup.read_with(cx, |setup, _| failed(setup).is_some()));
        let why = setup.read_with(cx, |setup, _| failed(setup)).unwrap();
        assert_eq!(why == install::shut_out(host), told, "{host}: {why}");
        assert!(to_register(&root, cx));
        assert!(is_drawn("setup-core-again", cx));
    }
    end(&root, cx, dir);
}

// 4rtofl/Gasho.GPUI#1262, 完了の条件 3: the same is to be done of them all.
#[test]
fn what_keeps_the_app_and_a_machine_out_is_said_once() {
    let relay = (1, place("100.101.102.103", "Ubuntu 24.04"));
    let workers = ["build", "gpu"].map(|host| place(host, "Ubuntu 24.04"));
    let mut install = Install::new(relay, (2..).zip(workers).collect());
    install.start();
    install.ended(1, Part::Relay, Ok(Outcome::Installed));
    install.start();
    let why = install::shut_out("100.101.102.103");
    install.app_registered(Err(why.clone()));
    install.ended(2, Part::Daemon, Err(why.clone()));
    install.ended(3, Part::Daemon, Err("no space left".into()));
    assert_eq!(
        screens::core_troubles(&install),
        [
            why,
            screens::not_installed("Daemon", "build", ""),
            screens::not_installed("Daemon", "gpu", "no space left"),
        ]
    );
}

// 設定 › 端末 (4rtofl/Gasho.Epic#2165): where this app added a machine it says how it is connected to, and starts its
// gasho-daemon again; of any other it says neither.
#[gpui::test]
fn a_machine_this_app_added_shows_its_host_and_is_started_again(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.simulate_resize(size(px(1200.), px(1200.)));
    let machine = |id: &str| json!({"id": id, "name": id, "connected": false, "sessions": []});
    let _sent = root.update(cx, |root, cx| connect_to(root, KINDS.to_vec(), cx));
    tell(
        &root,
        json!({"type": "snapshot", "machines": [machine("m1"), machine("m2")]}),
        cx,
    );
    root.update(cx, |root, cx| {
        root.go(crate::ui::Route::Settings, cx);
        root.show_machines(cx);
        let over = setup_over(root).expect("the settings have one").clone();
        over.update(cx, |setup, _| {
            setup.machines.change(|list| {
                let id = list.joined(place("build", ""), "Ubuntu 24.04".into(), false);
                list.registered(id, "m1");
            });
        });
    });
    let redraw = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            App::notify(cx, root.settings.entity_id());
            cx.notify();
        });
        cx.run_until_parked();
    };
    redraw(cx);
    press("machine-row-m1", cx);
    redraw(cx);
    assert!(is_drawn("machine-host", cx) && is_drawn("machine-restart", cx));
    press("machine-edit", cx);
    assert!(is_drawn("setup-add", cx), "the setup's own dialog, over the settings");
    root.update(cx, |root, cx| {
        assert!(setup_over_asks(root, cx), "which has the keys");
        root.open_machine(Some(gasho_gpui::trial::machines::Part::Daemon("m2".into())), cx);
    });
    redraw(cx);
    assert!(!is_drawn("machine-host", cx) && !is_drawn("machine-restart", cx));
}

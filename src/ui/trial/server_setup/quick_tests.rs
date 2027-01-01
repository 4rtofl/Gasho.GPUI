// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The quick setup's screens (4rtofl/Gasho.Epic#2167): the numbers are of 4rtofl/Gasho.GPUI#1268's completion conditions.
//! The gasho-daemon of this machine is made up, and its direct way opens as it is started. How it is installed is tested
//! in `crates/core/tests/suite/this_machine.rs`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use gasho_gpui::direct::is_direct;
use gasho_gpui::server_setup::software::Card;
use gasho_gpui::server_setup::this_machine::ThisMachine;
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::direct_tests::{at, click, daemon, gasho, open, sessions, snapshot, to_devices, url_written};
use super::tests::{answer, first_run, is_drawn, place, press, program, setup_of, tell, tool, until_drawn};
use super::*;
use crate::ui::anim::set_motion_reduced;
use crate::ui::connection_tests::{online, saved, to_register};
use crate::ui::parts::{run_until, window_for_test};
use crate::ui::reconnect::tests::end;
use crate::ui::sidebar::heading::tests::connect_to;
use crate::ui::test_hub::{DirectWay, HubSocket, Reply, Server, temp_dir};
use crate::ui::tests::root_for_test;

const WAIT: Duration = Duration::from_secs(5);

/// A gasho-daemon that is started as its direct way is enabled, or its service is installed.
const DAEMON: &str = r#"#!/bin/sh
case "$*" in
  "direct enable"|"service install")
    [ -e "$MADE_UP/breaks" ] || : >"$MADE_UP/started" ;;
  "direct status")
    echo "enabled, not open"
    if [ -e "$MADE_UP/breaks" ]; then echo "made-up trouble"; fi ;;
esac
"#;

/// This machine, with a gasho-daemon installed in `dir` that has not been started.
struct Installed {
    this: ThisMachine,
    _server: Server,
    sockets: Receiver<HubSocket>,
    way: Receiver<DirectWay>,
}

impl Installed {
    fn new(dir: &Path) -> Self {
        let mut this = ThisMachine::beside(&dir.join("gpui.json"));
        let current = this.root.join("current");
        fs::create_dir_all(&current).unwrap();
        program(&current, "gasho-daemon", DAEMON);
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).unwrap();
        // Nothing of this machine's own services is touched, nor anything downloaded.
        for name in ["systemctl", "loginctl", "curl"] {
            program(&bin, name, "#!/bin/sh\nexit 1\n");
        }
        this.path = Some(format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()));
        this.env.push(("MADE_UP".into(), dir.into()));
        this.waits = WAIT;
        let (server, sockets) = Server::start_hub(daemon);
        let (opened, way) = mpsc::channel();
        let (started, socket, url) = (dir.join("started"), dir.join("direct.sock"), server.url.clone());
        std::thread::spawn(move || {
            for _ in 0..2000 {
                if started.exists() {
                    opened.send(DirectWay::open(&socket, &url)).ok();
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        Self {
            this,
            _server: server,
            sockets,
            way,
        }
    }

    /// The connection of the app, once gasho-daemon is started.
    fn accept(&self, root: &Entity<Root>, cx: &mut VisualTestContext) -> (HubSocket, DirectWay) {
        run_until(cx, |cx| online(root, cx));
        let socket = self.sockets.recv_timeout(WAIT).expect("the app connects");
        (socket, self.way.recv_timeout(WAIT).expect("the way is open"))
    }
}

fn this_machine() -> Value {
    let mut told = snapshot("old-id");
    told["machines"][0]["canSetUpTools"] = json!(true);
    told
}

/// The setup opened for the first time, at 「セットアップの方法」.
fn to_choose(app: &mut TestAppContext) -> (Entity<Root>, Entity<Setup>, &mut VisualTestContext, PathBuf, Installed) {
    let (root, setup, cx, dir) = first_run(app);
    let installed = Installed::new(&dir);
    setup.update(cx, |setup, _| setup.quick.this = installed.this.clone());
    press("setup-start", cx);
    (root, setup, cx, dir, installed)
}

/// What is asked of gasho-daemon, by its request's id.
fn asked(setup: &Entity<Setup>, is: fn(&Asked) -> bool, cx: &mut VisualTestContext) -> Option<String> {
    setup.read_with(cx, |setup, _| {
        let mut asked = setup.asked.iter().filter(|(_, asked)| is(asked));
        asked.next().map(|(id, _)| id.clone())
    })
}

// 1, 2, 3, 4
#[gpui::test]
fn the_quick_setup_asks_for_neither_a_code_nor_an_address_and_does_not_come_again(app: &mut TestAppContext) {
    let mut again = app.clone();
    let (root, setup, cx, dir, this) = to_choose(app);
    assert!(is_drawn("setup-servers", cx));
    press("setup-quick", cx);
    let (mut socket, _way) = this.accept(&root, cx);
    socket.tell(&this_machine());
    let tools = |asked: &Asked| matches!(asked, Asked::Tools(_));
    run_until(cx, |cx| asked(&setup, tools, cx).is_some());
    for of_a_gasho_server in ["auth-card", "setup-field-relay", "setup-machine-add"] {
        assert!(!is_drawn(of_a_gasho_server, cx), "{of_a_gasho_server}");
    }
    press("setup-open", cx);
    assert!(is_drawn("setup", cx), "no agent is known to be there");

    let id = asked(&setup, tools, cx).unwrap();
    let here = json!([tool("claude", true, Some("available")), tool("codex", false, None)]);
    socket.tell(
        &json!({"type": "command.result", "requestId": id, "machine": "old-id", "result": {"ok": true, "setupTools": here}}),
    );
    run_until(cx, |cx| setup.read_with(cx, |setup, _| setup.may_open()));
    setup.read_with(cx, |setup, _| {
        assert_eq!(setup.software.card(Product::Claude), Card::Done)
    });
    assert!(!is_drawn("setup-act-claude", cx), "it is not installed again");
    assert!(is_drawn("setup-act-codex", cx));
    press("setup-open", cx);
    assert!(!is_drawn("setup", cx));
    assert_eq!(sessions(&root, cx), ["s1"]);
    assert!(is_direct(&at(&root, cx)));
    assert_eq!(saved(&dir).device, None);
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the app is connected");
        };
        let (client, _) = live.ws.take().expect("its connection is open");
        client.join();
    });

    let (root, cx) = open(&mut again, &dir);
    let mut socket = this.sockets.recv_timeout(WAIT).unwrap();
    socket.tell(&this_machine());
    run_until(cx, |cx| !sessions(&root, cx).is_empty());
    assert!(!is_drawn("setup", cx));
    end(&root, cx, dir);
}

// 5
#[gpui::test]
fn a_gasho_daemon_that_stopped_is_started_again_from_its_button(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let dir = temp_dir("quick-stopped");
    fs::write(dir.join("gpui.json"), r#"{"server":"http://localhost:7742"}"#).unwrap();
    fs::write(dir.join("direct.json"), r#"{"enabled": true}"#).unwrap();
    let this = Installed::new(&dir);
    let (root, cx) = open(app, &dir);
    assert!(is_drawn("setup-daemon-start", cx));
    assert!(!is_drawn("auth-card", cx));
    setup_of(&root, cx).update(cx, |setup, _| setup.quick.this = this.this.clone());
    press("setup-daemon-start", cx);
    let (mut socket, _way) = this.accept(&root, cx);
    socket.tell(&this_machine());
    run_until(cx, |cx| !sessions(&root, cx).is_empty());
    assert!(!is_drawn("setup", cx), "nothing is set up again");
    end(&root, cx, dir);
}

// 6
#[gpui::test]
fn why_gasho_daemon_is_not_ready_is_told_and_it_is_tried_again(app: &mut TestAppContext) {
    let (root, setup, cx, dir, this) = to_choose(app);
    fs::write(dir.join("breaks"), "").unwrap();
    setup.update(cx, |setup, _| setup.quick.this.waits = Duration::from_millis(50));
    press("setup-quick", cx);
    until_drawn("setup-own-again", cx);
    setup.read_with(cx, |setup, _| {
        let why = setup.quick.failed().expect("it says why");
        assert!(why.contains("made-up trouble"), "{why}");
    });
    fs::remove_file(dir.join("breaks")).unwrap();
    setup.update(cx, |setup, _| setup.quick.this.waits = WAIT);
    press("setup-own-again", cx);
    let (_socket, _way) = this.accept(&root, cx);
    assert!(!is_drawn("setup-own-again", cx));
    end(&root, cx, dir);
}

// 8
#[gpui::test]
fn a_machine_registered_with_a_gasho_server_leads_to_register_there(app: &mut TestAppContext) {
    let (root, _, cx, dir, this) = to_choose(app);
    let registration = r#"{"server": "http://192.0.2.1:7742", "machineId": "m", "token": "t", "name": "desk"}"#;
    fs::write(dir.join("daemon.json"), registration).unwrap();
    press("setup-quick", cx);
    until_drawn("auth-card", cx);
    assert_eq!(url_written(&root, cx), "http://192.0.2.1:7742");
    assert!(to_register(&root, cx));
    assert_eq!(fs::read_to_string(dir.join("daemon.json")).unwrap(), registration);
    assert!(!dir.join("started").exists());
    press("setup-back", cx);
    assert!(is_drawn("setup-quick", cx));
    drop(this);
    end(&root, cx, dir);
}

// 9
#[gpui::test]
fn the_first_login_of_a_machine_becomes_its_default(app: &mut TestAppContext) {
    the_login_becomes_the_default(json!([]), app);
}

// 9: gasho-daemon may take the login there was for a good one for a while after it ended.
#[gpui::test]
fn a_login_becomes_the_default_in_place_of_one_that_ended(app: &mut TestAppContext) {
    let home = json!({"id": "home", "status": "available", "email": null, "plan": null, "default": true});
    the_login_becomes_the_default(json!([home]), app);
}

/// Claude Code of a machine with the accounts `before`, none of which it can use, is logged in to.
fn the_login_becomes_the_default(before: Value, app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.simulate_resize(size(px(1200.), px(900.)));
    let kinds = vec!["setup.get", "account.login.start", "account.default.set"];
    let sent = root.update(cx, |root, cx| connect_to(root, kinds, cx));
    root.update(cx, |root, cx| {
        let of = cx.weak_entity();
        let config = temp_dir("quick-login").join("gpui.json");
        let setup = cx.new(|cx| Setup::new(of, config, None, cx));
        setup.update(cx, |setup, _| setup.quick.show_software());
        root.setup.view = Some(setup);
    });
    let machine = |accounts: Value| {
        json!({"type": "snapshot", "machines": [{
            "id": "m1", "name": "desk", "connected": true, "canSetUpTools": true, "sessions": [],
            "accounts": {"claude": accounts},
        }]})
    };
    tell(&root, machine(json!({"accounts": before, "login": null})), cx);
    let get = sent().expect("the tools are asked for");
    assert_eq!(get["type"], "setup.get");
    let tools = json!([tool("claude", true, Some("loginRequired"))]);
    answer(&root, &get, json!({"ok": true, "setupTools": tools}), cx);
    press("setup-act-claude", cx);
    let start = sent().expect("the login is started");
    assert_eq!(
        (&start["type"], &start["agent"]),
        (&json!("account.login.start"), &json!("claude"))
    );
    let login = json!({"loginId": "l1", "url": "https://example.com/", "userCode": null, "needsCode": true});
    answer(&root, &start, json!({"ok": true, "login": login}), cx);
    tell(&root, machine(json!({"accounts": before, "login": login})), cx);
    assert!(is_drawn("setup-login-page", cx));

    let account = json!({"id": "a1", "status": "available", "email": null, "plan": null, "default": false});
    let mut accounts = before.as_array().unwrap().clone();
    accounts.push(account);
    tell(&root, machine(json!({"accounts": accounts, "login": null})), cx);
    let (gets, mut sets): (Vec<_>, Vec<_>) = std::iter::from_fn(&sent).partition(|sent| sent["type"] == "setup.get");
    let set = sets.pop().expect("the default is set");
    assert_eq!(
        (&set["type"], &set["agent"], &set["account"]),
        (&json!("account.default.set"), &json!("claude"), &json!("a1"))
    );

    // What was asked before the default is another is answered of the one there was.
    for get in gets {
        let tools = json!([tool("claude", true, Some("loginRequired"))]);
        answer(&root, &get, json!({"ok": true, "setupTools": tools}), cx);
    }
    answer(&root, &set, json!({"ok": true}), cx);
    let get = sent().expect("the tools are asked for again");
    assert_eq!(get["type"], "setup.get");
    let tools = json!([tool("claude", true, Some("available"))]);
    answer(&root, &get, json!({"ok": true, "setupTools": tools}), cx);
    assert!(!is_drawn("setup-act-claude", cx), "it is logged in");
}

// 7
#[gpui::test]
fn a_relay_added_later_takes_this_machine_with_what_was_set(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let dir = temp_dir("quick-relay");
    let (way_server, way_sockets) = Server::start_hub(daemon);
    let _way = DirectWay::open(&dir.join("direct.sock"), &way_server.url);
    let (hub, hub_sockets) = Server::start_hub(gasho);
    let (root, cx) = open(app, &dir);
    let mut socket = way_sockets.recv_timeout(WAIT).unwrap();
    socket.tell(&this_machine());
    run_until(cx, |cx| !sessions(&root, cx).is_empty());
    root.update(cx, |root, cx| {
        root.sidebar_view
            .update(cx, |view, _| view.order = vec!["old-id//w/a".into()]);
        root.write_sidebar(cx).unwrap();
    });
    to_devices(&root, cx);
    click(&root, "direct-servers", cx);
    assert!(is_drawn("setup-machine-add", cx));
    assert!(!is_drawn("settings-modal", cx), "the settings are not over it");
    press("setup-back-to-choose", cx);
    assert!(!is_drawn("setup", cx), "it leads back to Gasho");
    click(&root, "direct-servers", cx);

    let setup = setup_of(&root, cx);
    // The relay, which says what devices it knows.
    let relay = program(
        &dir,
        "relay",
        "#!/bin/sh\ncat >/dev/null\necho 'dev  browser  desk  (last seen: never)'\n",
    );
    setup.update(cx, |setup, cx| {
        setup.ssh.program = relay;
        let build = (1, place("build", "Ubuntu 24.04"));
        let mut install = Install::new(build.clone(), vec![build]);
        install.start();
        install.ended(1, Part::Relay, Ok(Outcome::Installed));
        install.start();
        setup.software = Software::new(install.workers());
        setup.install = Some(install);
        setup.go(Page::Software, cx);
        setup.job_ended(
            Ended {
                machine: 1,
                part: Part::App,
                came: Ok(Outcome::Code {
                    server: hub.url.clone(),
                    code: "ABCDEF23".into(),
                }),
            },
            cx,
        );
    });
    // The app goes over to the relay, in steps the window's thread takes.
    let mut came = None;
    run_until(cx, |_| {
        came = hub_sockets.try_recv().ok();
        came.is_some()
    });
    let mut socket = came.unwrap();
    socket.tell(&snapshot("new-id"));
    run_until(cx, |cx| online(&root, cx) && at(&root, cx) == hub.url);
    assert!(way_server.routes().contains(&"POST /api/direct/register".to_owned()));
    let kept = saved(&dir);
    assert!(kept.device.is_some());
    assert_eq!(
        kept.sidebar.order,
        ["new-id//w/a"],
        "the machine is known by another id there"
    );
    let order = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).order.clone());
    assert_eq!(order, ["new-id//w/a"]);
    setup.read_with(cx, |setup, _| {
        let mut jobs = setup.install.iter().flat_map(Install::jobs);
        let app = jobs.find(|job| job.part == Part::App).unwrap();
        assert_eq!(app.state, install::State::Done);
    });
    end(&root, cx, dir);
}

// 7: the relay is set up as the server setup does (4rtofl/Gasho.GPUI#1262), and tells the same where it takes nothing from
// Tailscale.
#[gpui::test]
fn a_relay_added_later_that_takes_nothing_from_tailscale_says_what_to_write(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let dir = temp_dir("quick-tailscale");
    let (way_server, way_sockets) = Server::start_hub(daemon);
    let _way = DirectWay::open(&dir.join("direct.sock"), &way_server.url);
    let relay = Server::start(|_| Reply::json(403, "forbidden"));
    let (root, cx) = open(app, &dir);
    let mut socket = way_sockets.recv_timeout(WAIT).unwrap();
    socket.tell(&this_machine());
    run_until(cx, |cx| !sessions(&root, cx).is_empty());
    to_devices(&root, cx);
    click(&root, "direct-servers", cx);

    let setup = setup_of(&root, cx);
    let host = "100.101.102.103";
    setup.update(cx, |setup, cx| {
        let build = (1, place(host, "Ubuntu 24.04"));
        let mut install = Install::new(build.clone(), vec![build]);
        install.start();
        install.ended(1, Part::Relay, Ok(Outcome::Installed));
        install.ended(1, Part::Daemon, Ok(Outcome::Registered("m-1".into())));
        install.start();
        setup.software = Software::new(install.workers());
        setup.install = Some(install);
        setup.go(Page::Software, cx);
        let came = Ok(Outcome::Code {
            server: relay.url.clone(),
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
    assert_eq!(
        setup.read_with(cx, |setup, _| failed(setup)),
        Some(install::shut_out(host))
    );
    assert!(is_drawn("setup-core-again", cx), "it can be tried again");
    assert!(!way_server.routes().contains(&"POST /api/direct/register".to_owned()));
    end(&root, cx, dir);
}

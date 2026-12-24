// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The app parts this app runs (src/app_part.rs), with the tests' component (wasm-probe, built by CI with
// scripts/wasm-probe.ts, GASHO_APP_PROBE): 4rtofl/Gasho.GPUI#631's completion conditions 1, 2, 4, 5, 7 and 8. The
// component is built for world gasho:plugin/app-plugin of the WIT the host is: its instantiating checks that the
// interfaces put in the linker by hand (app-host, daemons) are of the WIT's shape. Without GASHO_APP_PROBE the tests
// pass on a machine of a person, and fail in CI.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gasho_gpui::app_part::{AppHub, AppPartOptions, AppParts, PartStatus, app_info, servers_of};
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_tree::{Part, TimeFormat, Tree, ViewState, drawn};
use gasho_gpui::state::{ClientToHub, HubToClient, MachineInfo, SessionInfo, SessionStatus};
use gasho_wasm_host::cache::{SHA256_MISMATCH, sha256_hex};
use gasho_wasm_host::core::ViewContext;
use gasho_wasm_host::watch::TIMED_OUT;
use serde_json::{Map, Value, json};

/// The tests' component, or none on a person's machine without it.
fn probe() -> Option<Vec<u8>> {
    match std::env::var("GASHO_APP_PROBE") {
        Ok(path) => Some(std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))),
        Err(_) if std::env::var_os("CI").is_some() => panic!("GASHO_APP_PROBE is not set (scripts/wasm-probe.ts)"),
        Err(_) => None,
    }
}

#[derive(Default)]
struct FakeHub {
    sent: Mutex<Vec<ClientToHub>>,
    logs: Mutex<Vec<String>>,
    invalidated: Mutex<Vec<String>>,
}

impl AppHub for FakeHub {
    fn send(&self, message: ClientToHub) -> Result<(), String> {
        self.sent.lock().unwrap().push(message);
        Ok(())
    }
    fn invalidate(&self, _plugin: &str, instance: &str) {
        self.invalidated.lock().unwrap().push(instance.into());
    }
    fn refresh(&self, _plugin: &str) {}
    fn log(&self, plugin: &str, level: &str, line: &str) {
        self.logs.lock().unwrap().push(format!("{plugin} {level} {line}"));
    }
}

struct Run {
    parts: Arc<AppParts>,
    hub: Arc<FakeHub>,
    fetched: Arc<AtomicUsize>,
    dir: PathBuf,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.parts.stop_all();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gasho-gpui-app-part-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run_in(dir: PathBuf, bytes: Vec<u8>) -> Run {
    let hub = Arc::new(FakeHub::default());
    let fetched = Arc::new(AtomicUsize::new(0));
    let counted = fetched.clone();
    let parts = Arc::new(AppParts::new(AppPartOptions {
        cache_dir: dir.join("components"),
        data_dir: dir.join("data"),
        fetch: Arc::new(move |plugin, _sha| {
            assert_eq!(plugin, "probe");
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(bytes.clone())
        }),
        hub: hub.clone(),
    }));
    Run {
        parts,
        hub,
        fetched,
        dir,
    }
}

/// The probe as gasho-hub lists it, its app component named by `sha256`.
fn info(sha256: &str) -> PluginInfo {
    serde_json::from_value(json!({
        "id": "probe", "enabled": true,
        "manifest": {
            "id": "probe", "name": "Probe", "version": "1.2.3", "api": "1.21",
            "settings": {"lang": {"label": "言語", "scope": "app", "type": "string", "default": "ja"}},
            "wasm": {"api": "2.0", "daemon": "daemon.wasm", "app": "app.wasm",
                "contributes": {"answerSelection": [{"id": "ok", "label": "試す", "parts": ["app", "daemon"]}]}},
        },
        "components": [{"part": "app", "sha256": sha256, "size": 1}],
        "daemon": {"m1": {"state": "running", "wasm": true}},
    }))
    .unwrap()
}

fn view(id: &str, params: &[(&str, &str)]) -> ViewContext {
    ViewContext {
        slot: "answer-selection".into(),
        id: id.into(),
        params: params.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        selected_text: Some("合掌".into()),
        reply_text: Some("合掌は手を合わせることです。".into()),
        text_before: Some(String::new()),
        text_after: Some("は手を合わせることです。".into()),
        app: app_info(false, &Map::new()),
        ..Default::default()
    }
}

fn wait<T>(r: oneshot::Receiver<Result<T, String>>) -> Result<T, String> {
    futures::executor::block_on(r).unwrap_or_else(|_| Err("no answer".into()))
}

fn texts(tree: &Value) -> Vec<String> {
    let t = Tree::from_json(tree).unwrap();
    drawn(&t, &ViewState::default(), &|at: u64, _: TimeFormat| at.to_string())
        .into_iter()
        .flat_map(|d| d.texts)
        .collect()
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(30);
    while !done() {
        assert!(Instant::now() < until, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// 完了の条件 1：wasm.app のあるプラグインの view を開くと、GPUI が app.wasm を取り、SHA-256 を確かめて動かし、render
/// の木を描く。
#[test]
fn the_app_part_is_got_checked_run_and_its_tree_drawn() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let d = dir("drawn");
    let run = run_in(d.clone(), bytes.clone());
    run.parts.ensure(&info(&sha)).unwrap();
    let tree = wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    let shown = texts(&tree);
    for line in [
        "slot answer-selection",
        "id ok",
        "selected 合掌",
        "reply 合掌は手を合わせることです。",
        "app gpui 2 false",
        "呼ぶ",
    ] {
        assert!(shown.contains(&line.to_string()), "{line} is not in {shown:?}");
    }
    assert_eq!(run.parts.status("probe"), Some(PartStatus::Running));
    assert_eq!(run.fetched.load(Ordering::SeqCst), 1);
    assert!(run.hub.logs.lock().unwrap().iter().any(|l| l.contains("probe: init")));
    // Kept with its compiled code: another start does not get it again.
    run.parts.stop_all();
    let again = Arc::new(AppParts::new(AppPartOptions {
        cache_dir: d.join("components"),
        data_dir: d.join("data"),
        fetch: Arc::new(|_, _| Err("got again".into())),
        hub: run.hub.clone(),
    }));
    again.ensure(&info(&sha)).unwrap();
    assert!(wait(again.render("probe", "v1", view("ok", &[]))).is_ok());
    again.stop_all();
}

/// 完了の条件 2：SHA-256 が合わない app.wasm は動かさず、view にエラーを出す。
#[test]
fn a_component_whose_sha256_differs_is_not_run() {
    let Some(bytes) = probe() else { return };
    let run = run_in(dir("mismatch"), bytes);
    let other = sha256_hex(b"another component");
    run.parts.ensure(&info(&other)).unwrap();
    assert_eq!(
        wait(run.parts.render("probe", "v1", view("ok", &[]))),
        Err(SHA256_MISMATCH.to_string())
    );
    assert_eq!(
        run.parts.status("probe"),
        Some(PartStatus::Failed(SHA256_MISMATCH.into()))
    );
    // Nothing was kept of it.
    let kept = std::fs::read_dir(run.dir.join("components"))
        .map(|d| d.count())
        .unwrap_or(0);
    assert_eq!(kept, 0);
}

/// 完了の条件 4：ボタンを押すと、その action と node の key が ui-event で handle に届く。
#[test]
fn a_button_pressed_reaches_handle_with_its_action_and_key() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("button"), bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    let tree = wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    let t = Tree::from_json(&tree).unwrap();
    assert!(
        t.nodes
            .iter()
            .any(|n| n.key.as_deref() == Some("b1") && matches!(n.part, Part::Button { .. }))
    );
    let event = json!({"action": "press", "key": "k9", "value": {"tag": "none"}});
    assert_eq!(
        wait(run.parts.event("probe", "v1", event)),
        Ok(vec![json!({"type": "toast", "message": "press k9 none"})])
    );
    let form = json!({"action": "search", "key": "f", "value": {"tag": "form", "val": [["q", {"tag": "text", "val": "合掌"}], ["all", {"tag": "flag", "val": true}]]}});
    assert_eq!(
        wait(run.parts.event("probe", "v1", form)),
        Ok(vec![json!({"type": "toast", "message": "search f q=合掌&all=true"})])
    );
    // A view never rendered has no handler.
    assert!(
        wait(
            run.parts
                .event("probe", "v2", json!({"action": "x", "value": {"tag": "none"}}))
        )
        .is_err()
    );
}

/// 完了の条件 5：app の part の daemons.call が、Gasho サーバー経由で caller "app" として daemon の part に届き、答えが返る。
#[test]
fn daemons_call_goes_through_gasho_hub_and_its_answer_comes_back() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("call"), bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[("machine", "m2")]))).unwrap();
    let tree = wait(run.parts.render("probe", "v1", view("ok", &[("machine", "m2")]))).unwrap();
    let t = Tree::from_json(&tree).unwrap();
    let b1 = t.nodes.iter().position(|n| n.key.as_deref() == Some("b1")).unwrap();
    let event = ViewState::default().button_event(&t, b1, None).unwrap();
    let answer = run.parts.event("probe", "v1", event);
    let mut request = None;
    wait_until("plugin.request is sent", || {
        request = run.hub.sent.lock().unwrap().first().cloned();
        request.is_some()
    });
    let Some(ClientToHub::PluginRequest {
        request_id,
        plugin,
        machine,
        method,
        params,
        session_id,
        ..
    }) = request
    else {
        panic!("not plugin.request: {request:?}");
    };
    assert_eq!(
        (plugin.as_str(), machine.as_str(), method.as_str()),
        ("probe", "m2", "echo")
    );
    assert_eq!(params, Some(json!({"from": "app"})));
    assert_eq!(session_id, None);
    // As this app's screens' plugin.request, on the wire.
    let wire = serde_json::to_value(run.hub.sent.lock().unwrap()[0].clone()).unwrap();
    assert_eq!(wire["type"], "plugin.request");
    assert_eq!(wire["machine"], "m2");
    // gasho-hub answers with what the daemon part said (it was called with the caller "app").
    assert!(run.parts.answer(&HubToClient::PluginResponse {
        request_id: request_id.clone(),
        result: Some(json!({"caller": "app"})),
        error: None,
    }));
    assert_eq!(
        wait(answer),
        Ok(vec![json!({"type": "toast", "message": "answer {\"caller\":\"app\"}"})])
    );
    // An answer not waited for is not the app parts'.
    assert!(!run.parts.answer(&HubToClient::PluginResponse {
        request_id,
        result: None,
        error: None,
    }));
}

#[test]
fn a_call_that_fails_on_gasho_hub_fails_in_the_handler() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("call-fails"), bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    let answer = run.parts.event(
        "probe",
        "v1",
        json!({"action": "call", "key": "b1", "value": {"tag": "none"}}),
    );
    let mut id = None;
    wait_until("plugin.request is sent", || {
        id = run.hub.sent.lock().unwrap().iter().find_map(|m| match m {
            ClientToHub::PluginRequest { request_id, .. } => Some(request_id.clone()),
            _ => None,
        });
        id.is_some()
    });
    run.parts.answer(&HubToClient::PluginResponse {
        request_id: id.unwrap(),
        result: None,
        error: Some("m1 はつながっていません。".into()),
    });
    assert_eq!(wait(answer), Err("m1 はつながっていません。".into()));
}

/// 完了の条件 7：app.wasm は、data-dir の外のファイルを開けず、環境変数を読めず、ネットワークにつながれない。
#[test]
fn the_app_part_reaches_nothing_but_its_data_dir() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("sandbox"), bytes);
    let outside = run.dir.join("outside.txt");
    std::fs::write(&outside, "secret").unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    // SAFETY: the tests of this file read no environment of their own after this.
    unsafe { std::env::set_var("GASHO_APP_PROBE_SECRET", "1") };
    run.parts.ensure(&info(&sha)).unwrap();
    let opened = view("sandbox", &[("outside", outside.to_str().unwrap()), ("addr", &addr)]);
    wait(run.parts.render("probe", "v1", opened.clone())).unwrap();
    // Tried in its handle (async): its render waits for nothing.
    let tried = wait(
        run.parts
            .event("probe", "v1", json!({"action": "sandbox", "value": {"tag": "none"}})),
    )
    .unwrap();
    assert_eq!(tried, vec![json!({"type": "toast", "message": "tried"})]);
    let tree = wait(run.parts.render("probe", "v1", opened)).unwrap();
    let shown = texts(&tree);
    assert!(shown[0].starts_with("outside refused"), "{shown:?}");
    assert_eq!(shown[1], "inside kept");
    assert_eq!(shown[2], "env 0");
    assert!(shown[4].starts_with("connect refused"), "{shown:?}");
    assert!(shown[5].starts_with("lookup refused"), "{shown:?}");
    assert!(listener.accept().is_err(), "the part connected");
    // What it wrote is in its own folder.
    assert_eq!(
        std::fs::read_to_string(run.dir.join("data").join("probe").join("probe.txt")).unwrap(),
        "kept"
    );
}

/// 完了の条件 8：app.wasm が落ちたり止まらなくなったりしても、GPUI は落ちず、view にエラーを出す。
#[test]
fn a_part_that_spins_or_traps_ends_with_why_and_starts_again() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("spin"), bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    let started = Instant::now();
    assert_eq!(
        wait(run.parts.render("probe", "spin", view("spin", &[]))),
        Err(TIMED_OUT.to_string())
    );
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(run.parts.status("probe"), Some(PartStatus::Failed(TIMED_OUT.into())));
    // Its views now say why; opening one again starts it again.
    assert_eq!(
        wait(run.parts.render("probe", "v1", view("ok", &[]))),
        Err(TIMED_OUT.to_string())
    );
    run.parts.ensure(&info(&sha)).unwrap();
    assert!(wait(run.parts.render("probe", "v1", view("ok", &[]))).is_ok());
    // A panic traps: the part ends, the app goes on.
    let trapped = wait(run.parts.render("probe", "trap", view("trap", &[])));
    assert!(matches!(&trapped, Err(why) if !why.is_empty()), "{trapped:?}");
    assert!(matches!(run.parts.status("probe"), Some(PartStatus::Failed(_))));
    run.parts.ensure(&info(&sha)).unwrap();
    // A tree that is not right is an error of the view, and the part goes on.
    assert!(wait(run.parts.render("probe", "bad", view("bad", &[]))).is_err());
    assert!(wait(run.parts.render("probe", "v1", view("ok", &[]))).is_ok());
}

#[test]
fn the_part_reads_its_own_state_and_the_working_servers() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("info"), bytes);
    let session = |id: &str, at: f64| SessionInfo {
        session_id: id.into(),
        cwd: format!("/home/a/{id}"),
        status: SessionStatus::Idle,
        managed: true,
        last_activity_at: Some(at),
        ..SessionInfo::default()
    };
    let machines = vec![
        MachineInfo {
            id: "m1".into(),
            name: "Mac".into(),
            connected: true,
            sessions: vec![session("old", 1.0), session("new", 2.0)],
            ..MachineInfo::default()
        },
        MachineInfo {
            id: "m2".into(),
            name: "Linux".into(),
            ..MachineInfo::default()
        },
    ];
    let info = info(&sha);
    run.parts.set_servers(servers_of(&machines, Some(&info)));
    run.parts.ensure(&info).unwrap();
    let tree = wait(run.parts.render("probe", "v1", view("info", &[]))).unwrap();
    let shown = texts(&tree);
    assert_eq!(shown[0], "id probe");
    assert_eq!(shown[1], "version 1.2.3");
    assert_eq!(shown[2], "api 2.0");
    assert_eq!(shown[3], r#"settings {"lang":"ja"}"#);
    assert_eq!(shown[4], "data-dir true");
    assert_eq!(shown[5], "servers m1 Mac true 1.2.3, m2 Linux false ");
    assert_eq!(shown[6], "sessions new, old");
}

/// daemon・hub の part が描き直しを頼むと、app の part は lifecycle.changed("refresh") を受ける。
#[test]
fn a_refresh_is_told_to_the_app_part() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_in(dir("refresh"), bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    run.parts.changed("probe", "refresh");
    let screen = wait(
        run.parts
            .event("probe", "v1", json!({"action": "changed", "value": {"tag": "none"}})),
    )
    .unwrap();
    assert_eq!(
        screen,
        vec![json!({"type": "toast", "message": r#"[{"key":null,"what":"refresh"}]"#})]
    );
}

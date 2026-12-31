// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The app parts this app runs (crates/core/src/app_part.rs), with the tests' component (wasm-probe, built by CI with
// scripts/wasm-probe.ts): 4rtofl/Gasho.GPUI#631's completion conditions 1, 2, 4, 5, 7 and 8, and #853's 1 to 4 and 11. The
// component is built for world gasho:plugin/app-plugin of the WIT the host is (GASHO_APP_PROBE), and of plugin API 2.0's
// (GASHO_APP_PROBE_2_0): its instantiating checks that the interfaces put in the linker (app-host by hand) are of the
// WIT's shape. Without the two the tests pass on a machine of a person, and fail in CI.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gasho_gpui_core::app_part::{
    AppHub, AppPartOptions, AppParts, PartStatus, app_info, servers_of, tell, why_not_run,
};
use gasho_gpui_core::plugin::PluginInfo;
use gasho_gpui_core::plugin_host::Now;
use gasho_gpui_core::state::{ClientToHub, HubToClient, MachineInfo, SessionInfo, SessionStatus};
use gasho_wasm_host::cache::{SHA256_MISMATCH, sha256_hex};
use gasho_wasm_host::core::{AppInfo, ViewContext};
use gasho_wasm_host::screens::NO_PERMISSION;
use gasho_wasm_host::views::{Drawn, OLD_APP};
use gasho_wasm_host::watch::{COPIED_TOO_MUCH, TIMED_OUT};
use serde_json::{Map, Value, json};

/// The tests' component of plugin API 2.2, or none on a person's machine without it.
fn probe() -> Option<Vec<u8>> {
    component("GASHO_APP_PROBE")
}

/// The same of plugin API 2.0.
fn probe_2_0() -> Option<Vec<u8>> {
    component("GASHO_APP_PROBE_2_0")
}

fn component(name: &str) -> Option<Vec<u8>> {
    match std::env::var(name) {
        Ok(path) => Some(std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))),
        Err(_) if std::env::var_os("CI").is_some() => panic!("{name} is not set (scripts/wasm-probe.ts)"),
        Err(_) => None,
    }
}

#[derive(Default)]
struct FakeHub {
    sent: Mutex<Vec<ClientToHub>>,
    logs: Mutex<Vec<String>>,
    invalidated: Mutex<Vec<String>>,
    /// What the views asked of the screen by themselves, by instance.
    asked: Mutex<Vec<(String, Vec<Value>)>>,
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
    fn ask(&self, plugin: &str, instance: &str, actions: Vec<Value>) {
        assert_eq!(plugin, "probe");
        self.asked.lock().unwrap().push((instance.into(), actions));
    }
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

/// Compiles `bytes` once into memory so tests that exercise runtime behavior (not fetch, SHA-256 verification, or cache
/// reuse) do not pay wasmtime compilation on every test and leave no temporary directory behind.
fn shared_compiled(
    slot: &'static OnceLock<Vec<(PathBuf, Vec<u8>)>>,
    tag: &str,
    bytes: &[u8],
) -> &'static [(PathBuf, Vec<u8>)] {
    slot.get_or_init(|| {
        let base = dir(tag);
        let cache = base.join("components");
        let sha = sha256_hex(bytes);
        let owned = bytes.to_vec();
        let hub = Arc::new(FakeHub::default());
        let parts = AppParts::new(AppPartOptions {
            cache_dir: cache.clone(),
            data_dir: base.join("data"),
            fetch: Arc::new(move |plugin, _| {
                assert_eq!(plugin, "probe");
                Ok(owned.clone())
            }),
            hub,
        });
        parts.ensure(&info(&sha)).unwrap();
        wait(parts.render("probe", "warm", view("ok", &[]))).unwrap();
        parts.stop_all();
        let mut files = Vec::new();
        read_tree(&cache, Path::new(""), &mut files);
        let _ = std::fs::remove_dir_all(&base);
        assert!(!files.is_empty(), "compiled cache must not be empty");
        files
    })
}

fn read_tree(dir: &Path, prefix: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let rel = prefix.join(entry.file_name());
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            read_tree(&path, &rel, out);
        } else {
            out.push((rel, std::fs::read(&path).unwrap()));
        }
    }
}

fn write_tree(files: &[(PathBuf, Vec<u8>)], to: &Path) {
    for (rel, bytes) in files {
        let dst = to.join(rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&dst, bytes).unwrap();
    }
}

fn run_cached(name: &str, bytes: Vec<u8>) -> Run {
    static COMPILED_2_2: OnceLock<Vec<(PathBuf, Vec<u8>)>> = OnceLock::new();
    let d = dir(name);
    write_tree(
        shared_compiled(&COMPILED_2_2, "shared-2-2", &bytes),
        &d.join("components"),
    );
    run_in(d, bytes)
}

fn run_cached_2_0(name: &str, bytes: Vec<u8>) -> Run {
    static COMPILED_2_0: OnceLock<Vec<(PathBuf, Vec<u8>)>> = OnceLock::new();
    let d = dir(name);
    write_tree(
        shared_compiled(&COMPILED_2_0, "shared-2-0", &bytes),
        &d.join("components"),
    );
    run_in(d, bytes)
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

/// An app that draws the parts of plugin API 2.2.
fn app() -> AppInfo {
    AppInfo {
        revision: 2,
        ..app_info(false, &Map::new())
    }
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
        app: app(),
        ..Default::default()
    }
}

fn wait<T>(r: oneshot::Receiver<Result<T, String>>) -> Result<T, String> {
    futures::executor::block_on(r).unwrap_or_else(|_| Err("no answer".into()))
}

/// The texts of a tree of either revision, in order, and the labels of its buttons.
fn texts(drawn: &Drawn) -> Vec<String> {
    let nodes = drawn.tree["nodes"].as_array().unwrap();
    (nodes.iter())
        .filter_map(|node| {
            let val = &node["part"]["val"];
            val["text"].as_str().or(val["label"].as_str()).map(str::to_owned)
        })
        .collect()
}

/// What the handler of the view `instance` asks of the screen for `action`.
fn does(run: &Run, instance: &str, action: &str) -> Result<Vec<Value>, String> {
    let event = json!({"action": action, "value": {"tag": "none"}});
    wait(run.parts.event("probe", instance, event))
}

/// What it toasts, as JSON.
fn says(run: &Run, instance: &str, action: &str) -> Value {
    let asked = does(run, instance, action).unwrap();
    assert_eq!(asked.len(), 1, "{asked:?}");
    serde_json::from_str(asked[0]["message"].as_str().unwrap()).unwrap()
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
    let run = run_cached("button", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    let tree = wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    let nodes = tree.tree["nodes"].as_array().unwrap();
    assert!((nodes.iter()).any(|n| n["key"] == "b1" && n["part"]["tag"] == "button"));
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
    let run = run_cached("call", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[("machine", "m2")]))).unwrap();
    let tree = wait(run.parts.render("probe", "v1", view("ok", &[("machine", "m2")]))).unwrap();
    let nodes = tree.tree["nodes"].as_array().unwrap();
    let b1 = nodes.iter().find(|n| n["key"] == "b1").unwrap();
    assert_eq!(
        b1["part"]["val"]["press"],
        json!({"tag": "action", "val": "call"}),
        "{b1}"
    );
    let event = json!({"action": "call", "key": "b1", "value": {"tag": "none"}});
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
    let run = run_cached("call-fails", bytes);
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
    let run = run_cached("sandbox", bytes);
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
    let run = run_cached("spin", bytes);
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

/// 4rtofl/Gasho.GPUI#853 (1): a part that traps as it handles has ended by the time its answer is there; started again,
/// it takes what is done in each of its views once they are drawn.
#[test]
fn a_part_that_traps_as_it_handles_goes_on_once_its_views_are_drawn_again() {
    let Some(bytes) = probe() else { return };
    let info = info(&sha256_hex(&bytes));
    let run = run_cached("handle-trap", bytes);
    run.parts.ensure(&info).unwrap();
    let views = ["v1", "v2"];
    for view_id in views {
        wait(run.parts.render("probe", view_id, view("ok", &[]))).unwrap();
    }
    for _ in 0..3 {
        let why = does(&run, "v1", "trap").unwrap_err();
        assert_eq!(run.parts.status("probe"), Some(PartStatus::Failed(why.clone())));
        assert_eq!(does(&run, "v2", "press"), Err(why), "until it is started");
        run.parts.ensure(&info).unwrap();
        for view_id in views {
            wait(run.parts.render("probe", view_id, view("ok", &[]))).unwrap();
        }
        for view_id in views {
            assert_eq!(does(&run, view_id, "press").unwrap().len(), 1, "{view_id}");
        }
    }
}

/// 4rtofl/Gasho.GPUI#853 (11): why a part trapped is one line where it is shown; the log has all of it, with the functions
/// it was in.
#[test]
fn why_a_part_trapped_is_one_line_and_the_log_has_all_of_it() {
    const FUNCTIONS: &str = "wasm backtrace";
    let Some(bytes) = probe() else { return };
    let info = info(&sha256_hex(&bytes));
    let run = run_cached("one-line", bytes);
    for in_render in [true, false] {
        run.hub.logs.lock().unwrap().clear();
        run.parts.ensure(&info).unwrap();
        let why = if in_render {
            wait(run.parts.render("probe", "v1", view("trap", &[]))).unwrap_err()
        } else {
            wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
            does(&run, "v1", "trap").unwrap_err()
        };
        assert!(
            why.starts_with("プラグインの中でエラーが起きたので、止まりました（"),
            "{why}"
        );
        assert!(why.lines().count() == 1 && !why.contains(FUNCTIONS), "{why}");
        assert_eq!(run.parts.status("probe"), Some(PartStatus::Failed(why.clone())));
        assert_eq!(does(&run, "v1", "press"), Err(why), "so is what is asked after");
        wait_until("its thread logs all of it once it has answered", || {
            let logs = run.hub.logs.lock().unwrap();
            logs.iter().any(|line| line.contains(FUNCTIONS))
        });
    }
}

/// 4rtofl/Gasho.GPUI#853 (1): a part that gives the app more than it takes in one call ends, and says so in Japanese, as
/// gasho-daemon does.
#[test]
fn a_part_that_gives_too_much_at_once_ends_with_why() {
    let Some(bytes) = probe() else { return };
    let info = info(&sha256_hex(&bytes));
    let run = run_cached("huge", bytes);
    run.parts.ensure(&info).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    assert_eq!(does(&run, "v1", "huge"), Err(COPIED_TOO_MUCH.into()));
    assert_eq!(
        run.parts.status("probe"),
        Some(PartStatus::Failed(COPIED_TOO_MUCH.into()))
    );
}

#[test]
fn the_part_reads_its_own_state_and_the_working_servers() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("info", bytes);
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
    assert_eq!(shown[2], "api 2.3");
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
    let run = run_cached("refresh", bytes);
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

/// 4rtofl/Gasho.GPUI#853 の完了の条件 1：`ui` の app.wasm（2.0）と `ui-2` の app.wasm（2.2）が、同じに動いて描かれる。
#[test]
fn a_part_of_either_revision_draws_and_handles() {
    for (bytes, name, revision) in [(probe_2_0(), "one", 1), (probe(), "two", 2)] {
        let Some(bytes) = bytes else { return };
        let sha = sha256_hex(&bytes);
        let run = if revision == 1 {
            run_cached_2_0(name, bytes)
        } else {
            run_cached(name, bytes)
        };
        run.parts.ensure(&info(&sha)).unwrap();
        let drawn = wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
        assert_eq!(drawn.revision, revision);
        let shown = texts(&drawn);
        for line in ["id ok", "selected 合掌", "app gpui 2 false", "呼ぶ"] {
            assert!(shown.contains(&line.to_string()), "{line} is not in {shown:?}");
        }
        let form = json!({"action": "search", "key": "f", "value": {"tag": "form", "val": [["q", {"tag": "text", "val": "合掌"}]]}});
        assert_eq!(
            wait(run.parts.event("probe", "v1", form)),
            Ok(vec![json!({"type": "toast", "message": "search f q=合掌"})])
        );
        assert_eq!(does(&run, "v1", "fail"), Err("probe: handle failed".into()));
        // Its host is of 2.3, whatever it is built for.
        let shown = texts(&wait(run.parts.render("probe", "v2", view("info", &[]))).unwrap());
        assert_eq!(shown[2], "api 2.3");
        assert!(wait(run.parts.render("probe", "bad", view("bad", &[]))).is_err());
        assert_eq!(run.parts.status("probe"), Some(PartStatus::Running));
    }
}

/// 4rtofl/Gasho.GPUI#1071 の完了の条件 12：`wasm.api` が 2.3 のプラグインの app の部分が動く。2.3 の WIT は 2.2 と同じなので、
/// component は 2.2 のもの。2.4 のものは動かさない。
#[test]
fn a_part_of_a_plugin_of_plugin_api_2_3_runs() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("api-2-3", bytes);
    let mut of_2_3 = info(&sha);
    of_2_3.manifest.wasm.as_mut().unwrap().api = "2.3".into();
    assert_eq!(why_not_run(&of_2_3), None);
    run.parts.ensure(&of_2_3).unwrap();
    let drawn = wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    assert!(texts(&drawn).contains(&"id ok".to_string()));
    assert_eq!(run.parts.status("probe"), Some(PartStatus::Running));

    let mut later = info(&sha);
    later.manifest.wasm.as_mut().unwrap().api = "2.4".into();
    assert!(why_not_run(&later).is_some());
}

/// An app that does not draw the parts of 2.2 yet says so, in place of the view.
#[test]
fn an_app_of_the_parts_of_2_0_says_that_a_view_of_2_2_needs_a_newer_one() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("older", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    let mut old = view("ok", &[]);
    old.app.revision = 1;
    assert_eq!(wait(run.parts.render("probe", "v1", old)), Err(OLD_APP.into()));
    assert_eq!(run.parts.status("probe"), Some(PartStatus::Running));
}

/// #853 の完了の条件 2：view が何を見せるかが変わったら、`render` の前に 1 度だけ `update` が呼ばれる。
#[test]
fn a_view_is_told_what_changed_once_before_it_is_drawn_again() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("update", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    let first = view("ok", &[("n", "1")]);
    let mut shows = vec![first.clone(), first.clone()];
    let mut change = |f: &dyn Fn(&mut ViewContext)| {
        let mut next = shows.last().unwrap().clone();
        f(&mut next);
        shows.push(next);
    };
    change(&|v| v.params = vec![("n".into(), "2".into())]);
    change(&|v| v.app.narrow = true);
    change(&|v| v.app.settings = r#"{"lang":"en"}"#.into());
    change(&|v| v.app.hidden = true);
    change(&|v| v.app.kept = vec![("sort".into(), "new".into())]);
    change(&|v| v.drafts = vec!["reply".into()]);
    change(&|v| v.app.utc_offset = 540);
    for context in shows {
        wait(run.parts.render("probe", "v1", context)).unwrap();
    }
    let seen = says(&run, "v1", "seen");
    let render = json!({"render": "v1"});
    let told: Vec<&Value> = seen.as_array().unwrap().iter().collect();
    assert_eq!(told[0]["new"]["params"], json!({"n": "1"}));
    // Drawn again for the same, it is told nothing.
    assert_eq!((told[1], told[2]), (&render, &render));
    let changed = [
        ("params", json!({"n": "2"})),
        ("narrow", json!(true)),
        ("settings", json!({"lang": "en"})),
        ("visible", json!(false)),
        ("kept", json!("new")),
        ("drafts", json!(["reply"])),
        ("utcOffset", json!(540)),
    ];
    assert_eq!(told.len(), 3 + 2 * changed.len(), "{seen}");
    for (pair, (what, value)) in told[3..].chunks(2).zip(changed) {
        assert_eq!(pair[0]["update"][what], value, "{what}");
        assert_eq!(pair[1], &render);
    }
}

/// #853 の完了の条件 2：アプリが覚えていること（時計・見えているか・`screen.keep` で覚えたもの・下書き）が、そのまま view に届く。
#[test]
fn what_the_app_knows_reaches_the_view() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("told", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    let mut context = view("ok", &[]);
    let now = Now {
        utc_offset: -210,
        visible: false,
        kept: [("sort".to_owned(), "new".to_owned())].into(),
    };
    tell(&mut context, now, vec!["b".into(), "a".into()]);
    wait(run.parts.render("probe", "v1", context)).unwrap();
    let made = &says(&run, "v1", "seen")[0]["new"];
    assert_eq!(made["utcOffset"], json!(-210));
    assert_eq!(made["visible"], json!(false));
    assert_eq!(made["kept"], json!("new"));
    assert_eq!(made["drafts"], json!(["b", "a"]));
}

/// #853 の完了の条件 3：`handle` のあとの頼みは、その view が開いているあいだだけ、画面に届く。
#[test]
fn what_a_part_asks_later_comes_while_its_view_is_open() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("later", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    for instance in ["open", "closed"] {
        wait(run.parts.render("probe", instance, view("ok", &[]))).unwrap();
        assert_eq!(does(&run, instance, "later"), Ok(vec![]));
    }
    run.parts.close("probe", "closed");
    assert_eq!(does(&run, "open", "go"), Ok(vec![]));
    let gone = json!({"gone": "closed"});
    wait_until("the closed view has no screen", || {
        says(&run, "open", "seen").as_array().unwrap().contains(&gone)
    });
    wait_until("the open view asks", || !run.hub.asked.lock().unwrap().is_empty());
    let asked = [
        json!({"type": "toast", "message": "later"}),
        json!({"type": "keep", "name": "sort", "value": "new"}),
    ];
    assert_eq!(*run.hub.asked.lock().unwrap(), [("open".to_owned(), asked.to_vec())]);
}

/// #853 の完了の条件 1：権限の要る頼みは、gasho-plugin.json に権限があるときだけ画面に届く。
#[test]
fn what_needs_a_permission_is_asked_only_with_it() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("permission", bytes);
    let mut info = info(&sha);
    run.parts.ensure(&info).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    assert_eq!(does(&run, "v1", "asks"), Err(format!("{NO_PERMISSION}session.input")));
    // Given while it runs, in another version of the plugin with the same component.
    info.manifest.permissions = vec!["session.input".into(), "terminal".into()];
    run.parts.ensure(&info).unwrap();
    assert_eq!(
        does(&run, "v1", "asks"),
        Ok(vec![
            json!({"type": "notify", "message": "message", "tone": "error"}),
            json!({"type": "send-input", "machine": "m1", "sessionId": "s1", "text": "text"}),
            json!({"type": "end-terminal", "machine": "m1", "sessionId": "s1"}),
        ])
    );
}

/// #853 の完了の条件 4：`types.session` の新しい項目は、画面が持っているセッションの値と同じになる。
#[test]
fn a_part_reads_what_2_2_added_to_the_sessions_and_the_working_servers() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("sessions", bytes);
    let machines: Vec<MachineInfo> = serde_json::from_value(json!([{
        "id": "m1", "name": "Mac", "connected": true, "profiles": ["chat"],
        "models": [{"id": "default", "name": "既定"}, {"id": "opus", "name": "Opus 5.6"}],
        "modelCatalog": [{"value": "opus", "effortLevels": ["low", "high"]}],
        "agents": {
            "codex": {"status": "loginRequired", "models":
                [{"id": "gpt", "name": "GPT", "efforts": ["low"], "defaultEffort": "low"}]},
            "claude": {"status": "available", "canLaunch": true, "operations": ["model", "fork"]},
        },
        "sessions": [
            {"sessionId": "s2", "cwd": "/w", "title": "題", "startedAt": 5, "lastActivityAt": 9, "pendingInputs": 2,
                "background": [{"id": "t1", "kind": "shell", "startedAt": 1}],
                "awaiting": {"for": "CI の完了", "then": "マージする", "at": 1},
                "previousSessionIds": ["s0", "s1"], "model": "Opus 5.6"},
            {"sessionId": "s3", "cwd": "/w", "title": ""},
        ],
    }]))
    .unwrap();
    run.parts.set_servers(servers_of(&machines, None));
    run.parts.ensure(&info(&sha)).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    assert_eq!(
        says(&run, "v1", "sessions"),
        json!([
            {"id": "s2", "title": "題", "startedAt": 5, "lastActivityAt": 9, "pendingInputs": 2, "background": 1,
                "awaiting": "CI の完了", "previousIds": ["s0", "s1"], "model": "Opus 5.6"},
            {"id": "s3", "title": null, "startedAt": null, "lastActivityAt": null, "pendingInputs": 0, "background": 0,
                "awaiting": null, "previousIds": [], "model": null},
        ])
    );
    assert_eq!(
        says(&run, "v1", "agents"),
        json!([{
            "agents": [
                {"id": "claude", "status": "available", "canLaunch": true, "operations": ["model", "fork"],
                    "models": [["opus", "Opus 5.6", ["low", "high"], null]]},
                {"id": "codex", "status": "loginRequired", "canLaunch": false, "operations": [],
                    "models": [["gpt", "GPT", ["low"], "low"]]},
            ],
            "profiles": ["chat"],
        }])
    );
}

/// `daemons.call-with`: what the operations log says of the call, and how long it waits.
#[test]
fn a_call_with_options_says_what_it_does() {
    let Some(bytes) = probe() else { return };
    let sha = sha256_hex(&bytes);
    let run = run_cached("call-with", bytes);
    run.parts.ensure(&info(&sha)).unwrap();
    wait(run.parts.render("probe", "v1", view("ok", &[]))).unwrap();
    let event = json!({"action": "call-with", "value": {"tag": "none"}});
    let answer = run.parts.event("probe", "v1", event);
    let mut sent = None;
    wait_until("plugin.request is sent", || {
        sent = run.hub.sent.lock().unwrap().first().cloned();
        sent.is_some()
    });
    let wire = serde_json::to_value(sent.unwrap()).unwrap();
    assert_eq!(
        (&wire["method"], &wire["summary"]),
        (&json!("echo"), &json!("#17 のラベルを変える"))
    );
    assert!(run.parts.answer(&HubToClient::PluginResponse {
        request_id: wire["requestId"].as_str().unwrap().into(),
        result: Some(json!(1)),
        error: None,
    }));
    assert_eq!(wait(answer), Ok(vec![json!({"type": "toast", "message": "answer 1"})]));
}

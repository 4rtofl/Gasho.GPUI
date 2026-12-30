// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// An app part for the tests (crates/core/tests/app_part.rs): its views try one thing the host allows or refuses, and say what came
// of it, by their id (view-context.id). It is of plugin API 2.2 (ui_2.rs), or with the feature api-2-0 of 2.0 (ui_1.rs,
// built with that WIT), as the plugins released for it are: the same views, drawn with the parts of either revision.
//
// - "ok": what it was opened with (slot, id, the selected text and the reply's), the app, and a button "call" (key
//   "b1") and a button "hub" (key "b2").
// - "sandbox": what came of its handle's "sandbox" (or "not tried"): a file outside its data-dir, a file in it, the
//   environment and its arguments, a TCP connection to the address of the param "addr", a name lookup. Tried in
//   handle, which is async: render is synchronous and waits for nothing, and a part that blocks in it traps.
// - "info": app-host's id, version, api, settings and data-dir; daemons.all, sessions and worktrees.
// - "spin": a render that never ends. "trap": a render that panics. "bad": a tree whose part names a node after it.
//
// Their handle: "call" calls the method "echo" of the daemon part on the working server of the param "machine" (or
// "m1") and toasts its answer; "hub" calls the hub part's "echo"; "spin" never ends; "trap" panics; "huge" toasts 65 MB; "fail" fails with a
// user error; "changed" toasts what lifecycle.changed was told; "sandbox" tries what the view "sandbox" shows and toasts
// "tried"; anything else toasts "<action> <key> <value>". What the views of 2.2 do besides, ui_2.rs says.
use std::cell::RefCell;
use std::sync::Mutex;

use serde_json::{Value, json};

#[cfg(not(feature = "api-2-0"))]
wit_bindgen::generate!({
    path: "wit",
    world: "gasho:plugin/app-plugin",
    generate_all,
});
#[cfg(feature = "api-2-0")]
wit_bindgen::generate!({
    path: "wit-2.0",
    world: "gasho:plugin/app-plugin",
    generate_all,
});

#[cfg(feature = "api-2-0")]
mod ui_1;
#[cfg(not(feature = "api-2-0"))]
mod ui_2;

use exports::gasho::plugin::lifecycle;
use gasho::plugin::types::{LogLevel, PluginError};
use gasho::plugin::ui_types::{Screen, ViewContext};
use gasho::plugin::{app_host, daemons, hub};

struct Probe;

// A static, not thread_local: each call of an export (an async task of its own) may have thread-local storage of its
// own, as gasho-daemon's probe (Gasho.Daemon plugin-host/probe).
static CHANGED: Mutex<Vec<Value>> = Mutex::new(Vec::new());

fn user(e: impl ToString) -> PluginError {
    PluginError::User(e.to_string())
}

impl lifecycle::Guest for Probe {
    fn init() -> Result<(), PluginError> {
        app_host::log(LogLevel::Info, "probe: init");
        Ok(())
    }

    async fn run() -> Result<(), PluginError> {
        Ok(())
    }

    async fn stop() {}

    fn changed(what: String, key: Option<String>) {
        CHANGED.lock().unwrap().push(json!({"what": what, "key": key}));
    }
}

#[inline(never)]
fn spin() -> u64 {
    let mut n: u64 = 0;
    loop {
        n = std::hint::black_box(n.wrapping_add(1));
        if n == u64::MAX {
            return n;
        }
    }
}

/// What a view draws, one a line under a column, whichever revision of the parts it is drawn with.
enum Line {
    Text(String),
    Button {
        label: &'static str,
        action: &'static str,
        key: &'static str,
    },
}

enum Drawing {
    Lines(Vec<Line>),
    /// A tree whose part names a node after it.
    Bad,
}

fn texts(lines: Vec<String>) -> Drawing {
    Drawing::Lines(lines.into_iter().map(Line::Text).collect())
}

fn sandbox(params: &[(String, String)]) -> Vec<String> {
    let param = |k: &str| {
        params
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let outside = match std::fs::read_to_string(param("outside")) {
        Ok(_) => "outside read".to_string(),
        Err(e) => format!("outside refused {e}"),
    };
    let inside = std::path::Path::new(&app_host::data_dir()).join("probe.txt");
    let inside = match std::fs::write(&inside, "kept").and_then(|_| std::fs::read_to_string(&inside)) {
        Ok(t) => format!("inside {t}"),
        Err(e) => format!("inside refused {e}"),
    };
    let env = format!("env {}", std::env::vars().count());
    let args = format!("args {}", std::env::args().count());
    let connect = match std::net::TcpStream::connect(param("addr")) {
        Ok(_) => "connect connected".to_string(),
        Err(e) => format!("connect refused {e}"),
    };
    let lookup = {
        use std::net::ToSocketAddrs as _;
        match ("example.com", 443).to_socket_addrs() {
            Ok(a) => format!("lookup found {}", a.count()),
            Err(e) => format!("lookup refused {e}"),
        }
    };
    vec![outside, inside, env, args, connect, lookup]
}

fn info() -> Vec<String> {
    let servers: Vec<String> = daemons::all()
        .iter()
        .map(|w| {
            let m = w.machine();
            format!(
                "{} {} {} {}",
                m.id,
                m.name,
                w.online(),
                w.plugin_version().unwrap_or_default()
            )
        })
        .collect();
    vec![
        format!("id {}", app_host::id()),
        format!("version {}", app_host::version()),
        format!("api {}", app_host::api()),
        format!("settings {}", app_host::settings()),
        format!("data-dir {}", !app_host::data_dir().is_empty()),
        format!("servers {}", servers.join(", ")),
        format!(
            "sessions {}",
            daemons::sessions()
                .iter()
                .map(|s| s.id())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!(
            "worktrees {}",
            daemons::worktrees()
                .iter()
                .map(|w| w.path())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ]
}

struct View {
    #[cfg_attr(feature = "api-2-0", allow(dead_code))]
    instance: String,
    context: RefCell<ViewContext>,
    /// What came of handle's "sandbox".
    tried: RefCell<Option<Vec<String>>>,
}

impl View {
    fn opened(instance: String, context: ViewContext) -> Self {
        View {
            instance,
            context: RefCell::new(context),
            tried: RefCell::new(None),
        }
    }

    fn draws(&self) -> Drawing {
        let c = self.context.borrow();
        match c.id().as_str() {
            "sandbox" => texts(self.tried.borrow().clone().unwrap_or_else(|| vec!["not tried".into()])),
            "info" => texts(info()),
            "spin" => {
                spin();
                texts(Vec::new())
            }
            "trap" => panic!("probe: trap"),
            "bad" => Drawing::Bad,
            _ => {
                let app = c.app();
                let said = [
                    format!("slot {}", c.slot()),
                    format!("id {}", c.id()),
                    format!("selected {}", c.selected_text().unwrap_or_default()),
                    format!("reply {}", c.reply_text().unwrap_or_default()),
                    format!("app {} {} {}", app.kind(), app.revision(), app.narrow()),
                ];
                let mut lines: Vec<Line> = said.into_iter().map(Line::Text).collect();
                lines.push(Line::Button {
                    label: "呼ぶ",
                    action: "call",
                    key: "b1",
                });
                lines.push(Line::Button {
                    label: "hub",
                    action: "hub",
                    key: "b2",
                });
                Drawing::Lines(lines)
            }
        }
    }

    /// Handles `action`, from the node of `key`, with `value` as text.
    async fn does(&self, action: &str, key: Option<String>, value: String, screen: &Screen) -> Result<(), PluginError> {
        let params = self.context.borrow().params();
        let param = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        match action {
            "call" => {
                let machine = param("machine").unwrap_or_else(|| "m1".into());
                let answer = daemons::call(machine, "echo".into(), json!({"from": "app"}).to_string()).await?;
                screen.toast(&format!("answer {answer}"));
            }
            "hub" => {
                let answer = hub::call("echo".into(), json!({"from": "app"}).to_string()).await?;
                screen.toast(&format!("answer {answer}"));
            }
            "spin" => {
                spin();
            }
            "trap" => panic!("probe: trap"),
            "huge" => screen.toast(&"x".repeat(65 << 20)),
            "fail" => return Err(user("probe: handle failed")),
            "changed" => screen.toast(&Value::Array(CHANGED.lock().unwrap().clone()).to_string()),
            "sandbox" => {
                *self.tried.borrow_mut() = Some(sandbox(&params));
                screen.toast("tried");
            }
            action => screen.toast(&format!("{action} {} {value}", key.unwrap_or_default())),
        }
        Ok(())
    }
}

export!(Probe);

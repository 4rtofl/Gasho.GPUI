// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// An app part for the tests (tests/app_part.rs): its views try one thing the host allows or refuses, and say what came
// of it, by their id (view-context.id).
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
// "m1") and toasts its answer; "hub" calls the hub part's "echo"; "spin" never ends; "trap" panics; "fail" fails with a
// user error; "changed" toasts what lifecycle.changed was told; "sandbox" tries what the view "sandbox" shows and toasts
// "tried"; anything else toasts "<action> <key> <value>".
use std::cell::RefCell;
use std::sync::Mutex;

use serde_json::{Value, json};

wit_bindgen::generate!({
    path: "wit",
    world: "gasho:plugin/app-plugin",
    generate_all,
});

use exports::gasho::plugin::{lifecycle, ui};
use gasho::plugin::parts::{
    Align, Button, ButtonStyle, Direction, EventValue, FieldValue, Gap, Node, Part, Stack, Text, TextStyle, Tone, Tree,
    UiEvent,
};
use gasho::plugin::types::{LogLevel, PluginError, Session, Worktree};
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

fn text(t: &str) -> Node {
    Node {
        part: Part::Text(Text {
            text: t.into(),
            style: TextStyle::Normal,
            tone: Tone::Neutral,
            max_lines: None,
            selectable: false,
        }),
        key: None,
    }
}

fn button(label: &str, action: &str, key: &str) -> Node {
    Node {
        part: Part::Button(Button {
            label: label.into(),
            action: action.into(),
            style: ButtonStyle::Primary,
            icon: None,
            disabled: false,
            confirm: None,
        }),
        key: Some(key.into()),
    }
}

fn column(children: Vec<u32>) -> Node {
    Node {
        part: Part::Stack(Stack {
            direction: Direction::Column,
            gap: Gap::Small,
            align: Align::Stretch,
            spread: false,
            children,
        }),
        key: None,
    }
}

/// A tree of texts, one a line, under a column.
fn lines(lines: Vec<String>) -> Tree {
    let mut nodes: Vec<Node> = lines.iter().map(|l| text(l)).collect();
    nodes.push(column((0..lines.len() as u32).collect()));
    Tree { nodes }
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
    context: ViewContext,
    params: Vec<(String, String)>,
    /// What came of handle's "sandbox".
    tried: RefCell<Option<Vec<String>>>,
}

fn value_text(v: &EventValue) -> String {
    match v {
        EventValue::None => "none".into(),
        EventValue::Text(t) => t.clone(),
        EventValue::Flag(f) => f.to_string(),
        EventValue::Form(fields) => fields
            .iter()
            .map(|(k, v)| match v {
                FieldValue::Text(t) => format!("{k}={t}"),
                FieldValue::Flag(f) => format!("{k}={f}"),
            })
            .collect::<Vec<_>>()
            .join("&"),
        _ => "other".into(),
    }
}

impl ui::GuestView for View {
    fn new(_instance: String, context: ViewContext) -> Self {
        let params = context.params();
        View {
            context,
            params,
            tried: RefCell::new(None),
        }
    }

    fn render(&self) -> Tree {
        let c = &self.context;
        match c.id().as_str() {
            "sandbox" => lines(self.tried.borrow().clone().unwrap_or_else(|| vec!["not tried".into()])),
            "info" => lines(info()),
            "spin" => {
                spin();
                Tree { nodes: Vec::new() }
            }
            "trap" => panic!("probe: trap"),
            "bad" => Tree {
                nodes: vec![column(vec![1]), text("a")],
            },
            _ => {
                let app = c.app();
                let mut t = lines(vec![
                    format!("slot {}", c.slot()),
                    format!("id {}", c.id()),
                    format!("selected {}", c.selected_text().unwrap_or_default()),
                    format!("reply {}", c.reply_text().unwrap_or_default()),
                    format!("app {} {} {}", app.kind(), app.revision(), app.narrow()),
                ]);
                let column_at = t.nodes.len() - 1;
                t.nodes.insert(column_at, button("呼ぶ", "call", "b1"));
                t.nodes.insert(column_at + 1, button("hub", "hub", "b2"));
                let n = t.nodes.len() as u32;
                t.nodes[n as usize - 1] = column((0..n - 1).collect());
                t
            }
        }
    }

    async fn handle(&self, event: UiEvent, screen: Screen) -> Result<(), PluginError> {
        let param = |k: &str| self.params.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        match event.action.as_str() {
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
            "fail" => return Err(user("probe: handle failed")),
            "changed" => screen.toast(&Value::Array(CHANGED.lock().unwrap().clone()).to_string()),
            "sandbox" => {
                *self.tried.borrow_mut() = Some(sandbox(&self.params));
                screen.toast("tried");
            }
            action => screen.toast(&format!(
                "{action} {} {}",
                event.key.unwrap_or_default(),
                value_text(&event.value)
            )),
        }
        Ok(())
    }
}

impl ui::Guest for Probe {
    type View = View;

    fn contributions(_place: String, _session: Option<Session>, _worktree: Option<Worktree>) -> Tree {
        Tree { nodes: Vec::new() }
    }

    async fn contribution_event(_place: String, event: UiEvent, screen: Screen) -> Result<(), PluginError> {
        screen.toast(&event.action);
        Ok(())
    }
}

export!(Probe);

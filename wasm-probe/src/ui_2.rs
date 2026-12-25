// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The probe's views as plugin API 2.2 has them (interface ui-2, with the parts of revision 2). Their handle does this
// besides (lib.rs says the rest):
//
// - "seen": toasts what was called of the views, in order: {"new": context}, {"update": context}, {"render": instance}.
// - "later": once "go" was done in some view, asks the screen of its view (ui-host.screen-of) for the toast "later" and
//   to keep "sort"; "gone" is seen when no app shows the view by then.
// - "asks": a notice, and what needs the permissions "session.input" and "terminal", which fails without them.
// - "sessions", "agents": toasts what 2.2 added to the sessions, and to the working servers.
// - "call-with": as "call", with a summary and a time of 5 s.
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use crate::exports::gasho::plugin::ui_2;
use crate::gasho::plugin::parts_2::{
    Align, Button, ButtonStyle, Direction, EventValue, FieldValue, Gap, Node, Part, Press, Stack, Text, TextStyle,
    Tone, Tree, UiEvent,
};
use crate::gasho::plugin::types::{PluginError, Session, Worktree};
use crate::gasho::plugin::ui_types::{NoticeOptions, NoticeTone, Screen, ViewContext};
use crate::gasho::plugin::{daemons, ui_host};
use crate::{Drawing, Line, Probe, View, wasi};

static SEEN: Mutex<Vec<Value>> = Mutex::new(Vec::new());
/// Whether what waits for "go" goes on.
static GO: AtomicBool = AtomicBool::new(false);

fn seen(what: Value) {
    SEEN.lock().unwrap().push(what);
}

fn context_json(c: &ViewContext) -> Value {
    let app = c.app();
    json!({
        "params": c.params().into_iter().collect::<std::collections::BTreeMap<_, _>>(),
        "session": c.session().map(|s| s.id()),
        "drafts": c.drafts(),
        "narrow": app.narrow(),
        "settings": serde_json::from_str::<Value>(&app.settings()).unwrap_or(Value::Null),
        "utcOffset": app.utc_offset(),
        "visible": app.visible(),
        "kept": app.kept("sort"),
    })
}

fn session_json(s: &Session) -> Value {
    json!({
        "id": s.id(), "title": s.title(), "startedAt": s.started_at(), "lastActivityAt": s.last_activity_at(),
        "pendingInputs": s.pending_inputs(), "background": s.background(), "awaiting": s.awaiting(),
        "previousIds": s.previous_ids(), "model": s.model(),
    })
}

fn server_json(w: &daemons::WorkingServer) -> Value {
    let model = |m: &daemons::AgentModel| json!([m.id(), m.name(), m.efforts(), m.default_effort()]);
    let agent = |a: &daemons::Agent| {
        json!({
            "id": a.id(), "status": a.status(), "canLaunch": a.can_launch(), "operations": a.operations(),
            "models": a.models().iter().map(model).collect::<Vec<_>>(),
        })
    };
    json!({"agents": w.agents().iter().map(agent).collect::<Vec<_>>(), "profiles": w.profiles()})
}

fn node(part: Part, key: Option<&str>) -> Node {
    Node {
        part,
        key: key.map(str::to_owned),
        hints: Vec::new(),
    }
}

fn text(t: String) -> Node {
    let text = Text {
        text: t,
        style: TextStyle::Normal,
        tone: Tone::Neutral,
        max_lines: None,
        selectable: false,
    };
    node(Part::Text(text), None)
}

fn column(children: Vec<u32>) -> Node {
    let stack = Stack {
        direction: Direction::Column,
        gap: Gap::Small,
        align: Align::Stretch,
        spread: false,
        children,
    };
    node(Part::Stack(stack), None)
}

fn line(line: Line) -> Node {
    match line {
        Line::Text(t) => text(t),
        Line::Button { label, action, key } => {
            let button = Button {
                label: label.into(),
                press: Press::Action(action.into()),
                style: ButtonStyle::Primary,
                icon: None,
                tooltip: None,
                badge: None,
                pressed: None,
                busy: false,
                disabled: false,
                confirm: None,
                shortcut: None,
            };
            node(Part::Button(button), Some(key))
        }
    }
}

fn value_text(v: &EventValue) -> String {
    match v {
        EventValue::None => "none".into(),
        EventValue::Text(t) => t.clone(),
        EventValue::Flag(f) => f.to_string(),
        EventValue::Texts(t) => t.join("+"),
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

/// Goes on after its handler answered.
fn later(instance: String) {
    wit_bindgen::spawn_local(async move {
        while !GO.load(Ordering::SeqCst) {
            wasi::clocks::monotonic_clock::wait_for(10_000_000).await;
        }
        match ui_host::screen_of(&instance) {
            Some(screen) => {
                screen.toast("later");
                screen.keep("sort", Some("new"));
            }
            None => seen(json!({"gone": instance})),
        }
    });
}

impl ui_2::GuestView for View {
    fn new(instance: String, context: ViewContext) -> Self {
        seen(json!({"new": context_json(&context)}));
        View::opened(instance, context)
    }

    fn update(&self, context: ViewContext) {
        seen(json!({"update": context_json(&context)}));
        *self.context.borrow_mut() = context;
    }

    fn render(&self) -> Tree {
        seen(json!({"render": self.instance}));
        let nodes = match self.draws() {
            Drawing::Lines(lines) => {
                let mut nodes: Vec<Node> = lines.into_iter().map(line).collect();
                nodes.push(column((0..nodes.len() as u32).collect()));
                nodes
            }
            Drawing::Bad => vec![column(vec![1]), text("a".into())],
        };
        Tree {
            nodes,
            header: None,
            fill: false,
        }
    }

    async fn handle(&self, event: UiEvent, screen: Screen) -> Result<(), PluginError> {
        match event.action.as_str() {
            "seen" => screen.toast(&Value::Array(SEEN.lock().unwrap().clone()).to_string()),
            "later" => later(self.instance.clone()),
            "go" => GO.store(true, Ordering::SeqCst),
            "asks" => {
                let notice = NoticeOptions::new();
                notice.set_tone(NoticeTone::Error);
                screen.notify("message", notice);
                screen.send_input("m1", "s1", "text")?;
                screen.end_terminal("m1", "s1")?;
            }
            "sessions" => {
                let all: Vec<Value> = daemons::sessions().iter().map(session_json).collect();
                screen.toast(&Value::Array(all).to_string());
            }
            "agents" => {
                let all: Vec<Value> = daemons::all().iter().map(server_json).collect();
                screen.toast(&Value::Array(all).to_string());
            }
            "call-with" => {
                let options = daemons::CallOptions::new();
                options.set_summary("#17 のラベルを変える");
                options.set_timeout_ms(5_000);
                let answer = daemons::call_with("m1".into(), "echo".into(), "{}".into(), options).await?;
                screen.toast(&format!("answer {answer}"));
            }
            action => {
                let value = value_text(&event.value);
                return self.does(action, event.key, value, &screen).await;
            }
        }
        Ok(())
    }
}

impl ui_2::Guest for Probe {
    type View = View;

    fn contributions(_place: String, _session: Option<Session>, _worktree: Option<Worktree>) -> Tree {
        Tree {
            nodes: Vec::new(),
            header: None,
            fill: false,
        }
    }

    async fn contribution_event(_place: String, event: UiEvent, screen: Screen) -> Result<(), PluginError> {
        screen.toast(&event.action);
        Ok(())
    }
}

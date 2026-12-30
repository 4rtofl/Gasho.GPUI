// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Removing a session (`session.remove`), as gasho-web does: its tab's "×" removes it at once and spins until it is
//! gone (`CloseTabButton`, `components/session-tabs.tsx`), unless that stops its work or drops its inputs waiting to be
//! sent. Then, and from its menu, the palette and Ctrl+Alt+W, the dialog 「セッションを削除しますか？」 asks first
//! (`RemoveDialog`, `components/session-menu.tsx`). Each removal waits for its own answer: another tab's "×" can be
//! pressed meanwhile. Once the open session is gone, its page goes to the tab after it ([`route_after_removal`]).

use std::rc::Rc;

use gasho_gpui::dashboard::session_label;
use gasho_gpui::i18n;
use gasho_gpui::state::{
    ANTIGRAVITY, CLAUDE, CODEX, ClientToHub, CommandResult, QWEN, SessionInfo, SessionStatus, agent_name, not_connected,
};
use gasho_gpui::worktree::{self, shown_status};
use gpui::{App, Context, FontWeight, HighlightStyle, SharedString, div, prelude::*, px};

use super::super::rich_text::{Inlines, Piece, rich_text};
use super::super::session_tabs::route_after_removal;
use super::super::theme::*;
use super::super::trial;
use super::{
    Control, Dialog, DialogFocus, Live, Root, Route, Screen, danger, error_text, lost, not_removed, pressable_button,
    secondary, session_actions_unavailable,
};

/// A `session.remove` not answered yet.
pub struct Removal {
    pub request_id: String,
    pub machine: String,
    pub session_id: String,
    /// The session's name, for a failure told once the list may no longer have it.
    pub label: String,
    /// Where the session's page goes once it is gone.
    pub after: Route,
    /// Asked in the dialog, which tells how it went: its tab's "×" does not spin meanwhile.
    pub asked: bool,
}

pub struct SessionRemove {
    pub machine: String,
    /// The session as it was when the dialog opened: what it says, once the list no longer has it.
    pub session: Box<SessionInfo>,
    /// The `requestId` of the `session.remove` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl SessionRemove {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("common-not-deleted").into());
            self.error = Some(error.into());
        }
        Some(result.ok)
    }
}

/// What removing `session` stops, as gasho-web's `workRemovalStops`: whether its work does, and how many of its inputs
/// waiting to be sent are not sent.
fn stops(session: &SessionInfo) -> (bool, u32) {
    let working = shown_status(session) == SessionStatus::Busy || session.status == SessionStatus::Waiting;
    (working, session.pending_inputs)
}

pub(super) fn render(
    live: &Live,
    d: &SessionRemove,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let machine = live.machines.list.iter().find(|m| m.id == d.machine);
    // What the session does now: it may have started working since the dialog opened.
    let session = machine
        .and_then(|m| m.sessions.iter().find(|s| s.session_id == d.session.session_id))
        .unwrap_or(&d.session);
    let machine_name = machine.map_or(d.machine.as_str(), |m| m.name.as_str());
    let can_resume = machine.is_some_and(|m| m.can_resume);
    let (what, kept) = lines(&d.session, session, machine_name, can_resume);
    let kept = match kept.find(RESUME) {
        Some(at) => resume_in_terminal(kept, at).into_any_element(),
        None => kept.into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("dialogs-session-remove-title")),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .debug_selector(|| "confirm-says".into())
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(div().child(what))
                .child(div().child(kept)),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("session-remove-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger(
                        "session-remove-run",
                        i18n::text(if busy { "common-deleting" } else { "common-delete-now" }),
                        !busy,
                    ),
                    focus.get(&Control::Confirm),
                    !busy,
                    cx,
                    |this, _, cx| this.remove_asked(cx),
                )),
        )
}

/// What the dialog says, as gasho-web's: what removing `session` (as it was when the dialog opened) stops, by what it
/// does `now`, and where its conversation stays.
fn lines(session: &SessionInfo, now: &SessionInfo, machine_name: &str, can_resume: bool) -> (String, String) {
    let label = session_label(session);
    let (working, pending) = stops(now);
    let agent = session.agent();
    let mut what = if agent == CLAUDE {
        i18n::text_with("dialogs-session-remove-does-claude", [("name", label.into())])
    } else {
        i18n::text_with("dialogs-session-remove-does", [("name", label.into())])
    };
    if working {
        what.push_str(&i18n::text("dialogs-session-remove-stops"));
    }
    if pending > 0 {
        what.push_str(&i18n::text_with(
            "dialogs-session-remove-unsent",
            [("count", i18n::plain(pending))],
        ));
    }
    let server = ("server", machine_name.into());
    let kept = match agent {
        CODEX => i18n::text_with("dialogs-session-remove-kept-codex", [server]),
        ANTIGRAVITY | QWEN => i18n::text_with(
            "dialogs-session-remove-kept-agent",
            [server, ("agent", agent_name(agent).into())],
        ),
        _ if can_resume => i18n::text_with("dialogs-session-remove-kept", [server]),
        _ => i18n::text_with(
            "dialogs-session-remove-kept-terminal",
            [server, ("command", RESUME.into())],
        ),
    };
    (what, kept)
}

/// The command that opens a conversation of Claude Code again, in the monospaced font in the dialog.
const RESUME: &str = "claude --resume";

/// `text`, with [`RESUME`] at `at` in the monospaced font (gasho-web's `font-mono`).
fn resume_in_terminal(text: String, at: usize) -> impl IntoElement + use<> {
    rich_text(
        "session-remove-resume",
        Rc::new(Inlines {
            pieces: vec![Piece {
                range: at..at + RESUME.len(),
                style: HighlightStyle::default(),
                mono: true,
            }],
            text: text.into(),
            ..Inlines::default()
        }),
    )
}

impl Root {
    /// A tab's "×": the session is removed at once, unless that stops its work or drops its inputs waiting to be sent,
    /// which the dialog asks first.
    pub(in crate::ui) fn close_tab(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some((_, session)) = live.machines.session(machine, session_id) else {
            return;
        };
        if worktree::removal_asks(session) {
            self.ask_remove(machine, session_id, cx);
            return;
        }
        if live
            .removing
            .iter()
            .any(|r| r.machine == machine && r.session_id == session_id)
        {
            return;
        }
        let label = session_label(session);
        if let Err(e) = self.send_removal(machine, session_id, false, cx) {
            self.notice = Some(not_removed(&label, &e).into());
        }
        cx.notify();
    }

    /// The dialog that asks whether to remove the session, from its menu, the palette or Ctrl+Alt+W, or its tab's "×"
    /// when that stops its work.
    pub(in crate::ui) fn ask_remove(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some((m, session)) = live.machines.session(machine, session_id) else {
            return;
        };
        if let Some(reason) = session_actions_unavailable(m) {
            self.notice = Some(reason.into());
            cx.notify();
            return;
        }
        let dialog = SessionRemove {
            machine: machine.to_owned(),
            session: Box::new(session.clone()),
            busy: None,
            error: None,
        };
        self.open_dialog(Dialog::SessionRemove(dialog), cx);
    }

    /// The dialog's 「削除する」.
    pub(in crate::ui) fn remove_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::SessionRemove(d)) = self.live_mut().and_then(|live| live.dialog(cx)) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        let (machine, session_id) = (d.machine.clone(), d.session.session_id.clone());
        let sent = self.send_removal(&machine, &session_id, true, cx);
        if let Some(Dialog::SessionRemove(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    /// Sends `session.remove` and keeps it until its answer comes, with where the session's page goes once it is gone,
    /// as the tabs are before it goes.
    fn send_removal(&mut self, machine: &str, session_id: &str, asked: bool, cx: &App) -> Result<String, SharedString> {
        let from_list = trial::route_after_removal(self, machine, session_id, cx);
        let (label, after) = {
            let live = self.live_mut().ok_or_else(|| SharedString::from(not_connected()))?;
            let (m, session) = live
                .machines
                .session(machine, session_id)
                .ok_or_else(|| SharedString::from(i18n::text("dialogs-session-gone")))?;
            (
                session_label(session),
                from_list.unwrap_or_else(|| route_after_removal(m, session)),
            )
        };
        let request_id = self.send_command(|request_id| ClientToHub::SessionRemove {
            request_id,
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
        })?;
        if let Some(live) = self.live_mut() {
            live.removing.push(Removal {
                request_id: request_id.clone(),
                machine: machine.to_owned(),
                session_id: session_id.to_owned(),
                label,
                after,
                asked,
            });
        }
        Ok(request_id)
    }
}

impl Live {
    /// Whether the tab of the session spins: removed at once by its "×", it waits for the answer.
    pub(in crate::ui) fn tab_removing(&self, machine: &str, session_id: &str) -> bool {
        self.removing
            .iter()
            .any(|r| !r.asked && r.machine == machine && r.session_id == session_id)
    }

    /// Where the page goes, while it shows a session being removed that the list no longer has: gasho-daemon takes it
    /// off the list before it waits for the agent to end, and the page goes then, as gasho-web's.
    pub(in crate::ui) fn route_from_removed(&self) -> Option<Route> {
        let Route::Session { machine, session_id } = &self.route else {
            return None;
        };
        let removal = self
            .removing
            .iter()
            .find(|r| r.machine == *machine && r.session_id == *session_id)?;
        self.machines
            .session(machine, session_id)
            .is_none()
            .then(|| removal.after.clone())
    }

    /// The answer to a `session.remove`, if `request_id` is one's: the session it removed, or the failure to tell
    /// when the dialog did not ask for it (which says it itself), and where the page goes when it shows the session
    /// removed.
    pub(in crate::ui) fn removal_answered(
        &mut self,
        request_id: &str,
        result: &CommandResult,
    ) -> Option<RemovalAnswer> {
        let i = self.removing.iter().position(|r| r.request_id == request_id)?;
        let removal = self.removing.remove(i);
        let shown = matches!(&self.route, Route::Session { machine, session_id }
            if *machine == removal.machine && *session_id == removal.session_id);
        Some(if result.ok {
            RemovalAnswer::Removed {
                key: (removal.machine, removal.session_id),
                after: shown.then_some(removal.after),
            }
        } else {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("common-not-deleted").into());
            RemovalAnswer::Failed((!removal.asked).then(|| not_removed(&removal.label, &error).into()))
        })
    }
}

pub enum RemovalAnswer {
    /// The session `key` is gone; the page goes `after` when it showed it.
    Removed {
        key: (String, String),
        after: Option<Route>,
    },
    /// What to tell at the top of the screen, unless the dialog tells it.
    Failed(Option<SharedString>),
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn session(json: Value) -> SessionInfo {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn the_dialog_says_what_removing_stops_and_where_the_conversation_stays_as_gasho_web_s() {
        let idle =
            session(json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "name": "作業", "status": "idle"}));
        assert_eq!(
            lines(&idle, &idle, "box", true),
            (
                "「作業」の Claude Code を終了し、Gasho の一覧から外します。".to_owned(),
                "会話の記録は box に残ります。タブの左の過去の会話から開き直せます。".to_owned()
            )
        );
        // What it does now, though it was idle when the dialog opened.
        let working = session(json!({
            "sessionId": "s1", "cwd": "/repo", "managed": true, "name": "作業", "status": "busy", "pendingInputs": 2
        }));
        assert_eq!(
            lines(&idle, &working, "box", false),
            (
                "「作業」の Claude Code を終了し、Gasho の一覧から外します。作業の途中で止まります。送信待ちの 2 件は送りません。"
                    .to_owned(),
                "会話の記録は box に残ります。ターミナルで claude --resume を使うと開き直せます。".to_owned()
            )
        );
        let waiting = session(json!({"sessionId": "s1", "cwd": "/repo", "status": "waiting"}));
        assert!(
            lines(&idle, &waiting, "box", true)
                .0
                .ends_with("作業の途中で止まります。")
        );
        let codex = session(json!({"sessionId": "s2", "cwd": "/repo", "managed": true, "name": "c", "agent": "codex"}));
        assert_eq!(
            lines(&codex, &codex, "box", true),
            (
                "「c」を Gasho の一覧から外します。".to_owned(),
                "会話は Codex に残り、box の codex resume で開けます。".to_owned()
            )
        );
        let antigravity =
            session(json!({"sessionId": "s3", "cwd": "/repo", "managed": true, "name": "a", "agent": "antigravity"}));
        assert_eq!(
            lines(&antigravity, &antigravity, "box", false).1,
            "会話は box の Antigravity に残ります。タブの左の過去の会話から開き直せます（送った画像は戻りません）。"
        );
        let qwen = session(json!({"sessionId": "s4", "cwd": "/repo", "managed": true, "name": "q", "agent": "qwen"}));
        assert_eq!(
            lines(&qwen, &qwen, "box", true),
            (
                "「q」を Gasho の一覧から外します。".to_owned(),
                "会話は box の Qwen Code に残ります。タブの左の過去の会話から開き直せます（送った画像は戻りません）。"
                    .to_owned()
            )
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod removing {
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use gasho_gpui::state::MachineInfo;
    use gasho_gpui::ws;
    use gpui::{App, TestAppContext};
    use serde_json::{Value, json};

    use super::super::super::tests::{hub_event, root_for_test};
    use super::*;

    /// box, with s1 and s2 idle and s3 working in /repo, started in that order.
    fn machine(sessions: &[(&str, &str)]) -> Value {
        let sessions: Vec<Value> = sessions
            .iter()
            .enumerate()
            .map(|(i, (id, status))| {
                json!({
                    "sessionId": id, "cwd": "/repo", "managed": true, "name": id, "status": status,
                    "startedAt": i as f64
                })
            })
            .collect();
        json!({
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "0.9.0", "canResume": true,
            "sessions": sessions
        })
    }

    const ALL: &[(&str, &str)] = &[("s1", "idle"), ("s2", "idle"), ("s3", "busy")];

    fn live(root: &mut Root) -> &mut Live {
        match &mut root.screen {
            Screen::Connected(live) => live,
            _ => panic!("expected connected screen"),
        }
    }

    /// A gasho-hub `root` is connected to, which hands over the `session.remove`s it is sent.
    fn connect(root: &mut Root, cx: &mut Context<Root>) -> impl Fn() -> Option<Value> + use<> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(message) = socket.read() {
                let Ok(wire) = serde_json::from_str::<Value>(message.to_text().unwrap_or_default()) else {
                    continue;
                };
                if wire["type"] == "session.remove" && sent_tx.send(wire).is_err() {
                    break;
                }
            }
        });
        let device = root.connection.connected_for_test().device.clone();
        let live = live(root);
        let (connected_tx, connected_rx) = mpsc::channel();
        let client = ws::Client::start(
            &format!("http://{addr}"),
            &device,
            ws::Options::default(),
            move |event| {
                if event == ws::Event::Connected {
                    let _ = connected_tx.send(());
                }
            },
        )
        .unwrap();
        connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        live.ws = Some((client, cx.spawn(async |_, _| {})));
        move || sent_rx.recv_timeout(Duration::from_millis(1500)).ok()
    }

    fn listed(root: &mut Root, sessions: &[(&str, &str)], cx: &mut Context<Root>) {
        root.ws_event(hub_event(json!({"type": "machine", "machine": machine(sessions)})), cx);
    }

    fn answer(root: &mut Root, wire: &Value, result: Value, cx: &mut Context<Root>) {
        let event =
            json!({"type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result});
        root.ws_event(hub_event(event), cx);
    }

    fn shown(root: &mut Root) -> Route {
        live(root).route.clone()
    }

    fn at(session_id: &str) -> Route {
        Route::Session {
            machine: "m1".into(),
            session_id: session_id.into(),
        }
    }

    #[test]
    fn an_idle_tab_s_x_removes_it_at_once_another_s_need_not_wait_and_the_page_goes_to_the_next_tab() {
        let mut app = TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![serde_json::from_value::<MachineInfo>(machine(ALL)).unwrap()].into();
            let sent = connect(root, cx);
            assert_eq!(shown(root), at("s1"));

            // The open one, idle: removed without asking, and its tab spins until it is gone.
            root.close_tab("m1", "s1", cx);
            let first = sent().expect("session.remove of s1");
            assert_eq!(first["sessionId"], "s1");
            assert!(live(root).dialog(cx).is_none());
            assert!(live(root).tab_removing("m1", "s1"));
            // Pressed again while it waits: nothing more is sent.
            root.close_tab("m1", "s1", cx);
            // Another tab's "×", while the first waits for its answer.
            root.close_tab("m1", "s2", cx);
            let second = sent().expect("session.remove of s2");
            assert_eq!(second["sessionId"], "s2");
            assert_eq!(sent(), None);
            assert!(live(root).tab_removing("m1", "s2"));

            // Off the list before the answer comes: the page goes to the tab after it as the tabs were, and from there
            // to the one after that once it goes too.
            listed(root, &ALL[1..], cx);
            assert_eq!(shown(root), at("s2"));
            listed(root, &ALL[2..], cx);
            assert_eq!(shown(root), at("s3"));
            answer(root, &first, json!({"ok": true}), cx);
            assert!(!live(root).tab_removing("m1", "s1"));
            // A failure is told at the top of the screen, with the session's name.
            answer(root, &second, json!({"ok": false, "error": "応答がありません"}), cx);
            assert!(live(root).removing.is_empty());
            assert_eq!(root.notice.as_deref(), Some("「s2」：応答がありません"));
        });
    }

    #[test]
    fn a_working_tab_s_x_asks_in_the_dialog_which_tells_a_failure_and_closes_once_removed() {
        let mut app = TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s3", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![serde_json::from_value::<MachineInfo>(machine(ALL)).unwrap()].into();
            let sent = connect(root, cx);
            root.close_tab("m1", "s3", cx);
            assert_eq!(sent(), None, "asked first");
            let asked = |root: &mut Root, cx: &App| match live(root).dialog(cx) {
                Some(Dialog::SessionRemove(d)) => {
                    Some((d.session.session_id.clone(), d.busy.is_some(), d.error.clone()))
                }
                _ => None,
            };
            assert_eq!(asked(root, cx), Some(("s3".into(), false, None)));

            root.remove_asked(cx);
            let wire = sent().expect("session.remove of s3");
            assert_eq!(asked(root, cx), Some(("s3".into(), true, None)));
            // Its tab does not spin: the dialog says it is removing it.
            assert!(!live(root).tab_removing("m1", "s3"));
            answer(root, &wire, json!({"ok": false, "error": "応答がありません"}), cx);
            assert_eq!(
                asked(root, cx),
                Some(("s3".into(), false, Some("応答がありません".into())))
            );
            assert_eq!(root.notice, None, "the dialog tells it");

            root.remove_asked(cx);
            let wire = sent().expect("session.remove of s3 again");
            answer(root, &wire, json!({"ok": true}), cx);
            assert_eq!(asked(root, cx), None);
            assert_eq!(shown(root), at("s2"), "the tab before it, as none comes after it");
        });
    }
}

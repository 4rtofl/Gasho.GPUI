// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Removing worktrees in the background, with the trial feature worktree-remove-background (gasho-web's `removeInTurn`,
//! `lib/worktree-remove.ts`, and the dialogs of `components/worktree-menu.tsx`): the dialogs close once pressed, each
//! working server removes one worktree at a time, the row says 「削除中」 meanwhile, an answer is waited for 160 seconds
//! at most, what failed is told at the top of the window, and those with changes that would be lost open the dialog
//! again, one ask after another.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;

use gasho_gpui::state::{CommandResult, WorktreeChanges};
use gasho_gpui::worktree::is_inside;
use gpui::Context;

use super::{Dialog, LOST, LaunchPlacement, Root, Route, Screen, changes_error, shows_removed_worktree};

/// How long a removal is waited for: a little longer than the Gasho server waits, the sessions ending, then git deleting
/// the folder (gasho-web's `REMOVE_WAIT_MS`).
const REMOVE_WAIT: Duration = Duration::from_secs(160);

/// A worktree to remove, as its dialog was pressed.
pub struct ToRemove {
    pub key: String,
    pub machine: String,
    pub path: String,
    /// Its local branch, deleted with it.
    pub branch: Option<String>,
    /// Its changes that would be lost go with it (the second press, 「変更を捨てて削除」).
    pub force: bool,
    /// What the top of the window names it by, also once the list no longer has it (gasho-web's `worktreeTitle`).
    pub title: String,
}

/// A removal that waits for its turn, and which press asked it.
struct Queued {
    what: ToRemove,
    press: u64,
    index: usize,
}

/// A working server's removals: the one on its way, and those after it.
#[derive(Default)]
struct Turn {
    /// Its `requestId`, and the sessions in it as it started.
    sent: Option<(Queued, String, Vec<String>)>,
    waiting: VecDeque<Queued>,
}

/// How one removal went.
enum Done {
    /// With what it warned of.
    Removed(Option<String>),
    /// Kept for these, by its key: asked again.
    Changes(String, WorktreeChanges),
    /// What the top of the window tells of it.
    Failed(String),
}

/// What a press asked, until every one of it is over (gasho-web's `Promise.all`).
struct Press {
    done: Vec<Option<Done>>,
    delete_branch: bool,
}

/// Removals that changes would be lost by, to ask again in one dialog (gasho-web's `askAgain`).
#[derive(Debug, PartialEq)]
pub struct Again {
    /// Each worktree's key and its changes, in the order asked.
    pub left: Vec<(String, WorktreeChanges)>,
    /// Whether their local branches were to go too.
    pub delete_branch: bool,
}

/// What an answer did.
pub struct Answer {
    /// The worktree it removed; none when it failed.
    pub removed: Option<Removed>,
    /// What the top of the window tells once its press is over.
    pub notice: Option<String>,
}

pub struct Removed {
    pub key: String,
    pub machine: String,
    pub path: String,
    /// The sessions in it as it started, and those it ended.
    pub ended: Vec<String>,
    pub warning: Option<String>,
}

/// The removals in the background, from when they are asked until they are over, failed or not.
#[derive(Default)]
pub struct RemoveInTurn {
    /// By working server, in the order of their ids.
    turns: BTreeMap<String, Turn>,
    presses: HashMap<u64, Press>,
    next_press: u64,
    asks: VecDeque<Again>,
}

impl RemoveInTurn {
    /// Whether the worktree `key` is being removed.
    pub fn removing(&self, key: &str) -> bool {
        self.turns.values().any(|turn| {
            turn.sent
                .iter()
                .map(|(q, ..)| q)
                .chain(&turn.waiting)
                .any(|q| q.what.key == key)
        })
    }

    /// Asks to remove what one press picked, each in its working server's turn.
    pub fn ask(&mut self, what: Vec<ToRemove>, delete_branch: bool) {
        let press = self.next_press;
        self.next_press += 1;
        self.presses.insert(
            press,
            Press {
                done: what.iter().map(|_| None).collect(),
                delete_branch,
            },
        );
        for (index, what) in what.into_iter().enumerate() {
            let turn = self.turns.entry(what.machine.clone()).or_default();
            turn.waiting.push_back(Queued { what, press, index });
        }
    }

    /// The next to send: the first waiting of a working server with none on its way.
    pub fn next(&self) -> Option<&ToRemove> {
        self.turns
            .values()
            .filter(|turn| turn.sent.is_none())
            .find_map(|turn| turn.waiting.front())
            .map(|q| &q.what)
    }

    /// What [`Self::next`] gave of `machine` is on its way as `request_id`, with the sessions in it as it started.
    pub fn sent(&mut self, machine: &str, request_id: String, sessions: Vec<String>) {
        if let Some(turn) = self.turns.get_mut(machine)
            && let Some(q) = turn.waiting.pop_front()
        {
            turn.sent = Some((q, request_id, sessions));
        }
    }

    /// What [`Self::next`] gave of `machine` could not be sent: it is over, with `error`. What the top of the window
    /// tells, once its press is over.
    pub fn not_sent(&mut self, machine: &str, error: String) -> Option<String> {
        let q = self.turns.get_mut(machine)?.waiting.pop_front()?;
        self.forget_idle(machine);
        self.over(q.press, q.index, Done::Failed(failed_text(&q.what.title, &error)))
    }

    /// The answer to `request_id`, if it is a removal's.
    pub fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<Answer> {
        let turn = self
            .turns
            .values_mut()
            .find(|turn| turn.sent.as_ref().is_some_and(|(_, r, _)| r == request_id))?;
        let (Queued { what, press, index }, _, mut ended) = turn.sent.take()?;
        self.forget_idle(&what.machine);
        let (done, removed) = if result.ok {
            ended.extend(result.ended.iter().cloned());
            let removed = Removed {
                key: what.key,
                machine: what.machine,
                path: what.path,
                ended,
                warning: result.warning.clone(),
            };
            (Done::Removed(result.warning.clone()), Some(removed))
        } else if let Some(changes) = result.changes {
            (Done::Changes(what.key, changes), None)
        } else {
            let error = result.error.as_deref().unwrap_or("削除できませんでした。");
            (Done::Failed(failed_text(&what.title, error)), None)
        };
        let notice = self.over(press, index, done);
        Some(Answer { removed, notice })
    }

    /// The connection is lost: every removal is over, and what the top of the window tells of them.
    pub fn connection_lost(&mut self) -> Option<String> {
        let notices: Vec<String> = std::mem::take(&mut self.turns)
            .into_values()
            .flat_map(|turn| {
                let sent = turn.sent.map(|(q, ..)| (q, LOST));
                let waiting = turn
                    .waiting
                    .into_iter()
                    .map(|q| (q, "接続が切れたため、削除要求を送っていません。"));
                sent.into_iter().chain(waiting)
            })
            .filter_map(|(q, error)| self.over(q.press, q.index, Done::Failed(failed_text(&q.what.title, error))))
            .collect();
        (!notices.is_empty()).then(|| notices.join(" "))
    }

    /// The first of the removals to ask again.
    pub fn next_ask(&mut self) -> Option<Again> {
        self.asks.pop_front()
    }

    fn forget_idle(&mut self, machine: &str) {
        if self
            .turns
            .get(machine)
            .is_some_and(|turn| turn.sent.is_none() && turn.waiting.is_empty())
        {
            self.turns.remove(machine);
        }
    }

    /// The `index`th of `press` is over as `done`. Once every one of the press is, those with changes are asked
    /// again, and what failed is told at the top of the window with the warnings; a warning alone was told with its
    /// removal (gasho-web's `removeInBackground`).
    fn over(&mut self, press: u64, index: usize, done: Done) -> Option<String> {
        let asked = self.presses.get_mut(&press)?;
        asked.done[index] = Some(done);
        if asked.done.iter().any(Option::is_none) {
            return None;
        }
        let press = self.presses.remove(&press)?;
        let (mut failed, mut warnings, mut left) = (Vec::new(), Vec::new(), Vec::new());
        for done in press.done.into_iter().flatten() {
            match done {
                Done::Removed(warning) => warnings.extend(warning),
                Done::Changes(key, changes) => left.push((key, changes)),
                Done::Failed(text) => failed.push(text),
            }
        }
        if !left.is_empty() {
            self.asks.push_back(Again {
                left,
                delete_branch: press.delete_branch,
            });
        }
        (!failed.is_empty() || warnings.len() > 1).then(|| {
            failed.append(&mut warnings);
            failed.join(" ")
        })
    }
}

/// What the top of the window tells of a worktree that removing in the background did not remove.
fn failed_text(title: &str, error: &str) -> String {
    format!("「{title}」：{error}")
}

impl Root {
    /// Whether the dialogs removing worktrees close once pressed and remove in the background.
    pub(super) fn removes_in_background(&self) -> bool {
        gasho_gpui::trial::WORKTREE_REMOVE_BACKGROUND && matches!(&self.screen, Screen::Connected(_))
    }

    /// Removes `what`, which the dialog just closed asked, in the background.
    pub(super) fn remove_in_turn(&mut self, what: Vec<ToRemove>, delete_branch: bool, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        live.remove_in_turn.ask(what, delete_branch);
        self.send_in_turn(cx);
        cx.notify();
    }

    /// Sends the removals whose turn it is.
    fn send_in_turn(&mut self, cx: &mut Context<Self>) {
        while let Some(live) = self.live_mut() {
            let Some(next) = live.remove_in_turn.next() else {
                return;
            };
            let (machine, path, branch, force) =
                (next.machine.clone(), next.path.clone(), next.branch.clone(), next.force);
            // As they are as it starts: once removed, its sessions are gone from the list (gasho-web's
            // `removeWorktree`).
            let sessions = live
                .machines
                .list
                .iter()
                .filter(|m| m.id == machine)
                .flat_map(|m| &m.sessions)
                .filter(|s| is_inside(&s.cwd, &path))
                .map(|s| s.session_id.clone())
                .collect();
            let sent = self.send_worktree_remove(machine.clone(), path, branch, force);
            let Some(live) = self.live_mut() else {
                return;
            };
            match sent {
                Ok(request_id) => {
                    live.remove_in_turn.sent(&machine, request_id.clone(), sessions);
                    // `sendCommand`'s timeout: no answer by then, and it is over as one that had none.
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(REMOVE_WAIT).await;
                        let none = CommandResult {
                            error: Some("応答がありませんでした。".into()),
                            ..CommandResult::default()
                        };
                        this.update(cx, |this, cx| this.remove_in_turn_result(&request_id, &none, cx))
                            .ok();
                    })
                    .detach();
                }
                Err(error) => {
                    if let Some(notice) = live.remove_in_turn.not_sent(&machine, error.into()) {
                        self.notice = Some(notice.into());
                    }
                }
            }
        }
    }

    /// What an answer to a removal in the background changes: the worktree removed is forgotten, and the page that
    /// shows it goes to the home; once its press is over, what failed is told and those with changes are asked again.
    pub(in crate::ui) fn remove_in_turn_result(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(answer) = live.remove_in_turn.answered(request_id, result) else {
            return;
        };
        if let Some(removed) = answer.removed {
            let shows = shows_removed_worktree(&live.route, &removed.machine, &removed.path, &removed.ended);
            if let Some(warning) = removed.warning {
                self.notice = Some(warning.into());
            }
            self.forget_worktree(&removed.key);
            if shows {
                self.replacing(cx, |this, cx| this.go(Route::Home, cx));
            }
        }
        if let Some(notice) = answer.notice {
            self.notice = Some(notice.into());
        }
        self.send_in_turn(cx);
        cx.notify();
    }

    /// The connection is lost: the removals in the background are over, and told at the top of the window.
    pub(in crate::ui) fn remove_in_turn_lost(&mut self) {
        if let Some(notice) = self.live_mut().and_then(|live| live.remove_in_turn.connection_lost()) {
            self.notice = Some(notice.into());
        }
    }

    /// Opens the first removal to ask again, once no dialog is open (gasho-web's `worktreeAsks[0]`): at its second
    /// press, as removing it was left.
    pub(in crate::ui) fn ask_worktree_again(&mut self, cx: &mut Context<Self>) {
        if self.home_launch_busy() {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.dialog.is_some() || live.launcher_at(LaunchPlacement::Modal).is_some() {
            return;
        }
        let Some(again) = live.remove_in_turn.next_ask() else {
            return;
        };
        match again.left.as_slice() {
            [(key, changes)] => {
                self.open_worktree_remove(key, cx);
                if let Some(Dialog::WorktreeRemove(d)) = self.live_mut().and_then(|live| live.dialog.as_mut()) {
                    d.delete_branch = again.delete_branch;
                    d.error = Some(changes_error(changes).into());
                    d.changes = Some(*changes);
                }
            }
            left => {
                let keys: Vec<String> = left.iter().map(|(key, _)| key.clone()).collect();
                self.open_bulk_remove(&keys, cx);
                if let Some(d) = self.bulk_remove_mut() {
                    d.ask_again(&again);
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use gasho_gpui::worktree;

    fn to_remove(machine: &str, path: &str) -> ToRemove {
        ToRemove {
            key: worktree::key(machine, path),
            machine: machine.into(),
            path: path.into(),
            branch: None,
            force: false,
            title: path.trim_start_matches('/').into(),
        }
    }

    fn ok() -> CommandResult {
        CommandResult {
            ok: true,
            ..Default::default()
        }
    }

    fn refused(error: &str) -> CommandResult {
        CommandResult {
            error: Some(error.into()),
            ..Default::default()
        }
    }

    const CHANGES: WorktreeChanges = WorktreeChanges {
        uncommitted: 2,
        unpushed: 0,
    };

    fn with_changes() -> CommandResult {
        CommandResult {
            changes: Some(CHANGES),
            ..Default::default()
        }
    }

    /// Sends what `turns` gives next, as `request_id`: its working server and folder.
    fn send(turns: &mut RemoveInTurn, request_id: &str) -> (String, String) {
        let next = turns.next().expect("one to send");
        let sent = (next.machine.clone(), next.path.clone());
        turns.sent(&sent.0, request_id.into(), vec![]);
        sent
    }

    // gasho-web's `removeInTurn`: two git commands at once in one repository can find its lock files taken, so each
    // working server removes one at a time, in the order asked; the worktree is being removed until it is over.
    #[test]
    fn each_working_server_removes_one_worktree_at_a_time_in_the_order_asked() {
        let mut turns = RemoveInTurn::default();
        turns.ask(
            vec![to_remove("m1", "/a"), to_remove("m1", "/b"), to_remove("m2", "/c")],
            true,
        );
        for (machine, path) in [("m1", "/a"), ("m1", "/b"), ("m2", "/c")] {
            assert!(
                turns.removing(&worktree::key(machine, path)),
                "{path} from when it is asked"
            );
        }
        assert!(!turns.removing(&worktree::key("m1", "/d")));

        assert_eq!(send(&mut turns, "r1"), ("m1".into(), "/a".into()));
        assert_eq!(
            send(&mut turns, "r2"),
            ("m2".into(), "/c".into()),
            "another working server's at once"
        );
        assert!(turns.next().is_none(), "/b waits for /a");

        assert!(turns.answered("unrelated", &ok()).is_none());
        let answer = turns.answered("r1", &ok()).expect("its answer");
        let removed = answer.removed.expect("/a is gone");
        assert_eq!(
            (removed.key.as_str(), removed.machine.as_str(), removed.path.as_str()),
            (worktree::key("m1", "/a").as_str(), "m1", "/a")
        );
        assert_eq!(answer.notice, None, "the press is not over");
        assert!(
            !turns.removing(&worktree::key("m1", "/a")),
            "over before it is answered"
        );
        assert_eq!(send(&mut turns, "r3"), ("m1".into(), "/b".into()), "then /b");
        assert!(turns.answered("r1", &ok()).is_none(), "answered once");
    }

    // gasho-web's `BatchRemoveDialog` in the background: once every one of a press is over, what failed is told at the top
    // of the window with the warnings, and those with changes that would be lost are asked again together.
    #[test]
    fn once_a_press_is_over_its_failures_are_told_and_those_with_changes_asked_again() {
        let mut turns = RemoveInTurn::default();
        turns.ask(
            vec![to_remove("m1", "/a"), to_remove("m1", "/b"), to_remove("m2", "/c")],
            false,
        );
        send(&mut turns, "ra");
        send(&mut turns, "rc");
        let answer = turns.answered("ra", &with_changes()).unwrap();
        assert!(answer.removed.is_none() && answer.notice.is_none());
        let answer = turns.answered("rc", &refused("ロックされています")).unwrap();
        assert!(answer.removed.is_none() && answer.notice.is_none());
        assert!(turns.next_ask().is_none(), "asked once the press is over");

        send(&mut turns, "rb");
        let warned = CommandResult {
            ok: true,
            warning: Some("ブランチ b は残りました。".into()),
            ..Default::default()
        };
        let answer = turns.answered("rb", &warned).unwrap();
        assert_eq!(
            answer.removed.and_then(|r| r.warning).as_deref(),
            Some("ブランチ b は残りました。")
        );
        assert_eq!(
            answer.notice.as_deref(),
            Some("「c」：ロックされています ブランチ b は残りました。")
        );
        let again = turns.next_ask().expect("/a is asked again");
        assert_eq!(again.left, [(worktree::key("m1", "/a"), CHANGES)]);
        assert!(!again.delete_branch, "as the press had it");
        assert!(turns.next_ask().is_none());
    }

    // gasho-web's `RemoveDialog` in the background: its failure is told at the top of the window, and a warning alone is
    // told by itself (with the removal), not again once the press is over.
    #[test]
    fn a_failure_alone_is_told_with_the_worktree_it_was_of() {
        let mut turns = RemoveInTurn::default();
        turns.ask(vec![to_remove("m1", "/a")], true);
        send(&mut turns, "r1");
        let answer = turns.answered("r1", &CommandResult::default()).unwrap();
        assert_eq!(answer.notice.as_deref(), Some("「a」：削除できませんでした。"));

        turns.ask(vec![to_remove("m1", "/a")], true);
        send(&mut turns, "r2");
        let warned = CommandResult {
            ok: true,
            warning: Some("ブランチ a は残りました。".into()),
            ..Default::default()
        };
        assert_eq!(turns.answered("r2", &warned).unwrap().notice, None);

        turns.ask(vec![to_remove("m1", "/a"), to_remove("m1", "/b")], true);
        turns.next().unwrap();
        assert_eq!(turns.not_sent("m1", "gasho-hub に接続していません".into()), None);
        assert!(!turns.removing(&worktree::key("m1", "/a")));
        send(&mut turns, "r3");
        assert_eq!(
            turns.answered("r3", &ok()).unwrap().notice.as_deref(),
            Some("「a」：gasho-hub に接続していません")
        );
    }

    // As the dialogs' (`connection_lost`): the one on its way may or may not have been removed, and those waiting were
    // not sent.
    #[test]
    fn a_lost_connection_ends_every_removal_and_tells_it() {
        let mut turns = RemoveInTurn::default();
        turns.ask(vec![to_remove("m1", "/a"), to_remove("m1", "/b")], true);
        send(&mut turns, "r1");
        assert_eq!(
            turns.connection_lost().as_deref(),
            Some(
                "「a」：接続が切れたため、結果を確かめられませんでした。届いていない場合はもう一度送ってください 「b」：接続が切れたため、削除要求を送っていません。"
            )
        );
        assert!(!turns.removing(&worktree::key("m1", "/a")) && !turns.removing(&worktree::key("m1", "/b")));
        assert!(turns.next().is_none());
        assert!(turns.answered("r1", &ok()).is_none());
        assert_eq!(turns.connection_lost(), None, "nothing left to end");
    }

    #[cfg(target_os = "linux")]
    // Its own tests are Gasho Canary's (the trial feature worktree-remove-background); bulk_remove's use the rest.
    #[cfg_attr(not(feature = "canary"), allow(dead_code, unused_imports))]
    pub(in crate::ui::dialogs) mod live {
        use super::super::super::{Menu, MenuAction, menu_actions, worktree_remove_problem};
        use super::super::*;
        use super::CHANGES;
        use gasho_gpui::state::MachineInfo;
        use gasho_gpui::worktree;
        use gpui::AppContext;
        use serde_json::{Value, json};
        use std::time::Duration;

        pub(in crate::ui::dialogs) const WAIT: Duration = Duration::from_secs(5);

        /// A gasho-hub on a socket: what the app sends it, as JSON, until the app lets the connection go.
        pub(in crate::ui::dialogs) fn hub() -> (
            gasho_gpui::ws::Client,
            std::sync::mpsc::Receiver<Value>,
            std::thread::JoinHandle<()>,
        ) {
            use gasho_gpui::{config, ws};
            use std::{net::TcpListener, sync::mpsc};

            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let (wire_tx, wire_rx) = mpsc::channel();
            let server = std::thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(WAIT)).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                while let Ok(message) = socket.read() {
                    if message.is_text() {
                        let wire = serde_json::from_str::<Value>(message.to_text().unwrap()).unwrap();
                        if wire_tx.send(wire).is_err() {
                            return;
                        }
                    }
                }
            });
            let (events_tx, events_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{address}"),
                &config::Device {
                    device_id: "dev".into(),
                    token: "tok".into(),
                    name: "test".into(),
                },
                ws::Options::default(),
                move |event| {
                    let _ = events_tx.send(event);
                },
            )
            .unwrap();
            loop {
                match events_rx.recv_timeout(WAIT).unwrap() {
                    ws::Event::Connected => break,
                    ws::Event::Connecting => continue,
                    other => panic!("unexpected event: {other:?}"),
                }
            }
            (client, wire_rx, server)
        }

        /// A working server with a repository and its worktrees /first (with a session in it) and /second.
        pub(in crate::ui::dialogs) fn working_server() -> MachineInfo {
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "canRemoveWorktree": true, "canEnd": true,
                "repos": [{"path": "/repo", "worktrees": [
                    {"path": "/repo", "branch": "main"},
                    {"path": "/first", "branch": "first"},
                    {"path": "/second", "branch": "second"}
                ]}],
                "sessions": [{"sessionId": "s1", "cwd": "/first", "managed": true, "status": "idle"}]
            }))
            .unwrap()
        }

        /// The next `worktree.remove` the app sends, past what else it asks as gasho-hub's answers come
        /// (`machine.get`…).
        pub(in crate::ui::dialogs) fn next_removal(wire: &std::sync::mpsc::Receiver<Value>) -> Value {
            loop {
                let message = wire.recv_timeout(WAIT).unwrap();
                if message["type"] == "worktree.remove" {
                    return message;
                }
            }
        }

        /// gasho-hub's answer to `request`.
        pub(in crate::ui::dialogs) fn answer(root: &mut Root, request: &Value, result: Value, cx: &mut Context<Root>) {
            let message = json!({
                "type": "command.result", "requestId": request["requestId"], "machine": "m1", "result": result
            });
            root.ws_event(
                gasho_gpui::ws::Event::Message(serde_json::from_value(message).unwrap()),
                cx,
            );
        }

        fn dialog(root: &mut Root) -> Option<&mut Dialog> {
            root.live_mut().unwrap().dialog.as_mut()
        }

        // The trial feature worktree-remove-background (4rtofl/Gasho.Epic#804, Gasho Canary's): 「削除する」 closes the
        // dialog at once, the
        // row says 「削除中」 and its menu does not remove it again, and the rest of the screen is used meanwhile. Changes
        // that would be lost open the dialog again at its second press, and another failure is told at the top.
        #[cfg(feature = "canary")]
        #[test]
        fn in_gasho_canary_the_dialog_closes_at_once_and_asks_again_for_changes_that_would_be_lost() {
            use crate::ui::tests::root_for_test;

            let (client, wire, server) = hub();
            gpui_platform::headless().run(move |cx| {
                let root = cx.new(|cx| root_for_test("m1", "s1", cx));
                root.update(cx, |root, cx| {
                    let live = root.live_mut().unwrap();
                    live.route = Route::Home;
                    live.machines.list = vec![working_server()].into();
                    live.ws = Some((client, cx.spawn(async |_, _| {})));
                    let first = worktree::key("m1", "/first");
                    root.open_worktree_remove(&first, cx);
                    root.toggle_delete_branch(cx);
                    root.remove_worktree(cx);
                    assert!(dialog(root).is_none(), "closed at once");
                    let sent = next_removal(&wire);
                    assert_eq!(sent["type"], "worktree.remove");
                    assert_eq!(sent["path"], "/first");
                    assert!(sent.get("branch").is_none() && sent.get("force").is_none());

                    let live = root.live_mut().unwrap();
                    assert!(live.remove_in_turn.removing(&first));
                    assert!(!live.modal_busy());
                    assert_eq!(
                        menu_actions(live, &Menu::Worktree(first.clone())),
                        [Some(MenuAction::RenameWorktree(first.clone())), None],
                        "it is not removed again meanwhile"
                    );
                    let entry = live
                        .machines
                        .list
                        .worktrees()
                        .iter()
                        .find(|e| e.key == first)
                        .unwrap()
                        .clone();
                    assert_eq!(
                        worktree_remove_problem(live, &entry).as_deref(),
                        Some("削除しています。")
                    );
                    root.open_worktree_remove(&worktree::key("m1", "/second"), cx);
                    assert!(
                        matches!(dialog(root), Some(Dialog::WorktreeRemove(d)) if d.path == "/second"),
                        "another dialog opens meanwhile"
                    );
                    root.close_modal(cx);

                    answer(
                        root,
                        &sent,
                        json!({"ok": false, "changes": {"uncommitted": 2, "unpushed": 0}}),
                        cx,
                    );
                    assert!(!root.live_mut().unwrap().remove_in_turn.removing(&first));
                    root.ask_worktree_again(cx);
                    let Some(Dialog::WorktreeRemove(d)) = dialog(root) else {
                        panic!("asked again");
                    };
                    assert_eq!((d.path.as_str(), d.changes), ("/first", Some(CHANGES)));
                    assert_eq!(
                        d.error.as_deref(),
                        Some("未コミットの変更 2 件があるため、削除していません。削除すると、これらは失われます。")
                    );
                    assert!(!d.delete_branch, "as it was pressed");
                    assert!(d.busy.is_none());

                    // 「変更を捨てて削除」, in the background too.
                    root.remove_worktree(cx);
                    assert!(dialog(root).is_none());
                    let again = next_removal(&wire);
                    assert_eq!(again["path"], "/first");
                    assert_eq!(again["force"], true);
                    assert!(again.get("branch").is_none());
                    answer(root, &again, json!({"ok": false, "error": "通信できませんでした"}), cx);
                    assert_eq!(root.notice.as_deref(), Some("「first」：通信できませんでした"));
                    root.ask_worktree_again(cx);
                    assert!(dialog(root).is_none(), "nothing to ask again");

                    // Removed: its warning is told.
                    root.open_worktree_remove(&first, cx);
                    root.remove_worktree(cx);
                    let last = next_removal(&wire);
                    assert_eq!(last["branch"], "first");
                    answer(
                        root,
                        &last,
                        json!({"ok": true, "warning": "ブランチ first は残りました。"}),
                        cx,
                    );
                    assert_eq!(root.notice.as_deref(), Some("ブランチ first は残りました。"));
                    let (client, _) = root.live_mut().unwrap().ws.take().unwrap();
                    client.join();
                });
                cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
            });
            server.join().unwrap();
        }

        // gasho-web's `REMOVE_WAIT_MS`: a removal in the background unanswered for 160 seconds is over. It is told at
        // the top of the window as having had no answer, and the next one of its working server is sent.
        #[cfg(feature = "canary")]
        #[gpui::test]
        fn a_removal_unanswered_for_160_seconds_is_told_and_the_next_one_is_sent(app: &mut gpui::TestAppContext) {
            use crate::ui::test_hub::ws_hub;
            use crate::ui::tests::{connect_for_test, root_for_test};

            let (url, next) = ws_hub(&["worktree.remove"]);
            let root = app.new(|cx| root_for_test("m1", "s1", cx));
            let (first, second) = (worktree::key("m1", "/first"), worktree::key("m1", "/second"));
            root.update(app, |root, cx| {
                connect_for_test(root, &url, cx);
                let live = root.live_mut().unwrap();
                live.route = Route::Home;
                live.machines.list = vec![working_server()].into();
                for key in [&first, &second] {
                    root.open_worktree_remove(key, cx);
                    root.remove_worktree(cx);
                }
            });
            assert_eq!(next()["path"], "/first");
            let removing = |app: &mut gpui::TestAppContext, key: &str| {
                root.update(app, |root, _| root.live_mut().unwrap().remove_in_turn.removing(key))
            };
            let notice = |app: &mut gpui::TestAppContext| root.read_with(app, |root, _| root.notice.clone());

            app.executor().advance_clock(Duration::from_secs(159));
            app.run_until_parked();
            assert!(removing(app, &first), "still waited for");
            assert_eq!(notice(app), None);

            app.executor().advance_clock(Duration::from_secs(1));
            app.run_until_parked();
            assert!(!removing(app, &first));
            assert_eq!(notice(app).as_deref(), Some("「first」：応答がありませんでした。"));
            assert_eq!(next()["path"], "/second", "then the next one");
            assert!(removing(app, &second));
        }

        // In Gasho, the dialog stays open until gasho-daemon answers, as before.
        #[cfg(not(feature = "canary"))]
        #[test]
        fn in_gasho_the_dialog_waits_for_the_answer() {
            use crate::ui::tests::root_for_test;

            let (client, wire, server) = hub();
            gpui_platform::headless().run(move |cx| {
                let root = cx.new(|cx| root_for_test("m1", "s1", cx));
                root.update(cx, |root, cx| {
                    let live = root.live_mut().unwrap();
                    live.route = Route::Home;
                    live.machines.list = vec![working_server()].into();
                    live.ws = Some((client, cx.spawn(async |_, _| {})));
                    let first = worktree::key("m1", "/first");
                    root.open_worktree_remove(&first, cx);
                    root.remove_worktree(cx);
                    let sent = next_removal(&wire);
                    let Some(Dialog::WorktreeRemove(d)) = dialog(root) else {
                        panic!("the dialog stays open");
                    };
                    assert_eq!(d.busy.as_deref(), sent["requestId"].as_str());
                    assert!(!root.live_mut().unwrap().remove_in_turn.removing(&first));

                    answer(root, &sent, json!({"ok": true}), cx);
                    assert!(dialog(root).is_none(), "closed once removed");
                    let (client, _) = root.live_mut().unwrap().ws.take().unwrap();
                    client.join();
                });
                cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
            });
            server.join().unwrap();
        }
    }
}

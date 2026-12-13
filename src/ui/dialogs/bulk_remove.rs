use std::collections::VecDeque;

use gasho_gpui::state::{CommandResult, MachineInfo, MachineList, SessionStatus, WorktreeChanges};
use gasho_gpui::worktree::{self, WorktreeEntry, is_inside, remove_problem, shown_status};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgb};

use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::{
    Control, Dialog, DialogFocus, LOST, Root, Route, Stop, changes_text, checkbox, danger, pressable_button, secondary,
    shows_removed_worktree, with_warning,
};

pub struct BulkRemove {
    targets: Vec<Target>,
    delete_branch: bool,
    started: bool,
    pending: VecDeque<usize>,
    in_flight: Option<(usize, String)>,
}

struct Target {
    entry: WorktreeEntry,
    sessions: Vec<(String, bool)>,
    outcome: Outcome,
}

enum Outcome {
    Ready,
    Excluded(String),
    Removed(Option<String>),
    Failed(SharedString, Option<WorktreeChanges>),
}

impl Outcome {
    fn retryable(&self) -> bool {
        matches!(self, Self::Ready | Self::Failed(..))
    }

    fn changes(&self) -> Option<WorktreeChanges> {
        match self {
            Self::Failed(_, changes) => *changes,
            _ => None,
        }
    }

    fn from_result(result: &CommandResult) -> Self {
        if result.ok {
            Self::Removed(result.warning.clone())
        } else {
            let reason = match result.changes {
                Some(changes) => {
                    format!("{}があります。削除すると、これらは失われます。", changes_text(&changes)).into()
                }
                None => result.error.as_deref().unwrap_or("理由は不明です").to_owned().into(),
            };
            Self::Failed(reason, result.changes)
        }
    }

    fn label(&self, started: bool) -> Option<SharedString> {
        match self {
            Self::Ready => None,
            Self::Excluded(reason) if !started => Some(reason.clone().into()),
            Self::Excluded(reason) => Some(format!("除外しました（{reason}）").into()),
            Self::Removed(warning) => Some(with_warning("削除しました", warning)),
            Self::Failed(reason, _) => Some(format!("削除できませんでした（{reason}）").into()),
        }
    }
}

fn problem(machines: &[MachineInfo], entry: &WorktreeEntry) -> Option<String> {
    match machines.iter().find(|m| m.id == entry.machine_id) {
        Some(machine) => remove_problem(machine, entry),
        None => Some("working server が一覧から外れました。".into()),
    }
}

impl BulkRemove {
    pub(super) fn can_remove(machines: &MachineList, keys: &[String]) -> bool {
        machines
            .worktrees()
            .iter()
            .any(|entry| keys.contains(&entry.key) && problem(machines, entry).is_none())
    }

    fn new(machines: &[MachineInfo], keys: &[String]) -> Self {
        let entries = worktree::worktrees(machines);
        let targets = keys
            .iter()
            .filter_map(|key| entries.iter().find(|entry| entry.key == *key))
            .map(|entry| Target {
                entry: entry.clone(),
                sessions: machines
                    .iter()
                    .find(|m| m.id == entry.machine_id)
                    .into_iter()
                    .flat_map(|m| &m.sessions)
                    .filter(|s| is_inside(&s.cwd, &entry.path))
                    .map(|s| {
                        let working = matches!(shown_status(s), SessionStatus::Busy | SessionStatus::Waiting);
                        (s.session_id.clone(), working)
                    })
                    .collect(),
                outcome: problem(machines, entry).map_or(Outcome::Ready, Outcome::Excluded),
            })
            .collect();
        Self {
            targets,
            delete_branch: true,
            started: false,
            pending: VecDeque::new(),
            in_flight: None,
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.in_flight.is_some() || !self.pending.is_empty()
    }

    fn candidates(&self) -> impl Iterator<Item = (usize, &Target)> {
        self.targets.iter().enumerate().filter(|(_, t)| t.outcome.retryable())
    }

    fn start(&mut self) {
        self.pending = self.candidates().map(|(i, _)| i).collect();
        self.started = true;
    }

    pub(super) fn connection_lost(&mut self) {
        if let Some((i, _)) = self.in_flight.take() {
            self.targets[i].outcome = Outcome::Failed(LOST.into(), None);
        }
        for i in self.pending.drain(..) {
            self.targets[i].outcome = Outcome::Failed("接続が切れたため、削除要求を送っていません。".into(), None);
        }
    }
}

/// What Tab goes through in the dialog, as [`Dialog::stops`]: its checkbox, its cancel, and its button removing them
/// while it shows.
pub(super) fn stops(d: &BulkRemove, stops: &mut Vec<(Stop, bool)>) {
    let busy = d.busy();
    let count = d.candidates().count();
    if d.candidates().any(|(_, t)| t.entry.branch.is_some()) {
        stops.push((Stop::Control(Control::DeleteBranch), !busy));
    }
    stops.push((Stop::Control(Control::Cancel), !busy));
    if count > 0 || busy {
        stops.push((Stop::Control(Control::Confirm), !busy && count > 0));
    }
}

pub(super) fn render(d: &BulkRemove, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy();
    let showing_results = d.started && !busy;
    let count = d.candidates().count();
    let ready = !busy && count > 0;
    let sessions = d.candidates().flat_map(|(_, t)| &t.sessions).count();
    let working = d
        .candidates()
        .flat_map(|(_, t)| &t.sessions)
        .any(|(_, working)| *working);
    let with_changes = d.candidates().any(|(_, t)| t.outcome.changes().is_some());
    let rows = |id, excluded| {
        div()
            .id(id)
            .mt_1()
            .max_h(px(if excluded { 128. } else { 192. }))
            .overflow_y_scroll()
            .p_1()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .children(
                d.targets
                    .iter()
                    .filter(|t| matches!(t.outcome, Outcome::Excluded(_)) == excluded)
                    .map(|t| {
                        div()
                            .px_2()
                            .py_1()
                            .child(t.entry.title().to_owned())
                            .child(
                                div()
                                    .tw_text_xs()
                                    .text_color(rgb(MUTED_FG))
                                    .child(format!("{} · {}", t.entry.machine_name, t.entry.path)),
                            )
                            .when(!t.sessions.is_empty() && !excluded && t.outcome.retryable(), |b| {
                                b.child(
                                    div()
                                        .tw_text_xs()
                                        .text_color(rgb(MUTED_FG))
                                        .child(format!("終了するセッション {} 件", t.sessions.len())),
                                )
                            })
                            .when_some(t.outcome.label(d.started), |b, label| {
                                b.child(
                                    div()
                                        .tw_text_xs()
                                        .text_color(rgb(if matches!(t.outcome, Outcome::Failed(..)) {
                                            DESTRUCTIVE
                                        } else {
                                            MUTED_FG
                                        }))
                                        .child(label),
                                )
                            })
                    }),
            )
            .scrollbars()
    };
    let heading = |text| div().mt_3().tw_text_xs().text_color(rgb(MUTED_FG)).child(text);

    div()
        .flex()
        .flex_col()
        .child(div().tw_text_base().font_weight(FontWeight::SEMIBOLD).child(if busy {
            "worktree を削除しています…".to_owned()
        } else if showing_results {
            "worktree の削除結果".to_owned()
        } else {
            format!("{count} 件の worktree を削除しますか？")
        }))
        .when(count > 0, |b| {
            b.child(div().mt_2().text_color(rgb(MUTED_FG))
                .child(if sessions > 0 {
                    format!("中の {sessions} 件のセッションを終了し、worktree のフォルダーを削除します。会話の記録はそれぞれの working server に残ります。")
                } else {
                    "worktree のフォルダーを削除します（git worktree remove）。".to_owned()
                })
                .when(working, |b| b.child(div().child("作業中のセッションは、作業が途中で止まります。"))))
        })
        .when(d.targets.iter().any(|t| !matches!(t.outcome, Outcome::Excluded(_))), |b| {
            b.child(heading(if showing_results { "削除の対象にした worktree" } else { "削除する worktree" }))
                .child(rows("bulk-remove-targets", false))
        })
        .when(d.targets.iter().any(|t| matches!(t.outcome, Outcome::Excluded(_))), |b| {
            b.child(heading("削除しない worktree")).child(rows("bulk-remove-excluded", true))
        })
        .when(d.candidates().any(|(_, t)| t.entry.branch.is_some()), |b| {
            b.child(checkbox(
                "bulk-remove-branch",
                d.delete_branch,
                !busy,
                focus.get(&Control::DeleteBranch),
                "それぞれのローカルのブランチも消す",
                cx,
                |this, cx| {
                    if let Some(d) = this.bulk_remove_mut().filter(|d| !d.busy()) {
                        d.delete_branch = !d.delete_branch;
                    }
                    cx.notify();
                },
            ))
        })
        .child(
            div().mt_5().flex().justify_end().gap_2()
                .child(pressable_button(
                    secondary("bulk-remove-close", if d.started { "閉じる" } else { "キャンセル" }, !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .when(count > 0 || busy, |b| {
                    let label = if busy {
                        "削除しています…".to_owned()
                    } else if with_changes {
                        "変更を捨てて削除".to_owned()
                    } else if d.started {
                        format!("{count} 件を再試行する")
                    } else {
                        format!("{count} 件を削除する")
                    };
                    b.child(pressable_button(
                        danger("bulk-remove-run", label, ready),
                        focus.get(&Control::Confirm),
                        ready,
                        cx,
                        |this, _, cx| this.confirm_bulk_remove(cx),
                    ))
                }),
        )
}

impl Root {
    fn bulk_remove_mut(&mut self) -> Option<&mut BulkRemove> {
        match self.live_mut()?.dialog.as_mut()? {
            Dialog::BulkRemove(d) => Some(d),
            _ => None,
        }
    }

    pub(super) fn open_bulk_remove(&mut self, keys: &[String], cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy()) else {
            return;
        };
        let dialog = BulkRemove::new(&live.machines.list, keys);
        if !dialog.targets.is_empty() {
            self.open_dialog(Dialog::BulkRemove(dialog), cx);
        }
    }

    fn confirm_bulk_remove(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.bulk_remove_mut().filter(|d| !d.busy()) {
            d.start();
            self.send_next_removal();
            cx.notify();
        }
    }

    // Git operations on worktrees of the same repository can contend for its locks.
    fn send_next_removal(&mut self) {
        while let Some(live) = self.live_mut() {
            let Some(Dialog::BulkRemove(d)) = &mut live.dialog else {
                return;
            };
            let Some(i) = d.pending.pop_front() else {
                return;
            };
            let t = &mut d.targets[i];
            if let Some(reason) = problem(&live.machines.list, &t.entry) {
                t.outcome = Outcome::Excluded(reason);
                continue;
            }
            let machine = t.entry.machine_id.clone();
            let path = t.entry.path.clone();
            let branch = t.entry.branch.clone().filter(|_| d.delete_branch);
            let force = t.outcome.changes().is_some();
            let sent = self.send_worktree_remove(machine, path, branch, force);
            let Some(d) = self.bulk_remove_mut() else {
                return;
            };
            match sent {
                Ok(id) => {
                    d.in_flight = Some((i, id));
                    return;
                }
                Err(error) => d.targets[i].outcome = Outcome::Failed(error, None),
            }
        }
    }

    pub(super) fn bulk_remove_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(Dialog::BulkRemove(d)) = &mut live.dialog else {
            return;
        };
        let Some((i, _)) = d.in_flight.take_if(|(_, id)| id == request_id) else {
            return;
        };
        let t = &mut d.targets[i];
        let removed = result.ok.then(|| t.entry.key.clone());
        let shows = if result.ok {
            let mut ended = result.ended.clone();
            ended.extend(t.sessions.iter().map(|(id, _)| id.clone()));
            shows_removed_worktree(&live.route, &t.entry.machine_id, &t.entry.path, &ended)
        } else {
            t.sessions.retain(|(id, _)| !result.ended.contains(id));
            false
        };
        t.outcome = Outcome::from_result(result);
        if let Some(key) = removed {
            self.forget_worktree(&key);
        }
        if shows {
            self.replacing(cx, |this, cx| this.go(Route::Home, cx));
        }
        self.send_next_removal();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gasho_gpui::state::{RegisteredRepo, RepoWorktree, SessionInfo};

    fn machine(id: &str, connected: bool, can_remove_worktree: bool) -> MachineInfo {
        MachineInfo {
            id: id.into(),
            name: id.into(),
            connected,
            can_remove_worktree,
            repos: vec![RegisteredRepo {
                path: "/repo".into(),
                worktrees: [("/repo", "main"), ("/first", "first"), ("/second", "second")]
                    .into_iter()
                    .map(|(path, branch)| RepoWorktree {
                        path: path.into(),
                        branch: Some(branch.into()),
                    })
                    .collect(),
                ..Default::default()
            }],
            sessions: vec![SessionInfo {
                session_id: "outside".into(),
                cwd: "/outside".into(),
                managed: true,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn selection_uses_the_single_removal_rules_and_only_queues_eligible_worktrees() {
        let machines = [
            machine("online", true, true),
            machine("offline", false, true),
            machine("old", true, false),
        ];
        let keys = [
            ("online", "/repo"),
            ("online", "/outside"),
            ("offline", "/first"),
            ("online", "/second"),
            ("old", "/first"),
            ("online", "/first"),
        ]
        .map(|(machine, path)| worktree::key(machine, path));
        let list = MachineList::from(machines.to_vec());
        assert!(!BulkRemove::can_remove(&list, &keys[..3]));
        assert!(BulkRemove::can_remove(&list, &keys));

        let mut d = BulkRemove::new(&machines, &keys);
        for (target, expected) in d.targets.iter().zip([
            Some("main の worktree"),
            Some("リポジトリの外"),
            Some("オフライン"),
            None,
            Some("gasho-daemon は古い"),
            None,
        ]) {
            match expected {
                Some(reason) => {
                    let label = target.outcome.label(true).unwrap();
                    assert!(label.contains("除外しました"));
                    assert!(label.contains(reason), "{label}");
                }
                None => assert!(target.outcome.label(false).is_none()),
            }
        }
        assert_eq!(d.targets.len(), keys.len());
        assert!(!d.busy());
        d.start();
        assert_eq!(d.pending, [3, 5]);
    }

    #[test]
    fn result_labels_keep_warnings_and_explain_when_a_second_confirmation_is_needed() {
        let removed = Outcome::from_result(&CommandResult {
            ok: true,
            warning: Some("ブランチは残りました".into()),
            ..Default::default()
        });
        assert_eq!(
            removed.label(true).unwrap().as_ref(),
            "削除しました（ブランチは残りました）"
        );
        assert!(!removed.retryable());

        let failed = Outcome::from_result(&CommandResult {
            error: Some("ロックされています".into()),
            ..Default::default()
        });
        assert_eq!(
            failed.label(true).unwrap().as_ref(),
            "削除できませんでした（ロックされています）"
        );
        assert!(failed.retryable());
        assert_eq!(failed.changes(), None);

        let changes = WorktreeChanges {
            uncommitted: 2,
            unpushed: 1,
        };
        let refused = Outcome::from_result(&CommandResult {
            changes: Some(changes),
            ..Default::default()
        });
        let label = refused.label(true).unwrap();
        assert!(label.contains("未コミットの変更 2 件、push していない commit 1 件"));
        assert!(label.contains("削除すると、これらは失われます"));
        assert_eq!(refused.changes(), Some(changes));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn sends_one_request_at_a_time_and_retries_only_the_failed_worktree() {
        use crate::ui::tests::root_for_test;
        use gasho_gpui::{config, ws};
        use std::{net::TcpListener, sync::mpsc, time::Duration};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (wire_tx, wire_rx) = mpsc::channel();
        let wait = Duration::from_secs(5);
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(wait)).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for _ in 0..3 {
                let message = socket.read().unwrap().into_text().unwrap();
                wire_tx
                    .send(serde_json::from_str::<serde_json::Value>(&message).unwrap())
                    .unwrap();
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
            match events_rx.recv_timeout(wait).unwrap() {
                ws::Event::Connected => break,
                ws::Event::Connecting => continue,
                other => panic!("unexpected event: {other:?}"),
            }
        }

        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("online", "outside", cx));
            root.update(cx, |root, cx| {
                let live = root.live_mut().unwrap();
                live.route = Route::Home;
                live.machines.list = vec![machine("online", true, true)].into();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                // Kept from when they had sessions.
                root.sidebar.kept = worktree::Kept {
                    worktrees: root
                        .live_mut()
                        .unwrap()
                        .machines
                        .list
                        .worktrees()
                        .iter()
                        .filter(|e| e.path != "/repo")
                        .map(worktree::Remembered::of)
                        .collect(),
                    parents: Vec::new(),
                };
                let kept = |root: &Root, path: &str| root.sidebar.kept.worktrees.iter().any(|r| r.path == path);
                assert!(kept(root, "/first") && kept(root, "/second"));
                let keys = ["/first", "/repo", "/second"].map(|path| worktree::key("online", path));
                root.open_bulk_remove(&keys, cx);
                root.confirm_bulk_remove(cx);

                let first = wire_rx.recv_timeout(wait).unwrap();
                assert_eq!(first["type"], "worktree.remove");
                assert_eq!(first["path"], "/first");
                assert_eq!(first["branch"], "first");
                assert!(first.get("force").is_none());
                root.dialog_result("unrelated", &CommandResult::default(), cx);
                assert_eq!(root.bulk_remove_mut().unwrap().pending, [2]);
                assert!(wire_rx.try_recv().is_err());

                let refused = CommandResult {
                    changes: Some(WorktreeChanges {
                        uncommitted: 1,
                        unpushed: 0,
                    }),
                    ..Default::default()
                };
                root.dialog_result(first["requestId"].as_str().unwrap(), &refused, cx);
                let second = wire_rx.recv_timeout(wait).unwrap();
                assert_eq!(second["path"], "/second");
                assert!(second.get("force").is_none());

                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };
                root.dialog_result(second["requestId"].as_str().unwrap(), &ok, cx);
                let d = root.bulk_remove_mut().unwrap();
                assert!(!d.busy());
                assert!(matches!(d.targets[0].outcome, Outcome::Failed(..)));
                assert!(matches!(d.targets[1].outcome, Outcome::Excluded(_)));
                assert!(matches!(d.targets[2].outcome, Outcome::Removed(_)));
                assert!(
                    kept(root, "/first") && !kept(root, "/second"),
                    "only the one removed is forgotten"
                );

                let d = root.bulk_remove_mut().unwrap();
                d.delete_branch = false;
                root.confirm_bulk_remove(cx);
                let retry = wire_rx.recv_timeout(wait).unwrap();
                assert_eq!(retry["path"], "/first");
                assert_eq!(retry["force"], true);
                assert!(retry.get("branch").is_none());
                root.dialog_result(retry["requestId"].as_str().unwrap(), &ok, cx);
                let d = root.bulk_remove_mut().unwrap();
                assert!(!d.busy());
                assert_eq!(d.candidates().count(), 0);
                assert!(matches!(d.targets[0].outcome, Outcome::Removed(_)));
                assert!(matches!(d.targets[1].outcome, Outcome::Excluded(_)));
                assert!(!kept(root, "/first"));
                let (client, _) = root.live_mut().unwrap().ws.take().unwrap();
                client.join();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        server.join().unwrap();
    }
}

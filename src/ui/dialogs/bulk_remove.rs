// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use crate::ui::theme::rgb;
use crate::ui::touch::ScrollsDown as _;
use std::collections::VecDeque;

use gasho_gpui::i18n;
use gasho_gpui::state::{CommandResult, MachineInfo, MachineList, WorktreeChanges, not_connected};
use gasho_gpui::worktree::{self, WorktreeEntry, is_inside, remove_problem};
use gpui::{App, Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::tooltip;
use super::remove_in_turn::{Again, RemoveInTurn, ToRemove};
use super::{
    Control, Dialog, DialogFocus, Root, Route, Screen, Stop, changes_text, checkbox, danger, lost, other_agent,
    pressable_button, removal_text, secondary, shows_removed_worktree, stops_work,
};

/// Removing the worktrees selected together, one after another (gasho-web's `BatchRemoveDialog`). Those that cannot be
/// removed are left out, with why. Those with changes that would be lost stay, with how many, and only a second press
/// ("変更を捨てて削除") removes them all the same. Once all are gone, it closes. With the trial feature
/// worktree-remove-background, it closes once pressed and they are removed in the background ([`RemoveInTurn`]).
pub struct BulkRemove {
    targets: Vec<Target>,
    delete_branch: bool,
    pending: VecDeque<usize>,
    in_flight: Option<(usize, String)>,
    /// How many this press removes, while it does (gasho-web's `busy.of`).
    of: usize,
    /// The warnings of those this press removed, told together once it is done.
    warnings: Vec<String>,
}

struct Target {
    entry: WorktreeEntry,
    /// The sessions in it as the dialog opened: their id, and whether they work.
    sessions: Vec<(String, bool)>,
    /// Whether one of them is another agent than Claude Code.
    other_agent: bool,
    /// How many sessions were in it as the dialog opened (gasho-web's `inside`).
    inside: usize,
    /// It was left out as the dialog opened.
    left_out: bool,
    outcome: Outcome,
}

enum Outcome {
    Ready,
    Excluded(String),
    Removed,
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
            Self::Removed
        } else {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("common-not-deleted").into());
            Self::Failed(error.into(), result.changes)
        }
    }

    /// What its row says under its place: why it was not removed (gasho-web's `text-amber-400` for changes, else
    /// `text-red-400`).
    fn failure(&self) -> Option<(SharedString, gpui::Rgba)> {
        match self {
            Self::Failed(_, Some(changes)) => {
                let has = i18n::text_with("dialogs-bulk-remove-has", [("changes", changes_text(changes).into())]);
                Some((has.into(), rgb(AMBER_400)))
            }
            Self::Failed(error, None) => Some((error.clone(), DESTRUCTIVE())),
            Self::Excluded(reason) => Some((reason.clone().into(), DESTRUCTIVE())),
            _ => None,
        }
    }
}

fn problem(machines: &[MachineInfo], removals: &RemoveInTurn, entry: &WorktreeEntry) -> Option<String> {
    if removals.removing(&entry.key) {
        return Some(i18n::text("dialogs-worktree-removing").into());
    }
    match machines.iter().find(|m| m.id == entry.machine_id) {
        Some(machine) => remove_problem(machine, entry),
        None => Some(i18n::text("dialogs-worktree-server-gone").into()),
    }
}

impl BulkRemove {
    pub(super) fn can_remove(machines: &MachineList, removals: &RemoveInTurn, keys: &[String]) -> bool {
        machines
            .worktrees()
            .iter()
            .any(|entry| keys.contains(&entry.key) && problem(machines, removals, entry).is_none())
    }

    fn new(machines: &[MachineInfo], removals: &RemoveInTurn, keys: &[String]) -> Self {
        let entries = worktree::worktrees(machines);
        let targets = keys
            .iter()
            .filter_map(|key| entries.iter().find(|entry| entry.key == *key))
            .map(|entry| {
                let inside: Vec<_> = machines
                    .iter()
                    .find(|m| m.id == entry.machine_id)
                    .into_iter()
                    .flat_map(|m| &m.sessions)
                    .filter(|s| is_inside(&s.cwd, &entry.path))
                    .collect();
                let problem = problem(machines, removals, entry);
                Target {
                    entry: entry.clone(),
                    other_agent: inside.iter().any(|s| other_agent(s)),
                    inside: inside.len(),
                    sessions: inside.iter().map(|s| (s.session_id.clone(), stops_work(s))).collect(),
                    left_out: problem.is_some(),
                    outcome: problem.map_or(Outcome::Ready, Outcome::Excluded),
                }
            })
            .collect();
        Self {
            targets,
            delete_branch: true,
            pending: VecDeque::new(),
            in_flight: None,
            of: 0,
            warnings: Vec::new(),
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.in_flight.is_some() || !self.pending.is_empty()
    }

    /// Opened again for those removing in the background left for their changes: at its second press.
    pub(super) fn ask_again(&mut self, again: &Again) {
        self.delete_branch = again.delete_branch;
        for t in self.targets.iter_mut().filter(|t| !t.left_out) {
            if let Some((_, changes)) = again.left.iter().find(|(key, _)| *key == t.entry.key) {
                t.outcome = Outcome::Failed(changes_text(changes).into(), Some(*changes));
            }
        }
    }

    /// Those that can be removed as the dialog opened (gasho-web's `removable`).
    fn removable(&self) -> impl Iterator<Item = &Target> {
        self.targets.iter().filter(|t| !t.left_out)
    }

    /// Those not removed yet (gasho-web's `remaining`).
    fn candidates(&self) -> impl Iterator<Item = (usize, &Target)> {
        self.targets.iter().enumerate().filter(|(_, t)| t.outcome.retryable())
    }

    fn start(&mut self) {
        self.pending = self.candidates().map(|(i, _)| i).collect();
        self.of = self.pending.len();
        self.warnings.clear();
    }

    /// How many of this press's are done.
    fn done(&self) -> usize {
        self.of - self.pending.len() - usize::from(self.in_flight.is_some())
    }

    /// Every one that could be removed is gone.
    fn all_removed(&self) -> bool {
        self.removable().all(|t| matches!(t.outcome, Outcome::Removed))
    }

    pub(super) fn connection_lost(&mut self) {
        if let Some((i, _)) = self.in_flight.take() {
            self.targets[i].outcome = Outcome::Failed(lost(), None);
        }
        for i in self.pending.drain(..) {
            self.targets[i].outcome = Outcome::Failed(not_connected().into(), None);
        }
    }
}

/// What Tab goes through in the dialog, as [`Dialog::stops`]: its checkbox, its cancel, and its button removing them.
pub(super) fn stops(d: &BulkRemove, stops: &mut Vec<(Stop, bool)>) {
    let busy = d.busy();
    let count = d.candidates().count();
    if d.removable().any(|t| t.entry.branch.is_some()) {
        stops.push((Stop::Control(Control::DeleteBranch), !busy));
    }
    stops.push((Stop::Control(Control::Cancel), !busy));
    stops.push((Stop::Control(Control::Confirm), !busy && count > 0));
}

pub(super) fn render(d: &BulkRemove, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy();
    let count = d.candidates().count();
    let ready = !busy && count > 0;
    let removable = d.removable().count();
    let sessions = d.removable().map(|t| t.inside).sum::<usize>();
    let other_agent = d.removable().any(|t| t.other_agent);
    let working = d.removable().flat_map(|t| &t.sessions).any(|(_, working)| *working);
    let with_changes = d.candidates().filter(|(_, t)| t.outcome.changes().is_some()).count();
    let list = |id, max_h: f32| {
        div()
            .id(id)
            .mt_1()
            .flex()
            .flex_col()
            .gap(px(2.))
            .max_h(px(max_h))
            .scroll_down()
            .p_1()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .tw_text_sm()
    };
    // A worktree's name, cut where it does not fit, with its folder in full under the pointer.
    let name = |i: usize, t: &Target| {
        div()
            .id(("worktrees-remove-name", i))
            .debug_selector(move || format!("worktrees-remove-name-{i}"))
            .truncate()
            .tooltip(tooltip::text(t.entry.path.clone()))
            .child(t.entry.title().to_owned())
    };
    let targets = d.targets.iter().enumerate().filter(|(_, t)| !t.left_out).map(|(i, t)| {
        let place = i18n::in_a_row(
            [
                t.entry.repo.clone(),
                Some(t.entry.machine_name.clone()),
                (t.inside > 0).then(|| i18n::text_with("dialogs-sessions", [("count", i18n::plain(t.inside))])),
            ]
            .into_iter()
            .flatten(),
        );
        div()
            .px_2()
            .py(px(6.))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap_2()
                    .child(name(i, t).flex_1().min_w_0())
                    .when(matches!(t.outcome, Outcome::Removed), |b| {
                        b.child(
                            div()
                                .flex_none()
                                .tw_text_xs()
                                .text_color(rgb(EMERALD_400))
                                .child(i18n::text("dialogs-bulk-remove-done")),
                        )
                    }),
            )
            .child(div().truncate().tw_text_xs().text_color(MUTED_FG()).child(place))
            .when_some(t.outcome.failure(), |b, (text, color)| {
                b.child(div().tw_text_xs().text_color(rgb(color)).child(text))
            })
    });
    let left_out = d.targets.iter().enumerate().filter(|(_, t)| t.left_out).map(|(i, t)| {
        let reason = match &t.outcome {
            Outcome::Excluded(reason) => reason.clone(),
            _ => String::new(),
        };
        div()
            .px_2()
            .py(px(6.))
            .text_color(MUTED_FG())
            .child(name(i, t))
            .child(div().tw_text_xs().child(reason))
    });
    let label = if busy {
        i18n::text_with(
            "dialogs-bulk-remove-running",
            [("done", i18n::plain(d.done())), ("of", i18n::plain(d.of))],
        )
    } else if with_changes > 0 {
        i18n::text("dialogs-worktree-remove-forced").into()
    } else {
        i18n::text_with("dialogs-bulk-remove-run", [("count", i18n::plain(count))])
    };

    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text_with(
                    "dialogs-bulk-remove-title",
                    [("count", i18n::plain(removable))],
                )),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(removal_text(sessions, other_agent, working))
                .when(sessions > 0, |b| b.child(i18n::text("dialogs-bulk-remove-kept"))),
        )
        .when(removable > 0, |b| {
            b.child(list("bulk-remove-targets", 224.).mt_3().children(targets).scrollbars())
        })
        .when(d.targets.iter().any(|t| t.left_out), |b| {
            b.child(
                div()
                    .mt_3()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text("dialogs-bulk-remove-left-out")),
            )
            .child(list("bulk-remove-excluded", 160.).children(left_out).scrollbars())
        })
        .when(d.removable().any(|t| t.entry.branch.is_some()), |b| {
            b.child(checkbox(
                "bulk-remove-branch",
                d.delete_branch,
                !busy,
                focus.get(&Control::DeleteBranch),
                i18n::text("dialogs-bulk-remove-branches"),
                cx,
                |this, cx| {
                    this.change_bulk_remove(cx, |d| d.delete_branch ^= !d.busy());
                },
            ))
        })
        .when(with_changes > 0 && !busy, |b| {
            b.child(
                div()
                    .mt_3()
                    .tw_text_sm()
                    .text_color(DESTRUCTIVE())
                    .child(i18n::text_with(
                        "dialogs-bulk-remove-with-changes",
                        [("count", i18n::plain(with_changes))],
                    )),
            )
        })
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("bulk-remove-close", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger("bulk-remove-run", label, ready),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.confirm_bulk_remove(cx),
                )),
        )
}

impl Root {
    pub(super) fn bulk_remove<'a>(&self, cx: &'a App) -> Option<&'a BulkRemove> {
        match &self.overlay.read(cx).dialog {
            Some(Dialog::BulkRemove(d)) => Some(d),
            _ => None,
        }
    }

    pub(super) fn change_bulk_remove<T>(&self, cx: &mut App, change: impl FnOnce(&mut BulkRemove) -> T) -> Option<T> {
        match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::BulkRemove(d)) => Some(change(d)),
            _ => None,
        }
    }

    pub(super) fn open_bulk_remove(&mut self, keys: &[String], cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy(cx)) else {
            return;
        };
        let dialog = BulkRemove::new(&live.machines.list, &live.remove_in_turn, keys);
        if !dialog.targets.is_empty() {
            self.open_dialog(Dialog::BulkRemove(dialog), cx);
        }
    }

    fn confirm_bulk_remove(&mut self, cx: &mut Context<Self>) {
        let background = self.removes_in_background();
        let Some(d) = self.bulk_remove(cx).filter(|d| !d.busy()) else {
            return;
        };
        if background {
            let what = d
                .candidates()
                .map(|(_, t)| ToRemove {
                    key: t.entry.key.clone(),
                    machine: t.entry.machine_id.clone(),
                    path: t.entry.path.clone(),
                    branch: t.entry.branch.clone().filter(|_| d.delete_branch),
                    force: t.outcome.changes().is_some(),
                    title: t.entry.title().to_owned(),
                })
                .collect();
            let delete_branch = d.delete_branch;
            self.close_modal(cx);
            self.remove_in_turn(what, delete_branch, cx);
            return;
        }
        self.change_bulk_remove(cx, BulkRemove::start);
        self.send_next_removal(cx);
        cx.notify();
    }

    // Git operations on worktrees of the same repository can contend for its locks.
    fn send_next_removal(&mut self, cx: &mut Context<Self>) {
        while let Screen::Connected(live) = &self.screen {
            let Some(next) = self.change_bulk_remove(cx, |d| d.pending.pop_front()) else {
                return;
            };
            let Some(i) = next else {
                self.bulk_removal_done(cx);
                return;
            };
            let Some(d) = self.bulk_remove(cx) else {
                return;
            };
            let t = &d.targets[i];
            if let Some(reason) = problem(&live.machines.list, &live.remove_in_turn, &t.entry) {
                self.change_bulk_remove(cx, |d| d.targets[i].outcome = Outcome::Excluded(reason));
                continue;
            }
            let machine = t.entry.machine_id.clone();
            let path = t.entry.path.clone();
            let branch = t.entry.branch.clone().filter(|_| d.delete_branch);
            let force = t.outcome.changes().is_some();
            let sent = self.send_worktree_remove(machine, path, branch, force);
            match sent {
                Ok(id) => {
                    self.change_bulk_remove(cx, |d| d.in_flight = Some((i, id)));
                    return;
                }
                Err(error) => {
                    self.change_bulk_remove(cx, |d| d.targets[i].outcome = Outcome::Failed(error, None));
                }
            }
        }
    }

    /// This press has removed what it could: the warnings show together at the top of the window, and the dialog closes
    /// once every one is gone (gasho-web's `BatchRemoveDialog`).
    fn bulk_removal_done(&mut self, cx: &mut Context<Self>) {
        let Some((warnings, all)) = self.change_bulk_remove(cx, |d| (std::mem::take(&mut d.warnings), d.all_removed()))
        else {
            return;
        };
        if !warnings.is_empty() {
            self.notice = Some(warnings.join(" ").into());
        }
        if all {
            self.close_modal(cx);
        }
    }

    pub(super) fn bulk_remove_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::BulkRemove(d)) = &mut overlay.dialog else {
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
        if let Some(warning) = result.warning.clone().filter(|_| result.ok) {
            d.warnings.push(warning);
        }
        drop(overlay);
        if let Some(key) = removed {
            self.forget_worktree(&key, cx);
        }
        if shows {
            self.replacing(cx, |this, cx| this.go(Route::Home, cx));
        }
        self.send_next_removal(cx);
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
            repos: Some(vec![RegisteredRepo {
                path: "/repo".into(),
                worktrees: [("/repo", "main"), ("/first", "first"), ("/second", "second")]
                    .into_iter()
                    .map(|(path, branch)| RepoWorktree {
                        path: path.into(),
                        branch: Some(branch.into()),
                    })
                    .collect(),
                ..Default::default()
            }]),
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
        let none = RemoveInTurn::default();
        assert!(!BulkRemove::can_remove(&list, &none, &keys[..3]));
        assert!(BulkRemove::can_remove(&list, &none, &keys));

        let mut d = BulkRemove::new(&machines, &none, &keys);
        for (target, expected) in d.targets.iter().zip([
            Some("main の worktree"),
            Some("リポジトリの外"),
            Some("オフライン"),
            None,
            Some("gasho-daemon は古い"),
            None,
        ]) {
            assert_eq!(target.left_out, expected.is_some());
            match expected {
                Some(reason) => {
                    let (text, _) = target.outcome.failure().unwrap();
                    assert!(text.contains(reason), "{text}");
                }
                None => assert!(target.outcome.failure().is_none()),
            }
        }
        assert_eq!(d.targets.len(), keys.len());
        assert_eq!(d.removable().count(), 2);
        assert!(!d.busy());
        d.start();
        assert_eq!(d.pending, [3, 5]);
        assert_eq!((d.done(), d.of), (0, 2));
        d.pending.pop_front();
        d.in_flight = Some((3, "r1".into()));
        assert_eq!(d.done(), 0, "the first is on its way");
        d.in_flight = None;
        assert_eq!(d.done(), 1);
    }

    // gasho-web's rows: what kept one from going, in amber for changes that would be lost, else in red.
    #[test]
    fn a_row_tells_why_it_was_not_removed() {
        let removed = Outcome::from_result(&CommandResult {
            ok: true,
            warning: Some("ブランチは残りました".into()),
            ..Default::default()
        });
        assert!(removed.failure().is_none());
        assert!(!removed.retryable());

        let failed = Outcome::from_result(&CommandResult {
            error: Some("ロックされています".into()),
            ..Default::default()
        });
        assert_eq!(failed.failure(), Some(("ロックされています".into(), DESTRUCTIVE())));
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
        assert_eq!(
            refused.failure(),
            Some((
                "未コミットの変更 2 件、push していない commit 1 件があります".into(),
                rgb(AMBER_400)
            ))
        );
        assert_eq!(refused.changes(), Some(changes));
    }

    // gasho-web's `RemoveDialog` and `BatchRemoveDialog`: Claude Code is named only when every session is its, and
    // the work stopped is told in the same sentence.
    #[test]
    fn the_removal_says_what_ends_with_the_worktrees() {
        assert_eq!(
            removal_text(0, false, false),
            "worktree のフォルダーを削除します（git worktree remove）。"
        );
        assert_eq!(
            removal_text(2, false, true),
            "中の 2 件のセッションの Claude Code を終了し、worktree のフォルダーを削除します（git worktree remove）。作業中のセッションは、作業が途中で止まります。"
        );
        assert_eq!(
            removal_text(1, true, false),
            "中の 1 件のセッションを終了し、worktree のフォルダーを削除します（git worktree remove）。"
        );
    }

    // The dialog that stays open until each is answered: Gasho's (Gasho Canary's closes at once, the trial feature
    // worktree-remove-background, below).
    #[cfg(all(target_os = "linux", not(feature = "canary")))]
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
                root.sidebar_view.as_mut(cx).kept = worktree::Kept {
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
                let kept = |root: &Root, path: &str, cx: &App| {
                    root.sidebar_view.read(cx).kept.worktrees.iter().any(|r| r.path == path)
                };
                assert!(kept(root, "/first", cx) && kept(root, "/second", cx));
                let keys = ["/first", "/repo", "/second"].map(|path| worktree::key("online", path));
                root.open_bulk_remove(&keys, cx);
                root.confirm_bulk_remove(cx);

                let first = wire_rx.recv_timeout(wait).unwrap();
                assert_eq!(first["type"], "worktree.remove");
                assert_eq!(first["path"], "/first");
                assert_eq!(first["branch"], "first");
                assert!(first.get("force").is_none());
                root.dialog_result("unrelated", &CommandResult::default(), cx);
                assert_eq!(root.bulk_remove(cx).unwrap().pending, [2]);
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
                let d = root.bulk_remove(cx).unwrap();
                assert!(!d.busy());
                assert!(matches!(d.targets[0].outcome, Outcome::Failed(..)));
                assert!(matches!(d.targets[1].outcome, Outcome::Excluded(_)));
                assert!(matches!(d.targets[2].outcome, Outcome::Removed));
                assert!(
                    kept(root, "/first", cx) && !kept(root, "/second", cx),
                    "only the one removed is forgotten"
                );

                root.change_bulk_remove(cx, |d| d.delete_branch = false).unwrap();
                root.confirm_bulk_remove(cx);
                let retry = wire_rx.recv_timeout(wait).unwrap();
                assert_eq!(retry["path"], "/first");
                assert_eq!(retry["force"], true);
                assert!(retry.get("branch").is_none());
                let warned = CommandResult {
                    ok: true,
                    warning: Some("ブランチ first は残りました。".into()),
                    ..Default::default()
                };
                root.dialog_result(retry["requestId"].as_str().unwrap(), &warned, cx);
                // As gasho-web's: once every one is gone, it closes, and the warnings show at the top.
                assert!(root.bulk_remove(cx).is_none(), "closed once all are removed");
                assert_eq!(root.notice.as_deref(), Some("ブランチ first は残りました。"));
                assert!(!kept(root, "/first", cx));
                let (client, _) = root.live_mut().unwrap().ws.take().unwrap();
                client.join();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        server.join().unwrap();
    }

    // gasho-web's `BatchRemoveDialog` with the trial feature worktree-remove-background (Gasho Canary's): it closes once
    // pressed, the
    // worktrees go one after another on their working server, those being removed are left out of another selection's
    // dialog, and those with changes that would be lost are asked again together, at the second press.
    #[cfg(all(target_os = "linux", feature = "canary"))]
    #[test]
    fn in_gasho_canary_the_selection_is_removed_in_turn_and_asked_again_together() {
        use super::super::remove_in_turn::tests::live::{answer, hub, next_removal, working_server};
        use crate::ui::tests::root_for_test;
        use serde_json::json;

        let (client, wire, server) = hub();
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let live = root.live_mut().unwrap();
                live.route = Route::Home;
                live.machines.list = vec![working_server()].into();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                let keys = ["/first", "/second"].map(|path| worktree::key("m1", path));
                root.open_bulk_remove(&keys, cx);
                root.confirm_bulk_remove(cx);
                assert!(root.live_mut().unwrap().dialog(cx).is_none(), "closed at once");
                let first = next_removal(&wire);
                assert_eq!(first["path"], "/first");
                assert_eq!(first["branch"], "first");
                assert!(
                    wire.try_iter().all(|m| m["type"] != "worktree.remove"),
                    "/second waits for /first"
                );

                let live = root.live_mut().unwrap();
                assert!(keys.iter().all(|key| live.remove_in_turn.removing(key)));
                assert!(!BulkRemove::can_remove(
                    &live.machines.list,
                    &live.remove_in_turn,
                    &keys
                ));
                root.open_bulk_remove(&[keys[1].clone(), worktree::key("m1", "/repo")], cx);
                assert!(root.bulk_remove(cx).is_some_and(|d| d.removable().count() == 0
                    && matches!(&d.targets[0].outcome, Outcome::Excluded(reason) if reason == "削除しています。")));
                root.close_modal(cx);

                let changes = json!({"ok": false, "changes": {"uncommitted": 1, "unpushed": 0}});
                answer(root, &first, changes.clone(), cx);
                let second = next_removal(&wire);
                assert_eq!(second["path"], "/second");
                root.ask_worktree_again(cx);
                assert!(
                    root.live_mut().unwrap().dialog(cx).is_none(),
                    "asked once both are over"
                );
                answer(root, &second, changes, cx);
                root.ask_worktree_again(cx);
                let d = root.bulk_remove(cx).expect("both asked again together");
                assert_eq!(d.removable().count(), 2);
                assert_eq!(d.candidates().filter(|(_, t)| t.outcome.changes().is_some()).count(), 2);
                assert!(d.delete_branch);

                root.confirm_bulk_remove(cx);
                assert!(root.live_mut().unwrap().dialog(cx).is_none());
                let forced = next_removal(&wire);
                assert_eq!((&forced["path"], &forced["force"]), (&json!("/first"), &json!(true)));
                let (client, _) = root.live_mut().unwrap().ws.take().unwrap();
                client.join();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        server.join().unwrap();
    }
}

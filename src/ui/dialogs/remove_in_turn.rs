// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use gasho_gpui::state::{BetaInfo, MachineInfo, WORKTREE_REMOVE_BACKGROUND};
    use serde_json::{Value, json};
    use std::time::Duration;

    pub(in crate::ui::dialogs) const WAIT: Duration = Duration::from_secs(5);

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
            assert!(turns.removing(&worktree::key(machine, path)), "{path} from when it is asked");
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
        assert!(!turns.removing(&worktree::key("m1", "/a")), "over before it is answered");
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

    /// The Beta feature worktree-remove-background as gasho-hub tells it, `on` or not.
    pub(in crate::ui::dialogs) fn background(on: bool) -> BetaInfo {
        serde_json::from_value(json!({
            "channel": "beta",
            "features": [{
                "id": WORKTREE_REMOVE_BACKGROUND, "name": "worktree の削除を裏で進める", "description": "",
                "epic": "4rtofl/Gasho.Epic#804", "status": "trial", "default": false, "requires": {}, "on": on,
                "chosen": on, "enabled": on, "missing": []
            }]
        }))
        .unwrap()
    }

    /// A gasho-hub on a socket: what the app sends it, as JSON, until the app lets the connection go.
    #[cfg(target_os = "linux")]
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

    /// gasho-hub's answer to `request`.
    pub(in crate::ui::dialogs) fn answer(root: &mut Root, request: &Value, result: Value, cx: &mut Context<Root>) {
        let message = json!({
            "type": "command.result", "requestId": request["requestId"], "machine": "m1", "result": result
        });
        root.ws_event(gasho_gpui::ws::Event::Message(serde_json::from_value(message).unwrap()), cx);
    }

    fn dialog(root: &mut Root) -> Option<&mut Dialog> {
        root.live_mut().unwrap().dialog.as_mut()
    }

    // The Beta feature worktree-remove-background (4rtofl/Gasho.Epic#804): 「削除する」 closes the dialog at once, the
    // row says 「削除中」 and its menu does not remove it again, and the rest of the screen is used meanwhile. Changes
    // that would be lost open the dialog again at its second press, and another failure is told at the top.
    #[cfg(target_os = "linux")]
    #[test]
    fn with_the_beta_feature_the_dialog_closes_at_once_and_asks_again_for_changes_that_would_be_lost() {
        use crate::ui::tests::root_for_test;

        let (client, wire, server) = hub();
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let live = root.live_mut().unwrap();
                live.route = Route::Home;
                live.machines.list = vec![working_server()].into();
                live.machines.beta = Some(background(true));
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                let first = worktree::key("m1", "/first");
                root.open_worktree_remove(&first, cx);
                root.toggle_delete_branch(cx);
                root.remove_worktree(cx);
                assert!(dialog(root).is_none(), "closed at once");
                let sent = wire.recv_timeout(WAIT).unwrap();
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
                let entry = live.machines.list.worktrees().iter().find(|e| e.key == first).unwrap().clone();
                assert_eq!(worktree_remove_problem(live, &entry).as_deref(), Some("削除しています。"));
                root.open_worktree_remove(&worktree::key("m1", "/second"), cx);
                assert!(
                    matches!(dialog(root), Some(Dialog::WorktreeRemove(d)) if d.path == "/second"),
                    "another dialog opens meanwhile"
                );
                root.close_modal(cx);

                answer(root, &sent, json!({"ok": false, "changes": {"uncommitted": 2, "unpushed": 0}}), cx);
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
                let again = wire.recv_timeout(WAIT).unwrap();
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
                let last = wire.recv_timeout(WAIT).unwrap();
                assert_eq!(last["branch"], "first");
                answer(root, &last, json!({"ok": true, "warning": "ブランチ first は残りました。"}), cx);
                assert_eq!(root.notice.as_deref(), Some("ブランチ first は残りました。"));
                let (client, _) = root.live_mut().unwrap().ws.take().unwrap();
                client.join();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        server.join().unwrap();
    }

    // Off, the dialog stays open until gasho-daemon answers, as before.
    #[cfg(target_os = "linux")]
    #[test]
    fn without_the_beta_feature_the_dialog_waits_for_the_answer() {
        use crate::ui::tests::root_for_test;

        let (client, wire, server) = hub();
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let live = root.live_mut().unwrap();
                live.route = Route::Home;
                live.machines.list = vec![working_server()].into();
                live.machines.beta = Some(background(false));
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                let first = worktree::key("m1", "/first");
                root.open_worktree_remove(&first, cx);
                root.remove_worktree(cx);
                let sent = wire.recv_timeout(WAIT).unwrap();
                let Some(Dialog::WorktreeRemove(d)) = dialog(root) else {
                    panic!("the dialog stays open");
                };
                assert_eq!(d.busy.as_ref().map(String::as_str), sent["requestId"].as_str());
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

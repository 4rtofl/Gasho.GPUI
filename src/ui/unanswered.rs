// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What waits for gasho-hub's answer as the connection is lost, or as the launch form that asked goes: it is told all
//! the same.

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::state::RESULT_LOST;
    use gasho_gpui::{worktree, ws};
    use gpui::{Context, TestAppContext, prelude::*};
    use serde_json::{Value, json};

    use super::super::dialogs::{Dialog, Removal};
    use super::super::sidebar::heading::tests::{connect, connect_to, live, machine};
    use super::super::tests::{hub_event, root_for_test};
    use super::super::trail::Way;
    use super::super::{
        CLONE_REPO, FOLDER, FOLDER_NAME, LAUNCH_NAME, LaunchPlacement, Launcher, Placing, Root, Route, Screen, Tool,
    };

    fn lost(root: &mut Root, cx: &mut Context<Root>) {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
    }

    fn answer(root: &mut Root, wire: &Value, result: Value, cx: &mut Context<Root>) {
        let event = json!({
            "type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result
        });
        root.ws_event(hub_event(event), cx);
    }

    fn session(id: &str) -> Route {
        Route::Session {
            machine: "m1".into(),
            session_id: id.into(),
        }
    }

    // The five below: gasho-web's `endWaits` answers every command that waits, and each says so as where gasho-hub
    // refuses it.
    #[test]
    fn a_heading_s_launch_the_connection_was_lost_in_opens_the_launcher_with_why() {
        let mut app = TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "session.launch", cx);
            root.launch_in(&worktree::key("m1", "/app"), None, None, cx);
            sent().expect("session.launch");
            lost(root, cx);
            assert!(live(root).heading_launch.is_none(), "the + no longer spins");
            let launcher = live(root).launcher.as_ref().expect("the launcher opens");
            assert_eq!(launcher.error.as_deref(), Some(RESULT_LOST));
            assert_eq!(root.value(FOLDER, cx), "/app");
        });
    }

    #[test]
    fn the_tabs_launch_the_connection_was_lost_in_is_told_by_the_tabs_or_at_the_top_once_its_tab_is_closed() {
        for closed in [false, true] {
            let mut app = TestAppContext::single();
            let root = app.new(|cx| root_for_test("m1", "s1", cx));
            root.update(&mut app, |root, cx| {
                live(root).machines.list = vec![machine()].into();
                let sent = connect(root, "session.launch", cx);
                root.launch_in_worktree(cx);
                sent().expect("session.launch");
                if closed {
                    live(root).tab_launch.as_mut().expect("under way").handed = true;
                }
                lost(root, cx);
                assert!(live(root).tab_launch.is_none(), "the + no longer spins");
                let at_the_top = format!("「wt」の新しいセッション：{RESULT_LOST}");
                assert_eq!(
                    (live(root).tab_launch_error.as_deref(), root.notice.as_deref()),
                    if closed {
                        (None, Some(at_the_top.as_str()))
                    } else {
                        (Some(RESULT_LOST), None)
                    }
                );
            });
        }
    }

    #[test]
    fn a_tab_s_removal_the_connection_was_lost_in_is_told_at_the_top() {
        let mut app = TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            live(root).removing.push(Removal {
                request_id: "r1".into(),
                machine: "m1".into(),
                session_id: "s2".into(),
                label: "調査".into(),
                after: Route::Home,
                asked: false,
            });
            lost(root, cx);
            assert!(live(root).removing.is_empty());
            assert_eq!(
                root.notice.as_deref(),
                Some(format!("「調査」：{RESULT_LOST}").as_str())
            );
        });
    }

    #[test]
    fn a_worktree_put_under_a_heading_as_the_connection_was_lost_says_so_there() {
        let mut app = TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            root.sidebar.placing.push(Placing {
                request_id: "r1".into(),
                key: worktree::key("m1", "/app-old"),
                heading: Some("h2".into()),
                from: "h1".into(),
            });
            lost(root, cx);
            assert!(root.sidebar.placing.is_empty(), "the row is back under its heading");
            assert_eq!(
                root.sidebar.move_error.as_ref().map(|(text, _)| text.to_string()),
                Some(format!("「old」を移せませんでした（{RESULT_LOST}）。"))
            );
        });
    }

    /// The home, with its launch form open on m1.
    fn home_form(cx: &mut Context<Root>) -> Root {
        let mut root = root_for_test("m1", "s1", cx);
        live(&mut root).machines.list = vec![machine()].into();
        root.go(Route::Home, cx);
        root.new_session(LaunchPlacement::Home, cx);
        root.set_value(FOLDER, "/app", cx);
        root
    }

    // gasho-web's `LaunchPanel`: only its own ✕ waits for the answer.
    #[test]
    fn the_home_s_form_waiting_for_an_answer_holds_neither_the_screens_nor_the_dialogs() {
        let mut app = TestAppContext::single();
        let root = app.new(home_form);
        root.update(&mut app, |root, cx| {
            let sent = connect(root, "session.launch", cx);
            root.launch(cx);
            sent().expect("session.launch");
            root.close_launcher(cx);
            assert!(root.launcher_mut().is_some_and(|l| l.busy()), "its own ✕ waits");

            root.new_session(LaunchPlacement::Modal, cx);
            assert!(root.modal_open(), "another form, over it");
            root.close_modal(cx);
            assert!(
                (root.launcher_mut()).is_some_and(|l| l.busy() && l.placement == LaunchPlacement::Home),
                "back, still waiting"
            );
            root.open_dialog(Dialog::Repos(Default::default()), cx);
            assert!(root.modal_open());
            root.close_modal(cx);
            // As the window is drawn.
            root.restore_home_launcher(cx);

            root.go(Route::Home, cx);
            assert!(
                root.launcher_mut().is_some_and(|l| l.busy()),
                "the home again: it stays"
            );

            root.go(Route::Devices, cx);
            assert_eq!(live(root).route, Route::Devices);
            root.open_session("m1", "s2", cx);
            assert_eq!(live(root).route, session("s2"));
            root.travel(Way::Back, cx);
            assert_eq!(live(root).route, Route::Devices);
        });
    }

    #[test]
    fn what_the_home_s_form_started_opens_after_it_was_left() {
        let mut app = TestAppContext::single();
        let root = app.new(home_form);
        root.update(&mut app, |root, cx| {
            let sent = connect(root, "session.launch", cx);
            root.launch(cx);
            let wire = sent().expect("session.launch");
            root.go(Route::Devices, cx);
            answer(
                root,
                &wire,
                json!({"ok": true, "sessionId": "s2", "warning": "既定のモデルを使えません"}),
                cx,
            );
            assert_eq!(live(root).route, session("s2"));
            assert_eq!(root.notice.as_deref(), Some("既定のモデルを使えません"));
        });
    }

    // Where gasho-web says nothing: its form, which would, is gone.
    #[test]
    fn what_the_home_s_form_could_not_do_is_told_at_the_top_after_it_was_left() {
        const WHY: &str = "できない理由";
        for (tool, kind, result, said) in [
            (
                None,
                "session.launch",
                json!({"ok": false, "error": WHY}),
                format!("「app」の新しいセッション：{WHY}"),
            ),
            (
                Some(Tool::Folder),
                "folder.create",
                json!({"ok": false, "error": WHY}),
                format!("フォルダーを作れませんでした：{WHY}"),
            ),
            (
                Some(Tool::Clone),
                "repo.clone",
                json!({"ok": false, "error": WHY}),
                format!("clone できませんでした：{WHY}"),
            ),
            (
                Some(Tool::Clone),
                "repo.clone",
                json!({"ok": true, "path": "/app/hello"}),
                "clone しました：/app/hello".into(),
            ),
        ] {
            for connection_lost in [false, true] {
                let mut app = TestAppContext::single();
                let root = app.new(home_form);
                root.update(&mut app, |root, cx| {
                    let sent = connect_to(root, vec![kind], cx);
                    match tool {
                        None => root.launch(cx),
                        Some(Tool::Folder) => {
                            root.set_value(FOLDER_NAME, "new", cx);
                            root.make_folder(cx);
                        }
                        Some(Tool::Clone) => {
                            root.set_value(CLONE_REPO, "acme/hello", cx);
                            root.clone_in_launcher(cx);
                        }
                    }
                    let wire = sent().expect(kind);
                    root.go(Route::Devices, cx);
                    if connection_lost {
                        lost(root, cx);
                        let notice = root.notice.clone().expect("it says so");
                        assert!(notice.ends_with(RESULT_LOST), "{notice}");
                    } else {
                        answer(root, &wire, result.clone(), cx);
                        assert_eq!(root.notice.as_deref(), Some(said.as_str()));
                    }
                    assert_eq!(live(root).route, Route::Devices);
                });
            }
        }
    }

    // Claude Code's question is asked in the launcher, as for the tabs' 「＋」; a dialog open meanwhile stays.
    #[test]
    fn the_trust_the_home_s_form_is_asked_for_after_it_was_left_is_asked_in_the_launcher() {
        for dialog in [false, true] {
            let mut app = TestAppContext::single();
            let root = app.new(home_form);
            root.update(&mut app, |root, cx| {
                let sent = connect(root, "session.launch", cx);
                root.launch(cx);
                let wire = sent().expect("session.launch");
                root.go(Route::Devices, cx);
                if dialog {
                    root.open_dialog(Dialog::Repos(Default::default()), cx);
                }
                answer(root, &wire, json!({"ok": false, "needsTrust": true}), cx);
                let asked = root.launcher_mut().is_some_and(|l| l.flow.to_trust().is_some());
                assert_eq!((asked, root.notice.is_some()), (!dialog, dialog));
                assert_eq!(matches!(live(root).dialog, Some(Dialog::Repos(_))), dialog);
            });
        }
    }

    // gasho-web's are two forms: what the home's, under a dialog, is answered changes it alone.
    #[test]
    fn what_the_home_s_form_is_answered_under_a_dialog_is_its_own() {
        let mut app = TestAppContext::single();
        let root = app.new(home_form);
        root.update(&mut app, |root, cx| {
            let sent = connect_to(root, vec!["repo.clone", "session.launch"], cx);
            root.set_value(CLONE_REPO, "acme/hello", cx);
            root.clone_in_launcher(cx);
            let wire = sent().expect("repo.clone");
            root.new_session(LaunchPlacement::Modal, cx);
            root.set_value(LAUNCH_NAME, "書きかけ", cx);
            root.set_value(CLONE_REPO, "acme/other", cx);
            answer(root, &wire, json!({"ok": true, "path": "/app/hello"}), cx);
            assert_eq!(root.value(CLONE_REPO, cx), "acme/other");
            root.close_modal(cx);
            let said = |l: &Launcher| {
                l.made_notice
                    .as_ref()
                    .map(|(text, path, _)| (text.to_string(), path.clone()))
            };
            assert_eq!(
                root.launcher_mut().and_then(|l| said(&*l)),
                Some(("acme/hello を clone しました".into(), "/app/hello".into()))
            );
            assert_eq!(root.value(CLONE_REPO, cx), "");

            root.launch(cx);
            let wire = sent().expect("session.launch");
            root.new_session(LaunchPlacement::Modal, cx);
            root.set_value(LAUNCH_NAME, "書きかけ", cx);
            answer(root, &wire, json!({"ok": true, "sessionId": "s2"}), cx);
            assert_eq!(live(root).route, session("s2"));
            assert!(root.modal_open(), "the dialog stays over the session");
            assert_eq!(root.value(LAUNCH_NAME, cx), "書きかけ");
        });
    }

    #[test]
    fn the_home_s_form_under_a_dialog_says_that_the_connection_was_lost() {
        let mut app = TestAppContext::single();
        let root = app.new(home_form);
        root.update(&mut app, |root, cx| {
            let sent = connect(root, "session.launch", cx);
            root.launch(cx);
            sent().expect("session.launch");
            root.open_dialog(Dialog::Repos(Default::default()), cx);
            lost(root, cx);
            root.close_modal(cx);
            root.restore_home_launcher(cx);
            let launcher = root.launcher_mut().expect("the form is back");
            assert_eq!((launcher.busy(), launcher.error.as_deref()), (false, Some(RESULT_LOST)));
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            assert_eq!(live.route, Route::Home);
        });
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What waits for gasho-hub's answer as the connection is lost, or as the launch form that asked goes: it is told all
//! the same.

use gasho_gpui::i18n;
use gasho_gpui::launch::{LaunchFlow, LaunchOutcome};
use gasho_gpui::state::{CommandResult, HubToClient, result_lost};
use gasho_gpui::worktree::basename;
use gasho_gpui::ws;
use gpui::{App, Context};

use super::launcher::tool_answered;
use super::sidebar::Launching;
use super::{AfterEvents, LaunchPlacement, Launcher, Live, Root, Screen, Tool};

impl Live {
    /// Another screen takes the launch form's place, and that of the home's under a dialog: one that waits for its
    /// answer is kept for it. Whether one was open as a dialog.
    pub(super) fn leave_launcher(&mut self, cx: &mut App) -> bool {
        let dialog = self.launch_open.dialog;
        let left = [LaunchPlacement::Modal, LaunchPlacement::Home].map(|placement| self.take_launcher(placement, cx));
        self.launch_left
            .extend(left.into_iter().flatten().filter(Launcher::busy));
        dialog
    }
}

impl Root {
    /// The connection is lost: the commands that wait, but for those whose own screens say so, are answered with it, as
    /// gasho-web's `endWaits` does. Each is then told, and taken back, as where gasho-hub refuses it.
    pub(super) fn answers_lost(&mut self, after: &mut AfterEvents, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let launches = (live.tab_launch.iter().map(|l| l.request_id.as_str()))
            .chain(live.heading_launch.iter().map(Launching::request_id))
            .chain(live.launch_left.iter().filter_map(Launcher::waiting));
        // Those taken back to how it was before them: the newest first.
        let moves = (self
            .sidebar_view
            .read(cx)
            .placing
            .iter()
            .rev()
            .map(|p| p.request_id.as_str()))
        .chain(self.tabs(cx).pinning().rev());
        let removals = (live.removing.iter())
            .filter(|r| !r.asked)
            .map(|r| r.request_id.as_str());
        #[cfg(feature = "canary")]
        let removals = removals.chain(
            live.handoffs_left
                .iter()
                .filter_map(super::composer::handoff::Left::waiting)
                .chain(live.trusts.waiting()),
        );
        let waiting: Vec<String> = removals.chain(launches).chain(moves).map(str::to_owned).collect();
        for request_id in waiting {
            let answer = HubToClient::CommandResult {
                request_id,
                machine: String::new(),
                result: CommandResult {
                    error: Some(result_lost().into()),
                    ..CommandResult::default()
                },
            };
            self.take_event(ws::Event::Message(answer), after, cx);
        }
        self.after_messages(after, cx);
    }

    /// The answer to what a launch form waited for as it was left: the home's under a dialog takes it as while it
    /// shows; for one that is gone, the session started opens, and the rest is told at the top of the screen.
    pub(super) fn left_launcher_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let waits = |l: &Launcher| l.waiting() == Some(request_id);
        if live.launch_open.home && waits(&live.launch.home.read(cx).form) {
            let form = live.launch.home.clone();
            let started = form.update(cx, |view, cx| {
                cx.notify();
                view.form.result(request_id, result)
            });
            tool_answered(live, &form, request_id, result, cx);
            if let Some((machine, session_id)) = started {
                self.open_under_launcher(&machine, &session_id, cx);
            }
        } else if let Some(at) = live.launch_left.iter().position(waits) {
            let form = live.launch_left.remove(at);
            self.gone_launcher_result(form, request_id, result, cx);
        }
    }

    fn gone_launcher_result(
        &mut self,
        mut form: Launcher,
        request_id: &str,
        result: &CommandResult,
        cx: &mut Context<Self>,
    ) {
        if let Some((tool, _)) = form.working {
            let (made, failed) = match tool {
                Tool::Folder => ("clone-left-folder-made", "clone-left-folder-not-made"),
                Tool::Clone => ("clone-left-cloned", "clone-left-not-cloned"),
            };
            let said = match result.path.as_deref().filter(|_| result.ok) {
                Some(path) => i18n::text_with(made, [("path", path.into())]),
                None => {
                    let why = (result.error.as_deref()).map_or_else(|| i18n::text("app-unknown-reason"), Into::into);
                    i18n::text_with(failed, [("why", why.into())])
                }
            };
            self.notice = Some(said.into());
            return cx.notify();
        }
        let LaunchFlow::Sending { launch, .. } = form.flow.clone() else {
            return;
        };
        let why = match form.flow.result(request_id, result) {
            Some(LaunchOutcome::Started {
                machine,
                session_id: Some(session_id),
            }) => {
                self.open_under_launcher(&machine, &session_id, cx);
                if let Some(warning) = result.warning.clone() {
                    self.notice = Some(warning.into());
                }
                return;
            }
            Some(LaunchOutcome::NeedsTrust) if !self.dialog_open(cx) => {
                return self.open_failed_launch(launch, None, result.trust_warnings.clone(), cx);
            }
            // Asked over what is being written in the dialog open, it would take its place.
            Some(LaunchOutcome::NeedsTrust) => i18n::text("clone-left-needs-trust").into(),
            Some(LaunchOutcome::Failed(why)) => why,
            Some(LaunchOutcome::Started { session_id: None, .. }) | None => return,
        };
        let said = i18n::text_with(
            "app-not-launched-in",
            [("worktree", basename(&launch.cwd).into()), ("why", why.into())],
        );
        self.notice = Some(said.into());
        cx.notify();
    }

    /// Opens the session a launch form started, under the launcher open meanwhile, which stays.
    fn open_under_launcher(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        // Not open as the session opens, the dialog's form is not left with the screen before it.
        let over = match &mut self.screen {
            Screen::Connected(live) => std::mem::take(&mut live.launch_open.dialog),
            _ => false,
        };
        self.open_session(machine, session_id, cx);
        if let Screen::Connected(live) = &mut self.screen {
            live.launch_open.dialog = over;
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::state::result_lost;
    use gasho_gpui::{worktree, ws};
    use gpui::{Context, TestAppContext, prelude::*};
    use serde_json::{Value, json};

    use super::super::dialogs::{Dialog, Removal};
    use super::super::sidebar::heading::tests::{connect, connect_to, live, machine};
    use super::super::tests::{hub_event, root_for_test};
    use super::super::trail::Way;
    use super::super::{
        CLONE_REPO, FOLDER, FOLDER_NAME, LAUNCH_NAME, LaunchPlacement, Placing, Root, Route, Screen, Tool,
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
            let launcher = root.launcher(cx).expect("the launcher opens");
            assert_eq!(launcher.error.as_deref(), Some(&*result_lost()));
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
                let why = result_lost();
                let at_the_top = format!("「wt」の新しいセッション：{why}");
                let by_the_tabs = live(root).tab_launch_error.clone();
                assert_eq!(
                    (by_the_tabs.as_deref(), root.notice.as_deref()),
                    if closed {
                        (None, Some(at_the_top.as_str()))
                    } else {
                        (Some(&*why), None)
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
                Some(format!("「調査」：{}", result_lost()).as_str())
            );
        });
    }

    #[test]
    fn the_worktrees_put_under_a_heading_as_the_connection_was_lost_say_so_there_together() {
        let mut app = TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            for (at, path) in ["/app-old", "/app-wt"].into_iter().enumerate() {
                root.sidebar_view.as_mut(cx).placing.push(Placing {
                    request_id: format!("r{at}"),
                    key: worktree::key("m1", path),
                    heading: Some("h2".into()),
                    from: "h1".into(),
                    before: Vec::new(),
                    drop: (1, at),
                });
            }
            lost(root, cx);
            assert!(
                root.sidebar_view.read(cx).placing.is_empty(),
                "the rows are back under their heading"
            );
            assert_eq!(
                root.sidebar_view
                    .read(cx)
                    .move_error
                    .as_ref()
                    .map(|(text, _)| text.to_string()),
                Some(format!("「old」「wt」を移せませんでした（{}）。", result_lost()))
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
            assert!(root.launcher(cx).is_some_and(|l| l.busy()), "its own ✕ waits");

            root.new_session(LaunchPlacement::Modal, cx);
            assert!(root.modal_open(cx), "another form, over it");
            root.close_modal(cx);
            assert!(
                (root.launcher(cx)).is_some_and(|l| l.busy() && l.placement == LaunchPlacement::Home),
                "back, still waiting"
            );
            root.open_dialog(Dialog::Repos(Default::default()), cx);
            assert!(root.modal_open(cx));
            root.close_modal(cx);

            root.go(Route::Home, cx);
            assert!(root.launcher(cx).is_some_and(|l| l.busy()), "the home again: it stays");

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
                        assert!(notice.ends_with(&*result_lost()), "{notice}");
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
                let asked = root.launcher(cx).is_some_and(|l| l.flow.to_trust().is_some());
                assert_eq!((asked, root.notice.is_some()), (!dialog, dialog));
                assert_eq!(matches!(live(root).dialog(cx), Some(Dialog::Repos(_))), dialog);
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
            let made = root.change_launcher(cx, |l| l.made_notice.take()).flatten();
            assert_eq!(
                made.map(|(text, path, _)| (text.to_string(), path)),
                Some(("acme/hello を clone しました".into(), "/app/hello".into()))
            );
            assert_eq!(root.value(CLONE_REPO, cx), "");

            root.launch(cx);
            let wire = sent().expect("session.launch");
            root.new_session(LaunchPlacement::Modal, cx);
            root.set_value(LAUNCH_NAME, "書きかけ", cx);
            answer(root, &wire, json!({"ok": true, "sessionId": "s2"}), cx);
            assert_eq!(live(root).route, session("s2"));
            assert!(root.modal_open(cx), "the dialog stays over the session");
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
            let launcher = root.launcher(cx).expect("the form is back");
            assert_eq!(
                (launcher.busy(), launcher.error.as_deref()),
                (false, Some(&*result_lost()))
            );
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            assert_eq!(live.route, Route::Home);
        });
    }
}

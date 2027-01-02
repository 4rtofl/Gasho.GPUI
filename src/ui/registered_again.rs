// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What was written, as this device's registration ends: kept where gasho-hub ended it, for the device registered
//! there again, and forgotten where the person signed out, as another may use the machine next (4rtofl/Gasho.Epic#1235).

use gpui::Context;

use super::composer::view::ComposerView;
use super::{Root, trial};

impl Root {
    /// gasho-hub ended this device's registration: the drafts stay, and the inputs whose results did not come are kept
    /// to be put back. Whose they are is in [`Root::written_on`].
    pub(super) fn keep_written(&mut self, cx: &mut Context<Self>) {
        self.keep_draft(cx);
        self.clear_inflight_inputs(cx);
        trial::plugin_sends_lost(self, cx);
        self.pending_inputs.clear();
        self.panel_file_connection_lost(cx);
    }

    /// This device is registered with `server`: what was kept of another one's sessions is forgotten.
    pub(super) fn written_belongs_to(&mut self, server: &str, cx: &mut Context<Self>) {
        if self.written_on.take().is_some_and(|on| on != server) {
            self.forget_written(cx);
        }
    }

    pub(super) fn forget_written(&mut self, cx: &mut Context<Self>) {
        self.update_composer(cx, ComposerView::forget_kept);
        self.pending_inputs.clear();
        self.dock.update(cx, |dock, _| dock.files.forget_drafts());
        trial::forget_comments(self, cx);
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests {
    use gasho_gpui::config::Device;
    use gasho_gpui::hub::Me;
    use gasho_gpui::session::Connected;
    use gasho_gpui::ws;
    use gpui::{App, Context, TestAppContext, prelude::*};
    use serde_json::json;

    use super::super::sidebar::heading::tests::{connect, live, machine};
    use super::super::tests::{hub_event, root_for_test};
    use super::super::{INPUT, Root, Screen, Sending};

    const SERVER: &str = "http://127.0.0.1:9";

    fn device() -> Device {
        Device {
            device_id: "dev".into(),
            token: "tok".into(),
            name: "test".into(),
        }
    }

    /// This device registered with the server at `url`, whose working server m1 has the sessions s1 and s2.
    fn register(root: &mut Root, url: &str, cx: &mut Context<Root>) {
        let connected = Connected {
            server: url.into(),
            me: Me {
                id: "dev".into(),
                name: "desk".into(),
            },
            device: device(),
        };
        root.register_for_test(connected, cx);
        live(root).ws = None;
        root.restoring = false;
        live(root).machines.list = vec![machine()].into();
    }

    /// Written on [`SERVER`]: a text in s1's box, one in s2's, an input to s1 whose result did not come, and a file.
    fn written(cx: &mut Context<Root>) -> Root {
        let mut root = root_for_test("m1", "s1", cx);
        register(&mut root, SERVER, cx);
        root.open_session("m1", "s2", cx);
        root.set_value(INPUT, "s2 の書きかけ", cx);
        root.open_session("m1", "s1", cx);
        root.set_value(INPUT, "s1 の書きかけ", cx);
        root.composer
            .as_mut(cx)
            .sending_inputs
            .push(Sending::for_test(("m1", "s1"), "r1", "送った指示"));
        root.composer
            .as_mut(cx)
            .prompt_histories
            .entry(("m1".into(), "s1".into()))
            .or_default()
            .push("送った指示");
        root.write_file_for_test("notes.md", "ファイルの書きかけ", cx);
        root
    }

    /// The device of `root` registered again with the server at `url`, after `gasho-hub` ended its registration.
    pub(in crate::ui) fn registered_again(root: &mut Root, url: &str, cx: &mut Context<Root>) {
        root.ws_event(ws::Event::Unauthorized, cx);
        assert!(matches!(root.screen, Screen::Pair));
        let connected = Connected {
            server: url.into(),
            me: Me {
                id: "dev2".into(),
                name: "desk".into(),
            },
            device: device(),
        };
        root.register_for_test(connected, cx);
        live(root).ws = None;
        root.restoring = false;
        live(root).machines.list = vec![machine()].into();
    }

    fn unsent(root: &Root, cx: &App) -> Vec<String> {
        root.composer
            .read(cx)
            .unsent
            .values()
            .flatten()
            .map(|u| u.text.clone())
            .collect()
    }

    // Where gasho-web keeps them.
    #[test]
    fn what_was_written_is_back_once_the_device_is_registered_with_its_server_again() {
        let mut app = TestAppContext::single();
        app.executor().allow_parking();
        let root = app.new(written);
        root.update(&mut app, |root, cx| {
            registered_again(root, SERVER, cx);
            let sent = connect(root, "session.input", cx);
            root.open_session("m1", "s2", cx);
            assert_eq!(root.value(INPUT, cx), "s2 の書きかけ");
            root.open_session("m1", "s1", cx);
            assert_eq!(root.value(INPUT, cx), "s1 の書きかけ");
            assert_eq!(
                root.file_written_for_test("notes.md", cx).as_deref(),
                Some("ファイルの書きかけ")
            );
            let key = ("m1".to_owned(), "s1".to_owned());
            assert_eq!(
                root.composer.read(cx).prompt_histories[&key].entries(),
                ["送った指示".to_owned()]
            );

            // Asked about, and not sent again by itself: it may have been typed into the session.
            assert_eq!(unsent(root, cx), ["送った指示"]);
            let snapshot = json!({"type": "snapshot", "machines": [machine_json()]});
            root.ws_event(hub_event(snapshot), cx);
            assert!(root.composer.read(cx).sending_inputs.is_empty() && root.pending_inputs.is_empty());
            assert!(sent().is_none());
            assert_eq!(unsent(root, cx), ["送った指示"]);
        });
    }

    fn machine_json() -> serde_json::Value {
        json!({"id": "m1", "name": "box", "connected": true, "sessions": [
            {"sessionId": "s1", "cwd": "/app-wt", "managed": true, "status": "idle"}
        ]})
    }

    fn assert_nothing_is_left(root: &mut Root, cx: &mut Context<Root>) {
        for session in ["s1", "s2"] {
            root.open_session("m1", session, cx);
            assert_eq!(root.value(INPUT, cx), "", "{session}");
        }
        assert_eq!(unsent(root, cx), [""; 0]);
        assert!(root.composer.read(cx).prompt_histories.is_empty());
        assert_eq!(root.file_written_for_test("notes.md", cx), None);
    }

    // Its working servers and sessions may have the IDs of the other's.
    #[test]
    fn what_was_written_shows_in_no_session_of_another_server() {
        let mut app = TestAppContext::single();
        app.executor().allow_parking();
        let root = app.new(written);
        root.update(&mut app, |root, cx| {
            registered_again(root, "http://127.0.0.1:10", cx);
            assert_nothing_is_left(root, cx);
            // Nor back once with its server again.
            registered_again(root, SERVER, cx);
            assert_nothing_is_left(root, cx);
        });
    }

    // Where gasho-web keeps them: a browser is a person's own, and the machine this app runs on may not be.
    #[test]
    fn what_was_written_is_gone_once_signed_out() {
        let mut app = TestAppContext::single();
        app.executor().allow_parking();
        let dir = super::super::test_hub::temp_dir("signed-out");
        let path = dir.join("gpui.json");
        let root = app.new(written);
        root.update(&mut app, |root, cx| {
            // With no registration saved, there is none to revoke at the server.
            root.path = Ok(path);
            root.logout(false, cx);
        });
        app.run_until_parked();
        root.update(&mut app, |root, cx| {
            assert!(matches!(root.screen, Screen::Pair));
            root.screen = root_for_test("m1", "s1", cx).screen;
            register(root, SERVER, cx);
            assert_nothing_is_left(root, cx);
        });
        std::fs::remove_dir_all(dir).unwrap();
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the plugins ask of the screen since plugin API 2.2 (4rtofl/Gasho.GPUI#861), as the answer to what the person did
//! and later, in a window.

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_views::PagePlace;

use super::super::super::SidePanel;
use super::super::super::dialogs::Dialog;
use super::super::super::trail::Way;
use super::pages::{kanban, page};
use super::panels::{on_session, on_tab, panel, placed, plugin_at, route, screen};
use super::*;

/// How a part asks: in its answer to what the person did, or in a message of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Answer,
    Later,
}

const HOWS: [How; 2] = [How::Answer, How::Later];

/// What is sent of `kind` next, past the rest.
pub(super) fn next_of(sent: &impl Fn() -> Option<Value>, kind: &str) -> Value {
    loop {
        let wire = sent().unwrap_or_else(|| panic!("{kind} is sent"));
        if wire["type"] == kind {
            return wire;
        }
    }
}

/// The button of the view `wire` asked for is pressed: the event sent. One that asks `Later` is answered already, with
/// nothing.
fn pressed(
    root: &Entity<Root>,
    wire: &Value,
    how: How,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
) -> Value {
    draws(root, wire, tree("画面", &[button("する", "do")]), cx);
    let instance = wire["instance"].as_str().unwrap();
    let view = root.update(cx, |root, _| {
        root.live_mut().unwrap().plugin_views.get(instance).unwrap().clone()
    });
    let event = json!({"action": "do", "key": null, "value": {"tag": "none"}});
    view.update(cx, |view, cx| view.press("do", event, cx));
    let event = next_of(sent, "plugin.view.event");
    if how == How::Later {
        says(
            root,
            json!({"type": "plugin.view.result", "requestId": event["requestId"]}),
            cx,
        );
    }
    event
}

/// The part of the view that `event` was of asks `actions` of the screen.
fn asks(root: &Entity<Root>, how: How, event: &Value, actions: Value, cx: &mut VisualTestContext) {
    let message = match how {
        How::Answer => json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": actions}),
        How::Later => json!({"type": "plugin.view.screen", "plugin": event["plugin"], "machine": event["machine"],
            "instance": event["instance"], "actions": actions}),
    };
    says(root, message, cx);
    redraw(root, cx);
}

/// The panel of p beside s1, whose button is pressed.
fn in_panel(root: &Entity<Root>, how: How, sent: &impl Fn() -> Option<Value>, cx: &mut VisualTestContext) -> Value {
    root.update(cx, |root, cx| {
        root.open_panel(SidePanel::Plugin(plugin_at("panel", &[])), cx);
    });
    redraw(root, cx);
    let wire = next_of(sent, "plugin.view.render");
    pressed(root, &wire, how, sent, cx)
}

fn detail_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.update(cx, |root, cx| match root.live_mut().unwrap().dialog(cx) {
        Some(Dialog::PluginDetail(id)) => Some(id.clone()),
        _ => None,
    })
}

/// 4rtofl/Gasho.GPUI#861 (1): a panel of another session, and Gasho's own screens: the plugin's settings for one this app
/// does not know.
#[test]
fn a_session_s_panel_and_gasho_s_own_screens_open() {
    for how in HOWS {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let event = in_panel(&root, how, &sent, cx);
        let open = json!([{"type": "open-session-panel", "machine": "m1", "sessionId": "s2", "panel": "more",
            "params": {"n": "1"}}]);
        asks(&root, how, &event, open, cx);
        assert_eq!(route(&root, cx), on_session("m1", "s2"), "{how:?}");
        assert_eq!(
            panel(&root, cx),
            SidePanel::Plugin(plugin_at("more", &[("n", "1")])),
            "{how:?}"
        );
    }
    for (name, to, detail) in [
        ("home", Route::Home, None),
        ("plugins", Route::Plugins, None),
        ("settings", Route::Plugins, Some("p")),
        ("elsewhere", Route::Plugins, Some("p")),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let event = in_panel(&root, How::Answer, &sent, cx);
        asks(
            &root,
            How::Answer,
            &event,
            json!([{"type": "open-gasho", "name": name}]),
            cx,
        );
        assert_eq!(route(&root, cx), to, "{name}");
        assert_eq!(detail_open(&root, cx).as_deref(), detail, "{name}");
    }
}

/// 4rtofl/Gasho.GPUI#861 (1): a page takes the place of the one open, the panel beside it staying, and back goes past it.
#[test]
fn a_page_takes_the_place_of_the_one_open() {
    for how in HOWS {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([kanban()]));
        root.update(cx, |root, cx| root.go(page("kanban", "board", &[("n", "1")]), cx));
        redraw(&root, cx);
        let wire = next_of(&sent, "plugin.view.render");
        let event = pressed(&root, &wire, how, &sent, cx);
        let actions = json!([{"type": "open-panel", "panel": "card", "params": {}},
            {"type": "replace-page", "page": "board", "params": {"n": "2"}}]);
        asks(&root, how, &event, actions, cx);
        let Route::Plugin(PagePlace { params, panel, .. }) = route(&root, cx) else {
            panic!("on the page")
        };
        assert_eq!(params, [("n".to_owned(), "2".to_owned())].into(), "{how:?}");
        assert_eq!(panel.map(|panel| panel.id).as_deref(), Some("card"), "{how:?}");
        root.update(cx, |root, cx| root.travel(Way::Back, cx));
        assert_eq!(
            route(&root, cx),
            page("kanban", "board", &[("n", "1")]),
            "before its panel"
        );
        root.update(cx, |root, cx| root.travel(Way::Back, cx));
        assert_eq!(route(&root, cx), on_session("m1", "s1"));
    }
}

/// 4rtofl/Gasho.GPUI#861 (1): so does a worktree's screen; from elsewhere, it opens.
#[test]
fn a_worktree_s_screen_takes_the_place_of_the_one_open() {
    let ci = |n: &str| -> PluginAt { plugin_at("ci", &[("n", n)]) };
    let replace = |n: &str| {
        json!([{"type": "replace-worktree-view", "machine": "m1", "path": "/repo", "view": "ci",
            "params": {"n": n}}])
    };
    for how in HOWS {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        root.update(cx, |root, cx| root.go(on_tab("m1", "/repo", ci("1")), cx));
        redraw(&root, cx);
        let wire = next_of(&sent, "plugin.view.render");
        let event = pressed(&root, &wire, how, &sent, cx);
        asks(&root, how, &event, replace("2"), cx);
        assert_eq!(route(&root, cx), on_tab("m1", "/repo", ci("2")), "{how:?}");
        root.update(cx, |root, cx| root.travel(Way::Back, cx));
        assert_eq!(route(&root, cx), on_session("m1", "s1"), "{how:?}");
    }
    let mut app = TestAppContext::single();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    let event = in_panel(&root, How::Answer, &sent, cx);
    let before = root.read_with(cx, |root, _| root.place());
    asks(&root, How::Answer, &event, replace("2"), cx);
    assert_eq!(route(&root, cx), on_tab("m1", "/repo", ci("2")));
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    assert!(
        root.read_with(cx, |root, _| root.place()) == before,
        "it opened over the session"
    );
}

/// 4rtofl/Gasho.GPUI#861 (1): a notice shows its words, and its button does its action in the view it came from.
#[test]
fn a_notice_s_button_does_its_action_in_the_view_it_came_from() {
    for how in HOWS {
        let (written, mut app) = written();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let event = in_panel(&root, how, &sent, cx);
        written.clear();
        let notify = json!([{"type": "notify", "message": "消しました", "tone": "success", "detail": "feat/x",
            "action": {"label": "元に戻す", "action": "undo"}}]);
        asks(&root, how, &event, notify, cx);
        for drawn in ["消しました", "feat/x", "元に戻す"] {
            assert!(written.drew(drawn), "{drawn}, {how:?}");
        }
        let at = cx.debug_bounds("plugin-notice-1-action").expect("its button is drawn");
        cx.simulate_click(at.center(), Modifiers::none());
        let undo = next_of(&sent, "plugin.view.event");
        assert_eq!(
            (&undo["instance"], &undo["machine"], &undo["sessionId"]),
            (&event["instance"], &json!("m1"), &json!("s1"))
        );
        assert_eq!(undo["event"], json!({"action": "undo", "value": {"tag": "none"}}));
        redraw(&root, cx);
        assert!(cx.debug_bounds("plugin-notice-1").is_none(), "it is closed");
        // What its handler asks is done too, and why it failed is told.
        asks(
            &root,
            How::Answer,
            &undo,
            json!([{"type": "notify", "message": "戻しました", "tone": "info",
                "action": {"label": "もう一度", "action": "again"}}]),
            cx,
        );
        assert!(written.drew("戻しました"), "{how:?}");
        let at = cx.debug_bounds("plugin-notice-2-action").expect("its button is drawn");
        cx.simulate_click(at.center(), Modifiers::none());
        let again = next_of(&sent, "plugin.view.event");
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": again["requestId"], "error": "だめでした"}),
            cx,
        );
        redraw(&root, cx);
        assert!(written.drew("だめでした"), "{how:?}");
        assert!(cx.debug_bounds("plugin-notice-3").is_some());
    }
}

/// 4rtofl/Gasho.GPUI#861 (1): a notice goes by itself, but not while the pointer is on it; one of an error stays until it
/// is closed; and the newest four show.
#[test]
fn a_notice_goes_by_itself_and_one_of_an_error_is_closed() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    let event = in_panel(&root, How::Later, &sent, cx);
    let notify = |message: &str, tone: &str| json!({"type": "notify", "message": message, "tone": tone});
    let wait = |seconds: u64, cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(seconds));
        cx.run_until_parked();
        redraw(&root, cx);
    };
    let actions = json!([notify("できました", "info"), notify("だめでした", "error")]);
    asks(&root, How::Later, &event, actions, cx);
    let first = cx.debug_bounds("plugin-notice-1").expect("it shows");
    cx.simulate_mouse_move(first.center(), None, Modifiers::none());
    wait(20, cx);
    assert!(cx.debug_bounds("plugin-notice-1").is_some(), "it is pointed at");
    cx.simulate_mouse_move(point(px(5.), px(5.)), None, Modifiers::none());
    wait(7, cx);
    assert!(cx.debug_bounds("plugin-notice-1").is_none());
    let close = cx.debug_bounds("plugin-notice-2-close").expect("the error stays");
    cx.simulate_click(close.center(), Modifiers::none());
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-notice-2").is_none());

    let many: Vec<_> = (0..5).map(|n| notify(&format!("{n}"), "error")).collect();
    asks(&root, How::Later, &event, json!(many), cx);
    // They are numbered as they are drawn first: the oldest never was.
    assert!(cx.debug_bounds("plugin-notice-7").is_none(), "the oldest went");
    assert!(cx.debug_bounds("plugin-notice-3").is_some() && cx.debug_bounds("plugin-notice-6").is_some());
}

/// 4rtofl/Gasho.GPUI#861 (1, 3): once the person went elsewhere, and the view closed, the notice shows without its button,
/// and the screen they are on is not left.
#[test]
fn what_a_view_closed_since_asks_leaves_the_person_where_they_are() {
    for how in HOWS {
        let (written, mut app) = written();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let event = in_panel(&root, how, &sent, cx);
        root.update(cx, |root, cx| root.go(Route::Plugins, cx));
        redraw(&root, cx);
        written.clear();
        let actions = json!([
            {"type": "open-session", "machine": "m1", "sessionId": "s2"},
            {"type": "open-page", "page": "x", "params": {}},
            {"type": "open-session-panel", "machine": "m1", "sessionId": "s2", "panel": "panel", "params": {}},
            {"type": "open-gasho", "name": "home"},
            {"type": "replace-page", "page": "x", "params": {}},
            {"type": "open-panel", "panel": "more", "params": {}},
            {"type": "close-panel"},
            {"type": "notify", "message": "worktree を消しました", "tone": "success",
                "action": {"label": "元に戻す", "action": "undo"}},
        ]);
        asks(&root, how, &event, actions, cx);
        assert!(written.drew("worktree を消しました"), "{how:?}");
        assert!(!written.drew("元に戻す"), "{how:?}");
        assert_eq!(route(&root, cx), Route::Plugins, "{how:?}");
    }
}

/// 4rtofl/Gasho.Epic#1260: what a view asks for beside the session under a file closes the file that what it answers
/// was done over, as the button of a notice is pressed; one opened since stays, also in the place of that.
#[test]
fn what_a_view_asks_for_closes_the_file_it_was_asked_over_and_not_one_opened_since() {
    let session = json!({"type": "open-session", "machine": "m1", "sessionId": "s1"});
    let more = json!({"type": "open-panel", "panel": "more", "params": {}});
    for how in HOWS {
        for (open, beside) in [(&session, "panel"), (&more, "more")] {
            for (before, since) in [(true, false), (false, true), (true, true)] {
                let mut app = TestAppContext::single();
                let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
                let view_file = |cx: &mut VisualTestContext| {
                    root.update(cx, |root, cx| {
                        // Too large to be read, which no gasho-hub is asked for.
                        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
                    });
                    redraw(&root, cx);
                    assert!(cx.debug_bounds("file-viewer").is_some());
                };
                root.update(cx, |root, cx| {
                    root.open_panel(SidePanel::Plugin(plugin_at("panel", &[])), cx);
                });
                redraw(&root, cx);
                let wire = next_of(&sent, "plugin.view.render");
                if before {
                    view_file(cx);
                }
                let event = pressed(&root, &wire, how, &sent, cx);
                if since {
                    root.update(cx, |root, cx| root.close_viewer(cx));
                    redraw(&root, cx);
                    view_file(cx);
                }
                asks(&root, how, &event, json!([open]), cx);
                let which = format!("{how:?} {open} before: {before} since: {since}");
                assert_eq!(cx.debug_bounds("file-viewer").is_some(), since, "{which}");
                let beside = SidePanel::Plugin(plugin_at(beside, &[]));
                assert_eq!(panel(&root, cx), beside, "{which}");
            }
        }
    }
}

/// 4rtofl/Gasho.GPUI#861 (1): the message of another plugin's, or of another working server's part, is not the view's.
#[test]
fn a_view_is_asked_for_by_its_own_part_alone() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    let event = in_panel(&root, How::Later, &sent, cx);
    let home = json!([{"type": "open-gasho", "name": "home"}]);
    for (what, other) in [
        ("plugin", json!("q")),
        ("machine", json!("m2")),
        ("machine", Value::Null),
    ] {
        let mut of = event.clone();
        of[what] = other;
        asks(&root, How::Later, &of, home.clone(), cx);
        assert_eq!(route(&root, cx), on_session("m1", "s1"), "{what}");
    }
    asks(&root, How::Later, &event, home, cx);
    assert_eq!(route(&root, cx), Route::Home);
}

/// 4rtofl/Gasho.GPUI#861 (3): a panel closed since is another place for what is about the panel alone.
#[test]
fn a_panel_the_person_closed_is_not_opened_again() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    let event = in_panel(&root, How::Answer, &sent, cx);
    root.update(cx, |root, cx| root.close_panel(cx));
    redraw(&root, cx);
    asks(
        &root,
        How::Answer,
        &event,
        json!([{"type": "replace-panel", "panel": "more", "params": {}}]),
        cx,
    );
    assert_eq!(panel(&root, cx), SidePanel::None);

    let event = in_panel(&root, How::Answer, &sent, cx);
    root.update(cx, |root, cx| root.close_panel(cx));
    redraw(&root, cx);
    let open = json!([{"type": "open-session", "machine": "m1", "sessionId": "s2"}]);
    asks(&root, How::Answer, &event, open, cx);
    assert_eq!(route(&root, cx), on_session("m1", "s2"), "the page is the same");
}

/// 4rtofl/Gasho.GPUI#861 (3): what the plugin itself opened is not the person going elsewhere: the rest of what it asked
/// is done. And what a view on the screen asks is, nobody having done anything in it.
#[test]
fn what_the_plugin_opened_itself_does_not_count_as_leaving() {
    for how in HOWS {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let event = in_panel(&root, how, &sent, cx);
        let actions = json!([{"type": "open-session", "machine": "m1", "sessionId": "s2"},
            {"type": "open-session-panel", "machine": "m1", "sessionId": "s2", "panel": "more", "params": {}}]);
        asks(&root, how, &event, actions, cx);
        assert_eq!(route(&root, cx), on_session("m1", "s2"), "{how:?}");
        assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("more", &[])), "{how:?}");
    }

    let mut app = TestAppContext::single();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    root.update(cx, |root, cx| {
        root.open_panel(SidePanel::Plugin(plugin_at("panel", &[])), cx);
    });
    redraw(&root, cx);
    let wire = next_of(&sent, "plugin.view.render");
    draws(&root, &wire, tree("p", &[]), cx);
    let home = json!([{"type": "open-gasho", "name": "home"}]);
    asks(&root, How::Later, &wire, home.clone(), cx);
    assert_eq!(route(&root, cx), Route::Home);
    // Closed now, with nothing done in it.
    root.update(cx, |root, cx| root.go(Route::Plugins, cx));
    redraw(&root, cx);
    asks(&root, How::Later, &wire, home, cx);
    assert_eq!(route(&root, cx), Route::Plugins);
}

/// 4rtofl/Gasho.GPUI#861 (3): the settings are a place the person went to, though they open over the view, which stays:
/// what it asks, also with nothing done in it, neither closes them nor changes what is under them.
#[test]
fn what_a_view_asks_leaves_the_settings_over_it() {
    let home = json!({"type": "open-gasho", "name": "home"});
    for pressed in [Some(How::Answer), Some(How::Later), None] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let of = if let Some(how) = pressed {
            in_panel(&root, how, &sent, cx)
        } else {
            root.update(cx, |root, cx| {
                root.open_panel(SidePanel::Plugin(plugin_at("panel", &[])), cx);
            });
            redraw(&root, cx);
            let wire = next_of(&sent, "plugin.view.render");
            draws(&root, &wire, tree("p", &[]), cx);
            wire
        };
        root.update(cx, |root, cx| root.go(Route::Settings, cx));
        redraw(&root, cx);
        let actions = json!([home, {"type": "close-panel"}]);
        asks(&root, pressed.unwrap_or(How::Later), &of, actions, cx);
        assert!(
            root.read_with(cx, |root, _| root.settings_modal_open()),
            "{pressed:?}: the settings stay open"
        );
        assert_eq!(route(&root, cx), on_session("m1", "s1"), "{pressed:?}");
        let there = SidePanel::Plugin(plugin_at("panel", &[]));
        assert_eq!(panel(&root, cx), there, "{pressed:?}");

        // They are where they were once they closed them.
        root.update(cx, |root, cx| root.close_settings(cx));
        redraw(&root, cx);
        asks(&root, How::Later, &of, json!([home]), cx);
        assert_eq!(route(&root, cx), Route::Home, "{pressed:?}");
    }
}

/// 4rtofl/Gasho.GPUI#861 (3): a session whose id /clear changed is where the person was.
#[test]
fn a_session_cleared_since_is_the_same_place() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    let event = in_panel(&root, How::Answer, &sent, cx);
    root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        let session = &mut live.machines.list[0].sessions[0];
        session.session_id = "s9".into();
        session.previous_session_ids = vec!["s1".into()];
        root.follow_cleared(cx);
    });
    redraw(&root, cx);
    assert_eq!(route(&root, cx), on_session("m1", "s9"));
    asks(
        &root,
        How::Answer,
        &event,
        json!([{"type": "replace-panel", "panel": "more", "params": {"n": "1"}}]),
        cx,
    );
    assert_eq!(route(&root, cx), on_session("m1", "s9"));
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("more", &[("n", "1")])));
}

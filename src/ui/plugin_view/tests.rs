// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins' views in a window (4rtofl/Gasho.GPUI#846), their parts on the working server m1 answered for by the test.

use std::sync::Arc;

use gasho_gpui::plugin::PartKind;
use gasho_gpui::state::SessionInfo;
use gasho_gpui::ws;
use gpui::{
    Bounds, EntityInputHandler, Focusable, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Pixels, TestAppContext,
    VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::detail::layer_tests::Written;
use super::super::file_viewer::tests::window::hub_answered;
use super::super::parts::{Place, drawn};
use super::super::sidebar::heading::tests::connect_to;
use super::super::tab_stops::session_tests::{at, redraw, session, tab};
use super::super::test_hub::{Reply, Server};
use super::super::tests::hub_event;
use super::super::{INPUT, Route};
use super::part_tests::{click, shows};
use super::*;

/// What the plugins ask of the screen since plugin API 2.2 (4rtofl/Gasho.GPUI#861).
mod asks;
/// What the person did in a view as its part goes and comes back (4rtofl/Gasho.GPUI#861).
mod back;
/// What closes the bubble over the text picked (4rtofl/Gasho.GPUI#852).
mod bubble;
/// What a plugin does by a session since plugin API 2.2, and the images its host gave (4rtofl/Gasho.GPUI#861).
mod deeds;
/// The ends of the latest reply's card and of the conversation (4rtofl/Gasho.GPUI#844).
mod ends;
/// The views as high as their places, and the margins of a full page (4rtofl/Gasho.GPUI#852).
mod fills;
/// The views on a device used by touch (4rtofl/Gasho.GPUI#852).
mod fingers;
/// The buttons of the panels in the header over a session, and those of a group (4rtofl/Gasho.GPUI#1070).
mod header;
/// The header of a view's tree since plugin API 2.2 (4rtofl/Gasho.GPUI#852).
mod heads;
/// What the places of the views know of the screen for them (4rtofl/Gasho.GPUI#852).
mod here;
/// The views drawn by an app part (4rtofl/Gasho.GPUI#853).
mod in_app;
/// The header over a session as an island (4rtofl/Gasho.GPUI#1071).
mod island;
/// The keys of the buttons, beside a conversation (4rtofl/Gasho.GPUI#853).
mod keys;
/// Going elsewhere from the view of a plugin's settings (4rtofl/Gasho.GPUI#852).
mod leaving;
/// How a view goes on while it shows (4rtofl/Gasho.GPUI#861).
mod life;
/// The sidebar's sessions in a plugin's categories (4rtofl/Gasho.GPUI#845).
mod list;
/// How long the notices and the toasts show, how many, and where (4rtofl/Gasho.GPUI#1128).
mod notices;
/// The pages, the panels beside them and the settings (4rtofl/Gasho.GPUI#843).
mod pages;
/// The panels beside a session and the tabs of a worktree (4rtofl/Gasho.GPUI#842).
mod panels;
/// The places of plugin API 2.2 (4rtofl/Gasho.GPUI#852).
mod places;
/// What the agent asks while a view is typed in (4rtofl/Gasho.GPUI#853).
mod questions;
/// What opens in the view of a plugin's settings, in the plugin's detail (4rtofl/Gasho.GPUI#851).
mod settings;
/// The keys of the terminals in the views (4rtofl/Gasho.GPUI#853).
mod shells;
/// The texts of the views in the size set for the conversation's (4rtofl/Gasho.GPUI#1042).
mod text_size;
/// The tiles of the home (4rtofl/Gasho.GPUI#844).
mod tiles;
/// What the views are told of the app since plugin API 2.2 (4rtofl/Gasho.GPUI#861).
mod told;
/// A terminal beside the conversation and one in a view, open at once (4rtofl/Gasho.Epic#2030).
mod two_terminals;

const KINDS: [&str; 5] = [
    "plugin.view.render",
    "plugin.view.contributions",
    "plugin.view.event",
    "plugin.view.close",
    "session.interrupt",
];

/// The plugin `id`, whose view `v` its daemon part draws, which stands as `daemon` on the working servers.
fn a_plugin(id: &str, daemon: Value) -> Value {
    json!({"id": id, "enabled": true, "daemon": daemon, "manifest": {"id": id, "name": id, "version": "1.0.0",
        "api": "1.21", "wasm": {"api": "2.0", "daemon": "daemon.wasm",
            "contributes": {"answerSelection": [{"id": "v", "label": format!("{id} の画面")}]}}}})
}

fn on_m1() -> Value {
    json!({"m1": {"state": "running", "wasm": true}})
}

/// A window on the session s1, at work, of the working server m1, with the plugins p and q; and what is sent to
/// gasho-hub of [`KINDS`].
pub(super) fn window(
    app: &mut TestAppContext,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let entries = json!([{"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "こんにちは"}]},
        {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "合掌です。"}]}]);
    let (root, cx) = session(app, true, entries, json!([]));
    let sent = root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        live.machines.list[0].sessions[0].status = serde_json::from_value(json!("busy")).unwrap();
        live.machines.plugins =
            serde_json::from_value(json!([a_plugin("p", on_m1()), a_plugin("q", on_m1())])).unwrap();
        connect_to(root, KINDS.to_vec(), cx)
    });
    redraw(&root, cx);
    (root, cx, sent)
}

fn item(root: &mut Root, plugin: &str) -> Contributed {
    let plugins = &root.live_mut().unwrap().machines.plugins;
    (plugin_views::contributed(plugins, "answerSelection", true).into_iter())
        .find(|item| item.plugin == plugin)
        .unwrap()
}

fn of_s1() -> ViewOpen {
    ViewOpen {
        slot: "answer-selection".into(),
        view_for: plugin_views::ViewFor::Session {
            machine: "m1".into(),
            session_id: "s1".into(),
        },
        ..ViewOpen::default()
    }
}

/// The view of `plugin`, opened for the session s1.
pub(super) fn opened(root: &Entity<Root>, plugin: &str, cx: &mut VisualTestContext) -> Entity<PluginView> {
    let view = root.update(cx, |root, cx| {
        let item = item(root, plugin);
        root.open_plugin_view(&item, of_s1(), cx).unwrap()
    });
    cx.run_until_parked();
    view
}

/// The part of the plugin p on m1 runs, or no longer does.
pub(super) fn part_runs(root: &Entity<Root>, runs: bool, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let daemon = if runs {
            on_m1()
        } else {
            json!({"m1": {"state": "failed", "error": "落ちました", "wasm": true}})
        };
        let live = root.live_mut().unwrap();
        live.machines.plugins = serde_json::from_value(json!([a_plugin("p", daemon), a_plugin("q", on_m1())])).unwrap();
        root.plugin_views_changed(cx);
    });
    cx.run_until_parked();
}

/// The bubble opened on the view of `plugin`, as its item of the menu of the text picked is pressed.
pub(super) fn in_bubble(root: &Entity<Root>, plugin: &str, cx: &mut VisualTestContext) -> Entity<PluginView> {
    in_bubble_as(root, plugin, of_s1(), cx)
}

/// A view of the settings of `plugin`. Its place in the plugin's detail comes with the pages of plugins
/// (4rtofl/Gasho.GPUI#843): the bubble draws it here, over that.
pub(super) fn settings_of(root: &Entity<Root>, plugin: &str, cx: &mut VisualTestContext) -> Entity<PluginView> {
    let open = ViewOpen {
        slot: "settings".into(),
        ..of_s1()
    };
    in_bubble_as(root, plugin, open, cx)
}

fn in_bubble_as(root: &Entity<Root>, plugin: &str, open: ViewOpen, cx: &mut VisualTestContext) -> Entity<PluginView> {
    let view = root.update(cx, |root, cx| {
        let item = item(root, plugin);
        root.show_menu(vec![item], open, point(px(500.), px(200.)), cx);
        root.open_bubble_item(0, cx);
        let live = root.live_mut().unwrap();
        let instance = live.plugin_views.bubble.view().unwrap().to_owned();
        live.plugin_views.get(&instance).unwrap().clone()
    });
    cx.run_until_parked();
    view
}

/// What gasho-hub says, taken; and all of it drawn.
pub(super) fn says(root: &Entity<Root>, message: Value, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.ws_event(hub_event(message), cx));
    cx.run_until_parked();
}

fn node(part: Value) -> Value {
    json!({"key": null, "part": part})
}

/// A tree of a line of text over `more`.
fn tree(text: &str, more: &[Value]) -> Value {
    let mut nodes = vec![node(
        json!({"tag": "text", "val": {"text": text, "style": "normal", "tone": "neutral",
        "maxLines": null, "selectable": false}}),
    )];
    nodes.extend(more.iter().cloned());
    let children: Vec<usize> = (0..nodes.len()).collect();
    nodes.push(node(
        json!({"tag": "stack", "val": {"direction": "column", "gap": "small", "align": "stretch",
        "spread": false, "children": children}}),
    ));
    json!({"nodes": nodes})
}

/// A button of both revisions of the parts: the first names its action, the second what a press does.
pub(super) fn button(label: &str, action: &str) -> Value {
    json!({"key": action, "part": {"tag": "button", "val": {"label": label, "style": "primary", "icon": null,
        "disabled": false, "action": action, "press": {"tag": "action", "val": action}, "confirm": null}}})
}

fn field(name: &str) -> Value {
    json!({"key": name, "part": {"tag": "field", "val": {"name": name, "label": name, "kind": "text", "value": "",
        "placeholder": null, "onChange": "typed"}}})
}

/// Answers the render `wire` asked for with `tree`.
#[track_caller]
pub(super) fn draws(root: &Entity<Root>, wire: &Value, tree: Value, cx: &mut VisualTestContext) {
    assert_eq!(wire["type"], "plugin.view.render", "{wire}");
    // Only a tree of revision 2 says whether it fills its place.
    let revision = if tree.get("fill").is_some() { 2 } else { 1 };
    let message =
        json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": revision, "tree": tree});
    says(root, message, cx);
}

pub(super) fn invalidate(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    let (plugin, instance) = view.read_with(cx, |view, _| (view.key.plugin.clone(), view.instance.clone()));
    let message = json!({"type": "plugin.view.invalidate", "machine": "m1", "plugin": plugin, "instance": instance});
    says(root, message, cx);
}

/// Where the control `what` of the node of `view` with the key `key` is.
#[track_caller]
pub(super) fn control(view: &Entity<PluginView>, what: &str, key: &str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let kept = kept_by(view, key, cx);
    cx.update(|_, cx| view.read(cx).stops.stop(format!("{what}-{kept}"), cx).bounds())
}

/// What the node of `view` with the key `key` is kept by ([`gasho_gpui::plugin_tree::Tree::state_key`]).
pub(super) fn kept_by(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, _| {
        let tree = view.tree.as_ref().expect("it shows a tree");
        let id = (tree.nodes.iter()).position(|node| node.key.as_deref() == Some(key));
        tree.state_key(id.expect("a node has the key")).to_owned()
    })
}

pub(super) fn bubble_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, _| {
        root.live_mut().unwrap().plugin_views.bubble.view().is_some()
    })
}

/// The window's text, written down.
pub(super) fn written() -> (Arc<Written>, TestAppContext) {
    let written = Arc::new(Written::default());
    let app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
    (written, app)
}

/// 4rtofl/Gasho.GPUI#846 (1): two views open at once show their own trees, and one drawn again draws neither the other,
/// nor the conversation, nor [`Root`].
#[test]
fn a_view_drawn_again_draws_neither_another_nor_the_conversation() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let p = in_bubble(&root, "p", cx);
    let q = opened(&root, "q", cx);
    written.clear();
    let (first, second) = (sent().unwrap(), sent().unwrap());
    assert_eq!((&first["plugin"], &second["plugin"]), (&json!("p"), &json!("q")));
    assert_ne!(first["instance"], second["instance"]);
    draws(&root, &first, tree("p の木", &[]), cx);
    draws(&root, &second, tree("q の木", &[]), cx);
    place(&root, &q, cx);
    assert!(written.drew("p の木") && written.drew("q の木"));

    let conversation = root.read_with(cx, |root, _| root.conversation_shown());
    let times = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        [root.entity_id(), conversation, q.entity_id(), p.entity_id()].map(drawn::times)
    };
    let before = times(cx);
    invalidate(&root, &p, cx);
    let again = sent().unwrap();
    assert_eq!(
        (&again["plugin"], &again["instance"]),
        (&json!("p"), &first["instance"])
    );
    written.clear();
    draws(&root, &again, tree("p の次の木\n2 行め", &[]), cx);
    let after = times(cx);
    assert_eq!(
        after[..3],
        before[..3],
        "Root, the conversation and q are not drawn again"
    );
    assert!(after[3] > before[3] && !written.drew("q の木"));
    assert!(written.drew("p の次の木"));
}

/// Keeps room for `view` beside the bubble, as its place in [`Root`]'s drawing does ([`room`]).
pub(super) fn place(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    place_wide(root, view, 300., cx);
}

/// [`place`], `width` px wide.
pub(super) fn place_wide(root: &Entity<Root>, view: &Entity<PluginView>, width: f32, cx: &mut VisualTestContext) {
    let bounds = Bounds::new(point(px(1200. - width), px(100.)), size(px(width), px(600.)));
    view.read_with(cx, |view, _| view.room.put(Place { bounds, mask: bounds }));
    root.update(cx, |root, cx| root.redraw_plugin_layer(cx));
    cx.run_until_parked();
}

/// 4rtofl/Gasho.GPUI#846 (2): what is typed in a view's field goes to it alone while the agent works, the text the IME
/// is converting too.
#[gpui::test]
fn what_is_typed_in_a_view_s_field_goes_to_it_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[field("f")]), cx);
    redraw(&root, cx);
    let at = control(&view, "field", "f", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    let input = view.read_with(cx, |view, _| view.fields()[0].clone());
    let texts = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let typed = input.read(cx).text().to_owned();
            (typed, root.read(cx).message_box(cx).read(cx).text().to_owned())
        })
    };
    // The agent goes on meanwhile, which draws the window again.
    let works = |n: usize, cx: &mut VisualTestContext| {
        let entry = json!({"uuid": format!("w{n}"), "role": "assistant", "blocks": [{"type": "text", "text": "作業"}]});
        says(
            &root,
            json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": [entry]}),
            cx,
        );
        redraw(&root, cx);
    };
    for (n, key) in ["a", "b", "c"].into_iter().enumerate() {
        cx.simulate_input(key);
        works(n, cx);
    }
    assert_eq!(texts(cx), ("abc".into(), String::new()));

    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "がっしょう", None, window, cx);
        });
    });
    works(3, cx);
    // Its part draws it again too: the field is the same, and what is being converted stays.
    invalidate(&root, &view, cx);
    draws(&root, &sent().unwrap(), tree("p、また", &[field("f")]), cx);
    let (composing, focused) = cx.update(|window, cx| {
        let input = input.read(cx);
        (input.is_composing(), input.focus_handle(cx).is_focused(window))
    });
    assert!(composing && focused);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| input.replace_text_in_range(None, "合掌", window, cx));
    });
    works(4, cx);
    assert_eq!(texts(cx), ("abc合掌".into(), String::new()));
}

/// 4rtofl/Gasho.GPUI#846 (3): Esc closes the plugin's view, and the agent goes on.
#[gpui::test]
fn esc_closes_the_view_and_does_not_interrupt_the_agent(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    // With the keys in the message box, and in the view's own field.
    for in_field in [false, true] {
        let view = in_bubble(&root, "p", cx);
        draws(&root, &sent().unwrap(), tree("p", &[field("f")]), cx);
        redraw(&root, cx);
        if in_field {
            let at = control(&view, "field", "f", cx);
            cx.simulate_click(at.center(), Modifiers::none());
            redraw(&root, cx);
        }
        assert!(bubble_open(&root, cx));
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!bubble_open(&root, cx), "in its field: {in_field}");
        assert_eq!(sent().unwrap()["type"], "plugin.view.close");
        assert_eq!(sent(), None, "nothing is interrupted");
        assert_eq!(
            at(&root, cx),
            format!("input {INPUT}"),
            "the message box has the keys again"
        );
    }
}

/// 4rtofl/Gasho.GPUI#846 (4): connected again, the views open are asked for again by the same instance, and their
/// buttons work.
#[gpui::test]
fn the_views_open_are_asked_for_again_as_the_connection_comes_back(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    let first = sent().unwrap();
    draws(&root, &first, tree("p", &[button("押す", "go")]), cx);
    // One is on its way as the connection ends.
    invalidate(&root, &view, cx);
    assert!(sent().is_some());
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
        root.ws_event(ws::Event::Connected, cx);
    });
    let again = sent().unwrap();
    assert_eq!(
        (&again["type"], &again["instance"]),
        (&json!("plugin.view.render"), &first["instance"])
    );
    assert_eq!(sent(), None, "once");
    draws(&root, &again, tree("p", &[button("押す", "go")]), cx);
    redraw(&root, cx);
    let at = control(&view, "button", "go", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    let event = sent().unwrap();
    assert_eq!(
        (&event["type"], &event["event"]["action"]),
        (&json!("plugin.view.event"), &json!("go"))
    );
}

/// 4rtofl/Gasho.GPUI#846 (4): a view its app part could not draw is drawn by its daemon part again once its working
/// server is back, and its buttons work.
#[gpui::test]
fn a_view_its_app_part_could_not_draw_stays_with_its_daemon_part(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let plugin = |components: Value| {
        let mut plugin = a_plugin("p", on_m1());
        plugin["hash"] = json!("h1");
        plugin["manifest"]["wasm"]["app"] = json!("app.wasm");
        plugin["manifest"]["wasm"]["contributes"]["answerSelection"][0]["parts"] = json!(["app", "daemon"]);
        plugin["components"] = components;
        serde_json::from_value(json!([plugin])).unwrap()
    };
    root.update(cx, |root, _| {
        root.live_mut().unwrap().machines.plugins = plugin(json!([]))
    });
    let view = in_bubble(&root, "p", cx);
    let first = sent().unwrap();
    // As its app part comes to be asked first, with nothing drawn yet; none is run here.
    root.update(cx, |root, cx| {
        let component = json!([{"part": "app", "sha256": "b".repeat(64), "size": 10}]);
        root.live_mut().unwrap().machines.plugins = plugin(component);
        let instance = view.read(cx).instance.clone();
        let n = view.update(cx, |view, cx| {
            let sources = vec![Source::App, Source::Daemon("m1".into())];
            view.part_changed(ViewParts::new(sources), None, cx);
            view.tries.files(Some("h1".into()));
            view.ask(false, String::new()).unwrap()
        });
        root.plugin_tree_said(&instance, n, Err("動かせません".into()), cx);
    });
    let by_daemon = sent().unwrap();
    assert_eq!(by_daemon["machine"], "m1");
    draws(&root, &by_daemon, tree("p", &[button("押す", "go")]), cx);

    let connect = |on: bool, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            root.live_mut().unwrap().machines.list[0].connected = on;
            root.plugin_views_changed(cx);
        });
        cx.run_until_parked();
    };
    connect(false, cx);
    let (drawn_by, away) = view.read_with(cx, |view, _| (view.parts.current().cloned(), view.away));
    assert_eq!(drawn_by, None, "not the app part");
    assert!(away, "its tree stays until then");
    connect(true, cx);
    let again = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.render");
    let again = again.expect("its daemon part is asked again");
    assert_eq!(
        (&again["machine"], &again["instance"]),
        (&json!("m1"), &first["instance"])
    );
    draws(&root, &again, tree("p", &[button("押す", "go")]), cx);
    redraw(&root, cx);
    let at = control(&view, "button", "go", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    let event = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.event");
    assert_eq!(event.expect("the button works")["event"]["action"], "go");
}

/// 4rtofl/Gasho.GPUI#846 (5): the view of a session is not asked for on another working server than its own, and says
/// why it cannot be shown.
#[test]
fn a_session_s_view_says_why_its_working_server_cannot_draw_it() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    root.update(cx, |root, _| {
        let live = root.live_mut().unwrap();
        let mut other = live.machines.list[0].clone();
        other.id = "m2".into();
        live.machines.list.push(other);
        let daemon = json!({"m1": {"state": "failed", "error": "落ちました", "wasm": true},
            "m2": {"state": "running", "wasm": true}});
        live.machines.plugins = serde_json::from_value(json!([a_plugin("p", daemon)])).unwrap();
    });
    written.clear();
    let view = in_bubble(&root, "p", cx);
    assert_eq!(sent(), None);
    let why = view.read_with(cx, |view, _| view.trouble.clone()).unwrap();
    assert!(why.contains("落ちました") && why.contains("box"), "{why}");
    // It is asked for as its part runs.
    root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        live.machines.plugins = serde_json::from_value(json!([a_plugin("p", on_m1())])).unwrap();
        root.plugin_views_changed(cx);
    });
    assert_eq!(sent().unwrap()["machine"], "m1");
}

/// 4rtofl/Gasho.GPUI#846 (6): however many times it is told to while it is being drawn, a view is asked for once more.
#[gpui::test]
fn a_view_told_to_be_drawn_again_many_times_is_asked_for_once_more(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    let first = sent().unwrap();
    for _ in 0..5 {
        invalidate(&root, &view, cx);
    }
    assert_eq!(sent(), None, "one at a time");
    draws(&root, &first, tree("1", &[]), cx);
    let second = sent().unwrap();
    assert_eq!(sent(), None);
    draws(&root, &second, tree("2", &[]), cx);
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#846 (7): a view that could not be drawn again keeps its tree, with why under it, and is asked for
/// again by 「もう一度」.
#[test]
fn a_view_that_could_not_be_drawn_again_keeps_its_tree_over_why() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("前の木", &[]), cx);
    invalidate(&root, &view, cx);
    let wire = sent().unwrap();
    written.clear();
    says(
        &root,
        json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "error": "部分が落ちました"}),
        cx,
    );
    redraw(&root, cx);
    // Its lines are the frame before's, laid out no more: the tree is the one it draws.
    let kept = view.read_with(cx, |view, _| format!("{:?}", view.tree));
    assert!(kept.contains("前の木"), "{kept}");
    for shown in ["部分が落ちました", "もう一度"] {
        assert!(written.drew(shown), "{shown}");
    }
    let (of_view, again) = cx.update(|_, cx| {
        let view = view.read(cx);
        (view.scroll.bounds(), view.stops.stop("again", cx).bounds())
    });
    assert!(
        again.top() > of_view.top() + px(8.),
        "under the tree: {again:?} in {of_view:?}"
    );
    cx.update(|window, cx| {
        let again = view.read(cx).stops.get("again", cx);
        window.focus(&again, cx);
    });
    cx.simulate_keystrokes("enter");
    let wire = sent().unwrap();
    written.clear();
    draws(&root, &wire, tree("次の木", &[]), cx);
    redraw(&root, cx);
    assert!(written.drew("次の木") && !written.drew("部分が落ちました"));
}

/// 4rtofl/Gasho.GPUI#846 (8): Tab goes round the view's buttons and fields, and Enter and Space press its buttons.
#[gpui::test]
fn the_keys_alone_reach_and_press_what_is_in_a_view(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    let shown = tree("p", &[button("1", "one"), field("f"), button("2", "two")]);
    draws(&root, &sent().unwrap(), shown.clone(), cx);
    redraw(&root, cx);
    let on = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let view = view.read(cx);
            if view.fields()[0].read(cx).focus_handle(cx).is_focused(window) {
                return "field".to_owned();
            }
            let live = match &root.read(cx).screen {
                Screen::Connected(live) => live,
                _ => panic!("expected connected screen"),
            };
            let of_view = view.stops.focused_id(window).map(|id| id.to_string());
            of_view.unwrap_or_else(|| match live.plugin_views.bubble.focused(window, cx) {
                true => "bubble".into(),
                false => "out of it".into(),
            })
        })
    };
    let mut gone = Vec::new();
    for _ in 0..5 {
        // The first from the message box, which has the keys as the bubble opens.
        tab(&root, cx, false);
        gone.push(on(cx));
    }
    assert_eq!(gone, ["bubble", "button-k:one", "field", "button-k:two", "bubble"]);
    for (keys, press, action) in [("tab", "enter", "one"), ("shift-tab shift-tab", "space", "two")] {
        cx.simulate_keystrokes(keys);
        redraw(&root, cx);
        assert_eq!(on(cx), format!("button-k:{action}"));
        cx.simulate_keystrokes(press);
        let event = sent().unwrap();
        assert_eq!(event["event"]["action"], action, "{press}");
        redraw(&root, cx);
        assert_eq!(on(cx), format!("button-k:{action}"), "it keeps the keys meanwhile");
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": []}),
            cx,
        );
        draws(&root, &sent().unwrap(), shown.clone(), cx);
        redraw(&root, cx);
    }
    // The button with the keys is gone from its new tree: they stay in the view.
    invalidate(&root, &view, cx);
    draws(&root, &sent().unwrap(), tree("p", &[field("f")]), cx);
    redraw(&root, cx);
    assert!(cx.update(|window, cx| view.read(cx).focus.contains_focused(window, cx)));
}

/// 4rtofl/Gasho.GPUI#846 (8): the keys alone open a view from the menu of the text picked, go on into it, and close it
/// by its 「×」, after which the message box has them.
#[gpui::test]
fn the_keys_alone_open_a_view_from_the_menu_and_close_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    root.update(cx, |root, cx| {
        let item = item(root, "p");
        root.show_menu(vec![item], of_s1(), point(px(500.), px(200.)), cx);
    });
    redraw(&root, cx);
    tab(&root, cx, false);
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(bubble_open(&root, cx));
    draws(&root, &sent().unwrap(), tree("p", &[button("押す", "go")]), cx);
    redraw(&root, cx);
    cx.simulate_keystrokes("tab");
    redraw(&root, cx);
    cx.simulate_keystrokes("tab");
    redraw(&root, cx);
    cx.simulate_keystrokes("space");
    assert_eq!(sent().unwrap()["event"]["action"], "go");
    cx.simulate_keystrokes("shift-tab");
    redraw(&root, cx);
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(!bubble_open(&root, cx));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
    assert_eq!(at(&root, cx), format!("input {INPUT}"));
}

/// 4rtofl/Gasho.GPUI#846 (9): a button pressed again before the first press is answered sends one event.
#[gpui::test]
fn a_button_pressed_twice_sends_one_event_until_it_is_answered(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    let shown = tree("p", &[button("押す", "go")]);
    draws(&root, &sent().unwrap(), shown.clone(), cx);
    redraw(&root, cx);
    let at = control(&view, "button", "go", cx).center();
    let click = |cx: &mut VisualTestContext| {
        cx.simulate_click(at, Modifiers::none());
        redraw(&root, cx);
    };
    click(cx);
    click(cx);
    let event = sent().unwrap();
    assert_eq!(
        (&event["type"], &event["sessionId"]),
        (&json!("plugin.view.event"), &json!("s1"))
    );
    assert_eq!(sent(), None);
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": []}),
        cx,
    );
    draws(&root, &sent().unwrap(), shown, cx);
    redraw(&root, cx);
    click(cx);
    assert_eq!(sent().unwrap()["type"], "plugin.view.event");
}

/// A button pressed twice, its view smaller by the second press, which is then over the conversation: the view stays
/// open. A press of the conversation alone closes it.
#[gpui::test]
fn the_rest_of_a_button_s_presses_does_not_close_its_view(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[]), cx);
    redraw(&root, cx);
    let bubble = cx.debug_bounds("plugin-view").expect("the bubble");
    let beside = point(bubble.left() + px(20.), bubble.bottom() + px(20.));
    let press = |click_count: usize, cx: &mut VisualTestContext| {
        cx.simulate_event(gpui::MouseDownEvent {
            button: gpui::MouseButton::Left,
            position: beside,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            button: gpui::MouseButton::Left,
            position: beside,
            modifiers: Modifiers::none(),
            click_count,
        });
        redraw(&root, cx);
    };
    press(2, cx);
    press(3, cx);
    assert!(bubble_open(&root, cx));
    assert_eq!(sent(), None);
    press(1, cx);
    assert!(!bubble_open(&root, cx));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.Epic#1260: the bubble, drawn over the Viewer, would hide it and be left there by Esc.
#[gpui::test]
fn the_bubble_closes_as_the_viewer_opens(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[]), cx);
    redraw(&root, cx);
    assert!(bubble_open(&root, cx));
    // Too large to be read, which no gasho-hub is asked for.
    let size = Some(u64::MAX);
    root.update(cx, |root, cx| {
        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), size, cx)
    });
    cx.run_until_parked();
    redraw(&root, cx);
    assert!(cx.debug_bounds("file-viewer").is_some());
    assert!(!bubble_open(&root, cx));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.Epic#1260: the Viewer opens by itself once gasho-hub has told of a file the panel cannot show, by when
/// the person may be at a plugin's view: neither closed with what is in it, nor left without the keys. What was open
/// before the file was pressed, with nothing written in it, gives way to the Viewer.
#[gpui::test]
fn the_viewer_does_not_open_by_itself_over_a_view_in_use(app: &mut TestAppContext) {
    fn pressed(root: &mut Root, hub: &Server, cx: &mut Context<Root>) {
        root.connection.move_for_test(hub.url.clone());
        root.open_file("a.zip".into(), cx);
        let file = json!({"path": "a.zip", "size": 2, "mtime": 1, "binary": true, "writable": true});
        root.panel_file_received(serde_json::from_value(file).unwrap(), cx);
    }
    // Too large to be read, which the Viewer says at once.
    let hub = Server::start(|_| Reply::json(200, "").header("content-length", "62914560"));
    let (root, cx, sent) = window(app);
    root.update(cx, |root, cx| {
        let item = item(root, "p");
        root.show_menu(vec![item], of_s1(), point(px(500.), px(200.)), cx);
        pressed(root, &hub, cx);
    });
    hub_answered(&root, cx);
    redraw(&root, cx);
    assert!(cx.debug_bounds("file-viewer").is_some());
    let menu_open = root.update(cx, |root, cx| {
        root.close_panel(cx);
        root.close_viewer(cx);
        root.close_bubble(cx)
    });
    assert!(!menu_open);
    redraw(&root, cx);

    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[field("f")]), cx);
    let input = view.read_with(cx, |view, _| view.fields()[0].clone());
    for written in [true, false] {
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                if written {
                    input.replace_text_in_range(None, "書きかけ", window, cx);
                } else {
                    input.set_text("", cx);
                }
            });
        });
        cx.run_until_parked();
        root.update(cx, |root, cx| pressed(root, &hub, cx));
        hub_answered(&root, cx);
        redraw(&root, cx);
        assert_eq!(cx.debug_bounds("file-viewer").is_some(), !written, "written: {written}");
        assert_eq!(bubble_open(&root, cx), written, "written: {written}");
        root.update(cx, |root, cx| {
            root.close_panel(cx);
            root.close_viewer(cx);
        });
        redraw(&root, cx);
    }

    let view = opened(&root, "q", cx);
    let wire = std::iter::from_fn(&sent).last().unwrap();
    draws(&root, &wire, tree("q", &[field("f")]), cx);
    place(&root, &view, cx);
    for typed in [true, false] {
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.close_panel(cx);
                pressed(root, &hub, cx);
                if typed {
                    let input = view.read(cx).fields()[0].clone();
                    input.update(cx, |input, cx| {
                        input.replace_text_in_range(None, "書きかけ", window, cx)
                    });
                }
            });
        });
        hub_answered(&root, cx);
        redraw(&root, cx);
        assert_eq!(cx.debug_bounds("file-viewer").is_none(), typed, "typed: {typed}");
    }
}

/// 4rtofl/Gasho.Epic#1260: Esc closes the Viewer, and kept down, as it is easily, stops nothing under it. macOS and X11
/// have it told of as pressed again and again.
#[gpui::test]
fn the_esc_that_closes_the_viewer_does_not_interrupt_the_agent_until_it_is_let_go_of(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let input = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| {
        window.activate_window();
        window.focus(&input, cx);
    });
    redraw(&root, cx);
    let view = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            root.live_mut().unwrap().detail.as_mut().unwrap().interrupting = None;
            // Too large to be read, which no gasho-hub is asked for.
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
        });
        cx.run_until_parked();
        redraw(&root, cx);
        assert!(cx.debug_bounds("file-viewer").is_some());
    };
    view(cx);
    let escape = || Keystroke::parse("escape").unwrap();
    let down = |cx: &mut VisualTestContext, is_held| {
        cx.simulate_event(KeyDownEvent {
            keystroke: escape(),
            is_held,
            prefer_character_input: false,
        });
        redraw(&root, cx);
    };
    down(cx, false);
    assert!(cx.debug_bounds("file-viewer").is_none());
    assert_eq!(at(&root, cx), format!("input {INPUT}"));
    for is_held in [true, false] {
        down(cx, is_held);
        assert_eq!(sent(), None, "held: {is_held}");
    }
    cx.simulate_event(KeyUpEvent { keystroke: escape() });
    down(cx, false);
    assert_eq!(sent().unwrap()["type"], "session.interrupt");

    // macOS does not tell of a key let go of while ⌘ is down.
    for next in ["escape", "cmd-escape"] {
        view(cx);
        cx.simulate_keystrokes("cmd-escape");
        redraw(&root, cx);
        assert!(cx.debug_bounds("file-viewer").is_none());
        cx.simulate_keystrokes(next);
        redraw(&root, cx);
        assert_eq!(sent().unwrap()["type"], "session.interrupt", "{next}");
    }
    view(cx);
    down(cx, false);
    cx.simulate_modifiers_change(Modifiers::command());
    cx.simulate_modifiers_change(Modifiers::none());
    down(cx, false);
    assert_eq!(sent().unwrap()["type"], "session.interrupt", "let go of under ⌘");
}

/// 4rtofl/Gasho.GPUI#846 (10): the bubble of a session closes as another is gone to.
#[gpui::test]
fn the_bubble_closes_as_another_session_is_gone_to(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    root.update(cx, |root, _| {
        let sessions = &mut root.live_mut().unwrap().machines.list[0].sessions;
        let other = SessionInfo {
            session_id: "s2".into(),
            ..sessions[0].clone()
        };
        sessions.push(other);
    });
    in_bubble(&root, "p", cx);
    let first = sent().unwrap();
    assert!(bubble_open(&root, cx));
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    cx.run_until_parked();
    assert!(!bubble_open(&root, cx));
    let close = sent().unwrap();
    assert_eq!(
        (&close["type"], &close["instance"]),
        (&json!("plugin.view.close"), &first["instance"])
    );

    // So does it as another screen is.
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    cx.run_until_parked();
    in_bubble(&root, "p", cx);
    assert!(bubble_open(&root, cx));
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    cx.run_until_parked();
    assert!(!bubble_open(&root, cx));
}

/// Asked for again by its place, a view is the one open already; another's of other arguments.
#[gpui::test]
fn a_view_is_opened_once_for_what_it_is_for(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = opened(&root, "p", cx);
    let wire = sent().unwrap();
    assert_eq!(
        (&wire["view"]["sessionId"], &wire["view"]["id"]),
        (&json!("s1"), &json!("v"))
    );
    draws(&root, &wire, tree("p", &[]), cx);
    assert_eq!(opened(&root, "p", cx), view);
    assert_eq!(sent(), None);
    let other = root.update(cx, |root, cx| {
        let open = ViewOpen {
            params: [("n".to_owned(), "1".to_owned())].into(),
            ..of_s1()
        };
        let item = item(root, "p");
        root.open_plugin_view(&item, open, cx).unwrap()
    });
    assert_ne!(other, view);
    assert_eq!(sent().unwrap()["view"]["params"], json!({"n": "1"}));
}

// The same question answered by the keys (4rtofl/Gasho.GPUI#1130): Esc leaves it, and so does Enter as it opens, on its
// 「やめる」. Its yes is taken once it has shown for a while, and closes it.
#[gpui::test]
fn the_question_of_a_button_is_answered_by_the_keys(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[]), cx);
    let shown = json!({"key": "b1", "part": {"tag": "button", "val": {"label": "消す", "style": "danger", "icon": null,
        "disabled": false, "action": "remove", "confirm": "本当に消しますか？"}}});
    shows(&root, &view, &sent, tree("p", &[shown]), cx);
    let asks = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            matches!(root.live_mut().unwrap().dialog(cx), Some(Dialog::PluginButton(_)))
        })
    };
    for left in ["escape", "enter"] {
        click(&root, control(&view, "button", "b1", cx), cx);
        redraw(&root, cx);
        assert!(asks(cx));
        cx.simulate_keystrokes(left);
        redraw(&root, cx);
        assert!(!asks(cx), "{left}");
        assert_eq!(sent(), None, "{left}");
    }
    click(&root, control(&view, "button", "b1", cx), cx);
    redraw(&root, cx);
    cx.simulate_keystrokes("tab enter");
    redraw(&root, cx);
    assert!(asks(cx), "it takes no yes yet");
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(!asks(cx));
    assert_eq!(
        sent().expect("sent as the person says yes")["event"]["action"],
        "remove"
    );
}

/// What a handler asks of the screen is done on it, and its view is drawn again.
#[test]
fn a_handler_s_toast_shows_for_a_while() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[button("押す", "go")]), cx);
    let event = json!({"action": "go", "key": null, "value": {"tag": "none"}});
    view.update(cx, |view, cx| view.press("go", event, cx));
    let wire = sent().unwrap();
    written.clear();
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"],
            "screen": [{"type": "toast", "message": "保存しました"}, {"type": "copy-text", "text": "写し"}]}),
        cx,
    );
    assert!(written.drew("保存しました"));
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("写し")
    );
    assert_eq!(sent().unwrap()["type"], "plugin.view.render");
    cx.executor().advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    written.clear();
    redraw(&root, cx);
    assert!(!written.drew("保存しました"));
}

// 4rtofl/Gasho.GPUI#809 (4): a button with `confirm` asks first, as gasho-web's `ButtonPart`: the button's label over the
// text of its `confirm`, its lines kept, and 「やめる」 beside a button that says the label again (「確かめる」 and 「続ける」
// for a button with none). Its event goes to the view's part once when the person says yes, and not when they cancel,
// nor once the view they were asked of has closed.
#[test]
fn a_button_s_event_is_sent_once_the_person_says_yes_to_its_confirm() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), tree("p", &[]), cx);
    let event = json!({"action": "remove", "key": "b1", "value": {"tag": "none"}});
    let ask = |label: &str, cx: &mut VisualTestContext| {
        let shown = json!({"key": "b1", "part": {"tag": "button", "val": {"label": label, "style": "danger", "icon": null,
            "disabled": false, "action": "remove", "confirm": "本当に消しますか？\n元には戻せません。"}}});
        shows(&root, &view, &sent, tree("p", &[shown]), cx);
        // Before: gpui draws the window as the update ends, and reuses the lines of the frame before after that.
        written.clear();
        click(&root, control(&view, "button", "b1", cx), cx);
        assert!(
            root.update(cx, |root, cx| matches!(
                root.live_mut().unwrap().dialog(cx),
                Some(Dialog::PluginButton(_))
            )),
            "it asks first"
        );
    };

    ask("消す", cx);
    for drawn in ["消す", "本当に消しますか？", "元には戻せません。", "やめる"] {
        assert!(written.drew(drawn), "{drawn}");
    }
    assert!(
        !written.drew("確かめる") && !written.drew("続ける"),
        "the label is the button's"
    );
    assert_eq!(sent(), None, "nothing is sent before the answer");
    root.update(cx, |root, cx| root.close_modal(cx));
    assert_eq!(sent(), None, "cancelled");

    ask("", cx);
    for drawn in ["確かめる", "続ける", "やめる"] {
        assert!(written.drew(drawn), "{drawn}, of a button with no label");
    }
    root.update(cx, |root, cx| root.plugin_button_yes(cx));
    assert_eq!(
        sent(),
        None,
        "a yes that comes with the question is of what was there before"
    );
    cx.executor().advance_clock(Duration::from_millis(500));
    root.update(cx, |root, cx| root.plugin_button_yes(cx));
    assert!(
        root.update(cx, |root, cx| root.live_mut().unwrap().dialog(cx).is_none()),
        "the dialog closes"
    );
    let wire = sent().expect("sent as the person says yes");
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    assert_eq!((&wire["instance"], &wire["event"]), (&json!(instance), &event));
    assert_eq!(sent(), None, "once");
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []}),
        cx,
    );
    draws(&root, &sent().unwrap(), tree("p", &[]), cx);

    ask("消す", cx);
    cx.executor().advance_clock(Duration::from_millis(500));
    root.update(cx, |root, cx| {
        root.close_bubble(cx);
        root.plugin_button_yes(cx);
    });
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
    assert_eq!(sent(), None, "not to a view that is gone");
}

/// What is written in any of the views open is seen, for the app not to end over it. It goes with its field
/// (`ViewState::follow`), which comes back as its part has it.
#[gpui::test]
fn what_is_written_in_any_of_the_views_is_seen(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let views = ["p", "q"].map(|plugin| {
        let view = opened(&root, plugin, cx);
        draws(&root, &sent().unwrap(), tree(plugin, &[field("f")]), cx);
        view
    });
    let written =
        |cx: &mut VisualTestContext| root.update(cx, |root, cx| root.live_mut().unwrap().plugin_views.written(cx));
    assert!(!written(cx));
    let write = |cx: &mut VisualTestContext| {
        let input = views[1].read_with(cx, |view, _| view.fields()[0].clone());
        // Typed, which the view hears of, as it does not of a text set.
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, "書きかけ", window, cx)
            });
        });
        cx.run_until_parked();
    };
    write(cx);
    assert!(written(cx));

    for fields in [Vec::new(), vec![field("f")]] {
        invalidate(&root, &views[1], cx);
        draws(&root, &sent().unwrap(), tree("q", &fields), cx);
    }
    assert!(!written(cx), "it went with its field");
    write(cx);
    assert!(written(cx));
    let instance = views[1].read_with(cx, |view, _| view.instance.clone());
    root.update(cx, |root, cx| root.close_plugin_view(&instance, cx));
    assert!(!written(cx), "the view is closed");
}

/// For the tests of what else looks at the views.
impl Root {
    /// Draws `tree` in the view open, or in one opened for it, as a part's answer.
    pub(in crate::ui) fn show_view_for_test(&mut self, tree: Value, cx: &mut Context<Self>) {
        const INSTANCE: &str = "test";
        let live = self.live_mut().expect("connected");
        let view = match live.plugin_views.get(INSTANCE).cloned() {
            Some(view) => view,
            None => {
                let item = Contributed {
                    plugin: "p".into(),
                    contribution: serde_json::from_value(json!({"id": "v"})).unwrap(),
                    place_part: PartKind::Daemon,
                };
                let open = ViewOpen::default();
                let key = ViewKey::new("p", &open);
                let app = (self.agent.clone(), cx.weak_entity(), self.terminal_controller.clone());
                let view = cx.new(|cx| PluginView::new(INSTANCE.into(), key, "P".into(), item, open, app, cx));
                let said = cx.subscribe(&view, Self::plugin_view_said);
                let heads = cx.observe(&view, |_, _, _| {});
                let held = Held {
                    view: view.clone(),
                    fields: Vec::new(),
                    embeds: embeds::Held::default(),
                    _said: said,
                    _heads: heads,
                };
                self.live_mut().unwrap().plugin_views.open.insert(INSTANCE.into(), held);
                view
            }
        };
        let n = view
            .update(cx, |view, _| view.ask(false, String::new()))
            .expect("no render on its way");
        self.plugin_tree_said(INSTANCE, n, Ok((tree, 1)), cx);
    }

    /// The input of the field `key` of the view [`Self::show_view_for_test`] opened.
    pub(in crate::ui) fn view_input_for_test(&self, key: &str, cx: &App) -> Entity<TextInput> {
        let views = self.plugin_views().expect("connected");
        views.get("test").expect("a view is open").read(cx).field_for_test(key)
    }
}

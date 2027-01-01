// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The settings in a dialog, by what 4rtofl/Gasho.GPUI#895 asks of them, in its order: a test named `cN_…` is of its
//! condition N.

use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::i18n::{ENGLISH, JAPANESE, use_language_on_this_thread};
use gpui::{
    Bounds, Entity, EntityInputHandler as _, Focusable as _, Modifiers, MouseButton, NavigationDirection, Pixels,
    TestAppContext, TestDispatcher, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use crate::ui::anim::set_motion_reduced;
use crate::ui::detail::layer_tests::Written;
use crate::ui::focus_ring::focus_visible;
use crate::ui::parts::painted_boxes;
use crate::ui::scrollbar::{out_of_panel, thumbs_on};
use crate::ui::settings::{Category, SettingsField};
use crate::ui::tab_stops::session_tests::{self, hub, session};
use crate::ui::theme::{PRIMARY, RADIUS_2XL, to_hex};
use crate::ui::trail::Way;
use crate::ui::{INPUT, Root, Route, Screen, SidePanel, touch, ws};

/// What gasho-hub is sent as a default is picked.
const DEFAULTS: &[&str] = &[
    "defaultAgent.set",
    "defaultModel.set",
    "defaultEffort.set",
    "agentDefault.set",
];

/// A working server that runs s1 and s2 and starts Claude Code and Codex. Of their models, the price of Haiku is not
/// known (Claude Code does not say what the alias runs on), nor that of a Codex model no table has.
fn machine() -> Value {
    let session = |id: &str| json!({"sessionId": id, "cwd": "/repo", "status": "idle", "managed": true});
    json!({
        "id": "m1", "name": "box", "connected": true,
        "modelCatalog": [
            {"value": "default", "resolvedModel": "claude-opus-5-6", "displayName": "Default (recommended)"},
            {"value": "opus", "resolvedModel": "claude-opus-5-6", "displayName": "Opus 5.6"},
            {"value": "haiku", "displayName": "Haiku"}
        ],
        "agents": {"codex": {"canLaunch": true, "status": "available", "models": [
            {"id": "gpt-6.2-sol", "name": "GPT-6.2 Sol", "efforts": ["low", "high"]},
            {"id": "gpt-unpriced", "name": "Nameless", "efforts": ["low", "high"]}
        ]}},
        "sessions": [session("s1"), session("s2")]
    })
}

/// The window on s1, 1400 × 900, gasho-hub keeping `server`.
fn window(app: &mut TestAppContext, server: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.server = Some(serde_json::from_value(server).expect("a server"));
        live.machines.list = serde_json::from_value(json!([machine()])).expect("a machine");
        live.machines.received = false;
        root.sync_forms(cx);
    });
    cx.update(|_, cx| set_motion_reduced(cx, true));
    settle(&root, cx);
    (root, cx)
}

/// A gasho-hub that keeps the defaults, with none picked but the agent, as it is at first.
fn unset() -> Value {
    json!({"version": "1.0.0", "defaultAgent": "claude", "agentDefaults": {}, "headings": []})
}

/// The window drawn until what opens is in its place.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        session_tests::redraw(root, cx);
    }
}

fn press_and_let_go(root: &Entity<Root>, cx: &mut VisualTestContext, key: &'static str) {
    session_tests::press_and_let_go(root, cx, key);
    settle(root, cx);
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.go(Route::Settings, cx));
    settle(root, cx);
}

/// The settings open at the agents' defaults.
fn open_defaults(root: &Entity<Root>, cx: &mut VisualTestContext) {
    open(root, cx);
    press(root, cx, "settings-category:既定");
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    drawn(cx, selector).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let center = at(cx, selector).center();
    cx.simulate_click(center, Modifiers::none());
    settle(root, cx);
}

fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Route {
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.route.clone()
    })
}

fn on(session_id: &str) -> Route {
    Route::Session {
        machine: "m1".into(),
        session_id: session_id.into(),
    }
}

/// Whether the settings are over the screen: drawn, and holding the keys of the window.
fn is_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    let (shown, held) = (
        drawn(cx, "settings-modal").is_some(),
        root.read_with(cx, |root, cx| root.modal_open(cx)),
    );
    assert_eq!(shown, held, "drawn, and holding the keys");
    shown
}

fn type_in_search(root: &Entity<Root>, cx: &mut VisualTestContext, query: &str) {
    root.update(cx, |root, cx| root.set_settings_field(SettingsField::Query, query, cx));
    settle(root, cx);
}

/// `message` without the id it is answered by.
fn told(mut message: Value) -> Value {
    message.as_object_mut().expect("a message").remove("requestId");
    message
}

/// gasho-hub's answer `result` to `message`.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, message: &Value, result: Value) {
    let id = message["requestId"].as_str().expect("its id").to_owned();
    let result = serde_json::from_value(result).expect("a result");
    root.update(cx, |root, cx| root.settings_result(&id, &result, cx));
    settle(root, cx);
}

#[gpui::test]
fn c1_on_a_wide_window_they_open_over_the_screen_the_categories_beside_what_they_hold(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let tab = at(cx, "tab-label-s1");
    assert!(!is_open(&root, cx));
    open(&root, cx);
    assert!(is_open(&root, cx));
    assert_eq!(route(&root, cx), on("s1"), "the screen stays");
    assert_eq!(at(cx, "tab-label-s1"), tab, "behind them, where it was");

    let modal = at(cx, "settings-modal");
    assert_eq!(modal.size, size(px(960.), px(736.)));
    assert_eq!(modal.center(), point(px(700.), px(450.)));
    let (list, page) = (at(cx, "settings-modal-categories"), at(cx, "settings-modal-page"));
    assert!(list.right() <= page.left(), "{list:?} beside {page:?}");
    for name in ["表示", "言語", "通知", "既定", "バージョン"] {
        let row = at(cx, &format!("settings-category:{name}"));
        assert!(row.left() >= list.left() && row.right() <= list.right(), "{name}");
    }
    assert!(at(cx, "settings-category:表示").bottom() < at(cx, "settings-category:言語").top());
    assert!(at(cx, "settings-category:言語").bottom() < at(cx, "settings-category:通知").top());
    assert!(at(cx, "settings-modal-close").left() >= page.left());

    // A window they do not fit in: as large as it leaves.
    cx.simulate_resize(size(px(800.), px(500.)));
    settle(&root, cx);
    let modal = at(cx, "settings-modal");
    assert!(modal.left() > px(0.) && modal.right() < px(800.), "{modal:?}");
    assert!(modal.top() > px(0.) && modal.bottom() < px(500.), "{modal:?}");
}

#[gpui::test]
fn c1_on_a_narrow_window_the_categories_fill_it_and_one_picked_goes_back_to_them(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    cx.simulate_resize(size(px(600.), px(900.)));
    settle(&root, cx);
    open(&root, cx);
    assert!(is_open(&root, cx));
    assert_eq!(route(&root, cx), on("s1"));
    assert_eq!(
        at(cx, "settings-modal"),
        Bounds::new(point(px(0.), px(0.)), size(px(600.), px(900.)))
    );
    at(cx, "settings-category:表示");
    assert!(drawn(cx, "settings-modal-page").is_none());

    press(&root, cx, "settings-category:既定");
    at(cx, "settings-modal-page");
    assert!(drawn(cx, "settings-category:表示").is_none(), "in the list's place");
    press(&root, cx, "settings-to-list");
    at(cx, "settings-category:表示");
    assert!(drawn(cx, "settings-modal-page").is_none());
    assert!(is_open(&root, cx));
}

#[gpui::test]
fn c1_on_a_device_used_by_touch_they_fill_the_window_however_wide(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    touch::set_for_test(true);
    settle(&root, cx);
    open(&root, cx);
    let modal = at(cx, "settings-modal");
    assert_eq!(modal.size, size(px(1400.), px(900.)));
    at(cx, "settings-category:表示");
    assert!(drawn(cx, "settings-modal-page").is_none(), "the categories first");
    touch::set_for_test(false);
}

// 4rtofl/Gasho.Epic#2040. The other heading (`AGENTS_HEADING`) is over the categories of each agent, which the dialog
// lists as one, 「既定」.
#[test]
fn the_heading_over_the_categories_is_in_the_language_picked() {
    for (language, heading) in [(&JAPANESE, "エージェント"), (&ENGLISH, "Agents")] {
        let written = Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app, unset());
        use_language_on_this_thread(language);
        written.clear();
        open(&root, cx);
        assert!(!written.says("settings-agents"), "the id of a text in {}", language.tag);
        assert!(written.drew(heading), "{heading} in {}", language.tag);
    }
    use_language_on_this_thread(&JAPANESE);
}

/// One way to close them.
type Close = fn(&Entity<Root>, &mut VisualTestContext);

#[gpui::test]
fn c2_esc_a_press_outside_and_the_close_button_go_back_to_the_screen_they_were_opened_from(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    root.update(cx, |root, cx| root.set_value(INPUT, "書きかけ", cx));
    let close: [(&str, Close); 3] = [
        ("Esc", |root, cx| press_and_let_go(root, cx, "escape")),
        ("a press outside", |root, cx| {
            cx.simulate_click(point(px(20.), px(450.)), Modifiers::none());
            settle(root, cx);
        }),
        ("the close button", |root, cx| press(root, cx, "settings-modal-close")),
    ];
    for (how, close) in close {
        open(&root, cx);
        press(&root, cx, "settings-category:通知");
        press(&root, cx, "settings-category:既定");
        assert!(is_open(&root, cx), "a press inside leaves them open");
        close(&root, cx);
        assert!(!is_open(&root, cx), "{how}");
        assert_eq!(route(&root, cx), on("s1"), "{how}");
        let (written, focused) = cx.update(|window, cx| {
            let root = root.read(cx);
            (root.value(INPUT, cx), root.focus(INPUT, cx).is_focused(window))
        });
        assert_eq!(written, "書きかけ", "{how}");
        assert!(focused, "{how}: the keys go back to the message box");
    }
}

#[gpui::test]
fn c3_what_is_picked_in_the_defaults_is_sent_to_gasho_hub(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    let done = json!({"ok": true});

    press(&root, cx, "default-agent-tab-codex");
    assert_eq!(told(sent()), json!({"type": "defaultAgent.set", "agent": "codex"}));

    press(&root, cx, "claude-model");
    press(&root, cx, "claude-model-option-opus");
    assert_eq!(told(sent()), json!({"type": "defaultModel.set", "model": "opus"}));
    press(&root, cx, "claude-effort-tab-high");
    assert_eq!(told(sent()), json!({"type": "defaultEffort.set", "effort": "high"}));

    press(&root, cx, "codex-model");
    press(&root, cx, "codex-model-option-gpt-6.2-sol");
    let model = sent();
    answer(&root, cx, &model, done);
    let of_codex = |field: &str, value: &str| json!({"type": "agentDefault.set", "agent": "codex", "field": field, "value": value});
    assert_eq!(told(model), of_codex("model", "gpt-6.2-sol"));
    press(&root, cx, "codex-effort-tab-low");
    assert_eq!(told(sent()), of_codex("effort", "low"));
}

#[gpui::test]
fn c3_the_keys_pick_a_model_and_an_effort(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    let to = |cx: &mut VisualTestContext, stop: &'static str| {
        cx.update(|window, cx| {
            let focus = root.read(cx).settings_page(cx).stops.get(stop, cx);
            window.focus(&focus, cx);
        });
        settle(&root, cx);
    };
    to(cx, "claude-model");
    for key in ["enter", "down", "enter"] {
        press_and_let_go(&root, cx, key);
    }
    assert_eq!(told(sent()), json!({"type": "defaultModel.set", "model": "haiku"}));
    assert!(drawn(cx, "claude-model-list").is_none());

    // None is picked: the keys come to the tabs all the same.
    to(cx, "claude-effort-tabs");
    press_and_let_go(&root, cx, "right");
    assert_eq!(told(sent()), json!({"type": "defaultEffort.set", "effort": "low"}));
}

/// The working server's list of Claude Code's models come anew with `models` alone, by their aliases.
fn list_models(root: &Entity<Root>, cx: &mut VisualTestContext, models: &[&str]) {
    let mut machine = machine();
    machine["modelCatalog"] = models
        .iter()
        .map(|model| json!({"value": model, "displayName": model}))
        .collect();
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        cx.notify();
    });
}

#[gpui::test]
fn c3_enter_picks_the_model_lit_though_its_place_changed_as_the_list_came_anew(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    press(&root, cx, "claude-model");
    press_and_let_go(&root, cx, "home");
    list_models(&root, cx, &["sonnet", "opus", "haiku"]);
    press_and_let_go(&root, cx, "enter");
    assert_eq!(told(sent()), json!({"type": "defaultModel.set", "model": "opus"}));
}

#[gpui::test]
fn c3_enter_picks_nothing_once_the_model_lit_is_gone(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    press(&root, cx, "claude-model");
    press_and_let_go(&root, cx, "home");
    list_models(&root, cx, &["sonnet", "haiku"]);
    press_and_let_go(&root, cx, "enter");
    at(cx, "claude-model-list");

    // The keys go on from none lit, and what they pick is the first that gasho-hub is told.
    for key in ["down", "down", "enter"] {
        press_and_let_go(&root, cx, key);
    }
    assert_eq!(told(sent()), json!({"type": "defaultModel.set", "model": "haiku"}));
}

#[gpui::test]
fn c3_a_press_let_go_on_another_model_as_the_list_came_anew_picks_nothing(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    press(&root, cx, "claude-model");
    let opus = at(cx, "claude-model-option-opus").center();
    cx.simulate_mouse_down(opus, MouseButton::Left, Modifiers::none());
    list_models(&root, cx, &["sonnet", "opus", "haiku"]);
    settle(&root, cx);
    cx.simulate_mouse_up(opus, MouseButton::Left, Modifiers::none());
    settle(&root, cx);
    at(cx, "claude-model-list");
    press(&root, cx, "claude-model-option-haiku");
    assert_eq!(told(sent()), json!({"type": "defaultModel.set", "model": "haiku"}));
}

#[gpui::test]
fn c4_the_names_of_the_agents_and_of_their_models_find_the_defaults(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open(&root, cx);
    for query in ["Codex", "claude code", "Nameless", "opus", "ＧＰＴ－6.2", "Effort"] {
        type_in_search(&root, cx, query);
        at(cx, "settings-category:既定");
        assert!(drawn(cx, "settings-category:表示").is_none(), "{query}");
    }
    type_in_search(&root, cx, "ベル");
    assert!(drawn(cx, "settings-category:既定").is_none());
}

#[gpui::test]
fn c4_wherever_an_agent_s_category_is_asked_for_the_defaults_open(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    for category in [Category::Claude, Category::Codex, Category::Antigravity, Category::Qwen] {
        root.update(cx, |root, cx| {
            root.go(Route::Settings, cx);
            root.change_settings(cx, |settings| settings.nav.show(category));
        });
        settle(&root, cx);
        for section in ["default-agent-tabs", "claude-defaults", "codex-defaults"] {
            at(cx, section);
        }
        assert!(drawn(cx, "antigravity-defaults").is_none(), "started nowhere");
        press_and_let_go(&root, cx, "escape");
    }
}

#[gpui::test]
fn c5_esc_closes_the_list_of_the_models_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    for width in [1400., 600.] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        open_defaults(&root, cx);
        press(&root, cx, "claude-model");
        at(cx, "claude-model-list");
        press_and_let_go(&root, cx, "escape");
        assert!(drawn(cx, "claude-model-list").is_none(), "{width}");
        assert!(is_open(&root, cx), "{width}");
        at(cx, "claude-defaults");
        press_and_let_go(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{width}");
    }
}

#[gpui::test]
fn c5_a_press_outside_the_list_of_the_models_closes_it_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    press(&root, cx, "claude-model");
    at(cx, "claude-model-list");
    cx.simulate_click(point(px(20.), px(450.)), Modifiers::none());
    settle(&root, cx);
    assert!(drawn(cx, "claude-model-list").is_none());
    assert!(is_open(&root, cx));
}

#[gpui::test]
fn c6_a_model_shows_its_price_where_it_is_known(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    press(&root, cx, "claude-model");
    at(cx, "claude-model-price-opus:入力 $4・出力 $20");
    at(cx, "claude-model-option-haiku");
    assert!(!priced(cx, "claude", "haiku"));
    press_and_let_go(&root, cx, "escape");

    press(&root, cx, "codex-model");
    at(cx, "codex-model-price-gpt-6.2-sol:入力 $2・出力 $10");
    at(cx, "codex-model-option-gpt-unpriced");
    assert!(!priced(cx, "codex", "gpt-unpriced"));
}

/// Whether the row of `agent`'s model `model` has a price, whatever it is.
fn priced(cx: &mut VisualTestContext, agent: &str, model: &str) -> bool {
    drawn(cx, &format!("{agent}-model-price-{model}")).is_some()
}

#[gpui::test]
fn c7_nothing_picked_is_shown_as_nothing_picked_and_not_offered(app: &mut TestAppContext) {
    // gasho-hub also has 「既定」 as one picked where it was before.
    let kept = json!({"version": "1.0.0", "defaultAgent": "claude", "defaultModel": "default", "agentDefaults": {}});
    for server in [unset(), kept] {
        let (root, cx) = window(app, server);
        let sent = hub(&root, cx, DEFAULTS);
        open_defaults(&root, cx);
        for agent in ["claude", "codex"] {
            at(cx, &format!("{agent}-model:モデルを選ぶ"));
            assert_eq!(picked_tabs(cx, &format!("{agent}-effort-bar")), 0, "{agent}");
            press(&root, cx, &format!("{agent}-model"));
            at(cx, &format!("{agent}-model-list"));
            assert!(drawn(cx, &format!("{agent}-model-option-default")).is_none(), "{agent}");
            press_and_let_go(&root, cx, "escape");
        }
        // The first of the tabs is an effort level, and nothing was sent before it was picked.
        let bar = at(cx, "claude-effort-bar");
        cx.simulate_click(point(bar.left() + px(15.), bar.center().y), Modifiers::none());
        assert_eq!(told(sent()), json!({"type": "defaultEffort.set", "effort": "low"}));
    }
}

/// How many tabs of the bar `selector` are drawn as picked.
fn picked_tabs(cx: &mut VisualTestContext, selector: &str) -> usize {
    let bar = at(cx, selector);
    let picked = (to_hex(PRIMARY()) << 8) | 0xff;
    painted_boxes(cx)
        .iter()
        .filter(|quad| quad.ground == picked && bar.contains(&quad.bounds.center()))
        .count()
}

#[gpui::test]
fn c7_what_was_picked_is_shown_though_no_list_has_it_now(app: &mut TestAppContext) {
    let server = json!({
        "version": "1.0.0", "defaultAgent": "codex", "defaultModel": "claude-gone-1", "defaultEffort": "high",
        "agentDefaults": {"codex": {"model": "gpt-gone", "effort": "high"}}
    });
    let (root, cx) = window(app, server);
    open_defaults(&root, cx);
    at(cx, "claude-model:claude-gone-1");
    at(cx, "codex-model:gpt-gone");
    at(cx, "codex-problem-0");
    for agent in ["claude", "codex"] {
        assert_eq!(picked_tabs(cx, &format!("{agent}-effort-bar")), 1, "{agent}");
    }
}

// Behind the settings.

#[gpui::test]
fn the_keys_and_buttons_that_go_back_leave_the_screen_behind_them_where_it_is(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    root.update(cx, |root, cx| root.go(on("s2"), cx));
    settle(&root, cx);
    open(&root, cx);
    press_and_let_go(&root, cx, if cfg!(target_os = "macos") { "cmd-[" } else { "alt-left" });
    cx.simulate_mouse_down(
        point(px(20.), px(450.)),
        MouseButton::Navigate(NavigationDirection::Back),
        Modifiers::none(),
    );
    settle(&root, cx);
    assert_eq!(route(&root, cx), on("s2"));
    assert!(is_open(&root, cx));

    // Nor are they a place of their own on the way back.
    press_and_let_go(&root, cx, "escape");
    root.update(cx, |root, cx| root.travel_shortcut(Way::Back, cx));
    settle(&root, cx);
    assert_eq!(route(&root, cx), on("s1"));
    assert!(!is_open(&root, cx));
}

#[gpui::test]
fn they_stay_open_as_the_connection_comes_back_and_go_with_another(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        root.ws_event(ws::Event::Connected, cx);
    });
    settle(&root, cx);
    assert!(is_open(&root, cx));
    at(cx, "claude-defaults");

    root.update(cx, |root, cx| root.settings_reset(cx));
    settle(&root, cx);
    assert!(!is_open(&root, cx));
}

#[gpui::test]
fn they_stay_as_the_session_behind_them_goes_and_close_as_another_screen_is_gone_to(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open(&root, cx);
    // As the page of a session removed gives its place to another's.
    root.update(cx, |root, cx| root.replacing(cx, |root, cx| root.go(on("s2"), cx)));
    settle(&root, cx);
    assert!(is_open(&root, cx));
    press_and_let_go(&root, cx, "escape");
    assert_eq!(route(&root, cx), on("s2"));

    // As a notification pressed opens its session: the one behind them too.
    for session_id in ["s1", "s1"] {
        open(&root, cx);
        root.update(cx, |root, cx| root.go(on(session_id), cx));
        settle(&root, cx);
        assert!(!is_open(&root, cx));
        assert_eq!(route(&root, cx), on(session_id));
    }
}

#[gpui::test]
fn they_keep_the_category_as_the_window_narrows_and_widens(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    for (width, beside) in [(600., false), (1400., true)] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        assert!(is_open(&root, cx), "{width}");
        at(cx, "claude-defaults");
        assert_eq!(drawn(cx, "settings-category:表示").is_some(), beside, "{width}");
    }
}

#[gpui::test]
fn the_folds_of_the_sample_are_its_own_and_not_the_conversation_s_behind_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let folds = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            let behind = root
                .detail_ref()
                .is_some_and(|detail| detail.toggled.contains("a-step"));
            let sample = root.settings_page(cx).sample().toggled.contains("a-step");
            (sample, behind)
        })
    };
    open(&root, cx);
    press(&root, cx, "settings-category:表示");
    root.update(cx, |root, cx| root.toggle_fold("a-step", cx));
    assert_eq!(folds(cx), (true, false));
    press_and_let_go(&root, cx, "escape");
    root.update(cx, |root, cx| root.toggle_fold("a-step", cx));
    assert_eq!(folds(cx), (true, true));
}

#[gpui::test]
fn a_change_answered_after_they_closed_is_told_as_they_open_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    press(&root, cx, "claude-effort-tab-high");
    let change = sent();
    press_and_let_go(&root, cx, "escape");
    answer(&root, cx, &change, json!({"ok": false, "error": "書けませんでした"}));
    open_defaults(&root, cx);
    at(cx, "claude-effort-error");
}

// What Gasho's cards show too, by the shared tests (`super::super::screen_tests`, `nav::tests`).

/// The window with `models` of Codex's and `saved` as its defaults, which it draws.
fn keep_of_codex(root: &Entity<Root>, cx: &mut VisualTestContext, models: &Value, saved: Value) {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let mut machine = machine();
        machine["agents"]["codex"]["models"] = models.clone();
        let mut server = unset();
        server["agentDefaults"]["codex"] = saved;
        live.machines.server = Some(serde_json::from_value(server).expect("a server"));
        live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        cx.notify();
    });
    settle(root, cx);
}

#[gpui::test]
fn the_effort_levels_are_those_of_the_model_or_it_is_said_that_it_has_none(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    let models = json!([
        {"id": "neon", "name": "Neon", "efforts": ["low", "high"]},
        {"id": "flash", "name": "Flash", "efforts": []}
    ]);
    // What is drawn of: the tabs, why there are none, and why what is saved is not used.
    let mut drawn_of = |models: &Value, saved: Value| {
        keep_of_codex(&root, cx, models, saved);
        ["codex-effort-bar", "codex-no-effort", "codex-problem-0"].map(|selector| drawn(cx, selector).is_some())
    };
    assert_eq!(
        drawn_of(&models, json!({"model": "neon", "effort": "high"})),
        [true, false, false]
    );
    assert_eq!(drawn_of(&models, json!({"model": "flash"})), [false, true, false]);
    assert_eq!(
        drawn_of(&models, json!({"model": "flash", "effort": "low"})),
        [false, false, true],
        "said once"
    );
    assert_eq!(drawn_of(&json!([]), json!({})), [false; 3], "no model is listed yet");
}

#[gpui::test]
fn the_arrows_pick_the_next_effort_level_round_the_ends(app: &mut TestAppContext) {
    let mut server = unset();
    server["defaultEffort"] = json!("low");
    let (root, cx) = window(app, server);
    let sent = hub(&root, cx, DEFAULTS);
    open_defaults(&root, cx);
    let tabs = root.read_with(cx, |root, cx| {
        root.settings_page(cx).stops.get("claude-effort-tabs", cx)
    });
    cx.update(|window, cx| window.focus(&tabs, cx));
    settle(&root, cx);
    for (key, effort) in [("up", "max"), ("down", "medium"), ("right", "medium")] {
        press_and_let_go(&root, cx, key);
        let change = sent();
        assert_eq!(change["effort"], effort, "{key}");
        assert!(cx.update(|window, _| tabs.is_focused(window)), "{key}");
        // It is not kept: what is picked is still low.
        answer(&root, cx, &change, json!({"ok": false, "error": "書けませんでした"}));
    }
}

#[gpui::test]
fn the_defaults_fit_a_wide_window_and_a_narrow_one(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    let models = json!([{
        "id": "long", "name": "GPT-6.2 とても長い名前のモデル（Preview・2026-12-25・考える時間を長くしたもの）",
        "efforts": ["none", "minimal", "low", "medium", "high", "xhigh", "max", "ultra"]
    }]);
    keep_of_codex(&root, cx, &models, json!({"model": "long", "effort": "ultra"}));
    for width in [1400., 480.] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        let page = at(cx, "settings-modal-page");
        for part in [
            "default-agent-tabs",
            "claude-model",
            "claude-effort-bar",
            "codex-model",
            "codex-effort-bar",
        ] {
            let part_at = at(cx, part);
            assert!(
                part_at.left() >= page.left() && part_at.right() <= page.right(),
                "{part} at {width}px: {part_at:?} in {page:?}"
            );
        }
        for effort in ["none", "ultra"] {
            let (tab, bar) = (
                at(cx, &format!("codex-effort-tab-{effort}")),
                at(cx, "codex-effort-bar"),
            );
            assert!(tab.right() <= bar.right(), "{effort} at {width}px: {tab:?} in {bar:?}");
        }
    }
}

// 4rtofl/Gasho.Epic#1914: 「既定」 on the title of the default agent's section.

/// The agents whose sections are drawn, from the top, each with whether 「既定」 is after its name.
fn sections_badged(cx: &mut VisualTestContext) -> Vec<(&'static str, bool)> {
    let mut sections: Vec<_> = ["claude", "codex", "antigravity", "qwen"]
        .into_iter()
        .filter_map(|agent| Some((drawn(cx, &format!("{agent}-defaults"))?.top(), agent)))
        .collect();
    sections.sort();
    (sections.into_iter())
        .map(|(_, agent)| {
            let badge = drawn(cx, &format!("{agent}-default-badge"));
            if let Some(badge) = badge {
                let name = at(cx, &format!("defaults-title-{agent}"));
                let middle = badge.center().y;
                assert!(
                    badge.left() >= name.right() && middle > name.top() && middle < name.bottom(),
                    "{agent}: {badge:?} beside {name:?}"
                );
            }
            (agent, badge.is_some())
        })
        .collect()
}

#[gpui::test]
fn the_default_agent_s_title_alone_has_the_badge_which_moves_as_gasho_hub_tells_of_another(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    assert_eq!(sections_badged(cx), [("claude", true), ("codex", false)]);

    for (default, badged) in [
        ("codex", [("claude", false), ("codex", true)]),
        ("claude", [("claude", true), ("codex", false)]),
    ] {
        let mut server = unset();
        server["defaultAgent"] = json!(default);
        let message = serde_json::from_value(json!({"type": "server", "server": server})).expect("a message");
        root.update(cx, |root, cx| root.ws_event(ws::Event::Message(message), cx));
        settle(&root, cx);
        assert_eq!(sections_badged(cx), badged, "{default}");
    }
}

#[gpui::test]
fn no_title_has_the_badge_where_there_is_no_default_agent_to_pick(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    at(cx, "default-agent-tabs");
    assert_eq!(sections_badged(cx), [("claude", true), ("codex", false)]);

    let mut machine = machine();
    machine["agents"] = json!({});
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        cx.notify();
    });
    settle(&root, cx);
    assert!(drawn(cx, "default-agent-tabs").is_none());
    assert_eq!(sections_badged(cx), [("claude", false)]);
}

// What is said of a section (4rtofl/Gasho.Epic#1754): the bubble of its 「i」 is of the settings as of any screen, and
// closes before them, as it does before a dialog.
#[gpui::test]
fn the_bubble_of_a_section_opens_over_them_and_closes_before_them(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    for width in [1400., 480.] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        for (category, id) in [
            ("通知", "settings-5"),
            ("既定", "defaults-agent"),
            ("既定", "defaults-codex"),
        ] {
            open(&root, cx);
            press(&root, cx, &format!("settings-category:{category}"));
            let (mark, bubble) = (format!("info-tip-{id}"), format!("info-tip-bubble-{id}"));
            assert!(
                drawn(cx, &bubble).is_none(),
                "{id} at {width}px, not before it is pressed"
            );
            press(&root, cx, &mark);
            let shown = at(cx, &bubble);
            assert!(
                shown.left() >= px(0.) && shown.right() <= px(width),
                "{id} at {width}px: {shown:?}"
            );
            press_and_let_go(&root, cx, "escape");
            assert!(drawn(cx, &bubble).is_none(), "{id} at {width}px: Esc");
            assert!(is_open(&root, cx), "{id} at {width}px: Esc closes the bubble alone");
            press_and_let_go(&root, cx, "escape");
            assert!(!is_open(&root, cx), "{id} at {width}px: the next one closes them");
        }
    }
}

#[gpui::test]
fn a_press_outside_them_closes_the_bubble_of_a_section_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open_defaults(&root, cx);
    press(&root, cx, "info-tip-defaults-claude");
    at(cx, "info-tip-bubble-defaults-claude");
    let press_outside = |cx: &mut VisualTestContext| {
        cx.simulate_click(point(px(20.), px(450.)), Modifiers::none());
        settle(&root, cx);
    };
    press_outside(cx);
    assert!(drawn(cx, "info-tip-bubble-defaults-claude").is_none());
    assert!(is_open(&root, cx), "it closes the bubble alone");
    press_outside(cx);
    assert!(!is_open(&root, cx), "the next one closes them");
}

// The keys.

#[gpui::test]
fn esc_leaves_what_is_converted_then_what_is_searched_for_before_it_closes_them(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open(&root, cx);
    let field = root.read_with(cx, |root, cx| {
        root.settings.read(cx).fields[SettingsField::Query].clone()
    });
    cx.update(|window, cx| {
        window.focus(&field.read(cx).focus_handle(cx), cx);
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "つうち", None, window, cx)
        });
    });
    settle(&root, cx);
    press_and_let_go(&root, cx, "escape");
    assert!(is_open(&root, cx), "the conversion is given up, by the IME");

    cx.update(|window, cx| field.update(cx, |field, cx| field.replace_text_in_range(None, "通知", window, cx)));
    settle(&root, cx);
    press_and_let_go(&root, cx, "escape");
    assert_eq!(
        root.read_with(cx, |root, cx| root
            .settings_field(SettingsField::Query, cx)
            .read(cx)
            .text()
            .to_owned()),
        ""
    );
    assert!(is_open(&root, cx), "what was searched for is let go");
    press_and_let_go(&root, cx, "escape");
    assert!(is_open(&root, cx), "the box is left");
    press_and_let_go(&root, cx, "escape");
    assert!(!is_open(&root, cx));
}

// As on a screen: the ring is of what the keys came to.
#[gpui::test]
fn what_is_pressed_in_them_has_no_ring_though_a_key_opened_them(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    let ring_of = |cx: &mut VisualTestContext, stop: String| {
        cx.update(|window, cx| {
            let focus = root.read(cx).settings_page(cx).stops.get(stop.clone(), cx);
            assert!(focus.is_focused(window), "{stop} has the focus");
            focus_visible(&focus, window, cx)
        })
    };
    press_and_let_go(&root, cx, "ctrl-,");
    assert!(is_open(&root, cx));
    press(&root, cx, "settings-category:既定");
    let category = format!("settings-category-{}", Category::Defaults as usize);
    assert!(!ring_of(cx, category), "a category");

    press(&root, cx, "claude-model");
    press_and_let_go(&root, cx, "escape");
    assert!(ring_of(cx, "claude-model".into()), "closed by a key");

    press(&root, cx, "claude-model");
    press_and_let_go(&root, cx, "down");
    press(&root, cx, "claude-model-option-opus");
    assert!(
        !ring_of(cx, "claude-model".into()),
        "the button of the list picked from"
    );
}

#[gpui::test]
fn tab_goes_round_the_settings_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    open(&root, cx);
    press(&root, cx, "settings-category:サイドバー");
    let fields = [SettingsField::Query, SettingsField::HeadingNew];
    let mut gone = Vec::new();
    for _ in 0..60 {
        cx.simulate_keystrokes("tab");
        settle(&root, cx);
        let now = cx.update(|window, cx| {
            let root = root.read(cx);
            let field = (fields.iter()).find(|&&i| root.settings_field_focus(i, cx).is_focused(window));
            let stop = root.settings_page(cx).stops.focused_id(window).map(|id| id.to_string());
            field.map(|i| format!("field {i:?}")).or(stop)
        });
        let now = now.unwrap_or_else(|| panic!("Tab left the settings after {gone:?}"));
        if gone.first() == Some(&now) {
            break;
        }
        gone.push(now);
    }
    for there in ["settings-modal-close".to_owned(), "field HeadingNew".to_owned()] {
        assert!(gone.contains(&there), "{there} in {gone:?}");
    }
}

#[gpui::test]
fn the_panel_beside_the_conversation_stays_as_it_was(app: &mut TestAppContext) {
    let (root, cx) = window(app, unset());
    root.update(cx, |root, cx| root.open_panel(SidePanel::Graph { repo: None }, cx));
    settle(&root, cx);
    open(&root, cx);
    press_and_let_go(&root, cx, "escape");
    assert!(root.read_with(cx, |root, _| root.panel == SidePanel::Graph { repo: None }));
}

/// The settings open at 「表示」 in a window `width` wide, lower than what it holds.
fn long_page(app: &mut TestAppContext, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, unset());
    cx.simulate_resize(size(px(width), px(420.)));
    settle(&root, cx);
    open(&root, cx);
    press(&root, cx, "settings-category:表示");
    (root, cx)
}

/// The thumb beside what 「表示」 holds.
#[track_caller]
fn page_thumb() -> Bounds<Pixels> {
    let id = format!("settings-modal-page-{}", Category::Display as usize);
    let thumbs = thumbs_on(&id).unwrap_or_else(|| panic!("{id} has no scrollbar"));
    let [thumb] = thumbs[..] else {
        panic!("{id} has one thumb, not {thumbs:?}")
    };
    thumb
}

/// How far the page is scrolled, and how far it scrolls.
fn page_scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (f32, f32) {
    root.read_with(cx, |root, cx| {
        let scroll = &root.settings_page(cx).scroll;
        (-f32::from(scroll.offset().y), f32::from(scroll.max_offset().y))
    })
}

/// The thumb held at its middle and dragged far below the window.
fn drag_to_the_end(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let (from, to) = (page_thumb().center(), point(page_thumb().center().x, px(2000.)));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(root, cx);
}

// 4rtofl/Gasho.Epic#1815: the page scrolls along the dialog's side, down to its round corner.
#[gpui::test]
fn the_thumb_stays_inside_the_round_corner_at_the_dialog_s_foot(app: &mut TestAppContext) {
    let (root, cx) = long_page(app, 1000.);
    let page = at(cx, "settings-modal-page");
    assert_eq!(
        page_thumb().top(),
        page.top(),
        "under the title, clear of the corner above"
    );

    drag_to_the_end(&root, cx);
    let (scrolled, max) = page_scrolled(&root, cx);
    assert!(max > 0. && (max - scrolled).abs() < 0.5, "{scrolled} of {max}");
    let (thumb, panel) = (page_thumb(), at(cx, "settings-modal"));
    let out = out_of_panel(thumb, panel, RADIUS_2XL);
    assert!(out < 0.01, "{thumb:?} is {out}px out of {panel:?}");
}

#[gpui::test]
fn the_thumb_goes_to_the_foot_of_a_window_the_settings_fill(app: &mut TestAppContext) {
    let (root, cx) = long_page(app, 600.);
    drag_to_the_end(&root, cx);
    assert_eq!(page_thumb().bottom(), px(420.));
}

#[gpui::test]
fn a_press_at_the_track_s_foot_scrolls_to_the_end_and_one_below_it_does_nothing(app: &mut TestAppContext) {
    let (root, cx) = long_page(app, 1000.);
    let head = page_thumb().top() + px(0.5);
    drag_to_the_end(&root, cx);
    let foot = page_thumb().bottom();
    let x = page_thumb().center().x;
    let mut pressed = |y: Pixels, button: MouseButton, modifiers: Modifiers| {
        cx.simulate_mouse_down(point(x, y), button, modifiers);
        cx.simulate_mouse_up(point(x, y), button, modifiers);
        settle(&root, cx);
        page_scrolled(&root, cx)
    };

    for (button, modifiers) in [
        (MouseButton::Left, Modifiers::shift()),
        (MouseButton::Middle, Modifiers::none()),
    ] {
        assert_eq!(pressed(head, button, modifiers).0, 0., "{button:?} at the head");
        let (scrolled, max) = pressed(foot - px(0.5), button, modifiers);
        assert!((max - scrolled).abs() < 0.5, "{button:?}: {scrolled} of {max}");
    }

    pressed(head, MouseButton::Middle, Modifiers::none());
    let below = foot + (at(cx, "settings-modal").bottom() - foot) / 2.;
    let mut pressed = |y: Pixels| {
        cx.simulate_click(point(x, y), Modifiers::none());
        settle(&root, cx);
        page_scrolled(&root, cx)
    };
    assert_eq!(pressed(below).0, 0., "below the track");
    let pages = (1..20).find(|_| {
        let (scrolled, max) = pressed(foot - px(0.5));
        (max - scrolled).abs() < 0.5
    });
    assert!(pages.is_some(), "page after page");
    assert!(is_open(&root, cx), "no press came to what is behind, which closes them");
}

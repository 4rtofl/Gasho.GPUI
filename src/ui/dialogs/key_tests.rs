// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys in the dialogs (4rtofl/Gasho.Epic#1236): what Tab goes through, what Enter presses, and where the focus is
//! once a dialog has closed. The keys of 「アカウントを切り替え」 are with its own tests.

#[cfg(feature = "canary")]
use gasho_gpui::state::ScreenLevel;
use gpui::{Entity, FocusHandle, Keystroke, TestAppContext, VisualTestContext, size};
use serde_json::{Value, json};

use super::super::INPUT;
use super::super::input::InputEvent;
use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, hub_event, root_for_test};
use super::*;

/// What the app is sent of what the dialogs send.
const KINDS: &[&str] = &[
    "worktree.name",
    "account.login.start",
    "account.login.code",
    "account.login.cancel",
    "account.api.add",
    "screen.grant",
    "automation.create",
];

/// The working server m1, with the session s1, a worktree on the branch feat-a, and `accounts`.
fn machine(accounts: Value) -> Value {
    json!({
        "id": "m1", "name": "box", "connected": true, "canManageAccounts": true, "canAddApiAccount": true,
        "accounts": accounts,
        "repos": [{"path": "/repo", "worktrees": [{"path": "/repo-wt", "branch": "feat-a"}]}],
        "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
    })
}

/// The plugin a, kept at `version`.
fn plugins(version: &str) -> Vec<gasho_gpui::plugin::PluginInfo> {
    let kept = json!([{"id": "a", "enabled": true, "manifest": {"name": "a", "version": version}}]);
    serde_json::from_value(kept).expect("the plugins")
}

/// A window on the plugins screen, whose buttons take the focus, connected to a hub: what it is sent of [`KINDS`], one
/// by one. The plugin a, at 1.0.0, can be updated to 1.1.0.
fn window(app: &mut TestAppContext, accounts: Value) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value) {
    let (url, next) = ws_hub(KINDS);
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![serde_json::from_value(machine(accounts)).expect("a machine")].into();
        live.machines.senju = serde_json::from_value(json!([
            {"id": "d1", "name": "DELL-PC", "connected": true, "screens": [], "policy": "ask"},
            {"id": "d2", "name": "mac", "connected": true, "screens": [], "policy": "off"},
            {"id": "d3", "name": "mini", "connected": true, "screens": [], "policy": "view"}
        ]))
        .expect("the Senjus");
        live.machines.plugins = plugins("1.0.0");
        live.machines.catalog = serde_json::from_value(json!({
            "repo": "r", "checkedAt": 1, "plugins": [{"id": "a", "version": "1.1.0", "api": "1.0"}]
        }))
        .expect("the catalog");
        root.go(Route::Plugins, cx);
        root
    });
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(1000.)));
    draw(&root, cx);
    (root, cx, next)
}

fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// `keys` pressed and let go one after another, as GPUI clicks what has the focus as Enter and Space are let go.
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: Keystroke::parse(key).expect("a key"),
        });
        draw(root, cx);
    }
}

/// The button `id` of the plugins screen, given the focus.
fn on_button(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str) -> FocusHandle {
    let button = root.read_with(cx, |root, cx| root.plugins_page(cx).grid.stops.get(id, cx));
    cx.update(|window, cx| window.focus(&button, cx));
    draw(root, cx);
    button
}

fn act(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>)) {
    cx.update(|window, cx| root.update(cx, |root, cx| f(root, window, cx)));
    draw(root, cx);
}

/// What the dialog open is, and nothing where none is.
fn dialog<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&Dialog) -> T) -> Option<T> {
    root.read_with(cx, |root, cx| match &root.screen {
        Screen::Connected(live) => live.dialog(cx).map(read),
        _ => None,
    })
}

/// The field or the control of the dialog that has the focus.
pub(super) fn at(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Stop> {
    cx.update(|window, cx| {
        let root = root.read(cx);
        let field = (0..root.inputs.len())
            .chain([INPUT])
            .chain(crate::ui::OVERLAY_FIELDS)
            .find(|&i| root.focus(i, cx).is_focused(window));
        let add = &root.accounts.read(cx).add;
        let of_account = AddField::ALL
            .into_iter()
            .find(|&field| add[field].focus_handle(cx).is_focused(window));
        let field = field.map(Stop::Field).or_else(|| of_account.map(Stop::AccountAdd));
        field.or_else(|| {
            let mut controls = root.dialog_focus.controls.iter();
            controls
                .find(|(_, focus)| focus.handle.is_focused(window))
                .map(|(control, _)| Stop::Control(control.clone()))
        })
    })
}

/// `text` in the field `field` of the dialog that adds an account.
fn type_in(root: &Entity<Root>, cx: &mut VisualTestContext, field: AddField, text: &str) {
    let input = root.read_with(cx, |root, cx| root.accounts.read(cx).add[field].clone());
    input.update(cx, |input, cx| input.set_text(text, cx));
}

/// Tab (Shift+Tab, `back`): in a field, its own, which the tests' window does not hear from it.
fn tab(root: &Entity<Root>, cx: &mut VisualTestContext, back: bool) -> Option<Stop> {
    match at(root, cx) {
        Some(Stop::Field(field)) => act(root, cx, |root, window, cx| {
            root.input_event(field, &InputEvent::Tab { back }, window, cx)
        }),
        Some(Stop::AccountAdd(field)) => act(root, cx, |root, window, cx| {
            root.account_add_event(field, &InputEvent::Tab { back }, window, cx)
        }),
        _ => press(root, cx, if back { "shift-tab" } else { "tab" }),
    }
    at(root, cx)
}

/// Where Tab goes in the dialog from where the focus is, until it is back there.
fn round(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<Stop> {
    let mut gone: Vec<Stop> = at(root, cx).into_iter().collect();
    for _ in 0..20 {
        let next = tab(root, cx, false).expect("Tab stays in the dialog");
        if gone.first() == Some(&next) {
            return gone;
        }
        gone.push(next);
    }
    panic!("Tab does not come round: {gone:?}");
}

/// Tab pressed until it comes to `control`.
fn tab_to(root: &Entity<Root>, cx: &mut VisualTestContext, control: Control) {
    let wanted = Some(Stop::Control(control));
    for _ in 0..20 {
        if tab(root, cx, false) == wanted {
            return;
        }
    }
    panic!("Tab does not come to {wanted:?}");
}

fn controls<const N: usize>(controls: [Control; N]) -> Vec<Stop> {
    controls.into_iter().map(Stop::Control).collect()
}

fn login(needs_code: bool, user_code: Option<&str>) -> Value {
    json!({
        "loginId": "l1", "url": "https://example.com/auth", "needsCode": needs_code, "userCode": user_code,
        "expiresAt": 0
    })
}

fn open_names(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let key = gasho_gpui::worktree::key("m1", "/repo-wt");
    root.update(cx, |root, cx| {
        root.open_menu(Menu::Worktrees(vec![key]), gpui::point(px(100.), px(100.)), cx)
    });
    draw(root, cx);
    press(root, cx, "down enter");
}

// Of 4rtofl/Gasho.Epic#1236, 1-4: gasho-web's `BatchNameDialog`: the two fields, 「キャンセル」, 「N 件を変更する」.
#[gpui::test]
fn tab_comes_to_the_buttons_of_the_dialog_renaming_worktrees_and_enter_presses_them(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, json!({}));
    open_names(&root, cx);
    assert_eq!(at(&root, cx), Some(Stop::Field(NAMES_SEARCH)));
    assert_eq!(
        round(&root, cx),
        [
            Stop::Field(NAMES_SEARCH),
            Stop::Field(NAMES_REPLACE),
            Stop::Control(Control::Cancel)
        ],
        "with nothing to change, 「N 件を変更する」 is passed over"
    );
    root.update(cx, |root, cx| {
        root.set_value(NAMES_SEARCH, "feat", cx);
        root.set_value(NAMES_REPLACE, "fix", cx);
    });
    draw(&root, cx);
    tab_to(&root, cx, Control::Confirm);
    press(&root, cx, "enter");
    let wire = next();
    assert_eq!(
        (&wire["type"], &wire["name"]),
        (&json!("worktree.name"), &json!("fix-a"))
    );

    // Sent, it waits: neither button can be pressed until it is answered.
    press(&root, cx, "enter");
    let waits = dialog(
        &root,
        cx,
        |d| matches!(d, Dialog::WorktreeNames(d) if d.busy.len() == 1),
    );
    assert_eq!(waits, Some(true));
}

#[gpui::test]
fn enter_on_the_cancel_of_the_dialog_renaming_worktrees_closes_it(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({}));
    open_names(&root, cx);
    tab_to(&root, cx, Control::Cancel);
    press(&root, cx, "enter");
    assert!(dialog(&root, cx, |_| ()).is_none());
}

// 5-25: gasho-web's `LoginFlow` of a login that takes a code: the ✕, the page, its URL, the code and 「送る」, 「取り消す」.
#[gpui::test]
fn tab_comes_to_the_controls_of_a_login_with_a_code_and_enter_presses_them(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, json!({"claude": {"accounts": [], "login": login(true, None)}}));
    act(&root, cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Claude, window, cx)
    });
    tab_to(&root, cx, Control::Close);
    let mut stops = controls([Control::Close, Control::AccountPage, Control::AccountCopy]);
    stops.push(Stop::AccountAdd(AddField::Code));
    stops.push(Stop::Control(Control::Cancel));
    assert_eq!(round(&root, cx), stops, "with no code yet, 「送る」 is passed over");

    tab_to(&root, cx, Control::AccountPage);
    press(&root, cx, "enter");
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/auth"));
    tab_to(&root, cx, Control::AccountCopy);
    press(&root, cx, "enter");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("https://example.com/auth"));

    type_in(&root, cx, AddField::Code, "abc");
    tab_to(&root, cx, Control::AccountSend);
    press(&root, cx, "enter");
    let wire = next();
    assert_eq!(
        (&wire["type"], &wire["loginId"], &wire["code"]),
        (&json!("account.login.code"), &json!("l1"), &json!("abc"))
    );
    tab_to(&root, cx, Control::Close);
    press(&root, cx, "enter");
    assert!(dialog(&root, cx, |_| ()).is_none());
    assert_eq!(next()["type"], "account.login.cancel");
}

// 5-25: Codex's, whose code is copied from the dialog into the page.
#[gpui::test]
fn tab_comes_to_the_code_a_login_shows_and_enter_copies_it(app: &mut TestAppContext) {
    let (root, cx, _next) = window(
        app,
        json!({"codex": {"accounts": [], "login": login(false, Some("ABCD-1234"))}}),
    );
    act(&root, cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Codex, window, cx)
    });
    tab_to(&root, cx, Control::Close);
    assert_eq!(
        round(&root, cx),
        controls([
            Control::Close,
            Control::AccountPage,
            Control::AccountCopy,
            Control::AccountDeviceCode,
            Control::Cancel
        ])
    );
    tab_to(&root, cx, Control::AccountDeviceCode);
    press(&root, cx, "enter");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("ABCD-1234"));
}

// 5-25: a login started as the dialog opens is started once: neither Enter nor Space goes to the button it was opened
// from. Failed, 「もう一度始める」 starts it again.
#[gpui::test]
fn a_login_is_started_once_and_again_by_enter_on_its_button(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, json!({"claude": {"accounts": []}}));
    on_button(&root, cx, "card-a");
    act(&root, cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Claude, window, cx)
    });
    let started = next();
    assert_eq!(started["type"], "account.login.start");
    press(&root, cx, "enter space");
    let still = dialog(&root, cx, |d| matches!(d, Dialog::AccountAdd(..)));
    assert_eq!(still, Some(true), "the button behind the dialog is not pressed");

    act(&root, cx, |root, _, cx| {
        root.ws_event(
            hub_event(json!({
                "type": "command.result", "requestId": started["requestId"], "machine": "m1",
                "result": {"ok": false, "error": "claude がありません。"}
            })),
            cx,
        );
    });
    tab_to(&root, cx, Control::AccountRestart);
    press(&root, cx, "enter");
    let again = next();
    assert_eq!(again["type"], "account.login.start");
    assert_ne!(again["requestId"], started["requestId"]);
}

// 5-25: gasho-web's `ApiForm`: its fields, 「キーを見る」 in the last, 「キャンセル」, 「登録する」.
#[gpui::test]
fn tab_comes_to_the_controls_of_the_api_connection_s_form_and_enter_presses_them(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, json!({}));
    let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        dialog(root, cx, |d| matches!(d, Dialog::AccountAdd(d, _) if d.key_shown)) == Some(true)
    };
    act(&root, cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx)
    });
    let fields = [
        AddField::Name,
        AddField::Url,
        AddField::Model,
        AddField::Tokens,
        AddField::Key,
    ]
    .map(Stop::AccountAdd);
    let mut stops = fields.to_vec();
    stops.extend(controls([Control::AccountKeyShown, Control::Cancel, Control::Close]));
    assert_eq!(
        round(&root, cx),
        stops,
        "with nothing written, 「登録する」 is passed over"
    );

    tab_to(&root, cx, Control::AccountKeyShown);
    assert!(!shown(&root, cx));
    press(&root, cx, "enter");
    assert!(shown(&root, cx), "「キーを見る」");
    press(&root, cx, "space");
    assert!(!shown(&root, cx), "「キーを隠す」");

    for (field, text) in [
        (AddField::Name, "社内"),
        (AddField::Url, "https://api.example.com"),
        (AddField::Model, "qwen3"),
        (AddField::Key, "k-1"),
    ] {
        type_in(&root, cx, field, text);
    }
    tab_to(&root, cx, Control::Confirm);
    press(&root, cx, "enter");
    let wire = next();
    assert_eq!(
        (&wire["type"], &wire["name"]),
        (&json!("account.api.add"), &json!("社内"))
    );
}

/// The Senju and the level picked in the dialog open, and whether it was sent (or could not be).
#[cfg(feature = "canary")]
fn grant(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Option<String>, ScreenLevel, bool) {
    dialog(root, cx, |d| match d {
        Dialog::ScreenGrant(d) => (d.device.clone(), d.level, d.busy.is_some() || d.error.is_some()),
        _ => panic!("「画面を許す」 is open"),
    })
    .expect("a dialog is open")
}

// 5-26: gasho-web's `GrantDialog`, whose radio buttons are a browser's: one stop for the Senjus and one for the levels,
// each on the one picked, and the arrows go round those that can be picked. Senju is a trial feature, Gasho Canary's.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_senjus_and_the_levels_are_a_stop_each_and_the_arrows_pick_in_them(app: &mut TestAppContext) {
    use super::super::focus_ring::drawn as ring;

    let (root, cx, next) = window(app, json!({}));
    let picked = |device: &str, level: ScreenLevel| (Some(device.to_owned()), level, false);
    on_button(&root, cx, "reload");
    act(&root, cx, |root, window, cx| {
        root.open_screen_grant("m1", "s1", window, cx)
    });
    assert_eq!(
        at(&root, cx),
        Some(Stop::Control(Control::Choices(0))),
        "on the Senju picked"
    );
    assert_eq!(
        round(&root, cx),
        controls([
            Control::Choices(0),
            Control::Choices(1),
            Control::Cancel,
            Control::Confirm
        ])
    );
    let before = ring::times();
    press(&root, cx, "down");
    assert_eq!(
        grant(&root, cx),
        picked("d3", ScreenLevel::View),
        "past the one that is off"
    );
    assert_eq!(
        at(&root, cx),
        Some(Stop::Control(Control::Choices(0))),
        "the focus goes with it"
    );
    assert!(
        ring::times() > before && ring::last_outline(),
        "Chromium's ring round the circle"
    );
    press(&root, cx, "right");
    assert_eq!(grant(&root, cx), picked("d1", ScreenLevel::View), "round the end");
    press(&root, cx, "up");
    assert_eq!(grant(&root, cx), picked("d3", ScreenLevel::View));
    press(&root, cx, "left");
    assert_eq!(grant(&root, cx), picked("d1", ScreenLevel::View));

    tab(&root, cx, false);
    press(&root, cx, "down");
    assert_eq!(grant(&root, cx), picked("d1", ScreenLevel::Operate));

    // Neither Enter nor Space on a choice lets the session use the screen: only 「許す」 does.
    press(&root, cx, "enter space");
    assert_eq!(grant(&root, cx), picked("d1", ScreenLevel::Operate));
    tab_to(&root, cx, Control::Confirm);
    assert_eq!(grant(&root, cx), picked("d1", ScreenLevel::Operate));
    press(&root, cx, "enter");
    let wire = next();
    assert_eq!(
        (&wire["type"], &wire["device"], &wire["level"]),
        (&json!("screen.grant"), &json!("d1"), &json!("operate"))
    );
}

// A click picks as before, and leaves the focus on the one picked.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_senju_clicked_is_picked_and_the_arrows_go_on_from_it(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({}));
    act(&root, cx, |root, window, cx| {
        root.open_screen_grant("m1", "s1", window, cx)
    });
    let click = |root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str| {
        let at = cx.debug_bounds(selector).expect("the choice is drawn").center();
        cx.simulate_click(at, gpui::Modifiers::none());
        draw(root, cx);
    };
    tab_to(&root, cx, Control::Cancel);
    click(&root, cx, "screen-grant-device-d3");
    assert_eq!(grant(&root, cx).0.as_deref(), Some("d3"));
    assert_eq!(at(&root, cx), Some(Stop::Control(Control::Choices(0))));
    click(&root, cx, "screen-grant-device-d2");
    assert_eq!(
        grant(&root, cx).0.as_deref(),
        Some("d3"),
        "one that is off is not picked"
    );
    press(&root, cx, "down");
    assert_eq!(grant(&root, cx).0.as_deref(), Some("d1"));
}

/// 「新しい Reaction」 open, with `servers` working servers that keep Reactions, m1 the first.
#[cfg(feature = "canary")]
fn open_new_reaction(root: &Entity<Root>, cx: &mut VisualTestContext, servers: usize) {
    act(root, cx, |root, window, cx| {
        let keeping = (1..=servers).map(|i| {
            json!({"id": format!("m{i}"), "name": format!("box{i}"), "connected": true, "canReactions": true,
                "automations": [], "sessions": []})
        });
        root.live_mut().expect("connected").machines.list =
            serde_json::from_value(keeping.collect()).expect("the working servers");
        root.open_reaction_dialog(None, window, cx);
    });
}

/// The working server and the emoji picked in the dialog open, and whether it was sent (or could not be).
#[cfg(feature = "canary")]
fn reaction(root: &Entity<Root>, cx: &mut VisualTestContext) -> (String, Option<String>, bool) {
    dialog(root, cx, |d| match d {
        Dialog::Reaction(d) => (
            d.machine.clone(),
            d.emoji.clone(),
            d.busy.is_some() || d.error.is_some(),
        ),
        _ => panic!("「新しい Reaction」 is open"),
    })
    .expect("a dialog is open")
}

// 6-17: the emoji of gasho-web's `ReactionDialog`: one stop, on the one picked, and the arrows pick in their rows of 8,
// ←→ the one before or after and ↑↓ the one above or below, or the first or the last where there is none. Reactions are
// a trial feature, Gasho Canary's.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_emoji_are_one_stop_and_the_arrows_pick_in_their_rows(app: &mut TestAppContext) {
    use super::super::focus_ring::drawn as ring;

    let (root, cx, next) = window(app, json!({}));
    open_new_reaction(&root, cx, 1);
    act(&root, cx, |root, _, cx| root.set_value(REACTION_NAME, "ci-fix", cx));
    let mut stops = vec![Stop::Field(REACTION_NAME)];
    stops.extend(controls([
        Control::Choices(0),
        Control::Cancel,
        Control::Confirm,
        Control::Close,
    ]));
    assert_eq!(round(&root, cx), stops);

    tab_to(&root, cx, Control::Choices(0));
    for (key, emoji) in [
        ("left", None),
        ("up", None),
        ("right", Some("👀")),
        ("right", Some("🩹")),
        ("down", Some("🧹")),
        ("down", Some("🔍")),
        ("down", Some("🤝")),
        ("right", Some("🤝")),
        ("up", Some("🧭")),
    ] {
        let before = ring::times();
        press(&root, cx, key);
        let picked = ("m1".to_owned(), emoji.map(str::to_owned), false);
        assert_eq!(reaction(&root, cx), picked, "{key}");
        assert_eq!(at(&root, cx), Some(Stop::Control(Control::Choices(0))), "{key}");
        assert!(
            ring::times() > before && !ring::last_outline(),
            "{key}: gasho-web's ring in its cell"
        );
    }
    press(&root, cx, "enter space");
    assert!(!reaction(&root, cx).2, "nothing is sent");

    tab_to(&root, cx, Control::Confirm);
    press(&root, cx, "enter");
    let wire = next();
    assert_eq!(
        (&wire["type"], &wire["name"], &wire["emoji"]),
        (&json!("automation.create"), &json!("ci-fix"), &json!("🧭"))
    );
    // While it is made, it stays as it was sent.
    let cell = cx.debug_bounds("reaction-emoji-0").expect("the first emoji").center();
    cx.simulate_click(cell, gpui::Modifiers::none());
    draw(&root, cx);
    assert_eq!(reaction(&root, cx).1.as_deref(), Some("🧭"));
}

// 6-17: with two working servers or more, Tab comes to which one it is made on, a browser's `<select>`: ↑↓ pick at once,
// and Enter and Space open its list.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_working_server_a_reaction_is_made_on_is_picked_by_the_keys(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, json!({}));
    open_new_reaction(&root, cx, 2);
    let mut stops = vec![Stop::Field(REACTION_NAME)];
    stops.extend(controls([
        Control::Choices(0),
        Control::Cancel,
        Control::Close,
        Control::ReactionServer,
    ]));
    assert_eq!(round(&root, cx), stops, "「作成する」 waits for a name");

    tab_to(&root, cx, Control::ReactionServer);
    for (keys, machine, list) in [
        ("down", "m2", false),
        ("up", "m1", false),
        ("enter", "m1", true),
        ("down enter", "m2", false),
        ("space", "m2", true),
        ("up space", "m1", false),
        ("enter", "m1", true),
        ("escape", "m1", false),
    ] {
        press(&root, cx, keys);
        assert_eq!(reaction(&root, cx), (machine.to_owned(), None, false), "{keys}");
        assert_eq!(cx.debug_bounds("reaction-server-list").is_some(), list, "{keys}");
        assert_eq!(at(&root, cx), Some(Stop::Control(Control::ReactionServer)), "{keys}");
    }
    press(&root, cx, "down");
    act(&root, cx, |root, _, cx| root.set_value(REACTION_NAME, "ci-fix", cx));
    tab_to(&root, cx, Control::Confirm);
    press(&root, cx, "enter");
    assert_eq!(next()["machine"], "m2");
}

// 6-17: the list opened in a dialog is drawn over the dialog, and an option is picked by a press on it there.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_list_of_the_working_servers_is_over_the_dialog_and_is_pressed_there(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({}));
    open_new_reaction(&root, cx, 2);
    tab_to(&root, cx, Control::ReactionServer);
    press(&root, cx, "enter");
    let list = cx.debug_bounds("reaction-server-list").expect("the list is open");
    let (list, quads) = cx.update(|window, _| (list.scale(window.scale_factor()), window.painted_quads()));
    let (width, height) = (list.size.width.0, list.size.height.0);
    let drawn = (quads.iter())
        .filter(|quad| {
            let size = quad.bounds.size;
            (size.width.0 - width).abs() < 1.5 && (size.height.0 - height).abs() < 1.5
        })
        .map(|quad| quad.order)
        .max()
        .expect("the list is drawn");
    let behind = (quads.iter())
        .filter(|quad| quad.bounds.size.width.0 > width + 1.5 && quad.bounds.contains(&list.center()))
        .map(|quad| quad.order)
        .max()
        .expect("the dialog is drawn");
    assert!(
        behind < drawn,
        "the dialog, at {behind}, is drawn over its list, at {drawn}"
    );

    let option = cx.debug_bounds("reaction-server-option-1").expect("the second one");
    cx.simulate_click(option.center(), gpui::Modifiers::none());
    draw(&root, cx);
    assert_eq!(reaction(&root, cx).0, "m2");
    assert!(cx.debug_bounds("reaction-server-list").is_none(), "picked, it closes");
}

// 8-16: gasho-web's dialogs give the focus back to what had it (`lib/focus-back.ts`).
#[gpui::test]
fn the_focus_goes_back_to_the_button_each_dialog_was_opened_from(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({"claude": {"accounts": []}}));
    type Open = fn(&Entity<Root>, &mut VisualTestContext);
    let dialogs: [(&str, Open); 5] = [
        ("フォーク", |root, cx| {
            act(root, cx, |root, window, cx| root.ask_fork("m1", "s1", window, cx))
        }),
        ("アカウントの追加", |root, cx| {
            act(root, cx, |root, window, cx| {
                root.open_account_add("m1", Provider::Claude, window, cx)
            })
        }),
        ("API 接続の登録", |root, cx| {
            act(root, cx, |root, window, cx| {
                root.open_account_add("m1", Provider::Api, window, cx)
            })
        }),
        ("画面を許す", |root, cx| {
            act(root, cx, |root, window, cx| {
                root.open_screen_grant("m1", "s1", window, cx)
            })
        }),
        ("名前をまとめて変える", open_names),
    ];
    for (name, open) in dialogs {
        let button = on_button(&root, cx, "reload");
        open(&root, cx);
        assert!(dialog(&root, cx, |_| ()).is_some(), "{name} is open");
        assert!(
            !cx.update(|window, _| button.is_focused(window)),
            "{name}: the keys are the dialog's"
        );
        tab_to(&root, cx, Control::Cancel);
        press(&root, cx, "enter");
        assert!(dialog(&root, cx, |_| ()).is_none(), "{name} has closed");
        assert!(
            cx.update(|window, _| button.is_focused(window)),
            "{name}: back on the button"
        );
    }
}

fn detail_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    dialog(root, cx, |d| matches!(d, Dialog::PluginDetail(id) if id == "a")) == Some(true)
}

/// Whether the keys are the window's own, on none of its controls.
fn on_window(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| root.read(cx).focus.is_focused(window))
}

#[gpui::test]
fn the_focus_goes_back_to_the_card_a_plugin_s_detail_was_opened_from(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({}));
    let card = on_button(&root, cx, "card-a");
    press(&root, cx, "enter");
    assert!(detail_open(&root, cx));
    let close = on_button(&root, cx, "detail-close");
    assert!(cx.update(|window, _| close.is_focused(window)));
    press(&root, cx, "enter");
    assert!(dialog(&root, cx, |_| ()).is_none());
    assert!(cx.update(|window, _| card.is_focused(window)));
}

// What a dialog was opened from has gone meanwhile: the keys are the window's, and press nothing.
#[gpui::test]
fn nothing_is_pressed_once_the_button_a_dialog_was_opened_from_has_gone(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({}));
    on_button(&root, cx, "card-a");
    act(&root, cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx)
    });
    act(&root, cx, |root, _, _| {
        let live = root.live_mut().expect("connected");
        live.machines.plugins = vec![];
        live.machines.catalog = None;
    });
    tab_to(&root, cx, Control::Cancel);
    press(&root, cx, "enter");
    assert!(dialog(&root, cx, |_| ()).is_none());
    assert!(on_window(&root, cx));
    press(&root, cx, "enter space");
    assert!(dialog(&root, cx, |_| ()).is_none());
}

// The same of a plugin's detail, whose own button had the focus as it closed: updated elsewhere, the plugin has left
// 「更新」, and its card with it.
#[gpui::test]
fn nothing_is_pressed_once_the_card_a_plugin_s_detail_was_opened_from_has_gone(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, json!({}));
    act(&root, cx, |root, _, cx| {
        root.change_plugins(cx, |page| page.grid.tab = gasho_gpui::plugin::PluginTab::Updates);
    });
    on_button(&root, cx, "card-a");
    press(&root, cx, "enter");
    assert!(detail_open(&root, cx));
    act(&root, cx, |root, _, _| {
        root.live_mut().expect("connected").machines.plugins = plugins("1.1.0");
    });
    assert!(detail_open(&root, cx), "its detail stays");
    on_button(&root, cx, "detail-close");
    press(&root, cx, "enter");
    assert!(dialog(&root, cx, |_| ()).is_none());
    assert!(on_window(&root, cx));
    press(&root, cx, "enter space");
    assert!(dialog(&root, cx, |_| ()).is_none());
}

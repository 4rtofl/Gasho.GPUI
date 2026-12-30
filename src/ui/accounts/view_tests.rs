// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The accounts' screen as a view of its own (4rtofl/Gasho.Epic#1884): what is done on it draws neither the rest of the
//! window's state nor the conversation again, and it keeps where it is scrolled to and its focus. The list beside the
//! アカウント button, which keeps the same state, is drawn with what lies over the window.

use std::time::Duration;

use gpui::{
    Entity, EntityInputHandler, Focusable, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::dialogs::AddField;
use super::super::parts::drawn;
use super::super::test_hub::ws_hub;
use super::super::tests::connect_for_test;
use super::unified::Provider;
use super::window_tests::{accounts_window, redraw};
use super::*;

/// What the accounts' screen and the list beside the button keep.
fn page<'a>(root: &Root, cx: &'a App) -> &'a Accounts {
    root.accounts_page(cx)
}

fn change_page<T>(root: &mut Root, cx: &mut Context<Root>, change: impl FnOnce(&mut Accounts) -> T) -> T {
    root.change_accounts(cx, change)
}

/// How many times the window's state and the conversation were drawn.
fn drawn_times(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.parts.conversation.entity_id());
    (drawn::times(root.entity_id()), drawn::times(conversation))
}

/// How many times each was drawn again as `act` was done.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize) {
    let before = drawn_times(root, cx);
    act(cx);
    cx.run_until_parked();
    let after = drawn_times(root, cx);
    (after.0 - before.0, after.1 - before.1)
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

fn focused(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| root.read(cx).focus_described(window, cx))
}

fn dialog_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| live(root).dialog(cx).is_some())
}

/// c2 made the default, and not answered yet: its row turns.
fn switching() -> Operation {
    Operation::Switch {
        account: "c2".into(),
        name: "work@example.com".into(),
        provider: None,
    }
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_accounts_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    let title = bounds(cx, "accounts-title").center();
    let add = bounds(cx, "account-add");
    // Beside the button is its line, and under it the first account's row.
    let row = point(add.center().x, add.bottom() + px(24.));
    move_to(cx, title);
    cx.run_until_parked();
    for (at, part) in [
        (add.center(), "the button that adds one"),
        (row, "a row"),
        (title, "neither"),
    ] {
        let drawn = drawn_by(&root, cx, |cx| move_to(cx, at));
        assert_eq!(drawn, (0, 0), "over {part}");
    }
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_accounts_draws_only_their_screen_and_they_stay_scrolled(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    cx.simulate_resize(size(px(1280.), px(160.)));
    redraw(&root, cx);
    let title = bounds(cx, "accounts-title");
    move_to(cx, title.center());
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| {
        cx.simulate_event(ScrollEvent {
            position: title.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-30.))),
            ..Default::default()
        });
    });
    assert_eq!(drawn, (0, 0));
    let scrolled = title.top() - px(30.);
    assert_eq!(bounds(cx, "accounts-title").top(), scrolled);

    // The rest of the window's state drawn again, a dialog open over the screen and closed.
    redraw(&root, cx);
    assert_eq!(bounds(cx, "accounts-title").top(), scrolled);
    root.update_in(cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx)
    });
    redraw(&root, cx);
    assert!(dialog_open(&root, cx));
    root.update(cx, |root, cx| root.close_modal(cx));
    redraw(&root, cx);
    assert_eq!(bounds(cx, "accounts-title").top(), scrolled);
}

// 完了の条件 2: a logout asked and given up, on the screen and in the list beside the button.
#[gpui::test]
fn what_is_asked_of_an_account_draws_only_where_it_is_asked(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    for listed in [false, true] {
        if listed {
            root.update(cx, |root, cx| {
                root.go(Route::Home, cx);
                cx.notify();
            });
            redraw(&root, cx);
            root.update(cx, |root, cx| root.toggle_accounts(cx));
            redraw(&root, cx);
        }
        let drawn = drawn_by(&root, cx, |cx| {
            root.update(cx, |root, cx| root.account_logout("m1", CLAUDE, "c2", cx));
        });
        bounds(cx, "account-dismiss");
        assert_eq!(drawn, (0, 0), "asked, beside the button: {listed}");
        let drawn = drawn_by(&root, cx, |cx| {
            root.update(cx, |root, cx| root.dismiss_account("m1", CLAUDE, cx));
        });
        assert!(cx.debug_bounds("account-dismiss").is_none());
        assert_eq!(drawn, (0, 0), "given up, beside the button: {listed}");
    }
}

// 完了の条件 2: what was sent and is not answered in time.
#[gpui::test]
fn a_command_of_an_account_sent_and_not_answered_draws_only_their_screen(app: &mut TestAppContext) {
    let (url, next) = ws_hub(&["account.default.set"]);
    let (root, cx) = accounts_window(app, 1280.);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    redraw(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| {
        root.update(cx, |root, cx| root.send_account("m1", CLAUDE, switching(), cx));
    });
    assert_eq!(next()["account"], "c2");
    assert_eq!(drawn, (0, 0), "sent");
    let drawn = drawn_by(&root, cx, |cx| {
        cx.executor()
            .advance_clock(switching().timeout() + Duration::from_secs(1))
    });
    let said = root.read_with(cx, |root, cx| page(root, cx).machines["m1"][CLAUDE].notice.clone());
    assert_eq!(said, Some(Err(i18n::text("common-no-reply").into_owned())));
    assert_eq!(drawn, (0, 0), "not answered");
}

// 完了の条件 2: the code of a login typed in the accounts by agent, Gasho's.
#[cfg(not(feature = "canary"))]
#[gpui::test]
fn typing_a_login_s_code_draws_only_the_accounts_screen(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    root.update(cx, |root, cx| {
        let login = json!({"loginId": "l1", "url": "https://example.com/auth", "needsCode": true});
        let machines = json!([{
            "id": "m1", "name": "box", "connected": true, "canManageAccounts": true,
            "accounts": {"claude": {"accounts": [], "login": login}},
        }]);
        live(root).machines.list = serde_json::from_value(machines).expect("a machine");
        let list = live(root).machines.list.clone();
        change_page(root, cx, |page| page.sync(&list, false));
        cx.notify();
    });
    redraw(&root, cx);
    let field = root.read_with(cx, |root, cx| page(root, cx).inputs().next().cloned());
    let field = field.expect("the code has its field");
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    redraw(&root, cx);
    // gpui draws the whole window again as the keys are taken up after the pointer.
    cx.simulate_input("a");
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("b"));
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "ab");
    assert_eq!(drawn, (0, 0));
}

// 完了の条件 2: a frame of what turns draws its layer alone.
#[gpui::test]
fn a_frame_of_what_turns_on_the_accounts_draws_neither_their_screen_nor_the_rest(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    root.update(cx, |root, cx| {
        change_page(root, cx, |page| {
            let row = page.machines.entry("m1".into()).or_default().entry(CLAUDE).or_default();
            row.pending = Some(("r1".into(), switching()));
        });
        cx.notify();
    });
    cx.run_until_parked();
    let layer = root.read_with(cx, |root, _| root.parts.over_screen.clone());
    assert_eq!(layer.read_with(cx, |layer, _| layer.drew()), 1, "its row turns");
    let before = drawn::times(layer.entity_id());
    let rest = drawn_by(&root, cx, |cx| cx.update(|_, cx| cx.notify(layer.entity_id())));
    assert_eq!(rest, (0, 0));
    assert_eq!(drawn::times(layer.entity_id()), before + 1);
}

// Drawn from gpui's cache, the screen misses nothing of the window's state it is drawn from.
#[gpui::test]
fn the_accounts_are_drawn_again_with_what_they_are_drawn_from(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    assert!(cx.debug_bounds("account-usage-0").is_none());
    root.update(cx, |root, cx| {
        let read = gasho_gpui::state::MachineUsage {
            error: Some("使用量を読めませんでした。".into()),
            ..Default::default()
        };
        let account = ("m1".into(), CLAUDE.into(), Some("c2".into()));
        live(root).machines.account_usage.insert(account, read);
        cx.notify();
    });
    cx.run_until_parked();
    bounds(cx, "account-usage-0");
}

// 完了の条件 2: gasho-web's focus, which stays on the control as the screen is drawn again.
#[gpui::test]
fn the_focus_stays_on_an_account_s_button_as_the_accounts_are_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    let button = if unified() {
        "accounts:m1/claude/c2/menu"
    } else {
        "accounts:m1/claude/c2/logout"
    };
    let mut tabs = 0;
    while focused(&root, cx) != button {
        cx.simulate_keystrokes("tab");
        tabs += 1;
        assert!(tabs < 60, "Tab does not come to it: on {}", focused(&root, cx));
    }
    let add = bounds(cx, "account-add").center();
    move_to(cx, add);
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), button, "the screen drawn again");
    redraw(&root, cx);
    assert_eq!(focused(&root, cx), button, "the window's state drawn again");
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").expect("a key"),
    });
    cx.run_until_parked();
    if unified() {
        assert!(
            root.read_with(cx, |root, _| root.menu.is_some()),
            "Enter opens its menu"
        );
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
    } else {
        bounds(cx, "account-dismiss");
    }
    assert_eq!(focused(&root, cx), button, "once Enter pressed it");
}

/// What is typed in the dialog that adds an account of `provider`, open with its first field focused, is in none of
/// the window's fields.
fn typed_in_the_dialog(app: &mut TestAppContext, provider: Provider) {
    let (root, cx) = accounts_window(app, 1280.);
    if provider == Provider::Claude {
        root.update(cx, |root, _| {
            let login = json!({"loginId": "l1", "url": "https://example.com/auth", "needsCode": true});
            let mut list = live(root).machines.list.to_vec();
            list[0] = serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "canManageAccounts": true,
                "accounts": {"claude": {"accounts": [], "login": login}},
            }))
            .expect("a machine");
            live(root).machines.list = list.into();
        });
    }
    root.update_in(cx, |root, window, cx| root.open_account_add("m1", provider, window, cx));
    redraw(&root, cx);
    cx.simulate_input("typed");
    cx.run_until_parked();
    let (text, own) = cx.update(|window, cx| {
        let root = root.read(cx);
        let focused = |field: &Entity<TextInput>| field.focus_handle(cx).is_focused(window);
        let own = root.own_fields(cx).any(focused);
        let mut fields = root.own_fields(cx).chain(root.additional_fields(cx));
        let field = fields
            .find(|field| focused(field))
            .expect("the first field has the focus");
        (field.read(cx).text().to_owned(), own)
    });
    assert_eq!(text, "typed", "{provider:?}");
    assert!(!own, "{provider:?}: it is one of Root's fields");
}

// 完了の条件 1.
#[gpui::test]
fn an_api_connection_is_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    typed_in_the_dialog(app, Provider::Api);
}

// 完了の条件 1.
#[gpui::test]
fn a_login_s_code_is_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    typed_in_the_dialog(app, Provider::Claude);
}

// Of the dialog's own fields, each says what it is for, and one it does not show says nothing.
#[gpui::test]
fn an_api_connection_s_context_takes_digits_alone(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    let tokens = root.read_with(cx, |root, cx| root.accounts.read(cx).add[AddField::Tokens].clone());
    let typed = |cx: &mut VisualTestContext| {
        tokens.update(cx, |field, cx| field.set_text("200,000 tokens", cx));
        root.update_in(cx, |root, window, cx| {
            root.account_add_event(AddField::Tokens, &InputEvent::Edited, window, cx)
        });
        tokens.read_with(cx, |field, _| field.text().to_owned())
    };
    assert_eq!(typed(cx), "200,000 tokens", "no form is open");
    root.update_in(cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx)
    });
    assert_eq!(typed(cx), "200000");
}

// What the IME converts takes the keys first: Esc does not reach the dialog.
#[gpui::test]
fn the_keys_of_a_name_being_converted_do_not_reach_the_dialog(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    root.update_in(cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx)
    });
    redraw(&root, cx);
    let field = cx.update(|window, cx| {
        let root = root.read(cx);
        let mut fields = root.own_fields(cx).chain(root.additional_fields(cx));
        let field = fields.find(|field| field.focus_handle(cx).is_focused(window));
        field.cloned().expect("the name has the focus as the dialog opens")
    });
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "しゃない", None, window, cx);
        })
    });
    cx.simulate_keystrokes("escape");
    assert!(dialog_open(&root, cx), "Esc is the IME's");
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert!(!dialog_open(&root, cx), "converted, Esc closes the dialog");
}

// The connection lost, the screen stays and says so of what was sent; signed out, nothing of it is left for who signs
// in next.
#[gpui::test]
fn the_accounts_outlive_a_lost_connection_and_not_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    let kept = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            let row = page(root, cx).machines.get("m1")?.get(CLAUDE)?;
            Some((row.pending.is_some(), row.notice.clone()))
        })
    };
    root.update(cx, |root, cx| {
        change_page(root, cx, |page| {
            let row = page.machines.entry("m1".into()).or_default().entry(CLAUDE).or_default();
            row.pending = Some(("r1".into(), switching()));
        });
    });
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    bounds(cx, "accounts-title");
    assert_eq!(kept(cx), Some((false, Some(Err(result_lost().into_owned())))));
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Unauthorized, cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(kept(cx), None, "forgotten");
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_accounts(app: &mut TestAppContext) {
    let (root, cx) = accounts_window(app, 1280.);
    root.update(cx, |root, cx| {
        let mut list = live(root).machines.list.to_vec();
        list[0].sessions = (0..500)
            .map(|i| gasho_gpui::state::SessionInfo {
                session_id: format!("s{i}"),
                cwd: format!("/worktrees/{i}"),
                managed: true,
                ..Default::default()
            })
            .collect();
        live(root).machines.list = list.into();
        cx.notify();
    });
    cx.run_until_parked();
    let over = ["accounts-title", "account-add"].map(|part| bounds(cx, part).center());
    let mut times: Vec<u128> = Vec::new();
    let drawn = drawn_by(&root, cx, |cx| {
        for i in 0..60 {
            let start = std::time::Instant::now();
            move_to(cx, over[i % 2]);
            cx.run_until_parked();
            times.push(start.elapsed().as_micros());
        }
    });
    times.sort_unstable();
    eprintln!(
        "the pointer moved: median {} µs, 95% {} µs, draws {drawn:?}",
        times[30], times[57]
    );
}

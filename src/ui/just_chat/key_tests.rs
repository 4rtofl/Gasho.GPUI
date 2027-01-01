// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Chat page by the keys, as gasho-web's Just Chat: Tab goes through its list, the buttons of the chat open and its
//! conversation, and Enter presses the one it is at.

#[cfg(feature = "canary")]
use gpui::Modifiers;
use gpui::{Entity, TestAppContext, VisualTestContext, point, px, size};

use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::{at, press_and_let_go, redraw, round_from_the_box, settle, tab, tab_to};
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, root_for_test};
use super::super::window_controls::{self, told};
use super::*;

/// A window on `page`, of a gasho-hub that answers nothing and a working server that starts chats of Claude Code alone,
/// with the chats `ids`, the latest first: the first's session s1 runs, and the others have none. With it, what waits
/// for the next message sent of a chat.
fn window<'a>(
    app: &'a mut TestAppContext,
    ids: &'static [&'static str],
    page: Page,
) -> (Entity<Root>, &'a mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(&["plugin.request", "session.launch", "session.remove"]);
    let (root, cx) = window_for_test(app, |cx| root_for_test("", "", cx));
    root.update(cx, |root, cx| {
        connect_for_test(root, &url, cx);
        let live = root.chat_live().unwrap();
        live.route = Route::JustChat;
        live.detail = None;
        live.link = Link::Online;
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "profiles": ["chat"],
            "agents": {"claude": {"status": "available", "canLaunch": true}},
            "sessions": [{
                "sessionId": "s1", "cwd": "/chats/c1", "managed": true, "status": "idle", "agent": "claude",
                "profile": "chat"
            }]
        }]))
        .unwrap();
        live.machines.received = true;
        live.machines.plugins = serde_json::from_value(json!([{
            "id": "just-chat", "enabled": true, "manifest": {"api": "1.30"}, "daemon": {"m1": {"state": "running"}}
        }]))
        .unwrap();
        let chats = (ids.iter().enumerate()).map(|(i, id)| {
            serde_json::from_value(json!({
                "id": id, "agent": "claude", "createdAt": 1_796_700_000_000_f64 - i as f64 * 1000.,
                "cwd": format!("/chats/{id}"), "sessionId": (i == 0).then_some("s1")
            }))
            .unwrap()
        });
        root.just_chat.as_mut(cx).page = ChatPage {
            snapshot: true,
            requested: HashSet::from(["m1".to_owned()]),
            lists: HashMap::from([("m1".to_owned(), Ok(chats.collect()))]),
            page,
            ..ChatPage::default()
        };
        root.chat_sync(cx);
        cx.notify();
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    settle(&root, cx);
    (root, cx, next)
}

fn key(id: &str) -> Key {
    Key::new("m1", id)
}

fn selected(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Key> {
    root.update(cx, |root, cx| root.chat_page_kept(cx).selected().cloned())
}

/// Whether the chat open is being renamed, and whether it is asked to be removed.
fn asked(root: &Entity<Root>, cx: &mut VisualTestContext) -> (bool, bool) {
    root.update(cx, |root, cx| {
        let chat = root.chat_page_kept(cx);
        (chat.editing, chat.confirm_remove)
    })
}

/// The page's own controls among those `gone` through.
fn of_the_page(gone: &[String]) -> Vec<&str> {
    gone.iter().filter_map(|at| at.strip_prefix("chat:")).collect()
}

/// Tab pressed until the focus is back where it began: the page's own controls it went through.
fn round(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    tab(root, cx, false);
    let first = at(root, cx);
    let mut gone = vec![first.clone()];
    for _ in 0..100 {
        tab(root, cx, false);
        let now = at(root, cx);
        if now == first {
            return of_the_page(&gone).into_iter().map(str::to_owned).collect();
        }
        gone.push(now);
    }
    panic!("Tab did not come round: {gone:?}");
}

#[gpui::test]
fn tab_goes_through_the_list_and_the_buttons_of_the_chat_open(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    let gone = round_from_the_box(&root, cx, false);
    let expected = [
        "chat-new",
        "chat-row/m1/c1",
        "chat-row/m1/c2",
        "chat-rename",
        "chat-remove",
    ];
    assert_eq!(of_the_page(&gone), expected, "{gone:?}");
    let sidebar = gone.iter().rposition(|at| at.starts_with("sidebar:")).unwrap();
    assert!(
        gone[..=sidebar].iter().all(|at| !at.starts_with("chat:")),
        "after the sidebar: {gone:?}"
    );
    let mut back = round_from_the_box(&root, cx, true);
    back.reverse();
    assert_eq!(back, gone);
}

// The rows are links: Enter opens one, and Space does nothing.
#[gpui::test]
fn enter_opens_the_chat_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    tab_to(&root, cx, "chat:chat-row/m1/c2");
    press_and_let_go(&root, cx, "space");
    assert_eq!(selected(&root, cx), Some(key("c1")));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(selected(&root, cx), Some(key("c2")));

    tab_to(&root, cx, "chat:chat-new");
    press_and_let_go(&root, cx, "enter");
    root.update(cx, |root, cx| {
        assert!(root.chat_page_kept(cx).page == Page::New);
    });
}

// Without a chat: 「Claude Code でチャットを始める」 and 「設定で変える」, and not the buttons of the agents that cannot be
// started there.
#[gpui::test]
fn tab_comes_to_the_buttons_that_start_a_chat(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, &[], Page::Latest);
    assert_eq!(round(&root, cx), ["chat-new", "chat-start-claude", "chat-settings"]);
    tab_to(&root, cx, "chat:chat-start-claude");
    press_and_let_go(&root, cx, "enter");
    let sent = next();
    assert_eq!(
        (&sent["type"], &sent["method"], &sent["params"]["agent"]),
        (&json!("plugin.request"), &json!("create"), &json!("claude"))
    );
    settle(&root, cx);
    assert_ne!(
        at(&root, cx),
        "chat:chat-start-claude",
        "it cannot be pressed meanwhile"
    );
    tab_to(&root, cx, "chat:chat-settings");
    press_and_let_go(&root, cx, "enter");
    root.update(cx, |root, _| {
        assert!(trial::settings_shown(root));
    });
}

#[gpui::test]
fn a_chat_is_renamed_by_the_keys(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    tab_to(&root, cx, "chat:chat-rename");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(asked(&root, cx), (true, false));
    assert_eq!(at(&root, cx), "a chat's name", "its field has the keys");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "chat:chat-save-name");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "chat:chat-cancel-name");
    press_and_let_go(&root, cx, "space");
    assert_eq!(asked(&root, cx), (false, false));
    settle(&root, cx);
    assert_eq!(at(&root, cx), format!("input {INPUT}"), "gone with the field");

    tab_to(&root, cx, "chat:chat-rename");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    root.update(cx, |root, cx| {
        let name = root.just_chat.read(cx).name.clone();
        name.update(cx, |input, cx| input.set_text("名前", cx));
    });
    tab_to(&root, cx, "chat:chat-save-name");
    press_and_let_go(&root, cx, "enter");
    let sent = next();
    assert_eq!(
        (&sent["method"], &sent["params"]),
        (&json!("rename"), &json!({"id": "c1", "title": "名前"}))
    );
}

// 4rtofl/Gasho.Epic#1260: opened by the mouse, the Viewer leaves the keys to the window, not to the field under it.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_new_name_of_a_chat_takes_no_keys_under_the_viewer(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    tab_to(&root, cx, "chat:chat-rename");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "a chat's name");
    cx.simulate_click(point(px(900.), px(450.)), Modifiers::none());
    root.update(cx, |root, cx| {
        // Too large to be read, which no gasho-hub is asked for.
        root.open_file_viewer("/chats/c1/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx);
    });
    settle(&root, cx);
    assert!(cx.debug_bounds("file-viewer").is_some());
    assert_eq!(asked(&root, cx), (true, false), "still renamed");
    assert_eq!(at(&root, cx), "the window's");
}

// gasho-web's page: the button pressed goes, and Tab goes on from where it was, to those that took its place.
#[gpui::test]
fn a_chat_is_removed_by_the_keys_once_asked(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    tab_to(&root, cx, "chat:chat-remove");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(asked(&root, cx), (false, true));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(asked(&root, cx), (false, true), "Enter again removes nothing");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "chat:chat-remove-confirm");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "chat:chat-remove-cancel");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(asked(&root, cx), (false, false));
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "chat:chat-rename");

    tab_to(&root, cx, "chat:chat-remove");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    tab(&root, cx, false);
    press_and_let_go(&root, cx, "enter");
    let sent = next();
    assert_eq!(
        (&sent["type"], &sent["sessionId"]),
        (&json!("session.remove"), &json!("s1")),
        "nothing was sent before"
    );
}

#[gpui::test]
fn tab_comes_to_what_starts_or_opens_a_chat_again(app: &mut TestAppContext) {
    let (root, cx, next) = window(app, &["c1", "c2"], Page::Chat(key("c2")));
    tab_to(&root, cx, "chat:chat-launch");
    root.update(cx, |root, cx| {
        root.change_chat(cx, |_, page| {
            page.opened(&key("c2")).conversation.phase = Phase::OpenFailed(Some("見つかりません。".into()));
            let Ok(chats) = page.lists.get_mut("m1").unwrap() else {
                unreachable!("the chats are read")
            };
            chats[1].session_id = Some("gone".into());
        });
        cx.notify();
    });
    settle(&root, cx);
    let gone = round(&root, cx);
    assert!(
        gone.ends_with(&["chat-reopen".to_owned(), "chat-start-new".to_owned()]),
        "{gone:?}"
    );
    tab_to(&root, cx, "chat:chat-reopen");
    press_and_let_go(&root, cx, "enter");
    let sent = next();
    assert_eq!(
        (&sent["method"], &sent["params"]["id"]),
        (&json!("open"), &json!("c2")),
        "what starts it was not pressed"
    );
}

#[gpui::test]
fn enter_and_space_press_no_button_of_the_page_without_the_focus(app: &mut TestAppContext) {
    let (root, cx, _next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| window.focus(&message, cx));
    redraw(&root, cx);
    for keys in ["enter", "space"] {
        press_and_let_go(&root, cx, keys);
        assert_eq!(asked(&root, cx), (false, false), "{keys}");
        assert_eq!(selected(&root, cx), Some(key("c1")), "{keys}");
    }
}

// 4rtofl/Gasho.Epic#1916: at the usual width, Windows drags the window by what is empty at the page's top: around
// 「新しいチャット」 and beside the chat's name, and not by what is pressed there, the field of its name too.
#[gpui::test]
fn on_windows_the_window_is_dragged_by_what_is_empty_at_the_page_s_top(app: &mut TestAppContext) {
    window_controls::show_for_test(true);
    let (root, cx, _next) = window(app, &["c1", "c2"], Page::Chat(key("c1")));
    let bounds =
        |id: &'static str, cx: &mut VisualTestContext| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    let new = bounds("chat-new", cx);
    assert!(!told::at(cx, new.center()), "it is pressed");
    assert!(told::at(cx, point(new.center().x, px(4.))), "over it");
    let rename = bounds("chat-rename", cx);
    assert!(!told::at(cx, rename.center()), "it is pressed");
    let beside = point(rename.left() - px(40.), rename.center().y);
    assert!(told::at(cx, beside), "between the name and the buttons");
    let left = new.left() - px(8.);
    told::sweep(cx, left, px(1400.));

    root.update(cx, |root, cx| root.chat_rename(cx));
    settle(&root, cx);
    told::sweep(cx, left, px(1400.));

    root.update(cx, |root, cx| root.chat_page(Page::New, cx));
    settle(&root, cx);
    assert!(told::at(cx, beside), "the first screen of a chat");
    told::sweep(cx, left, px(1400.));
}

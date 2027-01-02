// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screens explain (4rtofl/Gasho.Epic#1754): what helps only where one hesitates is in the bubble of the 「i」
//! beside a title, what one must know before a press stays shown, and what only says a title again is gone.

use gpui::{Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use gasho_gpui::launch::Launch;
use gasho_gpui::state::CODEX;
use gasho_gpui::usage::now_ms;
use gasho_gpui::worktree;

use super::accounts::unified::Provider;
use super::anim::set_motion_reduced;
use super::devices::{DeviceDialog, DeviceRevoke};
use super::dialogs::{Dialog, Repos};
use super::parts::window_for_test;
use super::settings::Category;
use super::tab_stops::reveal;
use super::tests::root_for_test;
use super::{LaunchFlow, LaunchPlacement, Root, Route, Screen};
use gasho_gpui::hub::DeviceInfo;

const HOUR: f64 = 3_600_000.;

/// 「この端末に通知する」 and 「ホームに出す通知」, by their cards' numbers.
const NOTIFY: &str = "settings-5";
const HOME: &str = "settings-8";

/// A working server that has all the screens explain: it can start each agent, keeps Reactions, has a repository
/// registered with a worktree, and a session that used tokens in the last hour.
fn machine() -> Value {
    let models = json!([{"id": "neon", "name": "Neon", "efforts": ["low", "high"]}]);
    let hour = (now_ms() / HOUR).floor() * HOUR;
    json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "folders": ["/repo"],
        "daemonVersion": "1.90.0", "canRemoveWorktree": true, "canReactions": true, "canAutomations": true,
        "canManageAccounts": true, "canAddApiAccount": true,
        "agents": {
            "codex": {"canLaunch": true, "status": "available", "models": models},
            "antigravity": {"canLaunch": true, "status": "available", "models": models}
        },
        "automations": [{
            "id": "a1", "name": "朝の確かめ", "enabled": true,
            "trigger": {"type": "schedule", "at": "09:00"}
        }],
        "repos": [{"path": "/repo", "worktrees": [
            {"path": "/repo", "branch": "main"}, {"path": "/repo-wt", "branch": "feat"}
        ]}],
        "folderRepos": [],
        "sessions": [{
            "sessionId": "s1", "cwd": "/repo-wt", "managed": true, "status": "idle", "name": "設計",
            "worktree": {"path": "/repo-wt", "repo": "/repo", "branch": "feat"},
            "tokenHours": [[hour, {"input": 10, "output": 20, "cacheWrite": 30, "cacheRead": 40}]]
        }]
    })
}

/// A window 1280 × 1000 on the settings, moving nothing.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.server = Some(
            serde_json::from_value(json!({
                "version": "1.0.0", "defaultAgent": "claude", "headings": [{"id": "h1", "title": "進行中"}],
                "homeNotificationKinds": ["done"], "agentDefaults": {}
            }))
            .unwrap(),
        );
        live.machines.list = serde_json::from_value(json!([machine()])).unwrap();
        root.go(Route::Settings, cx);
        root
    });
    cx.update(|window, cx| {
        window.activate_window();
        set_motion_reduced(cx, true);
    });
    cx.simulate_resize(size(px(1280.), px(1000.)));
    draw(&root, cx);
    (root, cx)
}

fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn act(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    f: impl FnOnce(&mut Root, &mut gpui::Window, &mut gpui::Context<Root>),
) {
    cx.update(|window, cx| root.update(cx, |root, cx| f(root, window, cx)));
    draw(root, cx);
}

fn find(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

#[track_caller]
fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    find(cx, selector).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// The bubble of the 「i」 `id`, while it shows.
fn bubble(cx: &mut VisualTestContext, id: &str) -> Option<Bounds<Pixels>> {
    find(cx, &format!("info-tip-bubble-{id}"))
}

/// Presses the 「i」 `id`.
#[track_caller]
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    let mark = at(cx, &format!("info-tip-{id}"));
    cx.simulate_click(mark.center(), Modifiers::none());
    draw(root, cx);
}

/// As [`press`], of one on the settings, scrolled to first: Gasho Canary's are in a dialog lower than what 「表示」 holds.
#[track_caller]
fn press_in_settings(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    let mark = at(cx, &format!("info-tip-{id}"));
    root.update(cx, |root, cx| reveal(mark, [&root.settings_page(cx).scroll]));
    draw(root, cx);
    press(root, cx, id);
}

fn show(root: &Entity<Root>, cx: &mut VisualTestContext, category: Category) {
    root.update(cx, |root, cx| {
        root.change_settings(cx, |settings| settings.nav.show(category))
    });
    draw(root, cx);
}

/// Goes to a screen with no 「i」 of its own: one drawn is the dialog's.
fn leave_the_settings(root: &Entity<Root>, cx: &mut VisualTestContext) {
    act(root, cx, |root, _, cx| root.go(Route::Accounts, cx));
    assert_eq!(find(cx, "info-tip-mark"), None);
}

fn dialog_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(
        cx,
        |root, cx| matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_some()),
    )
}

/// Opens `dialog` in place of the one open.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext, dialog: Dialog) {
    act(root, cx, |root, _, cx| {
        root.close_modal(cx);
        root.open_dialog(dialog, cx);
    });
}

fn device() -> DeviceInfo {
    DeviceInfo {
        id: "d1".into(),
        kind: "machine".into(),
        name: "build".into(),
        created_at: 1.,
        last_seen_at: None,
        current: false,
    }
}

// 4rtofl/Gasho.GPUI#887, 1: the 「i」 is right of the section's title, and its bubble comes over it, within the window.
#[test]
fn the_mark_beside_a_section_s_title_opens_its_bubble_over_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    show(&root, cx, Category::Notify);
    let (title, mark) = (at(cx, "settings-title-8"), at(cx, "info-tip-settings-8"));
    assert!(mark.left() >= title.right() && mark.left() - title.right() <= px(8.));
    assert!((mark.center().y - title.center().y).abs() <= px(1.));
    assert_eq!(bubble(cx, HOME), None, "not before it is pressed");
    press(&root, cx, HOME);
    let face = bubble(cx, HOME).expect("it shows");
    assert_eq!(face.bottom(), mark.top() - px(6.), "over the mark");
    assert!(face.left() < mark.left() && face.right() > mark.right());
    assert!(face.left() >= px(8.) && face.right() <= px(1280. - 8.) && face.size.width <= px(380.));
    // Pressed again, it goes.
    press(&root, cx, HOME);
    assert_eq!(bubble(cx, HOME), None);
}

// 1: the keys come to it as to a button.
#[test]
fn enter_and_space_open_and_close_the_bubble() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    show(&root, cx, Category::Notify);
    act(&root, cx, |root, window, cx| {
        let mark = root.settings_page(cx).stops.get("info-tip-settings-8", cx);
        window.focus(&mark, cx);
    });
    for key in ["enter", "space"] {
        cx.simulate_keystrokes(key);
        draw(&root, cx);
        assert!(bubble(cx, HOME).is_some(), "{key}");
        cx.simulate_keystrokes(key);
        draw(&root, cx);
        assert_eq!(bubble(cx, HOME), None, "{key} again");
    }
}

// 2
#[test]
fn a_press_outside_the_bubble_closes_it_and_one_in_it_does_not() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    show(&root, cx, Category::Notify);
    press(&root, cx, HOME);
    let face = bubble(cx, HOME).expect("it shows");
    cx.simulate_click(face.center(), Modifiers::none());
    draw(&root, cx);
    assert!(bubble(cx, HOME).is_some(), "pressed in it");
    cx.simulate_mouse_down(point(px(1270.), px(990.)), MouseButton::Left, Modifiers::none());
    draw(&root, cx);
    assert_eq!(bubble(cx, HOME), None);
}

// 3
#[test]
fn another_mark_pressed_closes_the_bubble_before_its_own_comes() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    show(&root, cx, Category::Notify);
    press(&root, cx, NOTIFY);
    assert!(bubble(cx, NOTIFY).is_some());
    press(&root, cx, HOME);
    assert_eq!(bubble(cx, NOTIFY), None);
    assert!(bubble(cx, HOME).is_some());
}

// 4
#[test]
fn escape_closes_the_bubble_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    show(&root, cx, Category::Notify);
    press(&root, cx, HOME);
    cx.simulate_keystrokes("escape");
    draw(&root, cx);
    assert_eq!(bubble(cx, HOME), None);
    at(cx, "settings-title-8");
}

// 5
#[test]
fn no_category_of_the_settings_has_a_badge_of_where_it_is_kept() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    cx.simulate_resize(size(px(1280.), px(4000.)));
    for category in [
        Category::General,
        Category::Display,
        Category::Language,
        Category::Notify,
        Category::Claude,
        Category::Codex,
        Category::Antigravity,
        Category::Qwen,
        Category::Sidebar,
        Category::Plugins,
        #[cfg(not(feature = "canary"))]
        Category::About,
        #[cfg(feature = "canary")]
        Category::Devices,
    ] {
        show(&root, cx, category);
        assert_eq!(find(cx, "settings-scope"), None, "{}", category as usize);
    }
}

// 11: of the settings: the agents' and the sidebar's cards have theirs, 「バージョン」 has none.
#[test]
fn the_cards_of_the_settings_have_their_marks_but_the_versions() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    cx.simulate_resize(size(px(1280.), px(4000.)));
    // Gasho Canary has the agents in one category, below.
    #[cfg(feature = "canary")]
    let agents: [(Category, &[&str]); 0] = [];
    #[cfg(not(feature = "canary"))]
    let agents = [
        (Category::Claude, &["default-agent-claude", "2", "3"][..]),
        (Category::Codex, &["default-agent-codex", "6"]),
        (Category::Antigravity, &["default-agent-antigravity", "9"]),
    ];
    for (category, ids) in ([(Category::Display, &["0"][..]), (Category::Sidebar, &["7"])].into_iter()).chain(agents) {
        show(&root, cx, category);
        for id in ids {
            press_in_settings(&root, cx, &format!("settings-{id}"));
            assert!(bubble(cx, &format!("settings-{id}")).is_some(), "{id}");
        }
    }
    #[cfg(feature = "canary")]
    for (category, id) in [
        (Category::Display, "settings-theme"),
        (Category::Language, "settings-language"),
        (Category::Sidebar, "settings-item-look"),
        (Category::Defaults, "defaults-agent"),
        (Category::Defaults, "defaults-claude"),
        (Category::Defaults, "defaults-codex"),
        (Category::Defaults, "defaults-antigravity"),
    ] {
        show(&root, cx, category);
        press_in_settings(&root, cx, id);
        assert!(bubble(cx, id).is_some(), "{id}");
    }
    // Gasho Canary has the versions in 「端末」.
    #[cfg(not(feature = "canary"))]
    {
        show(&root, cx, Category::About);
        at(cx, "version-row-0");
        assert_eq!(find(cx, "info-tip-mark"), None);
    }
}

// 6
#[test]
fn the_dialog_naming_a_worktree_says_what_an_empty_name_does_and_has_no_mark() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    leave_the_settings(&root, cx);
    let feat = worktree::key("m1", "/repo-wt");
    act(&root, cx, |root, window, cx| root.open_worktree_name(&feat, window, cx));
    // One line of `text-sm`.
    assert_eq!(at(cx, "worktree-name-says").size.height, px(20.));
    assert_eq!(find(cx, "info-tip-mark"), None);
    // The one naming many keeps what it does shown.
    act(&root, cx, |root, _, cx| {
        root.close_modal(cx);
        assert!(root.open_worktree_names(vec![feat.clone()], cx));
    });
    at(cx, "worktree-names-says");
    assert_eq!(find(cx, "info-tip-mark"), None);
}

// 7: closed by Esc or a press beside the dialog, the bubble goes alone: the dialog stays.
#[test]
fn the_dialog_renaming_a_session_says_where_else_the_name_changes_in_its_bubble() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    act(&root, cx, |root, window, cx| root.ask_rename("m1", "s1", window, cx));
    let id = "session-rename";
    assert_eq!(bubble(cx, id), None);
    let (title, mark) = (at(cx, "dialog-title"), at(cx, "info-tip-session-rename"));
    assert!(mark.left() >= title.right() && mark.left() - title.right() <= px(8.));
    press(&root, cx, id);
    assert!(bubble(cx, id).is_some());
    cx.simulate_keystrokes("escape");
    draw(&root, cx);
    assert_eq!(bubble(cx, id), None);
    assert!(dialog_open(&root, cx), "Esc closes the bubble alone");

    press(&root, cx, id);
    cx.simulate_click(point(px(5.), px(995.)), Modifiers::none());
    draw(&root, cx);
    assert_eq!(bubble(cx, id), None);
    assert!(dialog_open(&root, cx), "so does a press beside the dialog");
    cx.simulate_click(point(px(5.), px(995.)), Modifiers::none());
    draw(&root, cx);
    assert!(!dialog_open(&root, cx), "the next one closes the dialog");
}

// 8: nothing between the title and what follows it.
#[test]
fn what_only_said_a_title_again_is_gone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let name = root.read_with(cx, |root, cx| root.devices.read(cx).name.clone());
    open(&root, cx, Dialog::DeviceRename(DeviceDialog::new(&device()), name));
    let (title, field) = (at(cx, "device-rename-title"), at(cx, "device-rename-field"));
    assert_eq!(field.top() - title.bottom(), px(16.), "the device's name");

    act(&root, cx, |root, _, cx| {
        root.close_modal(cx);
        root.go(Route::Accounts, cx);
    });
    // One line of `text-xl`.
    assert_eq!(at(cx, "accounts-title").size.height, px(28.), "the accounts");

    act(&root, cx, |root, _, cx| root.new_session(LaunchPlacement::Modal, cx));
    // One line of `text-base`.
    assert_eq!(at(cx, "launcher-header").size.height, px(24.), "the launch form");
}

// 9
#[test]
fn an_api_connection_s_url_is_told_in_its_field_and_where_its_key_is_kept_under_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    leave_the_settings(&root, cx);
    act(&root, cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx);
    });
    let placeholder = root.read_with(cx, |root, cx| {
        let add = &root.accounts.read(cx).add;
        add[super::dialogs::AddField::Url].read(cx).placeholder().to_owned()
    });
    assert_eq!(placeholder, "Anthropic 互換の API の URL");
    at(cx, "account-add-key-says");
    assert_eq!(find(cx, "info-tip-mark"), None);
}

// 10: what a dialog asks to confirm is said before the press, in the dialog itself.
#[test]
fn what_is_asked_to_confirm_is_said_in_the_dialog() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    leave_the_settings(&root, cx);
    let feat = worktree::key("m1", "/repo-wt");
    let said = |cx: &mut VisualTestContext, what: &str| {
        assert!(at(cx, "confirm-says").size.height >= px(20.), "{what}");
        assert_eq!(find(cx, "info-tip-mark"), None, "{what}");
    };
    act(&root, cx, |root, _, cx| root.open_worktree_remove(&feat, cx));
    said(cx, "a worktree removed");
    act(&root, cx, |root, _, cx| {
        root.close_modal(cx);
        root.ask_remove("m1", "s1", cx);
    });
    said(cx, "a session removed");
    act(&root, cx, |root, _, cx| {
        root.close_modal(cx);
        root.open_repo_unregister("m1", "/repo", "repo", cx);
    });
    said(cx, "a repository taken off");
    open(&root, cx, Dialog::DeviceRevoke(DeviceRevoke::new(&device())));
    said(cx, "a device revoked");
    act(&root, cx, |root, _, cx| {
        root.close_modal(cx);
        root.go(Route::Home, cx);
        root.new_session(LaunchPlacement::Modal, cx);
        root.change_launcher(cx, |launcher| {
            launcher.flow = LaunchFlow::NeedsTrust {
                launch: Launch::at("m1", "/repo"),
                warnings: vec![],
            }
        });
    });
    assert!(at(cx, "confirm-says").size.height >= px(20.), "a folder trusted");
}

// 11
#[test]
fn the_registering_dialog_and_the_launch_form_have_their_marks() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    open(&root, cx, Dialog::Repos(Repos::default()));
    press(&root, cx, "repos");
    assert!(bubble(cx, "repos").is_some());

    act(&root, cx, |root, _, cx| {
        root.close_modal(cx);
        root.new_session(LaunchPlacement::Modal, cx);
    });
    press(&root, cx, "launch-folder");
    assert!(bubble(cx, "launch-folder").is_some());
    // Only Claude Code trusts folders.
    act(&root, cx, |root, _, cx| {
        root.change_launcher(cx, |launcher| launcher.agent = Some(CODEX));
    });
    assert_eq!(find(cx, "info-tip-launch-folder"), None);
}

// 11: a new Reaction says when what it does is decided, under its emoji; one changed has nothing to say.
#[test]
fn a_new_reaction_says_what_is_decided_later() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    act(&root, cx, |root, window, cx| {
        root.open_reaction_dialog(None, window, cx)
    });
    let (emoji, says) = (at(cx, "reaction-emoji-none"), at(cx, "reaction-dialog-says"));
    assert!(says.top() > emoji.bottom());
    act(&root, cx, |root, window, cx| {
        root.close_modal(cx);
        root.open_reaction_dialog(Some(("m1".into(), "a1".into())), window, cx);
    });
    at(cx, "modal-panel");
    assert_eq!(find(cx, "reaction-dialog-says"), None);
}

// 11: the home's notes on its tokens.
#[test]
fn the_home_s_tiles_of_tokens_have_their_marks() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    cx.simulate_resize(size(px(1280.), px(4000.)));
    act(&root, cx, |root, _, cx| {
        if let Screen::Connected(live) = &mut root.screen {
            let today = gasho_gpui::dashboard::token_day_of(now_ms());
            let days = vec![gasho_gpui::state::TokenDay(today, 100)];
            live.machines.token_days = Some([("m1".to_owned(), days)].into());
        }
        root.go(Route::Home, cx);
    });
    for id in ["token-breakdown", "token-heatmap"] {
        press(&root, cx, id);
        let face = bubble(cx, id).unwrap_or_else(|| panic!("{id}"));
        assert!(face.size.width <= px(250.), "{id}");
    }
    assert_eq!(find(cx, "heatmap-note"), None);
}

// 11
#[test]
fn just_chat_s_working_server_has_its_mark() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    act(&root, cx, |root, _, cx| {
        if let Screen::Connected(live) = &mut root.screen {
            live.machines.plugins = serde_json::from_value(json!([{
                "id": "just-chat", "enabled": true, "manifest": {"api": "1.30"},
                "daemon": {"m1": {"state": "running"}}
            }]))
            .unwrap();
        }
        root.open_plugin_settings("just-chat", cx);
    });
    press(&root, cx, "chat-server");
    assert!(bubble(cx, "chat-server").is_some());
}

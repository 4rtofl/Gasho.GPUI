// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What 「リポジトリを追加」 is done by (4rtofl/Gasho.GPUI#649), tried on a window as a person does: what is pressed and
//! typed, what gasho-hub is sent, and what is drawn once it answers.

use std::time::Duration;

use gasho_gpui::worktree;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::super::dialogs::Dialog;
use super::super::super::parts::window_for_test;
use super::super::super::tests::root_for_test;
use super::super::super::{PALETTE, Root, Route, ws};
use super::super::heading::tests::{connect_to, live};

/// The working server m1 (box) with /r/app registered, and /r/nakamaba and /r/audipp to register.
fn box_() -> Value {
    json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "1.99.0",
        "folders": ["/home/me/work"], "sessions": [],
        "repos": [{"path": "/r/app", "worktrees": [{"path": "/r/app", "branch": "main"}]}],
        "folderRepos": [
            {"path": "/r/app", "worktreeCount": 1},
            {"path": "/r/nakamaba", "worktreeCount": 1},
            {"path": "/r/audipp", "worktreeCount": 1}
        ]
    })
}

/// `machine` with the repository at `path` registered too.
fn with_repo(mut machine: Value, path: &str) -> Value {
    let repo = json!({"path": path, "worktrees": [
        {"path": path, "branch": "main"}, {"path": format!("{path}-wt"), "branch": "wt"}
    ]});
    machine["repos"].as_array_mut().expect("its repositories").push(repo);
    machine
}

/// A window of `width` on the home page, connected to the working servers `machines`.
fn window(app: &mut TestAppContext, machines: Vec<Value>, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let live = live(&mut root);
        live.route = Route::Home;
        live.detail = None;
        live.machines.list = serde_json::from_value::<Vec<gasho_gpui::state::MachineInfo>>(json!(machines))
            .expect("the working servers")
            .into();
        root
    });
    cx.simulate_resize(size(px(width), px(900.)));
    settle(&root, cx);
    (root, cx)
}

/// Lets what comes in come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    cx.debug_bounds(selector.to_owned().leak()).is_some()
}

fn press_with(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str, button: MouseButton) {
    let at = cx
        .debug_bounds(selector.to_owned().leak())
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, button, Modifiers::none());
    cx.simulate_mouse_up(at, button, Modifiers::none());
    settle(root, cx);
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    press_with(root, cx, selector, MouseButton::Left);
}

fn event(root: &Entity<Root>, cx: &mut VisualTestContext, message: Value) {
    let event = ws::Event::Message(serde_json::from_value(message).expect("a message of gasho-hub"));
    root.update(cx, |root, cx| root.ws_event(event, cx));
    settle(root, cx);
}

/// gasho-hub answers the command `sent`.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, sent: &Value, result: Value) {
    let message =
        json!({"type": "command.result", "requestId": sent["requestId"], "machine": sent["machine"], "result": result});
    event(root, cx, message);
}

fn dialog_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| live(root).dialog(cx).is_some())
}

/// The commands `kinds` the window sends from now on.
fn sent(root: &Entity<Root>, cx: &mut VisualTestContext, kinds: &[&'static str]) -> impl Fn() -> Option<Value> + use<> {
    let kinds = kinds.to_vec();
    root.update(cx, |root, cx| connect_to(root, kinds, cx))
}

/// The selector of the sidebar's row of the worktree `path` on m1.
fn worktree_row(path: &str) -> String {
    format!("sortable-{}", worktree::key("m1", path))
}

// 完了の条件 1: 「リポジトリを追加」を押して一覧のリポジトリを選んだとき、`repo.register` が送られ、ダイアログを開かずに
// サイドバーに出る.
#[test]
fn a_repository_picked_is_registered_without_a_dialog_and_shows_lit_in_the_sidebar() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 1400.);
    let sent = sent(&root, cx, &["repo.register"]);
    assert!(!drawn(cx, "repo-add-panel"));
    press(&root, cx, "repo-add");
    assert!(drawn(cx, "repo-add-panel"));
    assert!(!drawn(cx, "repo-add-offer-m1:/r/app"), "registered already");
    assert!(!drawn(cx, &worktree_row("/r/nakamaba")));

    press(&root, cx, "repo-add-offer-m1:/r/nakamaba");
    let wire = sent().expect("repo.register");
    assert_eq!((&wire["machine"], &wire["path"]), (&json!("m1"), &json!("/r/nakamaba")));
    assert!(!dialog_open(&root, cx));
    // One at a time.
    press(&root, cx, "repo-add-offer-m1:/r/audipp");
    assert_eq!(sent(), None);

    answer(&root, cx, &wire, json!({"ok": true, "path": "/r/nakamaba"}));
    event(
        &root,
        cx,
        json!({"type": "machine", "machine": with_repo(box_(), "/r/nakamaba")}),
    );
    assert!(!dialog_open(&root, cx));
    assert!(drawn(cx, &worktree_row("/r/nakamaba")));
    assert!(drawn(cx, "repo-added-in-list"), "lit in the sidebar");
    assert!(drawn(cx, "repo-add-panel"), "another can be registered");
    assert!(drawn(cx, "repo-add-done-m1:/r/nakamaba"));
    assert!(drawn(cx, "repo-add-offer-m1:/r/audipp"));
}

/// The list goes to the repository registered, wherever it is in it.
#[test]
fn the_sidebar_scrolls_to_the_repository_registered() {
    let mut machine = box_();
    machine["repos"] = (0..40)
        .map(|i| json!({"path": format!("/r/a{i:02}"), "worktrees": [{"path": format!("/r/a{i:02}"), "branch": "main"}]}))
        .collect();
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![machine.clone()], 1400.);
    let sent = sent(&root, cx, &["repo.register"]);
    press(&root, cx, "repo-add");
    press(&root, cx, "repo-add-offer-m1:/r/nakamaba");
    let wire = sent().expect("repo.register");
    // Told of in the list before the answer comes, or after: either way it is brought into view.
    event(
        &root,
        cx,
        json!({"type": "machine", "machine": with_repo(machine, "/r/nakamaba")}),
    );
    answer(&root, cx, &wire, json!({"ok": true, "path": "/r/nakamaba"}));
    let list = cx.debug_bounds("sidebar-list").expect("the list");
    let lit = cx.debug_bounds("repo-added-in-list").expect("lit in the sidebar");
    assert!(
        lit.top() >= list.top() && lit.bottom() <= list.bottom(),
        "{lit:?} in {list:?}"
    );
}

// 完了の条件 2: 登録した行の「セッションを始める」を押すと、そのリポジトリの main の worktree でセッションが始まる.
#[test]
fn the_session_of_the_repository_registered_starts_in_its_main_worktree() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 1400.);
    let sent = sent(&root, cx, &["repo.register", "session.launch"]);
    press(&root, cx, "repo-add");
    press(&root, cx, "repo-add-offer-m1:/r/nakamaba");
    let wire = sent().expect("repo.register");
    answer(&root, cx, &wire, json!({"ok": true, "path": "/r/nakamaba"}));
    event(
        &root,
        cx,
        json!({"type": "machine", "machine": with_repo(box_(), "/r/nakamaba")}),
    );

    press(&root, cx, "repo-add-start-m1:/r/nakamaba");
    let wire = sent().expect("session.launch");
    assert_eq!(wire["type"], "session.launch");
    assert_eq!((&wire["machine"], &wire["cwd"]), (&json!("m1"), &json!("/r/nakamaba")));
    assert!(!drawn(cx, "repo-add-panel"));
    assert!(!drawn(cx, "repo-added-in-list"));
    answer(&root, cx, &wire, json!({"ok": true, "sessionId": "new"}));
    root.update(cx, |root, _| {
        assert!(matches!(&live(root).route, Route::Session { machine, session_id } if machine == "m1" && session_id == "new"));
    });
}

// 完了の条件 3: 検索の欄に `/` から始まるパスを入れて選ぶと、そのフォルダーの登録が送られる。gasho-daemon が断ったとき、
// その理由が行の下に出る.
#[test]
fn a_path_typed_is_registered_and_why_it_could_not_be_shows_under_its_row() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 1400.);
    let sent = sent(&root, cx, &["repo.register"]);
    press(&root, cx, "repo-add");
    cx.simulate_input("/home/me/notes/");
    settle(&root, cx);
    assert!(!drawn(cx, "repo-add-offer-m1:/r/audipp"), "the folder typed alone");
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    let wire = sent().expect("repo.register");
    assert_eq!(
        (&wire["machine"], &wire["path"]),
        (&json!("m1"), &json!("/home/me/notes"))
    );

    answer(
        &root,
        cx,
        &wire,
        json!({"ok": false, "error": "git のリポジトリではありません。"}),
    );
    let row = cx
        .debug_bounds("repo-add-offer-m1:/home/me/notes")
        .expect("its row stays");
    let why = cx.debug_bounds("repo-add-refused").expect("why it was refused");
    assert!(why.top() >= row.bottom(), "{why:?} under {row:?}");
    root.read_with(cx, |root, cx| {
        assert_eq!(
            root.sidebar_view.read(cx).add_repo.refusal(),
            Some("git のリポジトリではありません。")
        );
    });

    // Typing on takes it away, and the folder is registered as the repository gasho-daemon answers with.
    cx.simulate_input("web");
    settle(&root, cx);
    assert!(!drawn(cx, "repo-add-refused"));
    press(&root, cx, "repo-add-offer-m1:/home/me/notes/web");
    let wire = sent().expect("repo.register");
    assert_eq!(wire["path"], "/home/me/notes/web");
    answer(&root, cx, &wire, json!({"ok": true, "path": "/home/me/web"}));
    event(
        &root,
        cx,
        json!({"type": "machine", "machine": with_repo(box_(), "/home/me/web")}),
    );
    assert!(drawn(cx, "repo-add-done-m1:/home/me/web"));
    assert!(drawn(cx, "repo-add-offer-m1:/r/audipp"), "what was typed is gone");
}

/// With several working servers, the folder typed is offered on each connected, and registered on the one picked.
#[test]
fn a_path_typed_is_registered_on_the_working_server_picked() {
    let mut linux = box_();
    (linux["id"], linux["name"]) = (json!("m2"), json!("linux"));
    let offline = json!({"id": "m3", "name": "mini", "connected": false, "sessions": []});
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_(), linux, offline], 1400.);
    let sent = sent(&root, cx, &["repo.register"]);
    press(&root, cx, "repo-add");
    cx.simulate_input("/srv/app");
    settle(&root, cx);
    assert!(drawn(cx, "repo-add-offer-m1:/srv/app"));
    assert!(!drawn(cx, "repo-add-offer-m3:/srv/app"));
    press(&root, cx, "repo-add-offer-m2:/srv/app");
    let wire = sent().expect("repo.register");
    assert_eq!((&wire["machine"], &wire["path"]), (&json!("m2"), &json!("/srv/app")));
}

// 完了の条件 4: 「GitHub から clone…」を押すと clone の画面が開き、clone が終わったあとリポジトリがサイドバーに出る.
#[test]
fn the_clone_opens_from_the_panel_and_what_it_cloned_shows_lit_in_the_sidebar() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 1400.);
    let sent = sent(&root, cx, &["repo.clone", "repo.register"]);
    press(&root, cx, "repo-add");
    press(&root, cx, "repo-add-clone");
    assert!(!drawn(cx, "repo-add-panel"));
    root.update(cx, |root, cx| {
        assert!(matches!(live(root).dialog(cx), Some(Dialog::ClonePalette(_))))
    });

    // The repository, the folder it goes in, and its name.
    cx.simulate_input("owner/cloned");
    settle(&root, cx);
    for _ in 0..3 {
        cx.simulate_keystrokes("enter");
        settle(&root, cx);
    }
    let wire = sent().expect("repo.clone");
    assert_eq!(wire["type"], "repo.clone");
    answer(&root, cx, &wire, json!({"ok": true, "path": "/home/me/work/cloned"}));
    let wire = sent().expect("repo.register");
    assert_eq!(wire["path"], "/home/me/work/cloned");
    answer(&root, cx, &wire, json!({"ok": true, "path": "/home/me/work/cloned"}));
    event(
        &root,
        cx,
        json!({"type": "machine", "machine": with_repo(box_(), "/home/me/work/cloned")}),
    );
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    assert!(!dialog_open(&root, cx));
    assert!(drawn(cx, &worktree_row("/home/me/work/cloned")));
    assert!(drawn(cx, "repo-added-in-list"));
}

// 完了の条件 5: 分け方が「リポジトリごと」でないとき、worktree の行の右クリックのメニューから、そのリポジトリの登録を外せる.
#[test]
fn a_worktree_s_menu_takes_its_repository_off_where_no_heading_does() {
    for (grouping, offered) in [
        (Grouping::Flat, true),
        (Grouping::Status, true),
        (Grouping::Repo, false),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![with_repo(box_(), "/r/nakamaba")], 1400.);
        let sent = sent(&root, cx, &["repo.unregister"]);
        root.update(cx, |root, cx| root.pick_grouping(grouping, cx));
        settle(&root, cx);
        press_with(&root, cx, &worktree_row("/r/nakamaba-wt"), MouseButton::Right);
        assert!(root.read_with(cx, |root, _| root.menu.is_some()), "{grouping:?}");
        assert_eq!(drawn(cx, "menu-worktree-unregister"), offered, "{grouping:?}");
        if !offered {
            continue;
        }
        press(&root, cx, "menu-worktree-unregister");
        root.update(cx, |root, cx| {
            assert!(
                matches!(live(root).dialog(cx), Some(Dialog::RepoUnregister(d)) if d.machine == "m1" && d.path == "/r/nakamaba"),
                "it asks before it takes it off"
            );
        });
        root.update(cx, |root, cx| root.unregister_from_heading(cx));
        assert_eq!(sent().expect("repo.unregister")["path"], "/r/nakamaba");
    }
}

/// The keys go through the menu's items in the order they show, and each does what it says.
#[test]
fn the_keys_of_a_worktree_s_menu_reach_the_item_that_takes_its_repository_off() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![with_repo(box_(), "/r/nakamaba")], 1400.);
    root.update(cx, |root, cx| root.pick_grouping(Grouping::Flat, cx));
    settle(&root, cx);
    press_with(&root, cx, &worktree_row("/r/nakamaba-wt"), MouseButton::Right);
    cx.simulate_keystrokes("down down enter");
    settle(&root, cx);
    root.update(cx, |root, cx| {
        assert!(matches!(live(root).dialog(cx), Some(Dialog::RepoUnregister(d)) if d.path == "/r/nakamaba"));
    });
}

// 完了の条件 6: 読めないリポジトリがあるとき、パネルの一番上に理由が出て、そこから登録を外せる.
#[test]
fn a_repository_that_cannot_be_read_is_told_of_first_and_can_be_taken_off() {
    let mut machine = box_();
    machine["repos"].as_array_mut().unwrap().push(json!({
        "path": "/r/gone", "worktrees": [], "error": "リポジトリを読めません。フォルダーが無くなったか、git のリポジトリではなくなっています。"
    }));
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![machine], 1400.);
    let sent = sent(&root, cx, &["repo.unregister"]);
    assert!(!drawn(cx, &worktree_row("/r/gone")), "the sidebar has no row of it");
    press(&root, cx, "repo-add");
    let gone = cx.debug_bounds("repo-add-unreadable-m1:/r/gone").expect("its row");
    let why = cx.debug_bounds("repo-add-why-m1:/r/gone").expect("why");
    let offer = cx.debug_bounds("repo-add-offer-m1:/r/audipp").expect("one to register");
    assert!(
        why.top() >= gone.top() && why.bottom() <= gone.bottom(),
        "{why:?} in {gone:?}"
    );
    assert!(gone.bottom() <= offer.top(), "{gone:?} over {offer:?}");

    press(&root, cx, "repo-add-unregister-m1:/r/gone");
    assert!(!drawn(cx, "repo-add-panel"));
    root.update(cx, |root, cx| {
        assert!(
            matches!(live(root).dialog(cx), Some(Dialog::RepoUnregister(d)) if d.machine == "m1" && d.path == "/r/gone")
        );
    });
    root.update(cx, |root, cx| root.unregister_from_heading(cx));
    assert_eq!(sent().expect("repo.unregister")["path"], "/r/gone");
}

// 完了の条件 7: リポジトリが 1 つも無いとき、一覧の場所の「リポジトリを追加」を押すと、同じパネルが開く.
#[test]
fn with_no_repository_the_list_s_place_has_a_button_that_opens_the_panel() {
    let mut none = box_();
    none["repos"] = json!([]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![none], 1400.);
    assert!(drawn(cx, "repo-none"));
    press(&root, cx, "repo-add-first");
    assert!(drawn(cx, "repo-add-panel"));
    let (panel, button) = (
        cx.debug_bounds("repo-add-panel").unwrap(),
        cx.debug_bounds("repo-add").unwrap(),
    );
    assert_eq!(panel.top(), button.top(), "where the button of the heading opens it");

    event(&root, cx, json!({"type": "machine", "machine": box_()}));
    assert!(!drawn(cx, "repo-none"));

    // Offline, nothing is known of its repositories.
    let mut app = TestAppContext::single();
    let offline = json!({"id": "m1", "name": "box", "connected": false, "sessions": []});
    let (_root, cx) = window(&mut app, vec![offline], 1400.);
    assert!(!drawn(cx, "repo-none"));
}

/// Beside the sidebar on a wide window; in the drawer, below its button and within the window. A press outside, its
/// button again, and Esc close it.
#[test]
fn the_panel_opens_beside_the_sidebar_or_below_its_button_and_closes() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 1400.);
    for close in ["button", "outside", "escape"] {
        press(&root, cx, "repo-add");
        assert!(drawn(cx, "repo-add-panel"), "{close}");
        cx.update(|window, cx| {
            assert!(
                root.read(cx).sidebar_view.read(cx).add_repo.focused(window, cx),
                "typed in at once"
            );
        });
        match close {
            "button" => press(&root, cx, "repo-add"),
            "outside" => {
                cx.simulate_mouse_down(gpui::point(px(1200.), px(700.)), MouseButton::Left, Modifiers::none());
                cx.simulate_mouse_up(gpui::point(px(1200.), px(700.)), MouseButton::Left, Modifiers::none());
                settle(&root, cx);
            }
            _ => {
                cx.simulate_keystrokes("escape");
                settle(&root, cx);
            }
        }
        assert!(!drawn(cx, "repo-add-panel"), "{close}");
    }

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 390.);
    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(&root, cx);
    press(&root, cx, "repo-add");
    let button = cx.debug_bounds("repo-add").unwrap();
    let panel = cx.debug_bounds("repo-add-panel").expect("the panel");
    assert!(panel.top() >= button.bottom(), "{panel:?} below {button:?}");
    assert_eq!((panel.left(), panel.right()), (px(8.), px(382.)));
    // Past the drawer's edge too, a press in the panel is its own.
    press(&root, cx, "repo-add-offer-m1:/r/nakamaba");
    assert!(drawn(cx, "repo-add-panel"));
}

/// The panel goes with the sidebar's list it is in: the window narrowed, or the settings opened over it, the keys go on
/// elsewhere.
#[test]
fn the_panel_closes_with_the_list_it_is_in() {
    for narrowed in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![box_()], 1400.);
        press(&root, cx, "repo-add");
        assert!(drawn(cx, "repo-add-panel"));
        if narrowed {
            cx.simulate_resize(size(px(390.), px(900.)));
        } else {
            root.update(cx, |root, cx| root.go(Route::Settings, cx));
        }
        settle(&root, cx);
        cx.update(|window, cx| {
            let add = &root.read(cx).sidebar_view.read(cx).add_repo;
            assert!(!add.is_open(), "narrowed: {narrowed}");
            assert!(!add.focused(window, cx));
        });
        assert!(!drawn(cx, "menu-backdrop"), "narrowed: {narrowed}");
    }
}

/// The command palette's item opens it however the sidebar is: folded, in the drawer, or behind the settings.
#[test]
fn the_command_palette_s_item_shows_the_panel_however_the_sidebar_is() {
    for (width, collapsed, route) in [
        (1400., true, Route::Home),
        (1400., false, Route::Settings),
        (390., false, Route::Home),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![box_()], width);
        root.update(cx, |root, cx| {
            root.go(route.clone(), cx);
            root.sidebar.collapsed = collapsed;
        });
        settle(&root, cx);
        cx.update(|window, cx| root.update(cx, |root, cx| root.toggle_palette(window, cx)));
        root.update(cx, |root, cx| root.set_value(PALETTE, "リポジトリを登録", cx));
        settle(&root, cx);
        cx.update(|window, cx| root.update(cx, |root, cx| root.run_palette_row(0, window, cx)));
        settle(&root, cx);
        assert!(!dialog_open(&root, cx));
        assert!(drawn(cx, "repo-add-panel"), "{width} {collapsed} {route:?}");
    }
}

/// The connection lost, whether it was registered is not known, and it can be asked for again.
#[test]
fn a_connection_lost_while_registering_is_told_and_leaves_it_to_be_asked_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![box_()], 1400.);
    let sent = sent(&root, cx, &["repo.register"]);
    press(&root, cx, "repo-add");
    press(&root, cx, "repo-add-offer-m1:/r/nakamaba");
    sent().expect("repo.register");
    let lost = ws::Event::Reconnecting { error: "gone".into() };
    root.update(cx, |root, cx| root.ws_event(lost, cx));
    settle(&root, cx);
    assert!(drawn(cx, "repo-add-refused"));
    press(&root, cx, "repo-add-offer-m1:/r/nakamaba");
    assert_eq!(sent().expect("asked again")["path"], "/r/nakamaba");
}

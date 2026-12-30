// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The header over a session as egpui's Dynamic Island (4rtofl/Gasho.GPUI#1071), over the plugins of [`super::header`].

use egpui::DynamicIslandState as Shown;
use gasho_gpui::i18n::{HEBREW, use_language_on_this_thread};
use gpui::Point;

use super::super::super::tab_stops::session_tests::{press_and_let_go, tab_until};
use super::super::super::{Popover, SidePanel, window_controls};
use super::header::{GROUP, at_panel, open, plugins};
use super::places::{bounds, gives, has, header_kit, m1, one, read, screen, tells};
use super::*;

const ISLAND: &str = "dynamic-island";
const MORE: &str = "island-more";
const CLOSE: &str = "island-close";

/// The window of [`screen`], `width` wide, its header an island.
fn island(
    app: &mut TestAppContext,
    width: f32,
    more: Value,
    plugins: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx, sent) = screen(app, more, plugins);
    root.update(cx, |root, cx| root.set_island_header(true, cx));
    cx.simulate_resize(size(px(width), px(900.)));
    rest(&root, cx);
    (root, cx, sent)
}

/// Drawn until what moves has come to rest.
fn rest(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(root, cx);
    }
}

fn laid(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    bounds(selector, cx).unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn press_at(root: &Entity<Root>, cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_click(at, Modifiers::none());
    rest(root, cx);
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let at = laid(cx, selector).center();
    press_at(root, cx, at);
}

/// The island opened by its 「＋」, 28px wide in the padding of its end, without the pointer coming over it before.
fn press_plus(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let island = laid(cx, ISLAND);
    press_at(root, cx, point(island.right() - px(23.), island.center().y));
    assert_eq!(shown(root, cx), Shown::Expanded);
}

fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Shown {
    root.read_with(cx, |root, cx| root.island_shown(cx))
}

fn point_at(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

/// Somewhere in the conversation out of the island.
fn elsewhere(cx: &mut VisualTestContext) -> Point<Pixels> {
    let conversation = laid(cx, "conversation");
    point(conversation.left() + px(20.), conversation.center().y)
}

/// 4rtofl/Gasho.GPUI#1071 (1): switched on, the open session has the island in place of the row, 10px under the top of the
/// conversation and in the middle of it, and nothing hides it; switched off, the row is back.
#[gpui::test]
fn the_island_takes_the_place_of_the_row_as_it_is_switched(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({"gitBranch": "main"}), plugins());
    let row = laid(cx, "conversation");
    assert!(bounds("session-header", cx).is_some() && bounds("tabs-header", cx).is_some());
    root.update(cx, |root, cx| root.set_island_header(true, cx));
    rest(&root, cx);
    assert!(bounds("session-header", cx).is_none() && bounds("tabs-header", cx).is_none());
    let (conversation, island) = (laid(cx, "conversation"), laid(cx, ISLAND));
    assert_eq!(conversation.top(), row.top() - px(44.), "it has the room of the row");
    assert_eq!(island.top(), conversation.top() + px(10.));
    assert!((island.center().x - conversation.center().x).abs() <= px(1.));
    assert_eq!(shown(&root, cx), Shown::Collapsed);
    assert!(bounds(CLOSE, cx).is_none());

    root.update(cx, |root, cx| root.set_island_header(false, cx));
    rest(&root, cx);
    assert!(bounds("session-header", cx).is_some() && bounds("tabs-header", cx).is_some());
    assert!(bounds(ISLAND, cx).is_none());
    assert_eq!(laid(cx, "conversation"), row);
}

/// 4rtofl/Gasho.GPUI#1071 (1): a header hidden before is there as the island all the same, and in a narrow window too,
/// whose top bar has no button for it.
#[gpui::test]
fn the_island_is_there_where_the_row_was_hidden(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({}), plugins());
    root.update(cx, |root, cx| root.toggle_header(cx));
    root.update(cx, |root, cx| root.set_island_header(true, cx));
    rest(&root, cx);
    assert!(bounds(ISLAND, cx).is_some());
    cx.simulate_resize(size(px(402.), px(874.)));
    rest(&root, cx);
    assert!(bounds(ISLAND, cx).is_some() && bounds("top-bar-name", cx).is_some());
    assert!(bounds("top-bar-header", cx).is_none());
    root.update(cx, |root, cx| root.set_island_header(false, cx));
    rest(&root, cx);
    assert!(bounds("top-bar-header", cx).is_some());
}

/// 4rtofl/Gasho.GPUI#1071 (3).
#[gpui::test]
fn the_pointer_opens_the_island_and_it_closes_250ms_after_the_pointer_left(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 1800., json!({"gitBranch": "main"}), plugins());
    let at = laid(cx, ISLAND).center();
    point_at(cx, at);
    assert_eq!(shown(&root, cx), Shown::Expanded);
    rest(&root, cx);
    assert_eq!(shown(&root, cx), Shown::Expanded, "while the pointer is there");
    let parts = [
        "meta-branch-graph",
        GROUP,
        "meta-files",
        "meta-plugin-shell-shell",
        CLOSE,
    ];
    let laid = parts.map(|part| laid(cx, part));
    for pair in laid.windows(2) {
        assert!(pair[0].right() <= pair[1].left(), "{laid:?}");
    }
    let away = elsewhere(cx);
    point_at(cx, away);
    cx.executor().advance_clock(Duration::from_millis(240));
    cx.run_until_parked();
    assert_eq!(shown(&root, cx), Shown::Expanded);
    cx.executor().advance_clock(Duration::from_millis(20));
    cx.run_until_parked();
    assert_eq!(shown(&root, cx), Shown::Collapsed);
    rest(&root, cx);
    assert!(bounds(CLOSE, cx).is_none());
}

/// 4rtofl/Gasho.GPUI#1071 (4).
#[gpui::test]
fn the_island_opened_by_its_plus_stays_until_its_close(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 1800., json!({"gitBranch": "main"}), plugins());
    press_plus(&root, cx);
    for at in [laid(cx, ISLAND).center(), elsewhere(cx)] {
        point_at(cx, at);
        rest(&root, cx);
        assert_eq!(shown(&root, cx), Shown::Expanded);
    }
    let away = elsewhere(cx);
    press_at(&root, cx, away);
    assert_eq!(shown(&root, cx), Shown::Expanded, "a press elsewhere is not its close");
    press(&root, cx, CLOSE);
    assert_eq!(shown(&root, cx), Shown::Collapsed);
}

/// 4rtofl/Gasho.GPUI#1071 (4): by the keys alone. Tab comes to the 「＋」 after the tabs, Enter opens the island on its
/// first part, and Esc closes a list, then the island.
#[gpui::test]
fn the_keys_open_the_island_and_its_list(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 1800., json!({"gitBranch": "main"}), plugins());
    tab_until(&root, cx, |at| at.starts_with("other"));
    press_and_let_go(&root, cx, "enter");
    rest(&root, cx);
    assert_eq!(shown(&root, cx), Shown::Expanded);
    assert_eq!(at(&root, cx), "tabs:meta-branch-graph");
    tab_until(&root, cx, |at| at == format!("tabs:{GROUP}"));
    press_and_let_go(&root, cx, "enter");
    rest(&root, cx);
    assert_eq!(
        (shown(&root, cx), open(&root, cx).1),
        (Shown::List, Some(Popover::PanelGroup))
    );
    press_and_let_go(&root, cx, "down");
    press_and_let_go(&root, cx, "enter");
    rest(&root, cx);
    assert_eq!(open(&root, cx), (at_panel("git", "pulls"), None));
    assert_eq!(shown(&root, cx), Shown::Expanded);
}

/// 4rtofl/Gasho.GPUI#1071 (5): the button of a group turns the island into the list of its panels; the one picked opens, and
/// the island is as it was before.
#[gpui::test]
fn a_group_turns_the_island_into_its_list_and_back_as_a_panel_is_picked(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 2200., json!({"gitBranch": "main"}), plugins());
    press_plus(&root, cx);
    press(&root, cx, GROUP);
    assert_eq!(shown(&root, cx), Shown::List);
    assert!(
        bounds("panel-group-menu", cx).is_none(),
        "in the island, not under the button"
    );
    let list = laid(cx, ISLAND);
    assert_eq!(list.size.width, px(264.));
    for row in ["git-issues", "git-pulls", "github-actions"] {
        let row = laid(cx, &format!("panel-group-{row}"));
        assert_eq!(row.size.height, px(34.));
        assert!(row.left() >= list.left() && row.bottom() <= list.bottom());
    }
    press(&root, cx, "panel-group-git-pulls");
    assert_eq!(open(&root, cx), (at_panel("git", "pulls"), None));
    assert_eq!(shown(&root, cx), Shown::Expanded);
    assert!(bounds("panel-group-git-pulls", cx).is_none() && bounds(CLOSE, cx).is_some());
}

/// 4rtofl/Gasho.Epic#1310: where the language is read from the right, the island starts there, and is pressed where it is
/// drawn.
#[gpui::test]
fn the_island_starts_at_the_right_where_the_language_is_read_from_there(app: &mut TestAppContext) {
    use_language_on_this_thread(&HEBREW);
    let (root, cx, _) = island(app, 2200., json!({"gitBranch": "main"}), plugins());
    let mark = |cx: &mut VisualTestContext| laid(cx, "dynamic-island-avatar");
    let folded = laid(cx, ISLAND);
    assert!(mark(cx).center().x > folded.center().x);
    press_at(&root, cx, point(folded.left() + px(23.), folded.center().y));
    assert_eq!(shown(&root, cx), Shown::Expanded, "by its plus");

    let (open_at, group, close) = (laid(cx, ISLAND), laid(cx, GROUP), laid(cx, CLOSE));
    assert_eq!(open_at.center().x, folded.center().x);
    assert!(
        close.left() >= open_at.left() && close.right() <= group.left(),
        "{close:?} {group:?}"
    );
    assert!(group.right() <= mark(cx).left() && mark(cx).right() <= open_at.right());
    press(&root, cx, GROUP);
    assert_eq!(shown(&root, cx), Shown::List);
    let (list, row) = (laid(cx, ISLAND), laid(cx, "panel-group-git-pulls"));
    assert!(
        row.left() >= list.left() && row.right() <= list.right(),
        "{row:?} {list:?}"
    );
    press(&root, cx, "panel-group-git-pulls");
    assert_eq!(open(&root, cx), (at_panel("git", "pulls"), None));
    press(&root, cx, CLOSE);
    assert_eq!(shown(&root, cx), Shown::Collapsed);
}

/// 4rtofl/Gasho.GPUI#1071 (6): a press out of the list, and Esc, go back to the open island; the panel open is marked.
#[gpui::test]
fn a_press_elsewhere_closes_the_list_and_the_panel_open_is_marked(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 2200., json!({"gitBranch": "main"}), plugins());
    press_plus(&root, cx);
    root.update(cx, |root, cx| root.open_panel(at_panel("git", "pulls"), cx));
    rest(&root, cx);
    for by_key in [false, true] {
        press(&root, cx, GROUP);
        assert_eq!(shown(&root, cx), Shown::List);
        assert!(bounds("panel-group-git-pulls-open", cx).is_some());
        assert!(bounds("panel-group-git-issues-open", cx).is_none());
        if by_key {
            press_and_let_go(&root, cx, "escape");
            rest(&root, cx);
        } else {
            let away = elsewhere(cx);
            press_at(&root, cx, away);
        }
        assert_eq!(shown(&root, cx), Shown::Expanded, "by a key: {by_key}");
        assert_eq!(open(&root, cx), (at_panel("git", "pulls"), None));
    }
}

/// 4rtofl/Gasho.GPUI#1071 (7): where the conversation is narrow, the buttons of the plugins are gathered in 「…」, from
/// which each panel opens; the files keep their button.
#[gpui::test]
fn a_narrow_island_gathers_the_buttons_and_opens_every_panel_from_there(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 800., json!({"gitBranch": "main"}), plugins());
    for (steps, panel) in [
        (vec!["meta-plugin-shell-shell"], at_panel("shell", "shell")),
        (vec![GROUP, "panel-group-git-issues"], at_panel("git", "issues")),
        (vec![GROUP, "panel-group-git-pulls"], at_panel("git", "pulls")),
        (vec![GROUP, "panel-group-github-actions"], at_panel("github", "actions")),
    ] {
        root.update(cx, |root, cx| root.close_panel(cx));
        rest(&root, cx);
        if shown(&root, cx) == Shown::Collapsed {
            press_plus(&root, cx);
        }
        assert!(bounds(GROUP, cx).is_none() && bounds("meta-plugin-shell-shell", cx).is_none());
        assert!(bounds("meta-files", cx).is_some());
        press(&root, cx, MORE);
        assert_eq!(
            (shown(&root, cx), open(&root, cx).1),
            (Shown::List, Some(Popover::HeaderMore))
        );
        for step in steps {
            press(&root, cx, step);
        }
        assert_eq!(open(&root, cx), (panel, None));
        assert_eq!(shown(&root, cx), Shown::Expanded);
    }
    // And back from it.
    press(&root, cx, MORE);
    press(&root, cx, "island-back");
    assert_eq!(shown(&root, cx), Shown::Expanded);
}

/// 4rtofl/Gasho.GPUI#1071 (7), (14): beside a panel that leaves the least of the conversation, the island has 「…」 and its
/// 「×」 alone, all in it, and the branch and the files are under 「…」 too.
#[gpui::test]
fn the_narrowest_island_gathers_all_it_holds(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 800., json!({"gitBranch": "main"}), plugins());
    root.update(cx, |root, _| root.panel_width = Some(620.));
    for (step, panel) in [
        ("meta-files", "folder"),
        ("meta-branch-graph", "graph"),
        ("meta-plugin-shell-shell", "shell"),
    ] {
        root.update(cx, |root, cx| root.open_panel(at_panel("git", "issues"), cx));
        rest(&root, cx);
        if shown(&root, cx) == Shown::Collapsed {
            press_plus(&root, cx);
        }
        let (conversation, dock) = (laid(cx, "conversation"), laid(cx, "dock"));
        assert!(dock.left() - conversation.left() < px(150.), "{dock:?}");
        let (island, more, close) = (laid(cx, ISLAND), laid(cx, MORE), laid(cx, CLOSE));
        assert!(
            conversation.left() <= island.left()
                && island.left() < more.left()
                && more.right() <= close.left()
                && close.right() < island.right()
                && island.right() <= dock.left(),
            "{island:?}, {more:?}, {close:?}"
        );
        assert!(bounds(step, cx).is_none(), "{step}");
        press(&root, cx, MORE);
        let (island, button) = (laid(cx, ISLAND), laid(cx, step));
        assert!(
            island.left() <= button.left() && button.right() <= island.right() && island.right() <= dock.left(),
            "{step}: {button:?} in {island:?}"
        );
        press(&root, cx, step);
        let (opened, list) = open(&root, cx);
        let opened = match opened {
            SidePanel::Folder { .. } => "folder",
            SidePanel::Graph { .. } => "graph",
            opened if opened == at_panel("shell", "shell") => "shell",
            _ => "another",
        };
        assert_eq!((opened, list), (panel, None));
        assert_eq!(shown(&root, cx), Shown::Expanded, "{step}");
    }
}

/// 4rtofl/Gasho.GPUI#1071 (7): so are more buttons than the island has room for, in a wide window too: it goes on being in
/// the conversation.
#[test]
fn more_buttons_than_there_is_room_for_are_gathered() {
    let panels: Vec<Value> = (0..40)
        .map(|i| json!({"id": format!("p{i}"), "label": format!("{i}"), "order": 500 + i}))
        .collect();
    let many = json!([super::places::kit("many", json!({"sessionPanel": panels}))]);
    for width in [402., 800., 1400.] {
        let mut app = TestAppContext::single();
        let (root, cx, _) = island(&mut app, width, json!({"gitBranch": "main"}), many.clone());
        press_plus(&root, cx);
        press(&root, cx, MORE);
        let (island, conversation) = (laid(cx, ISLAND), laid(cx, "conversation"));
        assert!(
            island.left() >= conversation.left() && island.right() <= conversation.right(),
            "{width}"
        );
        let last = laid(cx, "meta-plugin-many-p39");
        assert!(
            last.right() <= island.right() && last.bottom() <= island.bottom(),
            "{width}: {last:?}"
        );
        press(&root, cx, "meta-plugin-many-p39");
        assert_eq!(open(&root, cx).0, at_panel("many", "p39"), "{width}");
    }
}

/// 4rtofl/Gasho.GPUI#1071 (9).
#[gpui::test]
fn several_repositories_are_listed_in_the_island_and_the_one_picked_opens_on_github(app: &mut TestAppContext) {
    let github = json!({"owner": "o", "name": "a", "url": "https://github.com/o/a"});
    let repos = json!([{"path": "/repo/b", "branch": "main"}, {"path": "/repo/a", "branch": "dev", "github": github}]);
    let (root, cx, _) = island(app, 1800., json!({"repos": repos}), plugins());
    press_plus(&root, cx);
    press(&root, cx, "meta-repos");
    assert_eq!(
        (shown(&root, cx), open(&root, cx).1),
        (Shown::List, Some(Popover::Repos))
    );
    assert!(
        bounds("repos-popover", cx).is_none(),
        "in the island, not under the name"
    );
    press(&root, cx, "repo-pick-1");
    assert_eq!(cx.opened_url().as_deref(), Some("https://github.com/o/a"));
    assert_eq!(shown(&root, cx), Shown::Expanded);
    press(&root, cx, "meta-branches");
    assert!(matches!(open(&root, cx).0, SidePanel::Graph { .. }));
}

/// 4rtofl/Gasho.GPUI#1071: what a plugin draws in the header itself (`sessionHeader`) is asked for with the island, and is
/// after its buttons; in a narrow one, under those gathered.
#[test]
fn what_a_plugin_adds_to_the_header_is_in_the_island() {
    for (width, narrow) in [(1800., false), (800., true)] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!({}), json!([]));
        root.update(cx, |root, cx| {
            root.toggle_header(cx);
            root.set_island_header(true, cx);
        });
        cx.simulate_resize(size(px(width), px(900.)));
        super::places::has(&root, json!([header_kit()]), cx);
        let wire = read(&sent, "session-header");
        gives(&root, &wire, one(button("取り込む", "pull")), cx);
        rest(&root, cx);
        press_plus(&root, cx);
        assert_eq!(bounds("meta-plugin-kit", cx).is_none(), narrow);
        if narrow {
            press(&root, cx, MORE);
        } else {
            let (files, close) = (laid(cx, "meta-files"), laid(cx, CLOSE));
            let added = laid(cx, "meta-plugin-kit");
            assert!(files.right() <= added.left() && added.right() <= close.left());
        }
        let (added, island) = (laid(cx, "meta-plugin-kit"), laid(cx, ISLAND));
        assert!(
            added.left() >= island.left() && added.right() <= island.right(),
            "{width}"
        );
    }
}

/// 4rtofl/Gasho.GPUI#1071: the island is over the conversation, whose instruction being read is said under it, and whose
/// first message is under it as it is scrolled to its top.
#[gpui::test]
fn the_conversation_says_the_instruction_being_read_under_the_island(app: &mut TestAppContext) {
    let lines: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
    let entries = json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": lines.join("\n\n")}]}
    ]);
    let (root, cx) = session(app, true, entries, json!([]));
    tells(&root, m1(json!({})), cx);
    root.update(cx, |root, cx| {
        root.set_island_header(true, cx);
        root.detail_mut().unwrap().scroll_to_bottom();
    });
    rest(&root, cx);
    let (island, pill) = (laid(cx, ISLAND), laid(cx, "sent-prompts-pill"));
    assert!(pill.top() >= island.bottom(), "{pill:?} under {island:?}");
    // Scrolled to its top.
    root.update(cx, |root, _| {
        root.detail_mut().unwrap().scroll.set_offset(point(px(0.), px(0.)))
    });
    rest(&root, cx);
    let first = root.update(cx, |root, _| {
        root.detail_mut().unwrap().scroll.bounds_for_item(1).unwrap()
    });
    assert!(first.top() >= laid(cx, ISLAND).bottom(), "{first:?}");
}

/// 4rtofl/Gasho.GPUI#1071 (6): the island is over the instruction being read as a list, and until it has closed: a press
/// there is the island's.
#[gpui::test]
fn the_list_is_over_the_instruction_being_read_until_it_has_closed(app: &mut TestAppContext) {
    let lines: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
    let entries = json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": lines.join("\n\n")}]}
    ]);
    let (root, cx) = session(app, true, entries, json!([]));
    tells(&root, m1(json!({"gitBranch": "main"})), cx);
    has(&root, plugins(), cx);
    root.update(cx, |root, cx| {
        root.set_island_header(true, cx);
        root.detail_mut().unwrap().scroll_to_bottom();
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    rest(&root, cx);
    let pill = laid(cx, "sent-prompts-pill").center();
    press_plus(&root, cx);
    press(&root, cx, GROUP);
    assert!(laid(cx, ISLAND).contains(&pill), "the list over {pill:?}");

    root.update(cx, |root, cx| root.close_popover(cx));
    redraw(&root, cx);
    assert!(laid(cx, ISLAND).contains(&pill), "it is closing");
    cx.simulate_click(pill, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(open(&root, cx).1, None, "the island is still over it");

    rest(&root, cx);
    // That press was on a row of the list going away, whose panel narrows the conversation: the pill has moved.
    let pill = laid(cx, "sent-prompts-pill").center();
    assert!(!laid(cx, ISLAND).contains(&pill));
    cx.simulate_click(pill, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(open(&root, cx).1, Some(Popover::SentPrompts));
}

/// 4rtofl/Gasho.GPUI#1071 (14): with a panel beside the conversation, or over it where the window leaves too little room,
/// and where the panel is under the row of the tabs for the window's buttons, the island is in the middle of what is seen
/// of the conversation.
#[test]
fn the_island_is_clear_of_the_panel_and_of_the_window_s_buttons() {
    for controls in [false, true] {
        for width in [900., 1100., 1800.] {
            let mut app = TestAppContext::single();
            window_controls::show_for_test(controls);
            let (root, cx, _) = island(&mut app, width, json!({"gitBranch": "main"}), plugins());
            root.update(cx, |root, cx| root.open_panel(at_panel("shell", "shell"), cx));
            rest(&root, cx);
            press_plus(&root, cx);
            let (island, conversation, dock) = (laid(cx, ISLAND), laid(cx, "conversation"), laid(cx, "dock"));
            window_controls::show_for_test(false);
            let seen = (conversation.left(), conversation.right().min(dock.left()));
            assert!(
                island.left() >= seen.0 && island.right() <= seen.1,
                "{controls}, {width}: {island:?}"
            );
            let off = island.center().x - (seen.0 + seen.1) / 2.;
            assert!(off.abs() <= px(1.), "{controls}, {width}: {off:?}");
            assert_eq!(island.top(), conversation.top() + px(10.), "{controls}, {width}");
        }
    }
}

/// 4rtofl/Gasho.GPUI#1071 (3): one opened by the pointer is closed again on another session, and as a panel takes the
/// conversation's place meanwhile.
#[gpui::test]
fn the_island_is_closed_again_on_another_session(app: &mut TestAppContext) {
    let (root, cx, _) = island(app, 1800., json!({"gitBranch": "main"}), plugins());
    press_plus(&root, cx);
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    rest(&root, cx);
    assert_eq!(shown(&root, cx), Shown::Collapsed);
}

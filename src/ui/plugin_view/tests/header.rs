// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The buttons of the plugins' panels in the header over a session (4rtofl/Gasho.GPUI#1070): those of a group (plugin
//! API 2.3) behind one, which lists them, and the others each on its own.

use gasho_gpui::plugin::PluginAt;

use super::super::super::anim::set_motion_reduced;
use super::super::super::session_header::{GroupButton, HeaderButton};
use super::super::super::tab_stops::session_tests::{press_and_let_go, settle, tab_to};
use super::super::super::tooltip::said_over;
use super::super::super::{Popover, SidePanel};
use super::places::{bounds, click, has, header_buttons, kit, m1, over, screen, tells};
use super::*;

pub(super) const GROUP: &str = "meta-group-github";
const MENU: &str = "panel-group-menu";

/// The plugin `id` for plugin API 2.3, with `panels` and `groups`.
fn of(id: &str, groups: Value, panels: Value) -> Value {
    let mut plugin = kit(id, json!({"sessionPanelGroups": groups, "sessionPanel": panels}));
    plugin["manifest"]["wasm"]["api"] = json!("2.3");
    plugin
}

/// git and github, whose panels are in the group github, and shell, whose one is in none.
pub(super) fn plugins() -> Value {
    let github =
        json!([{"id": "github", "label": "GitHub", "icon": "github", "title": "GitHub のパネル", "order": 50}]);
    json!([
        of(
            "git",
            github.clone(),
            json!([
                {"id": "issues", "label": "Issues", "icon": "circle-dot", "order": 10, "group": "github"},
                {"id": "pulls", "label": "Pull requests", "icon": "git-pull-request", "order": 20, "group": "github"},
            ])
        ),
        of(
            "github",
            github,
            json!([{"id": "actions", "label": "Actions", "icon": "play", "order": 30, "group": "github"}])
        ),
        of(
            "shell",
            json!([]),
            json!([{"id": "shell", "label": "シェル", "icon": "terminal", "order": 500,
                "title": "このセッションのフォルダーのターミナルを開く"}])
        ),
    ])
}

pub(super) fn at_panel(plugin: &str, id: &str) -> SidePanel {
    SidePanel::Plugin(PluginAt {
        plugin: plugin.into(),
        id: id.into(),
        params: Default::default(),
    })
}

pub(super) fn open(root: &Entity<Root>, cx: &mut VisualTestContext) -> (SidePanel, Option<Popover>) {
    root.read_with(cx, |root, _| (root.panel.clone(), root.popover))
}

fn group(root: &Entity<Root>, cx: &mut VisualTestContext) -> GroupButton {
    let mut buttons = header_buttons(root, cx).into_iter();
    let group = buttons.find_map(|button| match button {
        HeaderButton::Group(group) => Some(group),
        _ => None,
    });
    group.expect("a group")
}

/// 4rtofl/Gasho.GPUI#1070 (2): the button of a group lists its panels under it; the one picked opens, and the list
/// closes.
#[gpui::test]
fn the_button_of_a_group_lists_its_panels_and_the_one_picked_opens(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({}), plugins());
    assert!(bounds(MENU, cx).is_none());
    click(&root, GROUP, cx);
    let (button, menu) = (bounds(GROUP, cx).unwrap(), bounds(MENU, cx).expect("the list"));
    assert!(menu.top() > button.bottom(), "{menu:?} under {button:?}");
    assert_eq!(menu.right(), button.right());
    let rows = ["issues", "pulls", "actions"].map(|id| {
        let plugin = if id == "actions" { "github" } else { "git" };
        bounds(&format!("panel-group-{plugin}-{id}"), cx).expect(id)
    });
    assert!(rows[0].top() < rows[1].top() && rows[1].top() < rows[2].top());

    click(&root, "panel-group-git-pulls", cx);
    assert_eq!(open(&root, cx), (at_panel("git", "pulls"), None));
    assert!(bounds(MENU, cx).is_none());

    // Another of them takes its place; the one open stays as it is picked again.
    for _ in 0..2 {
        click(&root, GROUP, cx);
        click(&root, "panel-group-github-actions", cx);
        assert_eq!(open(&root, cx), (at_panel("github", "actions"), None));
    }
}

/// The row under the pointer is lit where the list is drawn: in the header, and not in the message box, which has the
/// lists of its own buttons.
#[gpui::test]
fn the_list_of_a_group_is_drawn_again_as_the_pointer_goes_to_another_row(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({}), plugins());
    click(&root, GROUP, cx);
    for (at, id) in ["issues", "pulls"].into_iter().enumerate() {
        let row = bounds(&format!("panel-group-git-{id}"), cx).expect(id).center();
        let before = drawn::times(root.entity_id());
        cx.simulate_mouse_move(row, None, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(root.read_with(cx, |root, cx| root.lit_list_row(cx)), Some(at), "{id}");
        assert!(drawn::times(root.entity_id()) > before, "{id} is lit where it is drawn");
    }
}

/// 4rtofl/Gasho.GPUI#1070 (2): the list closes as its button is pressed again and as the press is elsewhere; the button
/// of another group opens that one's in its place.
#[gpui::test]
fn the_list_of_a_group_closes_by_its_button_and_a_press_elsewhere(app: &mut TestAppContext) {
    let mut all = plugins();
    let two = json!([{"id": "a", "label": "A", "group": "two"}, {"id": "b", "label": "B", "group": "two"}]);
    let more = of("more", json!([{"id": "two", "label": "ふたつ", "order": 700}]), two);
    all.as_array_mut().unwrap().push(more);
    let (root, cx, _) = screen(app, json!({}), all);
    for elsewhere in [false, true] {
        click(&root, GROUP, cx);
        assert_eq!(open(&root, cx).1, Some(Popover::PanelGroup));
        if elsewhere {
            cx.simulate_click(point(px(700.), px(400.)), Modifiers::none());
            redraw(&root, cx);
        } else {
            click(&root, GROUP, cx);
        }
        assert_eq!(open(&root, cx), (SidePanel::None, None), "elsewhere: {elsewhere}");
        // Longer than the press that closed it is minded for.
        std::thread::sleep(Duration::from_millis(310));
    }
    click(&root, GROUP, cx);
    click(&root, "meta-group-two", cx);
    assert!(bounds("panel-group-more-a", cx).is_some() && bounds("panel-group-git-issues", cx).is_none());
}

/// 4rtofl/Gasho.GPUI#1070 (3): while a panel is open, its row in the list is marked and the button of its group is lit.
#[gpui::test]
fn the_row_of_the_panel_open_is_marked_and_its_group_s_button_lit(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({}), plugins());
    let marked = |cx: &mut VisualTestContext| {
        click(&root, GROUP, cx);
        let rows = ["git-issues", "git-pulls", "github-actions"];
        let marked: Vec<&str> = (rows.into_iter())
            .filter(|row| bounds(&format!("panel-group-{row}-open"), cx).is_some())
            .collect();
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        (marked, group(&root, cx).lit())
    };
    assert_eq!(marked(cx), (vec![], false));
    for (panel, row, lit) in [
        (at_panel("git", "pulls"), vec!["git-pulls"], true),
        (at_panel("github", "actions"), vec!["github-actions"], true),
        (at_panel("shell", "shell"), vec![], false),
        (SidePanel::None, vec![], false),
    ] {
        root.update(cx, |root, cx| match panel.clone() {
            SidePanel::None => root.close_panel(cx),
            panel => root.open_panel(panel, cx),
        });
        redraw(&root, cx);
        assert_eq!(marked(cx), (row, lit), "{panel:?}");
    }
}

/// 4rtofl/Gasho.GPUI#1070 (4): the only panel of a group there is, and one of no group, have their own buttons, among
/// Gasho's own by their order.
#[gpui::test]
fn the_only_panel_of_a_group_and_one_of_none_have_buttons_of_their_own(app: &mut TestAppContext) {
    let ids = [
        GROUP,
        "meta-files",
        "meta-plugin-git-issues",
        "meta-plugin-git-pulls",
        "meta-plugin-github-actions",
        "meta-plugin-shell-shell",
    ];
    let (root, cx, _) = screen(app, json!({}), plugins());
    assert_eq!(over(&ids, cx), [GROUP, "meta-files", "meta-plugin-shell-shell"]);
    let mut without_git = plugins();
    without_git.as_array_mut().unwrap().remove(0);
    super::places::has(&root, without_git, cx);
    assert_eq!(
        over(&ids, cx),
        ["meta-plugin-github-actions", "meta-files", "meta-plugin-shell-shell"]
    );
    click(&root, "meta-plugin-github-actions", cx);
    assert_eq!(open(&root, cx).0, at_panel("github", "actions"));
    click(&root, "meta-plugin-github-actions", cx);
    assert_eq!(open(&root, cx).0, SidePanel::None);
}

/// 4rtofl/Gasho.GPUI#1070 (5): the buttons are icons, 28px square, that say their name and what they are for under the
/// pointer; one of a plugin that gives none, or one this app has not, is the plugins' own.
#[gpui::test]
fn the_buttons_say_their_name_and_what_they_open_under_the_pointer(app: &mut TestAppContext) {
    let mut all = plugins();
    let bare = json!([{"id": "none", "label": "無し", "order": 600},
        {"id": "unknown", "label": "知らない", "icon": "no-such-icon", "order": 601}]);
    all.as_array_mut().unwrap().push(of("bare", json!([]), bare));
    let (root, cx, _) = screen(app, json!({}), all);
    for (button, says) in [
        (GROUP, "GitHub\nGitHub のパネル"),
        ("meta-files", "ファイル\nこのセッションのフォルダーのファイルを開く"),
        (
            "meta-plugin-shell-shell",
            "シェル\nこのセッションのフォルダーのターミナルを開く",
        ),
        ("meta-plugin-bare-none", "無し"),
    ] {
        let at = bounds(button, cx).unwrap();
        assert_eq!(at.size.height, px(28.), "{button}");
        assert!(button == GROUP || at.size.width == px(28.), "{button}: {at:?}");
        let (said, _) = said_over(cx, button).expect(button);
        assert_eq!(said, says);
    }
    let icons: Vec<&str> = (header_buttons(&root, cx).iter())
        .filter_map(|button| match button {
            HeaderButton::Panel(panel) => Some(panel.icon),
            HeaderButton::Group(group) => Some(group.icon),
            _ => None,
        })
        .collect();
    assert_eq!(icons, ["github", "terminal", "puzzle", "puzzle"]);
}

/// 4rtofl/Gasho.GPUI#1070 (9): the keys alone open the list, go through it, and pick; Esc gives the button the keys
/// back, and Tab goes on from it.
#[gpui::test]
fn the_list_of_a_group_is_opened_and_picked_from_by_the_keys(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({}), plugins());
    let button = format!("tabs:{GROUP}");
    let lit = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.lit_list_row(cx));
    for key in ["enter", "space", "down"] {
        tab_to(&root, cx, &button);
        press_and_let_go(&root, cx, key);
        assert_eq!(
            (open(&root, cx).1, lit(cx)),
            (Some(Popover::PanelGroup), Some(0)),
            "{key}"
        );
        press_and_let_go(&root, cx, "escape");
        assert_eq!(open(&root, cx), (SidePanel::None, None), "{key}");
        assert_eq!(at(&root, cx), button, "{key}");
    }
    press_and_let_go(&root, cx, "enter");
    tab(&root, cx, false);
    assert_eq!(open(&root, cx).1, None);
    assert_eq!(at(&root, cx), "tabs:meta-files");

    tab_to(&root, cx, &button);
    press_and_let_go(&root, cx, "enter");
    for (key, to) in [("up", 2), ("down", 0), ("end", 2), ("home", 0), ("down", 1)] {
        press_and_let_go(&root, cx, key);
        assert_eq!(lit(cx), Some(to), "{key}");
    }
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx), (at_panel("git", "pulls"), None));
}

/// 4rtofl/Gasho.GPUI#1070 (8): where the buttons are wider than the window, they are scrolled across, and Tab brings each
/// into it.
#[gpui::test]
fn every_button_is_reached_in_a_window_narrower_than_them(app: &mut TestAppContext) {
    let panels: Vec<Value> = (0..20)
        .map(|i| json!({"id": format!("p{i}"), "label": format!("{i}"), "order": 500 + i}))
        .collect();
    let (root, cx, _) = screen(
        app,
        json!({"gitBranch": "main"}),
        json!([of("many", json!([]), json!(panels))]),
    );
    cx.simulate_resize(size(px(402.), px(874.)));
    root.update(cx, |root, cx| {
        if !root.header_open() {
            root.toggle_header(cx);
        }
    });
    redraw(&root, cx);
    let last = "meta-plugin-many-p19";
    assert!(bounds(last, cx).unwrap().right() > px(402.), "out of it at first");
    for id in ["meta-plugin-many-p0", last] {
        tab_to(&root, cx, &format!("tabs:{id}"));
        redraw(&root, cx);
        let at = bounds(id, cx).unwrap();
        assert!(at.left() >= px(0.) && at.right() <= px(402.), "{id} at {at:?}");
    }
    click(&root, last, cx);
    assert_eq!(open(&root, cx).0, at_panel("many", "p19"));
}

/// 4rtofl/Gasho.GPUI#1070 (2, 6): in a narrow header the lists open where the instruction being read is said, at the top
/// of the conversation: they are over it, and a press there is theirs.
#[gpui::test]
fn the_lists_of_the_header_are_over_the_instruction_being_read(app: &mut TestAppContext) {
    let lines: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
    let entries = json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": lines.join("\n\n")}]}
    ]);
    let (root, cx) = session(app, true, entries, json!([]));
    cx.update(|_, cx| set_motion_reduced(cx, true));
    let repos = json!([{"path": "/repo/a", "branch": "main"}, {"path": "/repo/b", "branch": "main"}]);
    tells(&root, m1(json!({"repos": repos})), cx);
    has(&root, plugins(), cx);
    cx.simulate_resize(size(px(770.), px(900.)));
    root.update(cx, |root, _| root.detail_mut().unwrap().scroll_to_bottom());
    settle(&root, cx);
    let pill = bounds("sent-prompts-pill", cx).expect("it is said").center();

    click(&root, "meta-repos", cx);
    let list = bounds("repos-popover", cx).expect("the repositories");
    assert!(list.contains(&pill), "{list:?} over {pill:?}");
    cx.simulate_click(pill, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(open(&root, cx).1, Some(Popover::Repos), "its heading does nothing");

    click(&root, GROUP, cx);
    let list = bounds(MENU, cx).expect("the panels");
    assert!(list.contains(&pill), "{list:?} over {pill:?}");
    cx.simulate_click(pill, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(open(&root, cx), (at_panel("git", "issues"), None));
}

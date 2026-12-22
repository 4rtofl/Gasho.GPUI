// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's items as tiles with their icon alone (the trial feature sidebar-tiles, 4rtofl/Gasho.Epic#1231, Gasho
//! Canary's alone), picked in 設定 › サイドバー ([`super::super::settings::item_look`]) in place of the rows with their
//! names. They are the same items in the same order, side by side: as many in a row as it has room for, and the rest
//! under them. A tile's name shows under it while the pointer is over it or the keys brought the focus to it, with what
//! its mark tells of. Folded to icons, the sidebar has its rows as before.

use std::cell::RefCell;

use gpui::{AnyElement, App, Context, FocusHandle, SharedString, Window, div, prelude::*};

use super::super::tab_stops::Stops;
use super::super::{Command, Live, Root, Route};
use super::items;

/// What a tile has at its corner: a number, or a dot where what it tells is none.
#[derive(Debug, Clone, PartialEq)]
struct Mark {
    count: Option<usize>,
    /// What it tells, said after the tile's name.
    says: String,
}

/// What picking a tile does.
#[derive(Debug, Clone, PartialEq)]
enum Pick {
    /// Its page opens ([`Root::open_sidebar_item`]).
    Open(Command),
    /// The list of 「その他のツール」 opens under it, or closes.
    More,
}

/// An item of the sidebar as a tile.
#[derive(Debug, Clone, PartialEq)]
struct Tile {
    /// The page it is ([`route_page`]), or [`MORE`].
    page: &'static str,
    label: &'static str,
    icon: &'static str,
    mark: Option<Mark>,
    /// Its page is open, or, of 「その他のツール」, that of an item hidden in it.
    current: bool,
    pick: Pick,
}

impl Tile {
    /// Its name, and what its mark tells after `between`.
    fn named(&self, _between: &str) -> String {
        self.label.to_owned()
    }
}

/// The tiles, in the order of the rows ([`super::pages`]).
fn tiles(_: &Root, _: &Live, _: &items::Items) -> Vec<Tile> {
    Vec::new()
}

/// What the tiles keep while the app runs.
#[derive(Default)]
pub(in crate::ui) struct Tiles {
    /// The focus of each tile, by its page.
    stops: Stops,
    /// The screen a tile had the focus over last.
    over: RefCell<Option<Route>>,
    /// Why how the items show, as picked last, could not be kept.
    pub(in crate::ui) error: Option<SharedString>,
}

/// The tiles, in the place of the rows.
pub(in crate::ui) fn render(_: &Root, _: &Live, _: &Context<Root>) -> AnyElement {
    div().into_any_element()
}

/// The focus of each tile on screen, in their order.
pub(in crate::ui) fn stops(_: &Root, _: &App) -> Vec<FocusHandle> {
    Vec::new()
}

/// Whether a tile has the focus and keeps it.
pub(in crate::ui) fn keep_focus(_: &Root, _: &Window, _: &App) -> bool {
    false
}

/// Takes Tab (Shift+Tab `back`) among the tiles. True where it did.
pub(in crate::ui) fn tab(_: &Root, _back: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

#[cfg(all(test, target_os = "linux", feature = "just-chat"))]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gpui::{Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point, px, size};
    use serde_json::{Value, json};

    use super::super::super::{Command, Live, Root, Route, Screen, parts::window_for_test, tests::root_for_test};
    use super::super::items;
    use super::{Pick, Tile};

    const CHAT: &str = "plugin:just-chat:chat";

    thread_local! {
        /// Tiles beside those of the items, for more of them than Gasho has items.
        pub(super) static ADDED: RefCell<Vec<Tile>> = const { RefCell::new(Vec::new()) };
    }

    fn live(root: &mut Root) -> &mut Live {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live
    }

    fn route(root: &Root) -> Route {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        live.route.clone()
    }

    /// A window on the home, with `set_up` done to it before it is drawn.
    fn home(app: &mut TestAppContext, set_up: impl FnOnce(&mut Root)) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            live(&mut root).route = Route::Home;
            live(&mut root).detail = None;
            set_up(&mut root);
            root
        });
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(1400.), px(900.)));
        settle(&root, cx);
        (root, cx)
    }

    /// Draws `root` until nothing of it moves.
    fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_millis(800));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
    }

    fn at(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
        // gpui looks up only a `&'static str`.
        cx.debug_bounds(id.to_owned().leak())
            .unwrap_or_else(|| panic!("{id} is not drawn"))
    }

    fn drawn(cx: &mut VisualTestContext, id: &'static str) -> bool {
        cx.debug_bounds(id).is_some()
    }

    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
        let middle = at(cx, id).center();
        cx.simulate_mouse_move(middle, None, Modifiers::none());
        cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(middle, MouseButton::Left, Modifiers::none());
        settle(root, cx);
    }

    /// The tile that has the focus.
    fn focused(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        cx.update(|window, cx| {
            let stops = &root.read(cx).sidebar.tiles.stops;
            stops.focused_id(window).map(|id| id.to_string())
        })
    }

    fn just_chat(live: &mut Live, items: Value) {
        live.machines.plugins = vec![
            serde_json::from_value(json!({
                "id": "just-chat", "enabled": true, "manifest": { "api": "1.30", "name": "Just Chat" }
            }))
            .unwrap(),
        ];
        live.machines.server = Some(serde_json::from_value(json!({ "sidebarItems": items })).unwrap());
    }

    // 完了の条件 1: a `gpui.json` that says nothing of how the items show, as every one written before.
    #[test]
    fn the_items_are_rows_with_their_names_until_tiles_are_picked() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root| {
            root.restore_sidebar(serde_json::from_value(json!({})).unwrap());
        });
        assert!(!drawn(cx, "sidebar-tiles"));
        let (home, devices) = (at(cx, "nav-home"), at(cx, "nav-devices"));
        assert!(devices.top() > home.bottom(), "one under the other");
        // The keys do not come to a row.
        cx.simulate_keystrokes("tab");
        settle(&root, cx);
        assert_eq!(focused(&root, cx), None);
    }

    // 完了の条件 4: ホーム・端末・プラグイン・自動処理・設定, in the narrowest sidebar and the widest.
    #[test]
    fn five_tiles_are_in_one_row_in_the_narrowest_sidebar_and_the_widest() {
        for width in [200., 360.] {
            let mut app = TestAppContext::single();
            let (_, cx) = home(&mut app, |root| {
                root.sidebar.item_tiles = true;
                root.sidebar.width = width;
            });
            let tiles =
                ["home", "devices", "plugins", "automations", "settings"].map(|page| at(cx, &format!("nav-{page}")));
            for pair in tiles.windows(2) {
                assert_eq!(pair[0].top(), pair[1].top(), "in one row at {width}");
                let gap = f32::from(pair[1].left() - pair[0].right());
                assert!((gap - 4.).abs() < 0.5, "4 apart at {width}: {gap}");
            }
            assert!(tiles.iter().all(|tile| tile.size.height == px(36.)));
            assert_eq!(tiles[0].left(), px(8.));
            let right = f32::from(tiles[4].right());
            assert!((right - (width - 9.)).abs() < 0.5, "they fill it at {width}: {right}");
        }
    }

    // 完了の条件 5: with three more than Gasho has.
    #[test]
    fn eight_tiles_are_in_two_rows_and_each_opens_its_page() {
        let added = |page: &'static str| Route::Worktree {
            machine: "m1".into(),
            path: format!("/{page}"),
        };
        let pages = [
            ("home", Route::Home),
            ("devices", Route::Devices),
            ("plugins", Route::Plugins),
            ("automations", Route::Automations),
            ("one", added("one")),
            ("two", added("two")),
            ("three", added("three")),
            ("settings", Route::Settings),
        ];
        ADDED.with(|tiles| {
            *tiles.borrow_mut() = ["one", "two", "three"]
                .map(|page| Tile {
                    page,
                    label: page,
                    icon: "puzzle",
                    mark: None,
                    current: false,
                    pick: Pick::Open(Command::Go(added(page))),
                })
                .into();
        });
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root| {
            root.sidebar.item_tiles = true;
            root.sidebar.width = 248.;
        });
        let tops = pages.clone().map(|(page, _)| at(cx, &format!("nav-{page}")).top());
        assert!(tops[..6].iter().all(|top| *top == tops[0]), "{tops:?}");
        assert!(tops[6..].iter().all(|top| *top == tops[0] + px(40.)), "{tops:?}");
        for (page, opens) in pages {
            let from = if opens == Route::Home {
                Route::Devices
            } else {
                Route::Home
            };
            root.update(cx, |root, cx| root.go(from, cx));
            settle(&root, cx);
            press(&root, cx, &format!("nav-{page}"));
            assert_eq!(root.read_with(cx, |root, _| route(root)), opens, "{page}");
        }
    }

    // 完了の条件 6. Tab goes round the tiles and on to the home, back with Shift, and Enter opens the page of the one
    // it is at, which keeps the focus.
    #[test]
    fn a_tile_s_name_shows_under_it_by_the_pointer_and_by_the_keys() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root| root.sidebar.item_tiles = true);
        let tile = at(cx, "nav-devices");
        assert!(!drawn(cx, "tile-name-devices"));
        cx.simulate_mouse_move(tile.center(), None, Modifiers::none());
        settle(&root, cx);
        let name = at(cx, "tile-name-devices");
        assert_eq!((name.left(), name.top()), (tile.left(), tile.bottom() + px(6.)));
        cx.simulate_mouse_move(point(px(900.), px(600.)), None, Modifiers::none());
        settle(&root, cx);
        assert!(!drawn(cx, "tile-name-devices"), "the pointer left it");

        let mut tab = |keys: &str, on: Option<&str>| {
            cx.simulate_keystrokes(keys);
            settle(&root, cx);
            assert_eq!(focused(&root, cx).as_deref(), on, "{keys}");
            for page in ["home", "devices", "plugins", "automations", "settings"] {
                let named = cx.debug_bounds(format!("tile-name-{page}").leak()).is_some();
                assert_eq!(named, on == Some(page), "{page} after {keys}");
            }
        };
        for page in ["home", "devices", "plugins", "automations", "settings"] {
            tab("tab", Some(page));
        }
        tab("tab", None);
        tab("shift-tab", Some("settings"));
        tab("shift-tab", Some("automations"));
        tab("shift-tab", Some("plugins"));
        tab("shift-tab", Some("devices"));
        tab("enter", Some("devices"));
        assert_eq!(root.read_with(cx, |root, _| route(root)), Route::Devices);
    }

    // As with a control of the screen: once the screen changes but by a tile, its first field takes the keys.
    #[test]
    fn a_session_opened_while_a_tile_has_the_focus_takes_the_keys() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root| {
            root.sidebar.item_tiles = true;
            let machine = json!({"id": "m1", "name": "box", "connected": true, "sessions": [
                {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}
            ]});
            live(root).machines.list = vec![serde_json::from_value(machine).unwrap()].into();
        });
        cx.simulate_keystrokes("tab");
        settle(&root, cx);
        assert_eq!(focused(&root, cx).as_deref(), Some("home"));
        let session = Route::Session {
            machine: "m1".into(),
            session_id: "s1".into(),
        };
        root.update(cx, |root, cx| root.go(session, cx));
        settle(&root, cx);
        assert_eq!(focused(&root, cx), None);
        assert!(cx.update(|window, cx| {
            let root = root.read(cx);
            let first = root.visible_fields(cx)[0];
            root.focus(first, cx).is_focused(window)
        }));
    }

    // 完了の条件 7 and 8: as set in 設定 › サイドバー, which gasho-hub keeps.
    #[test]
    fn the_tiles_are_in_the_order_set_and_those_hidden_are_in_the_list_of_more() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root| {
            root.sidebar.item_tiles = true;
            just_chat(live(root), json!({"order": [], "hidden": []}));
        });
        // Those drawn, from the left.
        let shown = |cx: &mut VisualTestContext| {
            let ids = [
                "nav-home",
                "nav-chat",
                "nav-devices",
                "nav-plugins",
                "nav-automations",
                "sidebar-more",
                "nav-settings",
            ];
            let mut tiles: Vec<_> = (ids.into_iter())
                .filter_map(|id| cx.debug_bounds(id).map(|at| ((at.top(), at.left()), id)))
                .collect();
            tiles.sort_by(|(a, _), (b, _)| a.partial_cmp(b).unwrap());
            tiles.into_iter().map(|(_, id)| id).collect::<Vec<_>>()
        };
        assert_eq!(
            shown(cx),
            [
                "nav-home",
                "nav-chat",
                "nav-devices",
                "nav-plugins",
                "nav-automations",
                "nav-settings"
            ]
        );
        root.update(cx, |root, _| {
            just_chat(
                live(root),
                json!({"order": ["devices", "plugins", "automations", "home"], "hidden": [CHAT]}),
            );
        });
        settle(&root, cx);
        assert_eq!(
            shown(cx),
            [
                "nav-devices",
                "nav-plugins",
                "nav-automations",
                "nav-home",
                "sidebar-more",
                "nav-settings"
            ]
        );
        assert!(drawn(cx, "tile-lit-home") && !drawn(cx, "tile-lit-more"));

        let more = at(cx, "sidebar-more");
        press(&root, cx, "sidebar-more");
        let menu = at(cx, "sidebar-more-menu");
        assert_eq!((menu.left(), menu.top()), (more.left(), more.bottom() + px(4.)));
        assert!(!drawn(cx, "tile-name-more"), "its name is not over its list");
        press(&root, cx, "more-chat");
        assert_eq!(root.read_with(cx, |root, _| route(root)), Route::JustChat);
        assert!(!drawn(cx, "sidebar-more-menu"));
        assert!(drawn(cx, "tile-lit-more") && !drawn(cx, "tile-lit-home"));
    }

    // What the rows' badges say, at the corners of the tiles and after their names; アカウント is in the drawer alone.
    #[test]
    fn the_marks_are_at_the_tiles_corners_and_told_with_their_names() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root| {
            root.sidebar.item_tiles = true;
            let live = live(root);
            let machine = json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.1.0", "update": {"canUpdate": true},
                "agents": {"claude": {"status": "loginRequired"}}, "sessions": []
            });
            live.machines.list = vec![serde_json::from_value(machine).unwrap()].into();
            live.machines.latest = serde_json::from_value(json!({"daemon": "1.2.0", "hub": "1.5.0"})).unwrap();
            // One no longer in the catalog.
            live.machines.plugins =
                serde_json::from_value(json!([{"id": "gone", "manifest": {"version": "1.0.0"}}])).unwrap();
            live.machines.catalog =
                serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": []})).unwrap();
        });
        let named = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                (super::tiles(root, live, &items::items(live)).iter())
                    .filter(|tile| tile.mark.is_some())
                    .map(|tile| tile.named("、"))
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(named(cx), ["端末、更新があります", "プラグイン、知らせが 1 件あります"]);
        let (tile, dot) = (at(cx, "nav-devices"), at(cx, "tile-dot-devices"));
        assert_eq!((dot.top(), dot.right()), (tile.top() - px(4.), tile.right() + px(4.)));
        let (tile, count) = (at(cx, "nav-plugins"), at(cx, "tile-count-plugins"));
        assert_eq!(
            (count.top(), count.right()),
            (tile.top() - px(7.), tile.right() + px(5.))
        );
        assert!(!drawn(cx, "nav-accounts"));

        cx.simulate_resize(size(px(700.), px(900.)));
        root.update(cx, |root, cx| root.open_drawer(cx));
        settle(&root, cx);
        assert_eq!(named(cx)[2], "アカウント、要ログイン");
        assert_eq!(at(cx, "nav-accounts").top(), at(cx, "nav-home").top());
        assert!(drawn(cx, "tile-dot-accounts"));
        // The keys go round the tiles alone while the drawer is over the screen.
        for page in [
            "home",
            "devices",
            "plugins",
            "automations",
            "settings",
            "accounts",
            "home",
        ] {
            cx.simulate_keystrokes("tab");
            settle(&root, cx);
            assert_eq!(focused(&root, cx).as_deref(), Some(page));
        }
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's items as tiles with their icon alone (the trial feature sidebar-tiles, 4rtofl/Gasho.Epic#1231, Gasho
//! Canary's alone), picked in 設定 › サイドバー ([`super::super::settings::item_look`]) in place of the rows with their
//! names. They are the same items in the same order, side by side: as many in a row as it has room for, and the rest
//! under them. A tile's name shows under it while the pointer is over it or the keys brought the focus to it, with what
//! its mark tells of. Folded to icons, the sidebar has its rows as before.

use std::cell::{Cell, RefCell};

use gasho_gpui::i18n;
use gpui::{
    Anchor, AnyElement, App, Context, Div, FocusHandle, FontWeight, KeyDownEvent, MouseButton, Role, SharedString,
    Window, anchored, deferred, div, point, prelude::*, px,
};

use super::super::anim::{GroupHoverExt, HoverColors, HoverColorsExt};
use super::super::focus_ring::{FocusRingExt, focus_visible};
use super::super::icons::icon;
use super::super::tab_stops::{BUTTON_KEYS, Stops, act, pressable};
use super::super::theme::{
    AMBER, FOREGROUND, RADIUS_LG, SIDEBAR_BG, SURFACE_RAISED, TwText, alpha, is_light, rgb, row_hover_bg, selected_bg,
    selected_fg,
};
use super::super::{Command, Live, Root, Route, Screen, SidebarState, accounts, plugins, tooltip};
use super::view::SidebarView;
use super::{ROW_HEIGHT, items, more, route_page, row_text};

/// The room between the tiles, and the narrowest one: a row has as many as leave each that much.
const GAP: f32 = 4.;
const NARROWEST: f32 = 32.;
/// What the sidebar leaves around the tiles: 8 at each side, and its border.
const AROUND: f32 = 8. * 2. + 1.;
/// egpui's drawer: this wide, or this share of a narrower window.
const DRAWER: f32 = 272.;
const DRAWER_SHARE: f32 = 0.85;
/// The room between a tile and its name under it, and between the name and the window's edges.
const NAME_GAP: f32 = 6.;
const EDGE: f32 = 8.;

/// What names the tile of 「その他のツール」, which is no page.
const MORE: &str = "more";

/// What a tile has at its corner: a number, or a dot where what it tells is none.
#[derive(Debug, Clone, PartialEq)]
struct Mark {
    count: Option<usize>,
    /// What it tells, said after the tile's name.
    says: String,
}

impl Mark {
    /// `count` things to look at: the text `says` tells what they are.
    fn count(count: usize, says: &str) -> Self {
        Self {
            count: Some(count),
            says: i18n::text_with(says, [("count", count.into())]),
        }
    }

    /// The text `says`, of no number.
    fn dot(says: &str) -> Self {
        Self {
            count: None,
            says: i18n::text(says).into(),
        }
    }

    /// What the badge of `item`'s row tells.
    fn of(item: &items::Item, live: &Live) -> Option<Self> {
        let badge = item.badge.as_deref()?;
        Some(match badge.parse::<usize>() {
            // Those the catalog no longer lists are counted too, and are no updates.
            Ok(count) if item.page == "plugins" && count == plugins::update_count(live) => {
                Self::count(count, "sidebar-mark-updates")
            }
            Ok(count) => Self::count(count, "sidebar-mark-notices"),
            // 端末's 「更新」.
            Err(_) => Self::dot("sidebar-mark-update"),
        })
    }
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
    label: SharedString,
    icon: &'static str,
    mark: Option<Mark>,
    /// Its page is open, or, of 「その他のツール」, that of an item hidden in it.
    current: bool,
    pick: Pick,
}

impl Tile {
    /// The item `page` that opens `route`, one the sidebar always has; `label` is the id of its name.
    fn fixed(page: &'static str, label: &str, icon: &'static str, route: Route, live: &Live) -> Self {
        Self {
            page,
            label: i18n::text(label).into(),
            icon,
            mark: None,
            current: live.route == route,
            pick: Pick::Open(Command::Go(route)),
        }
    }

    /// What it is known by, as its row is.
    fn selector(&self) -> SharedString {
        match self.pick {
            Pick::Open(_) => format!("nav-{}", self.page).into(),
            Pick::More => "sidebar-more".into(),
        }
    }

    /// Its name, and what its mark tells.
    fn words(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.label.as_ref()).chain(self.mark.as_ref().map(|mark| mark.says.as_str()))
    }
}

/// The tiles, in the order of the rows ([`super::pages`]): the items shown, 「その他のツール」 while some are hidden, 設定,
/// and, in the drawer, アカウント.
fn tiles(root: &Root, live: &Live, items: &items::Items) -> Vec<Tile> {
    let open = route_page(&live.route);
    let mut tiles: Vec<Tile> = (items.shown.iter())
        .map(|item| Tile {
            page: item.page,
            label: item.label.clone(),
            icon: item.icon,
            mark: Mark::of(item, live),
            current: open == Some(item.page),
            pick: Pick::Open(item.open.clone()),
        })
        .collect();
    #[cfg(all(test, target_os = "linux"))]
    tiles.extend(tests::ADDED.with(|added| added.borrow().clone()));
    if !items.hidden.is_empty() {
        tiles.push(Tile {
            page: MORE,
            label: i18n::text("sidebar-more").into(),
            icon: "ellipsis",
            mark: (items.hidden_badge() > 0).then(|| Mark::count(items.hidden_badge(), "sidebar-mark-notices")),
            current: items.hides(open),
            pick: Pick::More,
        });
    }
    tiles.push(Tile {
        // 「更新」, where 端末 is in the settings.
        mark: super::super::trial::settings_badge(live).map(|_| Mark::dot("sidebar-mark-update")),
        ..Tile::fixed("settings", "sidebar-settings", "settings", Route::Settings, live)
    });
    if root.sidebar.narrow {
        let login = accounts::needs_login(&live.machines.list, accounts::unified());
        tiles.push(Tile {
            mark: login.then(|| Mark::dot("sidebar-accounts-login")),
            ..Tile::fixed(
                "accounts",
                "sidebar-accounts",
                "circle-user-round",
                Route::Accounts,
                live,
            )
        });
    }
    tiles
}

/// How many of `tiles` go in a row `inner` wide.
fn columns(inner: f32, tiles: usize) -> u16 {
    let fit = ((inner + GAP) / (NARROWEST + GAP)).floor() as u16;
    fit.min(tiles as u16).max(1)
}

/// The width the tiles have once the sidebar, or the drawer, is as wide as it goes.
fn inner_width(state: &SidebarState) -> f32 {
    let width = if state.narrow {
        DRAWER.min(state.window_width * DRAWER_SHARE)
    } else {
        state.shown_width()
    };
    width - AROUND
}

/// What the tiles keep while the app runs.
#[derive(Default)]
pub(in crate::ui) struct Tiles {
    /// The focus of each tile, by its page.
    stops: Stops,
    /// The tile under the pointer, and the one the keys brought the focus to, by their pages.
    pointed: Cell<Option<&'static str>>,
    keyed: Cell<Option<&'static str>>,
    /// The screen a tile had the focus over last: another opened since, but by a tile, takes the keys.
    over: RefCell<Option<Route>>,
    /// Why how the items show, as picked last, could not be kept.
    pub(in crate::ui) error: Option<SharedString>,
}

impl Tiles {
    fn point(&self, page: &'static str, over: bool) {
        if over {
            self.pointed.set(Some(page));
        } else if self.pointed.get() == Some(page) {
            self.pointed.set(None);
        }
    }

    /// The tile whose name shows.
    fn named(&self) -> Option<&'static str> {
        self.pointed.get().or(self.keyed.get())
    }
}

/// The tiles, in the place of the rows.
pub(in crate::ui) fn render(root: &Root, live: &Live, cx: &Context<Root>) -> AnyElement {
    let state = root.sidebar_view.read(cx);
    let items = items::items(live);
    let tiles = tiles(root, live, &items);
    let inner = inner_width(&root.sidebar);
    // Not over the list of 「その他のツール」, nor while a row is dragged.
    let named = (state.tiles.named()).filter(|_| !state.more_open && !state.sort.dragging());
    div()
        .debug_selector(|| "sidebar-tiles".into())
        .grid()
        .grid_cols(columns(inner, tiles.len()))
        .gap(px(GAP))
        // Unfolding, the sidebar comes over them as they will be.
        .min_w(px(inner))
        .children(
            tiles
                .iter()
                .map(|tile| draw(tile, state, &items.hidden, named == Some(tile.page), cx)),
        )
        .into_any_element()
}

/// `tile`, with its mark, its name under it while `named`, and, of 「その他のツール」, the list of the items `hidden`.
fn draw(tile: &Tile, state: &SidebarView, hidden: &[items::Item], named: bool, cx: &Context<Root>) -> Div {
    let page = tile.page;
    let selector = tile.selector();
    let listing = tile.pick == Pick::More && state.more_open;
    let lit = tile.current || listing;
    let focus = state.tiles.stops.get(page, cx);
    // As the rows: nothing lights under the pointer while one is dragged.
    let still = lit || state.sort.dragging();
    let (ground, edge, text) = if lit {
        (0x26, 0x57, FOREGROUND())
    } else {
        (0x0b, 0x1a, row_text())
    };
    let (ground, edge) = (alpha(FOREGROUND(), ground), alpha(FOREGROUND(), edge));
    let (ground, text) = if tile.current {
        (selected_bg(ground), selected_fg(text))
    } else {
        (ground, text)
    };
    // Under the pointer, a ground one step nearer the text's color than the sidebar's: in Light `--surface-raised` is
    // white, which is lighter than the ground at rest.
    let hover = if is_light() {
        alpha(FOREGROUND(), 0x14)
    } else {
        SURFACE_RAISED()
    };
    let control = div()
        .id(selector.clone())
        .debug_selector({
            let selector = selector.clone();
            move || selector.to_string()
        })
        .role(Role::Button)
        .aria_label(i18n::listed(tile.words()))
        .aria_selected(tile.current)
        .when(tile.pick == Pick::More, |b| b.aria_expanded(listing))
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .border_1()
        .cursor_pointer()
        .child(
            div()
                .when(lit, |b| b.debug_selector(move || format!("tile-lit-{page}")))
                .child(icon(tile.icon, 18., text).group_hover_now(selector.clone(), move |b| {
                    if still { b } else { b.text_color(FOREGROUND()) }
                })),
        )
        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
            this.sidebar_view.as_mut(cx).tiles.point(page, *over);
        }))
        .hover_colors(
            HoverColors::default()
                .bg(ground, if still { ground } else { row_hover_bg(hover) })
                .border(edge, edge),
        )
        .hover_group(selector);
    let control = match &tile.pick {
        Pick::Open(open) => {
            let open = open.clone();
            pressable(
                control.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| this.keep_keys_off_tiles(window, cx)),
                ),
                &focus,
                BUTTON_KEYS,
                Some(act(cx, move |this, _, cx| {
                    this.sidebar_view.as_mut(cx).more_open = false;
                    // The tile keeps the focus over the page it opens.
                    *this.sidebar_view.read(cx).tiles.over.borrow_mut() = None;
                    this.open_sidebar_item(open.clone(), cx);
                })),
            )
        }
        Pick::More => {
            let button = control
                .track_focus(&focus)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.keep_keys_off_tiles(window, cx);
                        this.update_sidebar(cx, |sidebar| sidebar.more_pressed = false);
                        this.toggle_more(cx);
                    }),
                )
                // Open, its list has the keys ([`Root::more_key`]).
                .when(!listing, |b| {
                    b.on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        let key = &event.keystroke;
                        if !event.is_held && !key.modifiers.modified() && BUTTON_KEYS.contains(&key.key.as_str()) {
                            this.toggle_more(cx);
                            this.sidebar_view.as_mut(cx).more_highlight = Some(0);
                            cx.stop_propagation();
                        }
                    }))
                })
                .focus_ring(Some(&focus));
            // Pressed with its list open, the press is not one outside the list: it closes by its button.
            div()
                .capture_any_mouse_down(
                    cx.listener(|this, _, _, cx| this.update_sidebar(cx, |sidebar| sidebar.more_pressed = true)),
                )
                .child(button)
                .into_any_element()
        }
    };
    div()
        .relative()
        .min_w_0()
        .child(control)
        .children(tile.mark.as_ref().map(|mark| corner(mark, page)))
        .when(listing, |b| {
            b.child(under().child(more::menu(hidden, true, state.more_highlight, cx)))
        })
        .when(named, |b| b.child(under().child(name(tile))))
}

/// Where what shows under a tile starts: at its bottom left.
fn under() -> Div {
    div().absolute().size_0().top_full().left_0()
}

/// What `mark` is at the corner of the tile `page`, parted from it by a line of the sidebar's ground.
fn corner(mark: &Mark, page: &'static str) -> Div {
    let mark_of = |size: f32| {
        div()
            .absolute()
            .min_w(px(size))
            .h(px(size))
            .rounded_full()
            .border_2()
            .border_color(SIDEBAR_BG())
    };
    match mark.count {
        Some(count) => mark_of(20.)
            .debug_selector(move || format!("tile-count-{page}"))
            .top(px(-7.))
            .right(px(-5.))
            .px(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .bg(FOREGROUND())
            .text_size(px(10.5))
            .line_height(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular_nums()
            .text_color(SIDEBAR_BG())
            .child(count.to_string()),
        None => mark_of(12.)
            .debug_selector(move || format!("tile-dot-{page}"))
            .top(px(-4.))
            .right(px(-4.))
            .bg(rgb(AMBER)),
    }
}

/// The name of `tile` under it, as the folded sidebar's tooltip.
fn name(tile: &Tile) -> impl IntoElement + use<> {
    let page = tile.page;
    let words = tile.words().collect::<Vec<_>>().join("\u{3000}");
    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .offset(point(px(0.), px(NAME_GAP)))
            .snap_to_window_with_margin(px(EDGE))
            .child(
                div()
                    .debug_selector(move || format!("tile-name-{page}"))
                    .child(tooltip::face(words.into())),
            ),
    )
    .with_priority(1)
}

impl Root {
    /// The tiles on screen, in their order: none while the items show as rows, or the sidebar shows none of them.
    fn tiles_on_screen(&self, cx: &App) -> Vec<Tile> {
        let state = &self.sidebar;
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        // On a wide window, the settings' categories take their place.
        let on_screen = if state.narrow {
            state.drawer
        } else {
            !state.collapsed && live.route != Route::Settings
        };
        if !self.sidebar_view.read(cx).item_tiles || !on_screen {
            return Vec::new();
        }
        tiles(self, live, &items::items(live))
    }

    /// A press on a tile leaves the keys to the screen, as one on a row does: neither the tile nor the window's own
    /// focus takes them after it.
    fn keep_keys_off_tiles(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus, cx);
        window.prevent_default();
    }
}

/// The focus of each tile on screen, in their order.
pub(in crate::ui) fn stops(root: &Root, cx: &App) -> Vec<FocusHandle> {
    (root.tiles_on_screen(cx).iter())
        .map(|tile| root.sidebar_view.read(cx).tiles.stops.get(tile.page, cx))
        .collect()
}

/// Follows the focus as the window is drawn: whether a tile has it and keeps it, over the screen it came to it over, or
/// one opened by a tile. Once another opens (a session, from the palette), the screen's first field takes the keys.
pub(in crate::ui) fn keep_focus(root: &Root, window: &Window, cx: &App) -> bool {
    let kept = &root.sidebar_view.read(cx).tiles;
    let on_screen = root.tiles_on_screen(cx);
    if !on_screen.iter().any(|tile| Some(tile.page) == kept.pointed.get()) {
        kept.pointed.set(None);
    }
    kept.keyed.set(None);
    let Screen::Connected(live) = &root.screen else {
        return false;
    };
    let mut over = kept.over.borrow_mut();
    let focused = (on_screen.iter())
        .map(|tile| (tile.page, kept.stops.get(tile.page, cx)))
        .find(|(_, focus)| focus.is_focused(window));
    let Some((page, focus)) = focused else {
        // The palette and the dialogs give the focus back to the tile, maybe with another screen open.
        if !root.palette_open(cx) && !root.modal_open(cx) {
            *over = None;
        }
        return false;
    };
    if over.as_ref().is_some_and(|over| *over != live.route) {
        *over = None;
        return false;
    }
    *over = Some(live.route.clone());
    kept.keyed.set(focus_visible(&focus, window, cx).then_some(page));
    true
}

/// Takes Tab (Shift+Tab `back`) among the tiles where the screen has no order of its own to take them into (a
/// worktree's, Just Chat's), and among them alone in the drawer: from the last on to the screen's fields, where it has
/// some. True where it did.
pub(in crate::ui) fn tab(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    let drawer = root.sidebar.drawer;
    let Screen::Connected(live) = &root.screen else {
        return false;
    };
    // A session's screen steps through all it draws, the tiles too ([`Root::tab_session`]), or leaves Tab alone.
    if root.palette_open(cx)
        || root.menu.is_some()
        || root.modal_open(cx)
        || root.sidebar_view.read(cx).filter_open
        || (!drawer && (root.popover.is_some() || matches!(live.route, Route::Session { .. })))
    {
        return false;
    }
    let stops = stops(root, cx);
    let Some(last) = stops.len().checked_sub(1) else {
        return false;
    };
    let next = match (stops.iter().position(|focus| focus.is_focused(window)), back) {
        (None, false) => Some(0),
        (None, true) => Some(last),
        (Some(at), false) => (at < last).then_some(at + 1),
        (Some(at), true) => at.checked_sub(1),
    };
    let fields: &[usize] = if drawer { &[] } else { root.visible_fields(cx) };
    let field = if back { fields.last() } else { fields.first() };
    let focus = match (next, field) {
        (Some(next), _) => stops[next].clone(),
        (None, Some(&field)) => root.focus(field, cx),
        (None, None) => stops[if back { last } else { 0 }].clone(),
    };
    window.focus(&focus, cx);
    true
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gasho_gpui::i18n;
    use gpui::{
        Bounds, Context, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point, px, size,
    };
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
    fn home(
        app: &mut TestAppContext,
        set_up: impl FnOnce(&mut Root, &mut Context<Root>),
    ) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            live(&mut root).route = Route::Home;
            live(&mut root).detail = None;
            set_up(&mut root, cx);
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
            let stops = &root.read(cx).sidebar_view.read(cx).tiles.stops;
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

    /// The pages there are at first. In Gasho Canary 端末 is in the settings, which have its mark.
    const PAGES: &[&str] = if super::super::super::trial::DEVICES_IN_SETTINGS {
        &["home", "plugins", "automations", "settings"]
    } else {
        &["home", "devices", "plugins", "automations", "settings"]
    };

    // 完了の条件 1: a `gpui.json` that says nothing of how the items show, as every one written before.
    #[test]
    fn the_items_are_rows_with_their_names_until_tiles_are_picked() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root, cx| {
            root.restore_sidebar(serde_json::from_value(json!({})).unwrap(), cx);
        });
        assert!(!drawn(cx, "sidebar-tiles"));
        let (home, plugins) = (at(cx, "nav-home"), at(cx, "nav-plugins"));
        assert!(plugins.top() > home.bottom(), "one under the other");
        // The keys do not come to a row.
        cx.simulate_keystrokes("tab");
        settle(&root, cx);
        assert_eq!(focused(&root, cx), None);
    }

    // 完了の条件 4: ホーム・端末・プラグイン・自動処理・設定, in the narrowest sidebar and the widest.
    #[test]
    fn the_tiles_gasho_has_are_in_one_row_in_the_narrowest_sidebar_and_the_widest() {
        for width in [200., 360.] {
            let mut app = TestAppContext::single();
            let (_, cx) = home(&mut app, |root, cx| {
                root.sidebar_view.as_mut(cx).item_tiles = true;
                root.sidebar.width = width;
            });
            let tiles: Vec<_> = PAGES.iter().map(|page| at(cx, &format!("nav-{page}"))).collect();
            for pair in tiles.windows(2) {
                assert_eq!(pair[0].top(), pair[1].top(), "in one row at {width}");
                let gap = f32::from(pair[1].left() - pair[0].right());
                assert!((gap - 4.).abs() < 0.5, "4 apart at {width}: {gap}");
            }
            assert!(tiles.iter().all(|tile| tile.size.height == px(36.)));
            assert_eq!(tiles[0].left(), px(8.));
            let right = f32::from(tiles.last().unwrap().right());
            assert!((right - (width - 9.)).abs() < 0.5, "they fill it at {width}: {right}");
        }
    }

    // 完了の条件 5: with three more than Gasho has.
    #[test]
    fn tiles_past_one_row_are_in_two_and_each_opens_its_page() {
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
        let pages: Vec<_> = (pages.into_iter())
            .filter(|(page, _)| *page != "devices" || PAGES.contains(page))
            .collect();
        ADDED.with(|tiles| {
            *tiles.borrow_mut() = ["one", "two", "three"]
                .map(|page| Tile {
                    page,
                    label: page.into(),
                    icon: "puzzle",
                    mark: None,
                    current: false,
                    pick: Pick::Open(Command::Go(added(page))),
                })
                .into();
        });
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root, cx| {
            root.sidebar_view.as_mut(cx).item_tiles = true;
            root.sidebar.width = 248.;
        });
        let tops: Vec<_> = (pages.iter())
            .map(|(page, _)| at(cx, &format!("nav-{page}")).top())
            .collect();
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
            // The settings open over the screen shown.
            let shown = root.read_with(cx, |root, _| {
                if root.settings_modal_open() {
                    Route::Settings
                } else {
                    route(root)
                }
            });
            assert_eq!(shown, opens, "{page}");
        }
    }

    // 完了の条件 6. Tab goes round the tiles and on to the home, back with Shift, and Enter opens the page of the one
    // it is at, which keeps the focus.
    #[test]
    fn a_tile_s_name_shows_under_it_by_the_pointer_and_by_the_keys() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root, cx| root.sidebar_view.as_mut(cx).item_tiles = true);
        let tile = at(cx, "nav-plugins");
        assert!(!drawn(cx, "tile-name-plugins"));
        cx.simulate_mouse_move(tile.center(), None, Modifiers::none());
        settle(&root, cx);
        let name = at(cx, "tile-name-plugins");
        assert_eq!((name.left(), name.top()), (tile.left(), tile.bottom() + px(6.)));
        cx.simulate_mouse_move(point(px(900.), px(600.)), None, Modifiers::none());
        settle(&root, cx);
        assert!(!drawn(cx, "tile-name-plugins"), "the pointer left it");

        let mut tab = |keys: &str, on: Option<&str>| {
            cx.simulate_keystrokes(keys);
            settle(&root, cx);
            assert_eq!(focused(&root, cx).as_deref(), on, "{keys}");
            for &page in PAGES {
                let named = cx.debug_bounds(format!("tile-name-{page}").leak()).is_some();
                assert_eq!(named, on == Some(page), "{page} after {keys}");
            }
        };
        for &page in PAGES {
            tab("tab", Some(page));
        }
        tab("tab", None);
        tab("shift-tab", Some("settings"));
        tab("shift-tab", Some("automations"));
        tab("shift-tab", Some("plugins"));
        tab("enter", Some("plugins"));
        assert_eq!(root.read_with(cx, |root, _| route(root)), Route::Plugins);
    }

    // As with a control of the screen: once the screen changes but by a tile, its first field takes the keys.
    #[test]
    fn a_session_opened_while_a_tile_has_the_focus_takes_the_keys() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, |root, cx| {
            root.sidebar_view.as_mut(cx).item_tiles = true;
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
        let (root, cx) = home(&mut app, |root, cx| {
            root.sidebar_view.as_mut(cx).item_tiles = true;
            just_chat(live(root), json!({"order": [], "hidden": []}));
        });
        // Those drawn, from the left.
        let there = |ids: &[&'static str]| -> Vec<&'static str> {
            let devices = PAGES.contains(&"devices");
            (ids.iter().copied())
                .filter(|id| devices || *id != "nav-devices")
                .collect()
        };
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
            there(&[
                "nav-home",
                "nav-chat",
                "nav-devices",
                "nav-plugins",
                "nav-automations",
                "nav-settings"
            ])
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
            there(&[
                "nav-devices",
                "nav-plugins",
                "nav-automations",
                "nav-home",
                "sidebar-more",
                "nav-settings"
            ])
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
        let (root, cx) = home(&mut app, |root, cx| {
            root.sidebar_view.as_mut(cx).item_tiles = true;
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
                    .map(|tile| i18n::listed(tile.words()))
                    .collect::<Vec<_>>()
            })
        };
        let updates = if PAGES.contains(&"devices") {
            assert_eq!(named(cx), ["端末、更新があります", "プラグイン、知らせが 1 件あります"]);
            "devices"
        } else {
            assert_eq!(named(cx), ["プラグイン、知らせが 1 件あります", "設定、更新があります"]);
            "settings"
        };
        let (tile, dot) = (
            at(cx, &format!("nav-{updates}")),
            at(cx, &format!("tile-dot-{updates}")),
        );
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
        for page in PAGES.iter().chain(&["accounts", "home"]) {
            cx.simulate_keystrokes("tab");
            settle(&root, cx);
            assert_eq!(focused(&root, cx).as_deref(), Some(*page));
        }
    }
}

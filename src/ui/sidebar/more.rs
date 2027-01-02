// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「その他のツール」 right above 「設定」 (the trial feature `sidebar-items`, 4rtofl/Gasho.Epic#768): shown while some
//! items of plugins are hidden from the sidebar, it opens at its right a dropdown in EasyUI's panel (its title and how
//! many, a row with a tile for each hidden item, and 「サイドバーの項目を設定する」 under them), as gasho-web's. Picking a
//! row opens its page. Pressing outside it, or its button again, closes it; ↑↓, Home, End, Enter and Space go through
//! it as through the filter's menu.

use egpui::SidebarLook;
use gasho_gpui::i18n;
use gpui::{Anchor, AnyElement, Context, MouseButton, SharedString, anchored, deferred, div, point, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::enter;
use super::super::icons::icon;
use super::super::tab_stops::{KeyedExt, Stop, act};
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, RADIUS_2XL, RADIUS_LG, RADIUS_XL, SUBTLE_ON_GRAY, SURFACE,
    TwShadow, TwText, alpha, border, row_hover_bg, selected_bg, selected_fg, selected_subtle_fg,
};
use super::super::{Command, Root, Route, Screen, touch};
use super::items::{Item, Items};
use super::{count, item_row, lit_icon};

/// The dropdown's width (`w-72`), and the room between it and its button (`left: calc(100% + 12px)`, `top: -6px`).
const WIDTH: f32 = 288.;
const GAP: f32 = 12.;
const RAISE: f32 = 6.;
/// The room between it and the window's edges.
const EDGE: f32 = 8.;

/// What the dropdown's items do, in the order they show, which the keys go through.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::ui) enum MoreItem {
    /// A hidden item: its page opens.
    Open(Command),
    /// 「サイドバーの項目を設定する」: 設定 › サイドバー.
    Settings,
}

/// The dropdown's items: each hidden one, then 「サイドバーの項目を設定する」.
pub(in crate::ui) fn more_items(hidden: &[Item]) -> Vec<MoreItem> {
    hidden
        .iter()
        .map(|item| MoreItem::Open(item.open.clone()))
        .chain([MoreItem::Settings])
        .collect()
}

/// How it is drawn.
pub(super) struct More<'a> {
    pub items: &'a Items,
    pub open: bool,
    pub active: bool,
    /// In the drawer: the dropdown opens below it.
    pub below: bool,
    pub highlight: Option<usize>,
    pub collapsed: bool,
    pub labelled: bool,
    pub labels: f32,
}

/// 「その他のツール」's row, with its dropdown while it is open.
pub(super) fn render(more: More, look: &SidebarLook, stop: &Stop, cx: &Context<Root>) -> AnyElement {
    let More {
        items,
        active,
        open,
        below,
        highlight,
        collapsed,
        labelled,
        labels,
    } = more;
    let badge = Some(items.hidden_badge()).filter(|n| *n > 0);
    // Open, it has the ground of a row whose menu is open; the page of a hidden item open, the ground of the open row
    // ([`super::active_id`]).
    let row = item_row(look, "nav-more", collapsed.then(|| i18n::text("sidebar-more").into()))
        .selector("sidebar-more")
        .held(open)
        .content(lit_icon("ellipsis", active))
        .when(labelled, |b| {
            b.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .opacity(labels)
                    .when(active, |b| b.text_color(selected_fg(FOREGROUND())))
                    .child(i18n::text("sidebar-more")),
            )
        })
        .when(!collapsed, |b| {
            b.when_some(badge, |b, badge| b.child(count(badge.to_string())))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.update_sidebar(cx, |sidebar| sidebar.more_pressed = false);
                this.toggle_more(cx);
            }),
        )
        .keyed(
            stop,
            act(cx, |this, _, cx| {
                this.toggle_more(cx);
                // Opened by a key, its first item is highlighted, as Radix's menu.
                this.sidebar_view.as_mut(cx).more_highlight = Some(0);
            }),
        );
    // Pressed with the dropdown open, the press is not one outside it ([`menu`]): it closes by its button.
    let row = div()
        .capture_any_mouse_down(
            cx.listener(|this, _, _, cx| this.update_sidebar(cx, |sidebar| sidebar.more_pressed = true)),
        )
        .child(row);
    div()
        .relative()
        .child(row)
        .when(open, |b| {
            let at = div().absolute().size_0();
            let at = if below {
                at.top_full().left_0()
            } else {
                at.top_0().left_full()
            };
            b.child(at.child(menu(&items.hidden, below, highlight, cx)))
        })
        .into_any_element()
}

/// The dropdown, at the right of its button, or below it.
pub(super) fn menu(
    hidden: &[Item],
    below: bool,
    highlight: Option<usize>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let hovered = |at: usize| {
        cx.listener(move |this: &mut Root, _: &gpui::MouseMoveEvent, _, cx| {
            if this.sidebar_view.read(cx).more_highlight != Some(at) {
                this.sidebar_view.as_mut(cx).more_highlight = Some(at);
            }
        })
    };
    let rows = hidden.iter().enumerate().map(|(at, item)| {
        let what = MoreItem::Open(item.open.clone());
        let current = highlight == Some(at);
        let color = if current {
            selected_fg(FOREGROUND())
        } else {
            FOREGROUND()
        };
        let note = item
            .plugin
            .as_ref()
            .map(|name| i18n::text_with("sidebar-more-plugin", [("name", name.as_str().into())]))
            .unwrap_or_default();
        let page = item.page;
        div()
            .id(SharedString::from(format!("more-{page}")))
            .debug_selector(move || format!("more-{page}"))
            .flex_none()
            .min_h(px(48.))
            .flex()
            .items_center()
            .gap_3()
            .px_2()
            .py(px(6.))
            .rounded(px(RADIUS_XL))
            .cursor_pointer()
            .when(current, |b| b.bg(selected_bg(HIGHLIGHT())))
            .hover_now(|b| if current { b } else { b.bg(row_hover_bg(HIGHLIGHT())) })
            .on_mouse_move(hovered(at))
            .on_click(cx.listener(move |this, _, window, cx| this.run_more_item(what.clone(), window, cx)))
            .child(
                div()
                    .flex_none()
                    .size(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_LG))
                    .bg(alpha(FOREGROUND(), 0x0a))
                    .border_1()
                    .border_color(alpha(FOREGROUND(), 0x1a))
                    .child(icon(item.icon, 16., color)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(color)
                            .child(item.label.clone()),
                    )
                    .when(!note.is_empty(), |b| {
                        b.child(
                            div()
                                .truncate()
                                .tw_text_xs()
                                .text_color(if current {
                                    selected_subtle_fg(SUBTLE_ON_GRAY())
                                } else {
                                    SUBTLE_ON_GRAY()
                                })
                                .child(note),
                        )
                    }),
            )
            .children(item.badge.clone().map(count))
    });
    let settings_at = hidden.len();
    let settings = highlight == Some(settings_at);
    let body = div()
        .id("sidebar-more-menu")
        .debug_selector(|| "sidebar-more-menu".into())
        .occlude()
        .flex()
        .flex_col()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            if !this.update_sidebar(cx, |sidebar| std::mem::take(&mut sidebar.more_pressed)) {
                this.close_more(cx);
            }
        }))
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if !*hovered
                && this
                    .update_sidebar(cx, |sidebar| sidebar.more_highlight.take())
                    .is_some()
            {
                this.sidebar_shows(cx);
            }
        }))
        .child(
            div()
                .min_h(px(40.))
                .flex()
                .items_center()
                .gap_2()
                .pl(px(14.))
                .pr(px(6.))
                .py_1()
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(MUTED_FG())
                        .child(i18n::text("sidebar-more")),
                )
                .child(
                    div()
                        .debug_selector(|| "sidebar-more-count".into())
                        .px(px(6.))
                        .py(px(1.))
                        .rounded_full()
                        .bg(alpha(FOREGROUND(), 0x14))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(MUTED_ON_GRAY())
                        .child(hidden.len().to_string()),
                ),
        )
        .child(div().flex().flex_col().gap(px(2.)).px(px(6.)).pb(px(6.)).children(rows))
        .child(
            div().border_t_1().border_color(border()).p(px(6.)).child(
                div()
                    .id("more-settings")
                    .debug_selector(|| "more-settings".into())
                    .h_9()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px(px(10.))
                    .rounded(px(RADIUS_LG))
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .when(settings, |b| b.bg(selected_bg(HIGHLIGHT())))
                    .hover_colors(super::super::anim::HoverColors::default().text(
                        if settings {
                            selected_fg(MUTED_ON_GRAY())
                        } else {
                            MUTED_ON_GRAY()
                        },
                        if settings {
                            selected_fg(FOREGROUND())
                        } else {
                            FOREGROUND()
                        },
                    ))
                    .hover_now(|b| if settings { b } else { b.bg(row_hover_bg(HIGHLIGHT())) })
                    .on_mouse_move(hovered(settings_at))
                    .on_click(cx.listener(|this, _, window, cx| this.run_more_item(MoreItem::Settings, window, cx)))
                    .child(icon("settings", 14., MUTED_FG()))
                    .child(i18n::text("sidebar-more-settings")),
            ),
        );
    let (corner, offset) = if below {
        (Anchor::TopLeft, point(px(0.), px(4.)))
    } else {
        (Anchor::TopLeft, point(px(GAP), px(-RAISE)))
    };
    deferred(
        anchored()
            .anchor(corner)
            .offset(offset)
            .snap_to_window_with_margin(px(EDGE))
            .child(touch::fit(
                enter::panel(
                    "sidebar-more-enter",
                    div().w(px(WIDTH)).flex().flex_col(),
                    div()
                        .rounded(px(RADIUS_2XL))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE())
                        .shadow(TwShadow::Xl.layers()),
                    body,
                ),
                EDGE,
            )),
    )
    .with_priority(1)
}

impl Root {
    pub(in crate::ui) fn toggle_more(&mut self, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.more_open = !sidebar.more_open;
        sidebar.more_highlight = None;
        sidebar.filter_open = false;
        drop(sidebar);
        // The menu's backdrop is the window's.
        cx.notify();
    }

    pub(in crate::ui) fn close_more(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_view.read(cx).more_open {
            self.sidebar_view.as_mut(cx).more_open = false;
            cx.notify();
        }
    }

    /// Does what an item of 「その他のツール」 does; it closes.
    pub(in crate::ui) fn run_more_item(&mut self, item: MoreItem, _window: &mut gpui::Window, cx: &mut Context<Self>) {
        self.sidebar_view.as_mut(cx).more_open = false;
        match item {
            MoreItem::Open(open) => self.open_sidebar_item(open, cx),
            MoreItem::Settings => {
                self.pick_page(Route::Settings, cx);
                self.change_settings(cx, |settings| settings.show_sidebar());
            }
        }
        cx.notify();
    }

    /// The keys of 「その他のツール」 (Radix's `DropdownMenu`): ↑↓, Home and End move the highlight, Enter and Space
    /// do what the item highlighted does. Whether it took the key.
    pub(in crate::ui) fn more_key(&mut self, key: &str, window: &mut gpui::Window, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let all = more_items(&super::items::items(live).hidden);
        match key {
            "up" | "down" | "home" | "end" => {
                let usable = vec![true; all.len()];
                let mut sidebar = self.sidebar_view.as_mut(cx);
                sidebar.more_highlight = super::super::dialogs::menu_step(&usable, sidebar.more_highlight, key);
                true
            }
            "enter" | "space" => {
                if let Some(item) = self
                    .sidebar_view
                    .read(cx)
                    .more_highlight
                    .and_then(|i| all.get(i).cloned())
                {
                    self.run_more_item(item, window, cx);
                }
                true
            }
            _ => false,
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    // 「その他のツール」 is sidebar-items', Gasho Canary's: Gasho has one test of these, without the helpers of the
    // others.
    #![cfg_attr(not(feature = "canary"), allow(dead_code, unused_imports))]

    use gpui::{App, Bounds, Entity, Modifiers, MouseButton, Pixels, VisualTestContext, point, prelude::*, px, size};
    use serde_json::{Value, json};

    use super::super::super::{Live, Root, Route, Screen, parts::window_for_test, tests::root_for_test, trial};
    use super::super::items;

    const CHAT: &str = "plugin:just-chat:chat";

    /// Just Chat installed, and gasho-hub keeping `kept` (`None`: it sends none, as before they are first set).
    fn set_up(live: &mut Live, kept: Option<Value>) {
        live.machines.plugins = vec![
            serde_json::from_value(json!({
                "id": "just-chat", "enabled": true, "manifest": { "api": "1.30", "name": "Just Chat" }
            }))
            .unwrap(),
        ];
        live.machines.server = Some(
            serde_json::from_value(match kept {
                Some(kept) => json!({ "sidebarItems": kept }),
                None => json!({}),
            })
            .unwrap(),
        );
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

    fn pages(items: &[items::Item]) -> Vec<&'static str> {
        items.iter().map(|item| item.page).collect()
    }

    fn palette_pages(root: &Root, cx: &App) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            unreachable!();
        };
        let lists = root.lists(live, cx);
        let palette = lists.palette(root, live, cx);
        palette
            .entries
            .iter()
            .filter(|e| e.item.group == "ページ")
            .map(|e| e.item.label.clone())
            .collect()
    }

    // gasho-web's: in the order kept, those not in it after the one before them at first, those this app does not show
    // skipped, and the plugins' hidden ones in 「その他のツール」; the palette lists them all in that order. In Gasho
    // (no sidebar-items), or with none sent (none set yet, 4rtofl/Gasho.GPUI#464), as at first.
    #[test]
    fn the_items_show_in_the_order_set_without_those_hidden_only_in_gasho_canary() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let kept = json!({
                    "order": ["plugin:kanban:board", "devices", "home"],
                    "hidden": [CHAT, "plugin:kanban:board"]
                });
                // In Gasho Canary 端末 is in the settings: the order kept with it is that of the others.
                let first: &[&str] = if cfg!(feature = "canary") {
                    &["home", "chat", "plugins", "automations"]
                } else {
                    &["home", "chat", "devices", "plugins", "automations"]
                };
                set_up(live(root), Some(kept));
                let shown = items::items(live(root));
                if cfg!(feature = "canary") {
                    assert_eq!(pages(&shown.shown), ["home", "plugins", "automations"]);
                    assert_eq!(pages(&shown.hidden), ["chat"]);
                    assert_eq!(shown.hidden[0].plugin.as_deref(), Some("Just Chat"));
                    assert!(shown.hides(Some("chat")) && !shown.hides(Some("home")));
                    assert_eq!(
                        palette_pages(root, cx),
                        ["ホーム", "Chat", "プラグイン", "自動処理", "設定"]
                    );
                } else {
                    assert_eq!(
                        (pages(&shown.shown), shown.hidden.len()),
                        (first.to_vec(), 0),
                        "Gasho's"
                    );
                }
                set_up(live(root), None);
                let none = items::items(live(root));
                assert_eq!(
                    (pages(&none.shown), none.hidden.len()),
                    (first.to_vec(), 0),
                    "none sent"
                );
                let named: &[&str] = if cfg!(feature = "canary") {
                    &["ホーム", "Chat", "プラグイン", "自動処理", "設定"]
                } else {
                    &["ホーム", "Chat", "端末", "プラグイン", "自動処理", "設定"]
                };
                assert_eq!(palette_pages(root, cx), named);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn laid(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) -> Option<Bounds<Pixels>> {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.debug_bounds(id.to_owned().leak())
    }

    fn press(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    }

    // 「その他のツール」 right above 「設定」 while an item is hidden, folded to icons too; its dropdown at its right
    // with the hidden items and 「サイドバーの項目を設定する」; Chat picked in it opens, and 「その他のツール」 shows as
    // picked meanwhile. None hidden, it is not there.
    #[cfg(feature = "canary")]
    #[test]
    fn more_shows_above_settings_while_an_item_is_hidden_and_opens_it_from_its_dropdown() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("", "", cx);
            set_up(live(&mut root), Some(json!({"order": [], "hidden": [CHAT]})));
            live(&mut root).route = Route::Home;
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        let open = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.sidebar_view.read(cx).more_open);
        assert!(laid(&root, cx, "nav-chat").is_none(), "Chat is hidden");
        let more = laid(&root, cx, "sidebar-more").expect("「その他のツール」 shows");
        let settings = laid(&root, cx, "nav-settings").unwrap();
        let automations = laid(&root, cx, "nav-automations").unwrap();
        assert_eq!(more.top(), automations.bottom() + px(2.));
        assert_eq!(settings.top(), more.bottom() + px(2.));

        press(cx, more.center());
        assert!(open(cx));
        let menu = cx.debug_bounds("sidebar-more-menu").expect("its dropdown opens");
        assert_eq!(menu.left(), more.right() + px(12.));
        assert_eq!(menu.top(), more.top() - px(6.));
        assert_eq!(menu.size.width, px(288.));
        let chat = cx.debug_bounds("more-chat").expect("Chat is in it");
        let to_settings = cx
            .debug_bounds("more-settings")
            .expect("「サイドバーの項目を設定する」");
        assert!(chat.bottom() < to_settings.top());
        assert!(cx.debug_bounds("sidebar-more-count").is_some());

        // A press outside it closes it; its button again opens it.
        press(cx, point(px(900.), px(600.)));
        assert!(!open(cx));
        press(cx, more.center());
        assert!(open(cx));
        press(cx, more.center());
        assert!(!open(cx), "its button closes it");
        press(cx, more.center());
        let chat = cx.debug_bounds("more-chat").unwrap();
        press(cx, chat.center());
        assert!(!open(cx));
        assert_eq!(root.read_with(cx, |root, _| route(root)), Route::JustChat);
        assert!(root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            items::items(live).hides(super::super::route_page(&live.route))
        }));

        // The keys go through it: ↓ to Chat, ↓ to 「サイドバーの項目を設定する」, Enter.
        root.update(cx, |root, cx| root.toggle_more(cx));
        for key in ["down", "down", "enter"] {
            root.update_in(cx, |root, window, cx| assert!(root.more_key(key, window, cx)));
        }
        assert!(!open(cx));
        assert!(root.read_with(cx, |root, _| trial::settings_shown(root)));

        // Folded to icons, it is still there; none hidden, it is gone.
        root.update(cx, |root, cx| {
            root.go(Route::Home, cx);
            root.toggle_sidebar(cx);
        });
        cx.executor().advance_clock(std::time::Duration::from_millis(800));
        assert!(laid(&root, cx, "sidebar-more").is_some(), "folded");
        root.update(cx, |root, cx| {
            set_up(live(root), Some(json!({"order": [], "hidden": []})));
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("sidebar-more").is_none(), "none hidden");
    }
}

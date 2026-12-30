// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The card 「サイドバーの項目」 of 設定 › サイドバー (the trial feature `sidebar-items`, 4rtofl/Gasho.Epic#768), as
//! gasho-web's: the sidebar's items in their order, each moved by dragging its row or by its ↑↓, a switch on those of
//! plugins that hides them in 「その他のツール」, 「その他のツール」 and 「設定」 under them as rows that do not move, and
//! 「はじめの並びに戻す」 while they are not as they were at first. Each change is sent at once (`sidebarItems.set`), and
//! shown so while gasho-hub's is still the one it was made from, as the home's kinds are.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use gasho_gpui::i18n;
use gasho_gpui::sidebar_items;
use gasho_gpui::state::{ClientToHub, SidebarItems, result_lost};
use gpui::{
    AnyElement, App, Context, CursorStyle, Div, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Window, div,
    prelude::*, px,
};

use super::super::anim::{GroupHoverExt, HoverColors, HoverColorsExt};
use super::super::icons::icon;
use super::super::sidebar::items::{self, Item};
use super::super::sortable::{Mode, Sorter};
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::*;
use super::super::tooltip;
use super::super::{Link, Live, Root, Screen, trial};
use super::{PRIORITY, Settings, SettingsView, heading_button};

/// The changes sent and not answered yet, what they were made from, and what was said of the last refused.
pub(super) struct ItemChanges {
    /// gasho-hub's items they were made from, and those sent.
    sent: Option<(SidebarItems, SidebarItems)>,
    pending: Vec<(String, gpui::Task<()>)>,
    pub(super) error: Option<SharedString>,
    /// The rows dragged into another order.
    pub(super) sort: Sorter<()>,
}

impl Default for ItemChanges {
    fn default() -> Self {
        Self {
            sent: None,
            pending: Vec::new(),
            error: None,
            sort: Sorter::new(Mode::List).over(if trial::SETTINGS_MODAL { PRIORITY } else { 0 }),
        }
    }
}

impl ItemChanges {
    /// The items shown, of gasho-hub's `told`.
    pub(super) fn shown<'a>(&'a self, told: &'a SidebarItems) -> &'a SidebarItems {
        match &self.sent {
            Some((from, items)) if from == told => items,
            _ => told,
        }
    }

    /// Takes the answer to `id`, if it is one of these changes; a failure shows gasho-hub's again and says why.
    pub(super) fn answered(&mut self, id: &str, error: Option<&str>) -> bool {
        let Some(at) = self.pending.iter().position(|(pending, _)| pending == id) else {
            return false;
        };
        drop(self.pending.remove(at));
        if let Some(error) = error {
            self.sent = None;
            self.error = Some(not_kept(error));
        }
        true
    }

    /// Before the settings are drawn: the item dragged follows the pointer again.
    pub(super) fn sorting_frame(&mut self, window: &mut Window, cx: &App) {
        if self.sort.frame(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        self.sort.drawing();
    }

    pub(super) fn connection_lost(&mut self) {
        if !self.pending.is_empty() {
            self.pending.clear();
            self.sent = None;
            self.error = Some(not_kept(&result_lost()));
        }
    }
}

/// What the card says of a change that was not made, and why.
fn not_kept(why: &str) -> SharedString {
    i18n::text_with("settings-not-saved", [("error", why.into())]).into()
}

/// The ids of the items this app shows, in their first order.
fn present(first: &[Item]) -> Vec<&'static str> {
    first.iter().map(|item| item.id).collect()
}

/// What the category 「サイドバー」 says of its items: how many the sidebar shows (「設定」 not counted) and how many are
/// hidden.
pub(super) fn summary(live: &Live) -> Option<String> {
    items::kept(live)?;
    let items = items::items(live);
    Some(i18n::text_with(
        "settings-sidebar-value-items",
        [
            ("count", i18n::plain(items.shown.len())),
            ("hidden", i18n::plain(items.hidden.len())),
        ],
    ))
}

impl Root {
    /// gasho-hub's items, as the settings show them: the change sent last while it is not answered.
    fn sidebar_items_shown(&self, cx: &App) -> Option<SidebarItems> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let told = items::kept(live)?;
        Some(self.settings_page(cx).items.shown(told).clone())
    }

    /// Sends `next` as the items' order and those hidden, shown so at once.
    fn set_sidebar_items(&mut self, next: SidebarItems, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(told) = items::kept(live) else {
            return;
        };
        let message = ClientToHub::SidebarItemsSet {
            request_id: request_id.clone(),
            order: next.order.clone(),
            hidden: next.hidden.clone(),
        };
        self.settings.update(cx, |view, cx| {
            let changes = &mut view.page.items;
            changes.error = None;
            match live.send(&message) {
                Ok(()) => {
                    changes.sent = Some((told.clone(), next));
                    let timeout = SettingsView::wait(request_id.clone(), cx);
                    changes.pending.push((request_id, timeout));
                }
                Err(e) => changes.error = Some(not_kept(&e.to_string())),
            }
            cx.notify();
        });
    }

    /// Moves the item `id` to the place `to` among the items listed.
    pub(super) fn move_sidebar_item(&mut self, id: &str, to: usize, cx: &mut Context<Self>) {
        let (Screen::Connected(live), Some(shown)) = (&self.screen, self.sidebar_items_shown(cx)) else {
            return;
        };
        let first = items::first(live);
        let Some(order) = sidebar_items::moved(&present(&first), &shown.order, id, to) else {
            return;
        };
        self.set_sidebar_items(SidebarItems { order, ..shown }, cx);
    }

    /// Hides the plugin's item `id` in 「その他のツール」, or shows it in the sidebar again.
    pub(super) fn switch_sidebar_item(&mut self, id: &str, hidden: bool, cx: &mut Context<Self>) {
        let Some(shown) = self.sidebar_items_shown(cx) else {
            return;
        };
        let hidden = sidebar_items::toggled(&shown.hidden, id, hidden);
        self.set_sidebar_items(SidebarItems { hidden, ..shown }, cx);
    }

    /// 「はじめの並びに戻す」: the first order, none hidden.
    pub(super) fn reset_sidebar_items(&mut self, cx: &mut Context<Self>) {
        self.set_sidebar_items(SidebarItems::default(), cx);
    }

    /// The mouse pressed the row of the item `id` at `at`: it is dragged once the pointer moves.
    fn press_sidebar_item(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let order = items::ordered_with(live, self.sidebar_items_shown(cx).as_ref())
            .iter()
            .map(|item| item.id.to_owned())
            .collect();
        self.change_settings(cx, |settings| settings.items.sort.press((), id, order, 0, at));
    }

    /// The pointer moved to `at`, the button held.
    pub(in crate::ui) fn drag_sidebar_item(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.change_settings(cx, |settings| settings.items.sort.pointer(at)) {
            self.update_settings(cx, |_| ());
        }
    }

    /// The button was let go: the item goes where it was dragged to.
    pub(in crate::ui) fn release_sidebar_item(&mut self, cx: &mut Context<Self>) {
        let dropped = self.change_settings(cx, |settings| {
            let dropped = settings.items.sort.release();
            settings.items.sort.clicked();
            dropped
        });
        let Some(dropped) = dropped else { return };
        if let Some(to) = dropped.order.iter().position(|id| *id == dropped.id)
            && dropped.before.iter().position(|id| *id == dropped.id) != Some(to)
        {
            self.move_sidebar_item(&dropped.id, to, cx);
        }
        self.update_settings(cx, |_| ());
    }

    /// Esc while an item is dragged: the order goes back. Whether one was.
    pub(in crate::ui) fn cancel_sidebar_item_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let cancelled = self.change_settings(cx, |settings| settings.items.sort.cancel());
        if cancelled {
            self.update_settings(cx, |_| ());
        }
        cancelled
    }
}

/// 「はじめの並びに戻す」, beside the card's title while the items are not as they were at first.
pub(super) fn reset_action(live: &Live, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let Some(told) = items::kept(live) else {
        return div().into_any_element();
    };
    let shown = settings.items.shown(told);
    let first = items::first(live);
    if !sidebar_items::changed(&present(&first), shown) {
        return div().into_any_element();
    }
    let online = matches!(live.link, Link::Online);
    let button = heading_button(
        "sidebar-items-reset",
        "rotate-ccw",
        Some(i18n::text("settings-items-reset").into()),
        None,
        true,
        online.then(|| act(cx, |this, _, cx| this.reset_sidebar_items(cx))),
        "sidebar-items-reset".into(),
        settings,
        cx,
    );
    div()
        .debug_selector(|| "sidebar-items-reset".into())
        .child(button)
        .into_any_element()
}

/// An item's 「上へ」 or 「下へ」 (gasho-web's `QUIET`): `size-7 rounded-md text-muted-foreground`, lit under the pointer
/// (`hover:bg-surface-hover hover:text-foreground`), its icon 14px; at 30% where it cannot go (`act` is none), and the
/// keys stay on it there.
pub(super) fn step_button(
    id: String,
    glyph: &'static str,
    title: SharedString,
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    settings: &Settings,
    cx: &App,
) -> AnyElement {
    let id = SharedString::from(id);
    let enabled = act.is_some();
    let button = div()
        .id(id.clone())
        .debug_selector({
            let id = id.to_string();
            move || id
        })
        .flex_none()
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .when_else(
            enabled,
            |b| b.cursor_pointer().tooltip(tooltip::text(title)),
            |b| b.opacity(0.3),
        )
        .child(icon(glyph, 14., MUTED_FG()).group_hover_now(id.clone(), move |s| {
            s.text_color(if enabled { FOREGROUND() } else { MUTED_FG() })
        }))
        .hover_colors(HoverColors::default().bg(
            alpha(SURFACE_HOVER(), 0x00),
            alpha(SURFACE_HOVER(), if enabled { 0xff } else { 0x00 }),
        ))
        .hover_group(id.clone());
    pressable(button, &settings.stops.get(id.to_string(), cx), BUTTON_KEYS, act)
}

/// The card's body: the items, then 「その他のツール」 and 「設定」, which stay last.
pub(super) fn body(live: &Live, settings: &Settings, cx: &Context<Root>) -> Div {
    let Some(told) = items::kept(live) else {
        return div();
    };
    let kept = settings.items.shown(told);
    let online = matches!(live.link, Link::Online);
    let listed = items::ordered_with(live, Some(kept));
    let sort = &settings.items.sort;
    sort.scroll_in(&settings.scroll);
    // While one is dragged, in the order it would be dropped in.
    let shown: Vec<&Item> = match sort.order(&()) {
        Some(order) => order
            .iter()
            .filter_map(|id| listed.iter().find(|item| item.id == id))
            .collect(),
        None => listed.iter().collect(),
    };
    let generation = {
        let mut hasher = DefaultHasher::new();
        shown.iter().map(|item| item.id).collect::<Vec<_>>().hash(&mut hasher);
        hasher.finish()
    };
    let last = listed.len().saturating_sub(1);
    let hidden_count = listed
        .iter()
        .filter(|item| sidebar_items::hidden(kept, item.id))
        .count();
    let rows = shown.iter().enumerate().map(|(i, item)| {
        let item = *item;
        let id = item.id;
        // Where it is in the order kept, which ↑↓ move it from.
        let at = listed.iter().position(|other| other.id == id).unwrap_or(i);
        let hidden = sidebar_items::hidden(kept, id);
        let lifted = sort.lifted(&(), id);
        let fg = if hidden { MUTED_FG() } else { FOREGROUND() };
        let note = match &item.plugin {
            Some(name) if hidden => {
                i18n::text_with("settings-items-of-plugin-hidden", [("plugin", name.as_str().into())])
            }
            Some(name) => i18n::text_with("settings-items-of-plugin", [("plugin", name.as_str().into())]),
            None => i18n::text("settings-items-of-gasho").into(),
        };
        let grip = div()
            .id(SharedString::from(format!("sidebar-item-grip-{id}")))
            .debug_selector(move || format!("sidebar-item-grip-{id}"))
            .flex_none()
            .w(px(20.))
            .flex()
            .justify_center()
            .when(online, |b| b.cursor(CursorStyle::OpenHand))
            .tooltip(tooltip::text(i18n::text("settings-items-drag")))
            .child(icon("grip-vertical", 16., SUBTLE_FG()));
        let step = |glyph: &'static str, title: SharedString, to: Option<usize>| {
            step_button(
                format!("sidebar-item-{glyph}-{id}"),
                glyph,
                title,
                to.filter(|_| online)
                    .map(|to| act(cx, move |this, _, cx| this.move_sidebar_item(id, to, cx))),
                settings,
                cx,
            )
        };
        let switch_slot = div()
            .flex_none()
            .w(px(44.))
            .flex()
            .justify_center()
            .when(item.plugin.is_some(), |b| {
                let label = i18n::text_with("settings-items-show", [("item", item.label.as_str().into())]);
                b.child(pressable(
                    switch(SharedString::from(format!("sidebar-item-switch-{id}")), !hidden, online)
                        .debug_selector(move || format!("sidebar-item-switch-{id}"))
                        .tooltip(tooltip::text(label)),
                    &settings.stops.get(format!("sidebar-item-switch-{id}"), cx),
                    BUTTON_KEYS,
                    online.then(|| act(cx, move |this, _, cx| this.switch_sidebar_item(id, !hidden, cx))),
                ))
            });
        let row = div()
            .id(SharedString::from(format!("sidebar-item-{id}")))
            .debug_selector(move || format!("sidebar-item-{id}"))
            .flex()
            .items_center()
            .gap(px(10.))
            .py_2()
            .pl(px(6.))
            .pr(px(10.))
            .bg(BACKGROUND())
            .when(i != 0, |b| b.border_t_1().border_color(border()))
            .when(lifted, |b| {
                b.bg(SURFACE())
                    .rounded(px(RADIUS_LG))
                    .shadow(with_ring(TwShadow::Lg.layers(), 1., overlay(0x1a)))
            })
            // Pressed anywhere but on its buttons, which take the press, it is dragged.
            .when(online, |b| {
                b.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                        if !window.default_prevented() {
                            this.press_sidebar_item(id, event.position, cx);
                            cx.notify();
                        }
                    }),
                )
            })
            .child(grip)
            .child(icon(item.icon, 18., if hidden { SUBTLE_FG() } else { FOREGROUND() }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().tw_text_sm().text_color(fg).truncate().child(item.label.clone()))
                    .child(
                        div()
                            .debug_selector(move || format!("sidebar-item-note-{id}"))
                            .tw_text_xs()
                            .text_color(SUBTLE_FG())
                            .child(note),
                    ),
            )
            .child(step(
                "chevron-up",
                i18n::text("settings-move-up").into(),
                at.checked_sub(1),
            ))
            .child(step(
                "chevron-down",
                i18n::text("settings-move-down").into(),
                (at < last).then_some(at + 1),
            ))
            .child(switch_slot);
        sort.item((), id, generation, row).into_any_element()
    });
    let fixed = |glyph: &'static str, label: SharedString, note: SharedString, first: bool| {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .py_2()
            .pr(px(10.))
            .pl(px(32.))
            .when(!first, |b| b.border_t_1().border_color(border()))
            .child(icon(glyph, 18., MUTED_FG()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().tw_text_sm().child(label))
                    .child(div().tw_text_xs().text_color(SUBTLE_FG()).child(note)),
            )
    };
    let more_note = if hidden_count > 0 {
        i18n::text_with("settings-items-more-holds", [("count", i18n::plain(hidden_count))]).into()
    } else {
        i18n::text("settings-items-more-empty").into()
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .debug_selector(|| "sidebar-items".into())
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .children(rows),
        )
        .child(
            div()
                .debug_selector(|| "sidebar-items-fixed".into())
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_dashed()
                .border_color(border())
                .child(fixed(
                    "ellipsis",
                    i18n::text("settings-items-more").into(),
                    more_note,
                    true,
                ))
                .child(fixed(
                    "settings",
                    i18n::text("settings-title").into(),
                    i18n::text("settings-items-last").into(),
                    false,
                )),
        )
        .children(
            settings
                .items
                .error
                .clone()
                .map(|e| div().tw_text_xs().text_color(DESTRUCTIVE()).child(e)),
        )
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    // The card is sidebar-items', Gasho Canary's: Gasho has one test of these, without the helpers of the others.
    #![cfg_attr(not(feature = "canary"), allow(dead_code, unused_imports))]

    use std::time::Duration;

    use gasho_gpui::sidebar_items;
    use gasho_gpui::state::{CommandResult, SidebarItems};
    use gasho_gpui::ws;
    use gpui::{Task, VisualTestContext, prelude::*, px, size};
    use serde_json::{Value, json};

    use super::super::super::sidebar::items;
    use super::super::super::{Live, Root, Route, Screen, parts::window_for_test, tests::root_for_test};
    use super::super::Settings;

    const CHAT: &str = "plugin:just-chat:chat";

    fn set_up(live: &mut Live, kept: Value) {
        set_up_with(live, json!({ "sidebarItems": kept, "headings": [] }));
    }

    /// Just Chat installed, and gasho-hub's `server`.
    fn set_up_with(live: &mut Live, server: Value) {
        live.machines.plugins = vec![
            serde_json::from_value(json!({
                "id": "just-chat", "enabled": true, "manifest": { "api": "1.30", "name": "Just Chat" }
            }))
            .unwrap(),
        ];
        live.machines.server = Some(serde_json::from_value(server).unwrap());
    }

    fn sidebar_pages(root: &mut Root) -> Vec<&'static str> {
        items::items(live(root)).shown.iter().map(|item| item.page).collect()
    }

    fn live(root: &mut Root) -> &mut Live {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live
    }

    fn shown(root: &Root, cx: &gpui::App) -> SidebarItems {
        root.sidebar_items_shown(cx).unwrap()
    }

    // Each change is sent at once (`sidebarItems.set`), the whole order with the ids this app does not show where they
    // were, and shown so while gasho-hub's is the one it was made from; 「はじめの並びに戻す」 sends nothing but `[]`.
    #[cfg(feature = "canary")]
    #[test]
    fn moving_hiding_and_putting_back_the_items_is_sent_to_gasho_hub_at_once() {
        use std::{net::TcpListener, sync::mpsc, thread};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..4 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                set_up(
                    live(root),
                    json!({"order": ["plugin:kanban:board", "home"], "hidden": ["plugin:kanban:board"]}),
                );
                let device = root.connection.connected_for_test().device.clone();
                let link = live(root);
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                link.ws = Some((client, cx.spawn(async |_, _| {})));
                let next = || -> Value { sent_rx.recv_timeout(Duration::from_secs(5)).unwrap() };

                // 端末 up to the top: the board, which this app does not show, stays first.
                root.move_sidebar_item("devices", 0, cx);
                let wire = next();
                assert_eq!(wire["type"], "sidebarItems.set");
                let order = json!(["plugin:kanban:board", "devices", "home", CHAT, "plugins", "automations"]);
                assert_eq!(
                    (&wire["order"], &wire["hidden"]),
                    (&order, &json!(["plugin:kanban:board"]))
                );
                assert_eq!(json!(shown(root, cx).order), order, "shown so at once");

                // Chat hidden: the board stays hidden too.
                root.switch_sidebar_item(CHAT, true, cx);
                let wire = next();
                assert_eq!(
                    (&wire["order"], &wire["hidden"]),
                    (&order, &json!(["plugin:kanban:board", CHAT]))
                );
                // A Gasho item is not hidden.
                root.switch_sidebar_item("home", true, cx);
                assert_eq!(next()["hidden"], json!(["plugin:kanban:board", CHAT]));

                root.reset_sidebar_items(cx);
                let wire = next();
                assert_eq!((&wire["order"], &wire["hidden"]), (&json!([]), &json!([])));
                assert_eq!(root.settings_page(cx).items.pending.len(), 4);

                // Refused: gasho-hub's shows again, and why is said.
                let id = wire["requestId"].as_str().unwrap().to_owned();
                root.change_settings(cx, |settings| settings.items.answered(&id, Some("断りました。")));
                assert_eq!(json!(shown(root, cx).order), json!(["plugin:kanban:board", "home"]));
                assert!(root.settings_page(cx).items.error.is_some());

                if let Some((client, _)) = live(root).ws.take() {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's 「保存できませんでした：{error}」, whatever kept a change from being made.
    #[cfg(feature = "canary")]
    #[test]
    fn a_change_that_was_not_kept_says_that_it_was_not_and_why() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            set_up(live(root), json!({"order": [], "hidden": []}));
            // What the card says once `answer` is what came of a change sent.
            let mut said = |answer: &dyn Fn(&mut Settings)| {
                root.change_settings(cx, |settings| {
                    settings.items.pending.push(("sent".into(), Task::ready(())));
                    answer(settings);
                    assert!(settings.items.pending.is_empty());
                    settings.items.error.take().map(String::from)
                })
            };
            let refused = |error: Option<&str>| CommandResult {
                ok: false,
                error: error.map(str::to_owned),
                ..Default::default()
            };
            assert_eq!(
                said(&|settings: &mut Settings| {
                    settings.result("sent", &refused(Some("項目が多すぎます。")));
                })
                .as_deref(),
                Some("保存できませんでした：項目が多すぎます。")
            );
            assert_eq!(
                said(&|settings: &mut Settings| {
                    settings.result("sent", &refused(None));
                })
                .as_deref(),
                Some("保存できませんでした：Gasho サーバーが断りました。")
            );
            assert_eq!(
                said(&|settings: &mut Settings| {
                    settings.timeout("sent");
                })
                .as_deref(),
                Some("保存できませんでした：応答がありませんでした。")
            );
            assert_eq!(
                said(&Settings::connection_lost).as_deref(),
                Some("保存できませんでした：Gasho サーバーとの接続が切れたので、結果が分かりません。")
            );

            // Not connected: it is not sent.
            root.switch_sidebar_item(CHAT, true, cx);
            assert_eq!(
                root.settings_page(cx).items.error.as_deref(),
                Some("保存できませんでした：Gasho サーバーにつながっていません。")
            );
        });
    }

    // 設定 › サイドバー: the card over the headings' with a row for each item, a switch on the plugins' only, the rows
    // that stay last under them, and 「はじめの並びに戻す」 only while what shows is not as it was at first.
    #[cfg(feature = "canary")]
    #[test]
    fn the_card_lists_the_items_with_a_switch_on_plugins_and_puts_back_only_once_changed() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("", "", cx);
            // Only an id this app does not show is kept: nothing shows otherwise than at first.
            set_up(
                live(&mut root),
                json!({"order": ["plugin:kanban:board"], "hidden": ["plugin:kanban:board"]}),
            );
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, cx| {
            root.go(Route::Settings, cx);
            root.change_settings(cx, |settings| settings.show_sidebar());
        });
        let redraw = |cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        redraw(cx);
        let list = cx.debug_bounds("sidebar-items").expect("the card's items");
        let fixed = cx.debug_bounds("sidebar-items-fixed").expect("the rows that stay last");
        assert!(list.bottom() < fixed.top());
        let rows: Vec<_> = ["home", CHAT, "devices", "plugins", "automations"]
            .iter()
            .map(|id| {
                cx.debug_bounds(format!("sidebar-item-{id}").leak())
                    .unwrap_or_else(|| panic!("{id}"))
                    .top()
            })
            .collect();
        assert!(rows.is_sorted(), "{rows:?}");
        assert!(cx.debug_bounds(format!("sidebar-item-switch-{CHAT}").leak()).is_some());
        assert!(
            cx.debug_bounds("sidebar-item-switch-home").is_none(),
            "a Gasho item has none"
        );
        assert!(cx.debug_bounds("sidebar-items-reset").is_none());
        let headings = cx.debug_bounds("settings-card-7").expect("the headings' card");
        assert!(fixed.bottom() < headings.top(), "over the headings");

        root.update(cx, |root, _| {
            set_up(live(root), json!({"order": [], "hidden": [CHAT]}));
        });
        redraw(cx);
        assert!(cx.debug_bounds("sidebar-items-reset").is_some(), "Chat hidden");
        root.update(cx, |root, _| {
            set_up(live(root), json!({"order": ["devices", "home"], "hidden": []}));
        });
        redraw(cx);
        assert!(cx.debug_bounds("sidebar-items-reset").is_some(), "moved");
        let first = root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            items::first(live).iter().map(|item| item.id).collect::<Vec<_>>()
        });
        assert!(!sidebar_items::changed(&first, &SidebarItems::default()));
    }

    // gasho-web's `sort.item(id)` on the whole row, but its `button`s: pressed anywhere else, it is dragged.
    #[cfg(feature = "canary")]
    #[test]
    fn an_item_is_dragged_by_any_part_of_its_row_but_its_buttons() {
        use gpui::{Bounds, Modifiers, MouseButton, Pixels, point};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("", "", cx);
            set_up(live(&mut root), json!({"order": [], "hidden": []}));
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, cx| {
            root.go(Route::Settings, cx);
            root.change_settings(cx, |settings| settings.show_sidebar());
        });
        let redraw = |cx: &mut VisualTestContext| {
            cx.executor().advance_clock(Duration::from_millis(100));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        redraw(cx);
        let bounds = |cx: &mut VisualTestContext, id: &str| -> Bounds<Pixels> {
            let selector = format!("sidebar-item-{id}");
            cx.debug_bounds(selector.clone().leak())
                .unwrap_or_else(|| panic!("{selector} is drawn"))
        };
        let chat = bounds(cx, CHAT).center();
        // The order it would be dropped in, dragged from `from` to where Chat's row is.
        let dragged = |cx: &mut VisualTestContext, from: Bounds<Pixels>| -> Option<Vec<String>> {
            let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
            cx.simulate_mouse_down(from.center(), MouseButton::Left, none);
            cx.simulate_mouse_move(from.center() + point(px(0.), px(10.)), held, none);
            for _ in 0..2 {
                cx.simulate_mouse_move(point(from.center().x, chat.y), held, none);
                redraw(cx);
            }
            let order = root.read_with(cx, |root, cx| {
                root.settings_page(cx).items.sort.order(&()).map(<[String]>::to_vec)
            });
            root.update(cx, |root, cx| root.cancel_sidebar_item_drag(cx));
            cx.simulate_mouse_up(point(px(1.), px(1.)), MouseButton::Left, none);
            redraw(cx);
            order
        };
        // In the middle of the row is its name.
        let row = bounds(cx, "home");
        let order = dragged(cx, row).expect("dragged by its name");
        assert_eq!(order[..2], [CHAT, "home"]);
        for button in ["chevron-down-home", &format!("switch-{CHAT}")] {
            let button = bounds(cx, button);
            assert_eq!(dragged(cx, button), None, "{button:?}");
        }
    }

    // 4rtofl/Gasho.GPUI#464: gasho-hub sends no `sidebarItems` until they are first set, and none again once they are
    // put back. The first change from there is sent and shown at once, the sidebar follows gasho-hub's once it sends
    // it, and once put back the card stays, gasho-hub sending none again.
    #[cfg(feature = "canary")]
    #[test]
    fn the_items_are_set_from_the_first_order_gasho_hub_sends_none_of_and_put_back_to_it() {
        use std::{net::TcpListener, sync::mpsc, thread};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..2 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                set_up_with(live(root), json!({}));
                let first = ["home", "chat", "devices", "plugins", "automations"];
                assert_eq!(shown(root, cx), SidebarItems::default(), "none sent: the first order");
                assert_eq!(sidebar_pages(root), first);
                let device = root.connection.connected_for_test().device.clone();
                let link = live(root);
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                link.ws = Some((client, cx.spawn(async |_, _| {})));
                let next = || -> Value { sent_rx.recv_timeout(Duration::from_secs(5)).unwrap() };

                // 端末 up to the top.
                root.move_sidebar_item("devices", 0, cx);
                let wire = next();
                assert_eq!(wire["type"], "sidebarItems.set");
                let order = json!(["devices", "home", CHAT, "plugins", "automations"]);
                assert_eq!((&wire["order"], &wire["hidden"]), (&order, &json!([])));
                assert_eq!(json!(shown(root, cx).order), order, "shown so at once");
                // gasho-hub sends what it keeps now: the sidebar shows it.
                live(root).machines.server =
                    Some(serde_json::from_value(json!({ "sidebarItems": { "order": order, "hidden": [] } })).unwrap());
                assert_eq!(
                    sidebar_pages(root),
                    ["devices", "home", "chat", "plugins", "automations"]
                );

                // Put back: gasho-hub sends none again, and the card stays.
                root.reset_sidebar_items(cx);
                let wire = next();
                assert_eq!((&wire["order"], &wire["hidden"]), (&json!([]), &json!([])));
                assert_eq!(shown(root, cx), SidebarItems::default(), "shown so at once");
                live(root).machines.server = Some(serde_json::from_value(json!({})).unwrap());
                assert_eq!(shown(root, cx), SidebarItems::default());
                assert_eq!(sidebar_pages(root), first);
                assert!(
                    super::summary(live(root)).is_some(),
                    "the category says its items still"
                );

                if let Some((client, _)) = live(root).ws.take() {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.GPUI#464: 設定 › サイドバー has the card in Gasho Canary (sidebar-items), though gasho-hub sends no
    // `sidebarItems` (none set yet, or put back) and keeps no headings; Gasho draws no card.
    #[test]
    fn the_card_shows_in_gasho_canary_though_gasho_hub_sends_no_items() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("", "", cx);
            set_up_with(live(&mut root), json!({}));
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, cx| {
            root.go(Route::Settings, cx);
            root.change_settings(cx, |settings| settings.show_sidebar());
        });
        let redraw = |cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        redraw(cx);
        if !cfg!(feature = "canary") {
            assert!(cx.debug_bounds("sidebar-items").is_none(), "Gasho's");
            return;
        }
        assert!(cx.debug_bounds("sidebar-items").is_some(), "the card's items");
        assert!(cx.debug_bounds(format!("sidebar-item-switch-{CHAT}").leak()).is_some());
        assert!(
            cx.debug_bounds("sidebar-items-reset").is_none(),
            "as at first: nothing to put back"
        );
    }
}

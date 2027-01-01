// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The place "answerSelection": the bubble over a reply's text picked. Text picked in the conversation offers what the
//! plugins add there, each by its label, by the text; the one pressed opens its view in a bubble there. It goes as Esc
//! is pressed, as anything out of it is pressed, and as another session or screen is gone to.

use gasho_gpui::plugin_views::{self, Contributed, ViewFor, ViewOpen};
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, FontWeight, MouseButton, MouseDownEvent, Pixels, Point,
    SharedString, Window, anchored, deferred, div, point, prelude::*, px,
};

use super::super::anim::HoverColorsExt;
use super::super::focus_ring::watch_pointer;
use super::super::icons::icon;
use super::super::plugin_tree_view::named;
use super::super::tab_stops::{BUTTON_KEYS, Stops, pressable};
use super::super::theme::*;
use super::super::touch::{self, ScrollsDown as _};
use super::super::{Root, Route, Screen};
use super::layer::Layer;
use super::view::fitted;
use super::{Views, plugin};

/// The place's name in gasho-plugin.json `wasm.contributes`.
const PLACE: &str = "answerSelection";
/// The width of the bubble.
const WIDTH: f32 = 340.;
/// The room for the focus ring of what is at the edge of the view, which its scrolling would cut.
const RING_ROOM: f32 = 4.;
/// How far below the end of the text picked it starts.
const BELOW: f32 = 10.;

enum Shown {
    /// What the plugins add to the text picked, to pick one of.
    Menu {
        items: Vec<Contributed>,
        open: Box<ViewOpen>,
    },
    /// The view of an instance.
    View(String),
}

struct Open {
    at: Point<Pixels>,
    /// The screen it is over: gone once another is.
    route: Route,
    view_for: ViewFor,
    shown: Shown,
    /// Around the menu, or the view with its heading: Tab goes round what is in it.
    focus: FocusHandle,
}

#[derive(Default)]
pub(super) struct Bubble {
    open: Option<Open>,
    stops: Stops,
}

impl Bubble {
    /// The instance of the view it shows.
    pub(super) fn view(&self) -> Option<&str> {
        match self.open.as_ref()?.shown {
            Shown::View(ref instance) => Some(instance),
            Shown::Menu { .. } => None,
        }
    }

    /// Whether an item of its menu or its 「×」, no longer drawn, still has the keys, as the focus is lost.
    pub(super) fn holds_lost_focus(&self, window: &Window) -> bool {
        self.stops.focused(window)
    }

    /// What is around the menu, or the view with its heading, while it is open.
    pub(super) fn around(&self) -> Option<&FocusHandle> {
        self.open.as_ref().map(|open| &open.focus)
    }

    pub(super) fn focused(&self, window: &Window, cx: &App) -> bool {
        (self.open.as_ref()).is_some_and(|open| open.focus.contains_focused(window, cx) || self.stops.focused(window))
    }

    pub(super) fn render(
        &self,
        views: &Views,
        root: &Entity<Root>,
        window: &Window,
        cx: &Context<Layer>,
    ) -> Option<AnyElement> {
        let open = self.open.as_ref()?;
        let shown = match &open.shown {
            Shown::Menu { items, .. } => {
                let items = items.iter().enumerate().map(|(i, item)| self.item(i, item, root, cx));
                card("plugin-view-menu", &open.focus, root)
                    .p(px(4.))
                    .flex()
                    .flex_col()
                    .min_w(px(160.))
                    .children(items)
            }
            Shown::View(instance) => {
                let view = views.get(instance)?;
                let close = root.downgrade();
                let heading = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        div()
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(MUTED_FG())
                            .child(view.read(cx).label.clone()),
                    )
                    .child(pressable(
                        div()
                            .id("plugin-view-close")
                            .debug_selector(|| "plugin-view-close".into())
                            .cursor_pointer()
                            .rounded(px(RADIUS_SM))
                            .p(px(2.))
                            .hover_now(|s| s.bg(SECONDARY()))
                            .child(icon("x", 14., MUTED_FG())),
                        &self.stops.get("close", cx),
                        BUTTON_KEYS,
                        Some(move |_: &mut Window, cx: &mut App| {
                            close.update(cx, |root, cx| root.close_bubble(cx)).ok();
                        }),
                    ));
                card("plugin-view", &open.focus, root)
                    .w(px(WIDTH))
                    .max_h((touch::room(window).height - px(32.)).max(px(120.)))
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(heading)
                    .child(
                        div()
                            .id("plugin-view-scroll")
                            .min_h_0()
                            .m(px(-RING_ROOM))
                            .p(px(RING_ROOM))
                            .flex()
                            .flex_col()
                            .scroll_down()
                            .track_scroll(&view.read(cx).scroll)
                            .child(fitted(view, cx)),
                    )
            }
        };
        let shown = anchored()
            .position(open.at)
            .snap_to_window_with_margin(px(8.))
            .child(touch::fit(shown, 8.));
        Some(deferred(shown).with_priority(1).into_any_element())
    }

    fn item(&self, i: usize, item: &Contributed, root: &Entity<Root>, cx: &App) -> AnyElement {
        let label = (item.contribution.label.clone()).unwrap_or_else(|| item.plugin.clone());
        let named = item.contribution.icon.as_deref().and_then(named);
        let root = root.downgrade();
        let id = SharedString::from(format!("plugin-view-item-{i}"));
        pressable(
            div()
                .id(id.clone())
                .debug_selector({
                    let id = id.clone();
                    move || id.to_string()
                })
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(6.))
                .rounded(px(RADIUS_MD))
                .tw_text_sm()
                .cursor_pointer()
                .hover_now(|s| s.bg(SECONDARY()))
                .children(named.map(|name| icon(name, 14., MUTED_FG())))
                .child(label),
            &self.stops.get(id, cx),
            BUTTON_KEYS,
            Some(move |_: &mut Window, cx: &mut App| {
                root.update(cx, |root, cx| root.open_bubble_item(i, cx)).ok();
            }),
        )
    }
}

/// The card the menu and the view are drawn in: the pointer does not go through it to the conversation, which neither
/// picks its text nor offers the menu again. A press anywhere out of it closes it.
fn card(id: &'static str, focus: &FocusHandle, root: &Entity<Root>) -> gpui::Stateful<gpui::Div> {
    let root = root.downgrade();
    watch_pointer(div())
        .id(id)
        .debug_selector(move || id.into())
        .occlude()
        .on_mouse_down_out(move |event: &MouseDownEvent, _, cx| {
            if event.button == MouseButton::Left {
                root.update(cx, |root, cx| root.press_out_of_bubble(event, cx)).ok();
            }
        })
        .track_focus(focus)
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE_RAISED())
        .text_color(FOREGROUND())
        .shadow(TwShadow::Lg.layers())
}

impl Root {
    /// The pick of the conversation's text was let go of at `at`: what the plugins add to it is offered there.
    pub(in crate::ui) fn text_picked(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        // A press in the conversation closes the view: with one open, what is let go of was pressed in it.
        if live.plugin_views.bubble.view().is_some() {
            return;
        }
        let picked = (live.detail.as_ref())
            .and_then(|detail| detail.text_picks.text())
            .filter(|text| !text.trim().is_empty());
        let items = plugin_views::contributed(&live.machines.plugins, PLACE, true);
        let (Some(text), Some(detail), false) = (picked, live.detail.as_ref(), items.is_empty()) else {
            self.close_bubble(cx);
            return;
        };
        let transcript = detail.transcript();
        let view_for = ViewFor::Session {
            machine: transcript.machine.clone(),
            session_id: transcript.session_id.clone(),
        };
        let open = ViewOpen {
            slot: plugin_views::slot(PLACE).unwrap_or_default().into(),
            view_for,
            pick: Some(plugin_views::answer_pick(&transcript.entries, &text)),
            ..ViewOpen::default()
        };
        self.close_bubble(cx);
        self.show_menu(items, open, point(at.x, at.y + px(BELOW)), cx);
    }

    /// The text picked that the menu shown offers the plugins' views for.
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::ui) fn offered_for_pick(&mut self) -> Option<String> {
        let shown = &self.live_mut()?.plugin_views.bubble.open.as_ref()?.shown;
        let Shown::Menu { open, .. } = shown else { return None };
        open.pick.as_ref().map(|pick| pick.selected.clone())
    }

    /// A press out of the bubble, in the conversation or not, closes it (gasho-web's `useAnswerSelection`): not one in
    /// what its view opened out of it, nor one in what is open over the app, as the question one of its buttons asks.
    fn press_out_of_bubble(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.keys_owned(cx) || self.detail_ref().is_some_and(|detail| detail.viewing()) {
            return;
        }
        let Some(live) = self.live_mut() else { return };
        let views = &live.plugin_views;
        let view = views.bubble.view().and_then(|instance| views.get(instance));
        if view.is_some_and(|view| view.read(cx).kept.is_in_opened(event.position)) {
            return;
        }
        // Once the press is done with: what is open in the view closes by it too, which its part is told of first.
        let (clicks, root) = (event.click_count, cx.weak_entity());
        cx.defer(move |cx| {
            root.update(cx, |root, cx| root.press_beside_bubble(clicks, cx)).ok();
        });
    }

    /// What is out of the bubble, the conversation or the rest, is pressed, the `clicks`th time in a row: the bubble
    /// closes. Not by the rest of the presses of a button in its view, which may be smaller once the first is answered,
    /// and no longer under them: the first of them would have closed it, had it been out of it. Whether the press is
    /// such a one.
    pub(in crate::ui) fn press_beside_bubble(&mut self, clicks: usize, cx: &mut Context<Self>) -> bool {
        let of_view = (self.live_mut()).is_some_and(|live| live.plugin_views.bubble.view().is_some());
        if of_view && clicks > 1 {
            return true;
        }
        self.close_bubble(cx);
        false
    }

    /// Offers `items` at `at`, one of which opens with `open`.
    pub(super) fn show_menu(
        &mut self,
        items: Vec<Contributed>,
        open: ViewOpen,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let focus = cx.focus_handle();
        let Some(live) = self.live_mut() else { return };
        let bubble = Open {
            at,
            route: live.route.clone(),
            view_for: open.view_for.clone(),
            shown: Shown::Menu {
                items,
                open: Box::new(open),
            },
            focus,
        };
        self.show_bubble(bubble, cx);
    }

    fn show_bubble(&mut self, open: Open, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.plugin_views.bubble.open = Some(open);
        }
        self.redraw_plugin_layer(cx);
    }

    /// Opens the view of the menu's item `i` in the menu's place.
    pub(super) fn open_bubble_item(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(mut bubble) = live.plugin_views.bubble.open.take() else {
            return;
        };
        let Shown::Menu { items, open } = &bubble.shown else {
            live.plugin_views.bubble.open = Some(bubble);
            return;
        };
        let view = (items.get(i).cloned()).and_then(|item| self.open_plugin_view(&item, (**open).clone(), cx));
        if let Some(view) = view {
            bubble.shown = Shown::View(view.read(cx).instance.clone());
            self.show_bubble(bubble, cx);
        } else {
            self.redraw_plugin_layer(cx);
        }
    }

    /// Whether something is written in the view the bubble shows ([`super::PluginView::written`]), which would go with it.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(in crate::ui) fn written_in_bubble(&self, cx: &App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let views = &live.plugin_views;
        (views.bubble.view())
            .and_then(|instance| views.get(instance))
            .is_some_and(|view| view.read(cx).written(cx))
    }

    /// Closes the bubble, or its menu: whether one was open.
    pub(in crate::ui) fn close_bubble(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.live_mut().and_then(|live| live.plugin_views.bubble.open.take()) else {
            return false;
        };
        if let Shown::View(instance) = &open.shown {
            self.close_plugin_view(instance, cx);
        }
        self.redraw_plugin_layer(cx);
        // The screen takes back the keys it had.
        cx.notify();
        true
    }

    /// [`Root`] is being drawn: the bubble of a session, or of a screen, no longer shown is closed once it is.
    pub(in crate::ui) fn follow_bubble(&self, cx: &mut Context<Self>) {
        if self.bubble_left() {
            let root = cx.weak_entity();
            cx.defer(move |cx| {
                root.update(cx, |root, cx| {
                    if root.bubble_left() {
                        root.close_bubble(cx);
                    }
                })
                .ok();
            });
        }
    }

    /// Whether the bubble is open over what is no longer shown.
    fn bubble_left(&self) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        (live.plugin_views.bubble.open.as_ref()).is_some_and(|open| {
            // In a narrow window, a panel is in the place of the conversation.
            self.panel_alone()
                || live.route != open.route
                || !live.detail.as_ref().is_some_and(|detail| {
                    matches!(&open.view_for, ViewFor::Session { machine, session_id }
                        if detail.transcript().is_for(machine, session_id))
                })
        })
    }

    /// The plugins changed: the menu offers what they add now, and the bubble of one that is gone closes.
    pub(super) fn bubble_items_changed(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let now = plugin_views::contributed(&live.machines.plugins, PLACE, true);
        let gone = match live.plugin_views.bubble.open.as_mut().map(|open| &mut open.shown) {
            Some(Shown::Menu { items, .. }) => {
                if *items == now {
                    return;
                }
                *items = now;
                items.is_empty()
            }
            Some(Shown::View(instance)) => {
                let of = live.plugin_views.open.get(instance.as_str());
                let of = of.map(|held| held.view.read(cx).key.plugin.clone());
                !of.is_some_and(|of| plugin(live, &of).is_some_and(|info| info.enabled))
            }
            None => return,
        };
        if gone {
            self.close_bubble(cx);
        } else {
            self.redraw_plugin_layer(cx);
        }
    }

    /// Tab (Shift+Tab `back`) goes round what is in the bubble while it is open, as in a popover: whether it did.
    pub(in crate::ui) fn tab_bubble(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let Some(open) = &live.plugin_views.bubble.open else {
            return false;
        };
        if self.modal_open(cx)
            || self.palette_open(cx)
            || self.menu.is_some()
            || self.popover.is_some()
            || self.sidebar.drawer
        {
            return false;
        }
        self.tab_round(&open.focus, back, window, cx);
        true
    }
}

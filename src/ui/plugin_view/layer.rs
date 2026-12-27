// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What draws the plugins' views over the screen, apart from [`Root`] and the conversation: a view drawn again draws
//! this layer and itself, and neither of them, nor another view. Over them all, the dialog of one of the views: of
//! those that have one, the first that asked.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::plugin_tree::Part;
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Render,
    SharedString, Subscription, WeakEntity, Window, canvas, deferred, div, prelude::*, px, rgba,
};
use web_time::Instant;

use super::super::dialogs::BACKDROP;
use super::super::focus_ring::watch_pointer;
use super::super::parts::drawn_at;
use super::super::plugin_tree_view::WINDOW_PRIORITY;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::tooltip;
use super::super::touch::{self, ScrollsDown as _};
use super::super::{Root, Screen, enter};
use super::opening::enter as give_keys;
use super::pages::{self, detail_in};
use super::view::{PluginView, fitted};

/// How long a dialog takes no press and no key from when it shows (gasho-web's `GUARD_MS`): one meant for what was there
/// before it.
const SHUT: Duration = Duration::from_millis(500);

/// How wide a dialog is, and a wide one, and how far from the edges of the app's window it stays (gasho-web's
/// `DIALOG_PANEL`).
const WIDTH: f32 = 448.;
const WIDE: f32 = 1024.;
const EDGES: f32 = 32.;

/// The dialog that shows.
#[derive(Clone)]
pub(super) struct Showing {
    /// The view it is of, and its node there.
    pub(super) instance: String,
    pub(super) key: String,
    since: Instant,
    /// Around what it holds.
    pub(super) focus: FocusHandle,
    /// What had the keys before it.
    before: Option<FocusHandle>,
    /// What is the app's own and has the keys (the command palette, a dialog) is over it.
    covered: bool,
    /// It had the keys: not where it came under that.
    entered: bool,
}

impl Showing {
    /// Whether it takes nothing yet.
    pub(super) fn is_shut(&self, cx: &App) -> bool {
        cx.background_executor().now().saturating_duration_since(self.since) < SHUT
    }
}

#[derive(Default)]
struct Turns {
    /// The views that have a dialog, in the order they asked.
    waiting: Vec<String>,
    showing: Option<Showing>,
}

/// The dialogs of the views: one shows at a time.
#[derive(Clone, Default)]
pub(super) struct Dialogs(Rc<RefCell<Turns>>);

impl Dialogs {
    pub(super) fn showing(&self) -> Option<Showing> {
        self.0.borrow().showing.clone()
    }

    pub(super) fn is_open(&self) -> bool {
        self.0.borrow().showing.is_some()
    }

    /// The one that shows gives the keys back to `opener` as it closes: whether one shows.
    pub(super) fn opened_from(&self, opener: &FocusHandle) -> bool {
        let mut turns = self.0.borrow_mut();
        let Some(showing) = &mut turns.showing else {
            return false;
        };
        showing.before = Some(opener.clone());
        true
    }
}

pub(in crate::ui) struct Layer {
    root: WeakEntity<Root>,
    dialogs: Dialogs,
    /// The view whose dialog shows: that is drawn again with it, also where the view is not drawn in this layer.
    follows: Option<(Entity<PluginView>, Subscription)>,
}

impl Layer {
    pub(super) fn new(root: WeakEntity<Root>, dialogs: Dialogs) -> Self {
        Self {
            root,
            dialogs,
            follows: None,
        }
    }

    /// The dialog that shows follows the views in their places (`placed`), of `all` that are open. It has the keys, but
    /// while what has them is over it; what had them before it has them again once it closes.
    fn follow_dialogs(
        &self,
        all: &[Entity<PluginView>],
        placed: &[Entity<PluginView>],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asks: Vec<_> = (placed.iter())
            .filter_map(|view| {
                let of = view.read(cx);
                Some((of.instance.clone(), of.wants_dialog()?, view))
            })
            .collect();
        let mut turns = self.dialogs.0.borrow_mut();
        turns
            .waiting
            .retain(|waits| asks.iter().any(|(instance, ..)| instance == waits));
        for (instance, ..) in &asks {
            if !turns.waiting.contains(instance) {
                turns.waiting.push(instance.clone());
            }
        }
        let next = (turns.waiting.first()).and_then(|first| asks.iter().find(|(instance, ..)| instance == first));
        let detail = next.and_then(|(.., view)| view.read(cx).detail());
        let covered = (self.root.upgrade()).is_some_and(|root| root.read(cx).is_over_plugin_view(detail, cx));
        let same = match (&turns.showing, next) {
            (Some(showing), Some((instance, key, _))) => showing.instance == *instance && showing.key == *key,
            (None, None) => true,
            _ => false,
        };
        if same {
            if let (Some(showing), Some((.., view))) = (&mut turns.showing, next)
                && std::mem::replace(&mut showing.covered, covered)
                && !covered
            {
                if !std::mem::replace(&mut showing.entered, true) {
                    showing.since = cx.background_executor().now();
                    showing.before = showing.before.take().or_else(|| window.focused(cx));
                }
                hand_keys(view, window, cx);
            }
            return;
        }
        let last = turns.showing.take();
        let Some((instance, key, view)) = next else {
            if let Some(last) = last
                && let Some(before) = &last.before
                && (last.focus.contains_focused(window, cx) || window.focused(cx).is_none())
            {
                window.focus(before, cx);
            }
            tell(all, None, cx);
            // What waited behind it for the keys takes them as it is drawn.
            let root = self.root.clone();
            window.defer(cx, move |_, cx| {
                root.update(cx, |_, cx| cx.notify()).ok();
            });
            return;
        };
        turns.showing = Some(Showing {
            instance: instance.clone(),
            key: key.clone(),
            since: cx.background_executor().now(),
            focus: view.read(cx).dialog_focus.clone(),
            before: match last {
                Some(last) => last.before,
                None => window.focused(cx).filter(|_| !covered),
            },
            covered,
            entered: !covered,
        });
        // Over the Viewer too, which is not drawn again for it.
        tooltip::cover(false, cx);
        tell(all, Some((instance, key)), cx);
        if !covered {
            hand_keys(view, window, cx);
        }
    }

    /// The view whose dialog shows, of `all`, is followed.
    fn follow_shown(&mut self, all: &[Entity<PluginView>], cx: &mut Context<Self>) {
        let showing = self.dialogs.showing();
        let view = showing.and_then(|showing| all.iter().find(|view| view.read(cx).instance == showing.instance));
        if self.follows.as_ref().map(|(of, _)| of) != view {
            self.follows = view.map(|view| (view.clone(), cx.observe(view, |_, _, cx| cx.notify())));
        }
    }

    /// The dialog that shows, over all the rest.
    fn dialog(&self, all: &[Entity<PluginView>], window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let showing = self.dialogs.showing()?;
        let view = (all.iter())
            .find(|view| view.read(cx).instance == showing.instance)?
            .clone();
        let (drawing, kept, closing) = view.update(cx, |view, cx| {
            let drawing = view.drawing(window, cx)?;
            Some((drawing, view.kept.clone(), view.is_closing(&showing.key)))
        })?;
        let id = drawing.tree.node_of(&showing.key)?;
        let wide = matches!(drawing.tree.nodes[id].part, Part::Dialog { wide: true, .. });
        // Its times are not among those of the view, which is drawn by itself.
        let before = kept.next.take();
        let shown = drawing.dialog(id, closing, cx);
        kept.next_in_dialog.set(kept.next.replace(before));
        let waits = view.clone();
        cx.defer(move |cx| waits.update(cx, |view, cx| view.wait_for_times(cx)));

        let early = {
            let showing = showing.clone();
            move |_: &KeyDownEvent, _: &mut Window, cx: &mut App| {
                if showing.is_shut(cx) {
                    cx.stop_propagation();
                }
            }
        };
        // Whether something in it was open as the press began: that closes, and the dialog stays.
        let inner = Rc::new(Cell::new(false));
        let (opened, of, shut) = (inner.clone(), view.downgrade(), showing.clone());
        let begins = move |_: &MouseDownEvent, _: &mut Window, cx: &mut App| {
            opened.set(of.upgrade().is_some_and(|view| view.read(cx).has_inner()));
            if shut.is_shut(cx) {
                cx.stop_propagation();
            }
        };
        let of = view.downgrade();
        let beside = move |_: &MouseDownEvent, _: &mut Window, cx: &mut App| {
            if !inner.get() {
                of.update(cx, |view, cx| view.close_dialog(cx)).ok();
            }
        };
        let named =
            |what: &str| SharedString::from(format!("plugin-dialog-{what}-{}-{}", showing.instance, showing.key));
        let width = if wide {
            px(WIDE).min(touch::room(window).width - px(EDGES))
        } else {
            px(WIDTH)
        };
        let panel = enter::panel(
            named("enter"),
            div().w(width).max_w_full().max_h_full().flex().flex_col(),
            div()
                .rounded(px(RADIUS_2XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .shadow(TwShadow::Xl2.layers()),
            watch_pointer(div())
                .id(named("panel"))
                .debug_selector(|| "plugin-dialog".into())
                .track_focus(&showing.focus)
                .min_h_0()
                .flex()
                .flex_col()
                .p_5()
                // The face draws the border: this keeps its place.
                .border_1()
                .border_color(gpui::transparent_black())
                .text_color(FOREGROUND())
                .tw_text_sm()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(shown),
        );
        let overlay = div()
            .id(named("overlay"))
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .capture_any_mouse_down(begins)
            .capture_key_down(early)
            .on_mouse_down(MouseButton::Left, beside)
            .child(panel);
        let whole = enter::backdrop(named("backdrop"), touch::to_edges(overlay, px(16.)), rgba(BACKDROP));
        Some(deferred(whole).with_priority(WINDOW_PRIORITY).into_any_element())
    }
}

/// The keys go to the dialog of `view`, unless something in it has them: to what is typed in, or else to the dialog
/// itself, never to a button that does something.
fn hand_keys(view: &Entity<PluginView>, window: &mut Window, cx: &mut Context<Layer>) {
    let of = view.read(cx);
    let focus = of.dialog_focus.clone();
    let first = (of.tree.as_ref()).and_then(|tree| of.first_field(tree, tree.dialog()?, false, cx));
    let to = first.unwrap_or_else(|| focus.clone());
    window.defer(cx, move |window, cx| {
        if !focus.contains_focused(window, cx) {
            give_keys(&focus, Some(to), window, cx);
        }
    });
}

/// `all` the views know which of their dialogs shows: that of the view `shown` says. A key held down counts for nothing
/// as one comes or goes.
fn tell(all: &[Entity<PluginView>], shown: Option<(&String, &String)>, cx: &mut Context<Layer>) {
    for view in all {
        let of = view.read(cx);
        let now = (shown.filter(|(instance, _)| **instance == of.instance)).map(|(_, key)| key.clone());
        if *of.kept.dialog.borrow() == now && of.holding.is_none() {
            continue;
        }
        if now.is_none() {
            of.kept.next_in_dialog.set(None);
        }
        of.kept.dialog.replace(now);
        let view = view.clone();
        cx.defer(move |cx| {
            view.update(cx, |view, cx| {
                view.holding = None;
                cx.notify();
            });
        });
    }
}

/// Draws the layer once more where [`Root`], which is laid out after it was drawn, no longer has the views where they
/// were (`placed`): the dialog of one that is not on the screen does not show.
fn follows_places(placed: Vec<Entity<PluginView>>, cx: &Context<Layer>) -> impl IntoElement + use<> {
    let layer = cx.weak_entity();
    canvas(
        move |_, window, cx| {
            let now = (layer.upgrade()).and_then(|layer| {
                let root = layer.read(cx).root.upgrade()?;
                match &root.read(cx).screen {
                    Screen::Connected(live) => {
                        let detail = live.dialog.as_ref().and_then(detail_in);
                        Some((live.plugin_views.placed(detail, cx).cloned()).collect::<Vec<_>>())
                    }
                    _ => None,
                }
            });
            if now.is_some_and(|now| now != placed) {
                window.defer(cx, move |_, cx| {
                    layer.update(cx, |_, cx| cx.notify()).ok();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

impl Render for Layer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        let layer = div().absolute().inset_0();
        let Some(root) = self.root.upgrade() else {
            return layer;
        };
        let (mut all, placed) = {
            let Screen::Connected(live) = &root.read(cx).screen else {
                return layer;
            };
            let views = &live.plugin_views;
            // Under a question that a button of the settings asks, the detail is there too.
            let detail = live.dialog.as_ref().and_then(detail_in);
            (
                views.all().cloned().collect::<Vec<_>>(),
                views.placed(detail, cx).cloned().collect::<Vec<_>>(),
            )
        };
        all.sort_by_key(Entity::entity_id);
        self.follow_dialogs(&all, &placed, window, cx);
        self.follow_shown(&all, cx);
        let rooms: Vec<_> = all.iter().map(|view| in_room(view, cx)).collect();
        let dialog = self.dialog(&all, window, cx);
        let Screen::Connected(live) = &root.read(cx).screen else {
            return layer;
        };
        let views = &live.plugin_views;
        let pages = pages::in_rooms(views, &root, cx);
        let bubble = views.bubble.render(views, &root, window, cx);
        let toasts = views.toasts.render();
        let open = |instance: &str| views.get(instance).is_some();
        let narrow = root.read(cx).sidebar.narrow;
        let notices = (views.notices).render(narrow, views.toasts.count(), open, &root, cx);
        layer
            .children(rooms)
            .children(pages)
            .children(bubble)
            .children(toasts)
            .children(notices)
            .children(dialog)
            .child(follows_places(placed, cx))
    }
}

/// `view` where [`Root`] keeps room for it, if it does: read once [`Root`] has laid it out.
fn in_room(view: &Entity<PluginView>, cx: &Context<Layer>) -> AnyElement {
    let of = view.read(cx);
    let (spot, scroll, instance) = (of.room.clone(), of.scroll.clone(), of.instance.clone());
    let (within, fills) = (of.within, of.fills());
    let shown = div()
        .w_full()
        .when(fills, |b| b.h_full())
        .p(px(within.padding))
        .child(fitted(view, cx));
    let drawn = drawn_at(move || {
        let place = spot.get()?;
        if fills {
            return Some((shown.into_any_element(), place.bounds, place.mask));
        }
        let scrolled: AnyElement = div()
            .id(gpui::SharedString::from(format!("plugin-room-{instance}")))
            .size_full()
            .scroll_down()
            .track_scroll(&scroll)
            .child(shown)
            .scrollbars()
            .handle(&scroll)
            .into_any_element();
        Some((scrolled, place.bounds, place.mask))
    });
    (0..within.groups).fold(drawn.into_any_element(), |drawn, _| {
        div().absolute().inset_0().tab_group().child(drawn).into_any_element()
    })
}

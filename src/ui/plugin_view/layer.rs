// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What draws the plugins' views over the screen, apart from [`Root`] and the conversation: a view drawn again draws
//! this layer and itself, and neither of them, nor another view.

use gpui::{AnyElement, Context, Entity, IntoElement, Render, WeakEntity, Window, div, prelude::*, px};

use super::super::parts::drawn_at;
use super::super::scrollbar::ScrollbarsExt;
use super::super::{Root, Screen};
use super::pages;
use super::view::{PluginView, fitted};

pub(in crate::ui) struct Layer {
    root: WeakEntity<Root>,
}

impl Layer {
    pub(super) fn new(root: WeakEntity<Root>) -> Self {
        Self { root }
    }
}

impl Render for Layer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        let layer = div().absolute().inset_0();
        let Some(root) = self.root.upgrade() else {
            return layer;
        };
        let Screen::Connected(live) = &root.read(cx).screen else {
            return layer;
        };
        let views = &live.plugin_views;
        let mut placed: Vec<Entity<PluginView>> = views.all().cloned().collect();
        placed.sort_by_key(Entity::entity_id);
        let rooms: Vec<_> = placed.iter().map(|view| in_room(view, cx)).collect();
        let pages = pages::in_rooms(views, &root, cx);
        let bubble = views.bubble.render(views, &root, window, cx);
        let toasts = views.toasts.render();
        let open = |instance: &str| views.get(instance).is_some();
        let narrow = root.read(cx).sidebar.narrow;
        let notices = (views.notices).render(narrow, views.toasts.count(), open, &root, cx);
        (layer.children(rooms).children(pages).children(bubble))
            .children(toasts)
            .children(notices)
    }
}

/// `view` where [`Root`] keeps room for it, if it does: read once [`Root`] has laid it out.
fn in_room(view: &Entity<PluginView>, cx: &Context<Layer>) -> AnyElement {
    let of = view.read(cx);
    let (spot, scroll, instance) = (of.room.clone(), of.scroll.clone(), of.instance.clone());
    let (within, fills) = (of.within, of.fills());
    let shown = div()
        .w_full()
        .when(fills, |shown| shown.h_full())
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
            .overflow_y_scroll()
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

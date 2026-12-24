// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What draws the plugins' views over the screen, apart from [`Root`] and the conversation: a view drawn again draws
//! this layer and itself, and neither of them, nor another view.

use gpui::{AnyElement, Context, Entity, IntoElement, Render, WeakEntity, Window, div, prelude::*};

use super::super::parts::drawn_at;
use super::super::{Root, Screen};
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
        let bubble = views.bubble.render(views, &root, window, cx);
        let toasts = views.toasts.render();
        layer.children(rooms).children(bubble).children(toasts)
    }
}

/// `view` where [`Root`] keeps room for it, if it does: read once [`Root`] has laid it out.
fn in_room(view: &Entity<PluginView>, cx: &Context<Layer>) -> impl IntoElement + use<> {
    let of = view.read(cx);
    let (spot, scroll, instance) = (of.room.clone(), of.scroll.clone(), of.instance.clone());
    let fills = of.fills();
    let shown = fitted(view, cx);
    drawn_at(move || {
        let place = spot.get()?;
        if fills {
            return Some((shown, place.bounds, place.mask));
        }
        let scrolled: AnyElement = div()
            .id(gpui::SharedString::from(format!("plugin-room-{instance}")))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(shown)
            .into_any_element();
        Some((scrolled, place.bounds, place.mask))
    })
}

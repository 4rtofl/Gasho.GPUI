// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! egpui's components in the colors of a card: they read theirs from the one theme of the app, which is the card's while
//! they are laid out and drawn.

use gpui::{
    AnyElement, App, Bounds, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, Window, prelude::*,
};

pub(super) struct Themed {
    theme: egpui::Theme,
    child: AnyElement,
}

/// `child` with `theme` for egpui's in it.
pub(super) fn themed(theme: egpui::Theme, child: impl IntoElement) -> Themed {
    Themed {
        theme,
        child: child.into_any_element(),
    }
}

impl Themed {
    fn with<R>(&mut self, cx: &mut App, draw: impl FnOnce(&mut AnyElement, &mut App) -> R) -> R {
        let Some(app) = cx.try_global::<egpui::Theme>().cloned() else {
            return draw(&mut self.child, cx);
        };
        cx.set_global(self.theme.clone());
        let drawn = draw(&mut self.child, cx);
        cx.set_global(app);
        drawn
    }
}

impl IntoElement for Themed {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Themed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.with(cx, |child, cx| child.request_layout(window, cx)), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.with(cx, |child, cx| {
            child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.with(cx, |child, cx| child.paint(window, cx));
    }
}

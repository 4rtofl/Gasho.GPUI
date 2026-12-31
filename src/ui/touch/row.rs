// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The row of the buttons under the message, which has no room for all of them on an iPhone (4rtofl/Gasho.GPUI#829):
//! the names on them are cut there, the model's first of all, for none of them to run under the button that sends.

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    RenderOnce, SharedString, Size, Style, Window, div, point, prelude::*, px, relative, size,
};

/// The room between two buttons.
const GAP: Pixels = px(2.);
/// As high as the buttons are where the row is as narrow as an iPhone.
const HEIGHT: Pixels = px(40.);

/// How wide the name on a button may be: as wide as it is, but where a [`Row`] cuts it. What a button holds is drawn as
/// the row lays it out, which has told by then.
#[derive(Clone)]
pub(in crate::ui) struct Name(Rc<Cell<Pixels>>);

impl Default for Name {
    fn default() -> Self {
        Self(Rc::new(Cell::new(Pixels::MAX)))
    }
}

impl Name {
    /// The room there is for one no wider than `most`.
    pub(in crate::ui) fn at_most(&self, most: f32) -> Pixels {
        self.0.get().min(px(most))
    }

    /// The name `text`, cut, or left out where next to nothing of it is seen.
    pub(in crate::ui) fn cut(&self, text: impl Into<SharedString>) -> Option<AnyElement> {
        /// What a name needs to tell anything.
        const LEAST: Pixels = px(40.);

        let (text, room) = (text.into(), self.0.get());
        if room == Pixels::MAX {
            return Some(text.into_any_element());
        }
        (room >= LEAST).then(|| div().max_w(room).truncate().child(text).into_any_element())
    }
}

/// A word on a button which is said whole, or not at all where a [`Row`] leaves it no room.
#[derive(IntoElement)]
pub(in crate::ui) struct Word {
    pub(in crate::ui) text: Cow<'static, str>,
    pub(in crate::ui) name: Name,
    /// How wide it is, about.
    pub(in crate::ui) whole: f32,
}

impl RenderOnce for Word {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        if self.name.0.get() < px(self.whole) {
            gpui::Empty.into_any_element()
        } else {
            SharedString::from(self.text).into_any_element()
        }
    }
}

/// A button whose name may be cut.
struct Named {
    name: Name,
    /// How wide the button is but for its name.
    beside: Pixels,
    /// What is left for its name by those cut before it.
    least: Pixels,
}

/// The row: a plain one, but on a device used by touch, and where it is [`Row::fitted`].
#[derive(IntoElement, Default)]
pub(in crate::ui) struct Row {
    /// How high it is, where it is fitted.
    height: Option<Pixels>,
    buttons: Vec<(Option<Named>, AnyElement)>,
}

impl ParentElement for Row {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.buttons.extend(elements.into_iter().map(|button| (None, button)));
    }
}

impl Row {
    /// The names are cut on any device where there is no room for them, in a row as high as its buttons are.
    pub(in crate::ui) fn fitted(mut self, height: f32) -> Self {
        self.height = Some(px(height));
        self
    }

    /// `button`, `beside` wide but for its `name`, of which `least` is to be left where there is room for that. Of two,
    /// the one of which none is to be left is cut after the other.
    pub(in crate::ui) fn named(mut self, button: impl IntoElement, name: &Name, beside: f32, least: f32) -> Self {
        let named = Named {
            name: name.clone(),
            beside: px(beside),
            least: px(least),
        };
        self.buttons.push((Some(named), button.into_any_element()));
        self
    }
}

impl RenderOnce for Row {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        if let Some(height) = self.height.or(super::on().then_some(HEIGHT)) {
            return Fitted {
                height,
                buttons: self.buttons,
                beyond: false,
            }
            .into_any_element();
        }
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(GAP)
            .children(self.buttons.into_iter().map(|(_, button)| button))
            .into_any_element()
    }
}

/// The row where the names are cut.
struct Fitted {
    height: Pixels,
    buttons: Vec<(Option<Named>, AnyElement)>,
    /// Even so, it is wider than its place.
    beyond: bool,
}

impl Element for Fitted {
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
        let style = Style {
            flex_grow: 1.,
            flex_shrink: 1.,
            flex_basis: relative(0.).into(),
            min_size: size(px(0.).into(), px(0.).into()),
            size: size(gpui::Length::Auto, self.height.into()),
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let mut sizes = vec![Size::<Pixels>::default(); self.buttons.len()];
        let mut room = bounds.size.width - GAP * self.buttons.len().saturating_sub(1) as f32;
        for (at, (named, button)) in self.buttons.iter_mut().enumerate() {
            if named.is_none() {
                sizes[at] = button.layout_as_root(free, window, cx);
                room -= sizes[at].width;
            }
        }
        let mut named: Vec<usize> = (0..sizes.len()).filter(|&at| self.buttons[at].0.is_some()).collect();
        // The one of which something is to be left is cut to what the others leave.
        named.sort_by_key(|&at| self.buttons[at].0.as_ref().is_some_and(|name| name.least > px(0.)));
        for (i, &at) in named.iter().enumerate() {
            let kept: Pixels = (named[i + 1..].iter())
                .filter_map(|&at| self.buttons[at].0.as_ref())
                .map(|name| name.beside + name.least)
                .sum();
            let (named, button) = &mut self.buttons[at];
            if let Some(named) = named {
                named.name.0.set((room - kept - named.beside).floor().max(px(0.)));
            }
            sizes[at] = button.layout_as_root(free, window, cx);
            room -= sizes[at].width;
        }
        self.beyond = room < px(0.);
        let mut left = bounds.left();
        for ((_, button), size) in self.buttons.iter_mut().zip(sizes) {
            let top = bounds.top() + (bounds.size.height - size.height) / 2.;
            button.prepaint_at(point(left, top), window, cx);
            left += size.width + GAP;
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = self.beyond.then_some(gpui::ContentMask { bounds });
        window.with_content_mask(mask, |window| {
            for (_, button) in &mut self.buttons {
                button.paint(window, cx);
            }
        });
    }
}

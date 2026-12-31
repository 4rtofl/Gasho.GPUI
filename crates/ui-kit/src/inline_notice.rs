// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is said in its place on a screen until it is closed or no longer so: a band above the page, as gasho-web's
//! notices (`App.tsx`), or a box in a color among what it is of. When it shows is the app's to say: unlike a
//! [toast](super::toast), it does not go by itself.

use gpui::{AnyElement, App, Div, FontWeight, Pixels, SharedString, Stateful, Window, div, prelude::*, px};

use super::anim::{HoverColorsExt as _, Hovered};
use super::icons::icon;
use super::tab_stops::{BUTTON_KEYS, Stop, Stops, pressable};
use super::theme::{
    AMBER, AMBER_200, AMBER_400, EMERALD, EMERALD_300, FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_MD, SURFACE,
    SURFACE_HOVER, TwText as _, border, input_border, rgb, soft,
};

/// The color of a box ([`InlineNotice::boxed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxTone {
    Success,
    Warning,
}

#[derive(Clone, Copy)]
enum Look {
    Band(Band),
    Box(BoxTone),
}

#[derive(Clone, Copy, Default)]
struct Band {
    warning: bool,
    narrow: bool,
    room: Pixels,
    starts: Option<Pixels>,
    wraps: bool,
}

type Act = Box<dyn Fn(&mut Window, &mut App)>;

/// A notice in its place on a screen, with a button for what to do next and a ×, where it is given them.
#[derive(IntoElement)]
pub struct InlineNotice {
    id: SharedString,
    text: SharedString,
    look: Look,
    action: Option<(SharedString, Act)>,
    close: Option<Act>,
    /// Those of its button and of its ×.
    stops: Option<[Stop; 2]>,
}

impl InlineNotice {
    fn new(id: impl Into<SharedString>, look: Look, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            look,
            action: None,
            close: None,
            stops: None,
        }
    }

    /// A band above the page. Its ground and its line are those of any card: what it tells of colors only its icon
    /// (4rtofl/Gasho.Epic#1753). `id` is what its parts (`{id}-text`, `{id}-action`, `{id}-close`) are found by.
    pub fn band(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self::new(id, Look::Band(Band::default()), text)
    }

    /// A box in the color of `tone` at 10%, among what it is of.
    pub fn boxed(id: impl Into<SharedString>, tone: BoxTone, text: impl Into<SharedString>) -> Self {
        Self::new(id, Look::Box(tone), text)
    }

    /// A band of something that went wrong or is to be seen to: an amber icon (`{id}-icon`) is before its words.
    pub fn warning(mut self) -> Self {
        if let Look::Band(band) = &mut self.look {
            band.warning = true;
        }
        self
    }

    /// A band nearer the window's edges, while that `is_narrow`.
    pub fn narrow(mut self, is_narrow: bool) -> Self {
        if let Look::Band(band) = &mut self.look {
            band.narrow = is_narrow;
        }
        self
    }

    /// A band that ends `width` before its right, where the window's own buttons are.
    pub fn room(mut self, width: Pixels) -> Self {
        if let Look::Band(band) = &mut self.look {
            band.room = width;
        }
        self
    }

    /// A band that begins `width` from its left, past the window's own buttons there.
    pub fn starts_at(mut self, width: Pixels) -> Self {
        if let Look::Band(band) = &mut self.look {
            band.starts = Some(width);
        }
        self
    }

    /// A band whose buttons go under its words, where there is no room for them beside those.
    pub fn wraps(mut self) -> Self {
        if let Look::Band(band) = &mut self.look {
            band.wraps = true;
        }
        self
    }

    /// A button for what to do next.
    pub fn action(mut self, label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Box::new(act)));
        self
    }

    /// A × that closes it.
    pub fn on_close(mut self, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Box::new(act));
        self
    }

    /// Has the keys come to its button and its ×, by the focus `stops` keeps of them. Without, only the mouse presses
    /// them.
    pub fn keyed(mut self, stops: &Stops, cx: &App) -> Self {
        self.stops = Some(["action", "close"].map(|what| stops.stop(format!("{}-{what}", self.id), cx)));
        self
    }
}

impl RenderOnce for InlineNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            text,
            look,
            action,
            close,
            stops,
        } = self;
        let named = |what: &str| SharedString::from(format!("{id}-{what}"));
        let (action_stop, close_stop) = match &stops {
            Some([action, close]) => (Some(action), Some(close)),
            None => (None, None),
        };
        let action = action.map(|(label, act)| pressed_by(action_button(named("action"), label), action_stop, act));
        let close = close.map(|act| pressed_by(close_button(named("close")), close_stop, act));
        let (ground, warning) = match look {
            Look::Band(of) => (band(of), of.warning),
            Look::Box(tone) => (in_box(tone), false),
        };
        let (icon_name, text_name) = (named("icon"), named("text"));
        ground
            .debug_selector(move || id.into())
            .children(
                warning.then(|| icon("circle-alert", 15., rgb(AMBER_400)).debug_selector(move || icon_name.into())),
            )
            .child(
                div()
                    .debug_selector(move || text_name.into())
                    .flex_1()
                    .min_w_0()
                    .child(text),
            )
            .children(action)
            .children(close)
    }
}

fn band(of: Band) -> Div {
    let side = px(if of.narrow { 12. } else { 16. });
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .when(of.wraps, |band| band.flex_wrap().gap_y_1())
        .pl(of.starts.unwrap_or(side))
        .pr(of.room + side)
        .py_2()
        .border_b_1()
        .border_color(border())
        .bg(SURFACE())
        .text_color(FOREGROUND())
        .tw_text_xs()
}

fn in_box(tone: BoxTone) -> Div {
    let (ground, text) = match tone {
        BoxTone::Success => (EMERALD, EMERALD_300),
        BoxTone::Warning => (AMBER, AMBER_200),
    };
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(RADIUS_LG))
        .bg(soft(ground))
        .text_color(rgb(text))
        .tw_text_sm()
}

/// `button` doing `act`, by the keys too where it has a `stop`.
fn pressed_by(button: Hovered<Stateful<Div>>, stop: Option<&Stop>, act: Act) -> AnyElement {
    match stop {
        Some(stop) => pressable(stop.drawn(button), &stop.focus, BUTTON_KEYS, Some(act)),
        None => button.on_click(move |_, window, cx| act(window, cx)).into_any_element(),
    }
}

fn action_button(id: SharedString, label: SharedString) -> Hovered<Stateful<Div>> {
    div()
        .id(id.clone())
        .debug_selector(move || id.into())
        .flex_none()
        .px(px(10.))
        .py_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(input_border())
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover_now(|b| b.bg(SURFACE_HOVER()))
        .child(label)
}

fn close_button(id: SharedString) -> Hovered<Stateful<Div>> {
    div()
        .id(id.clone())
        .debug_selector(move || id.into())
        .flex_none()
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .cursor_pointer()
        .hover_now(|b| b.bg(SURFACE_HOVER()))
        .child(icon("x", 14., MUTED_FG()))
}

#[cfg(all(test, target_os = "linux"))]
mod tests;

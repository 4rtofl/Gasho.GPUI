// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Tooltips, as gasho-web's sidebar draws them (`components/ui/sidebar.tsx`): white, with the text dark, small and of
//! medium weight. [`text`] is gasho-web's `title` of a button or a mark, which the browser draws: here it has the
//! sidebar's look, and shows under the pointer once it has rested there (gpui's `tooltip`, after its 500ms), on any
//! part that has an id: `.tooltip(tooltip::text("…"))`.

use crate::ui::theme::{Shade, rgb};
use gpui::{
    AnyView, App, Context, Div, FontWeight, Global, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};

use super::theme::*;

/// gasho-web's `bg-white text-neutral-900` of its dark look, and the other way round in its light one.
const FACE: Shade = Shade::new(0xffffff, 0x171717);
const TEXT: Shade = Shade::new(0x171717, 0xffffff);

/// The tooltip's face with `label` on it (`rounded-md px-2 py-1 text-xs font-medium shadow-lg whitespace-nowrap`).
pub(in crate::ui) fn face(label: SharedString) -> Div {
    div()
        .debug_selector(|| "tooltip".into())
        .flex_none()
        .whitespace_nowrap()
        .rounded(px(RADIUS_MD))
        .bg(rgb(FACE))
        .px_2()
        .py_1()
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(TEXT))
        .shadow(TwShadow::Lg.layers())
        .child(label)
}

struct Tip {
    label: SharedString,
    /// Of a part of the Viewer.
    on_viewer: bool,
}

/// gpui puts a tooltip 1 to the right of the pointer and 1 below it, over the pointer: a browser's `title`, below it.
const UNDER_POINTER: f32 = 20.;

/// The widest a tooltip is drawn: a longer label goes on in lines under the first, as a browser's `title` does.
const MAX_WIDTH: f32 = 480.;

impl Render for Tip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = super::touch::room(window).width - px(16.);
        // gpui keeps one that has come until the pointer leaves its part, though the Viewer has opened over it.
        let covered = !self.on_viewer && is_covered(cx);
        div().when(!covered, |b| {
            b.pt(px(UNDER_POINTER)).child(
                face(self.label.clone())
                    .whitespace_normal()
                    .max_w(room.min(px(MAX_WIDTH))),
            )
        })
    }
}

/// Whether the Viewer of a file lies over the whole window, and nothing over it. A tooltip comes by the bounds of its
/// part, whatever lies over the part: one waiting to come as the Viewer opens (the pointer rested on the file for less
/// than 500ms) would be drawn over the Viewer.
struct Covered(bool);

impl Global for Covered {}

/// Tells that the Viewer lies over the window (`covered`), or no more: [`text`] says nothing then.
pub(in crate::ui) fn cover(covered: bool, cx: &mut App) {
    if covered != is_covered(cx) {
        cx.set_global(Covered(covered));
    }
}

/// Whether the Viewer lies over the window, as [`cover`] told.
pub(in crate::ui) fn is_covered(cx: &App) -> bool {
    cx.try_global::<Covered>().is_some_and(|covered| covered.0)
}

/// What a tooltip that has nothing to say draws.
struct Nothing;

impl Render for Nothing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// gasho-web's `title`: `label` by the pointer once it rests on the part. Nothing, while the Viewer lies over the part.
pub(in crate::ui) fn text(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    said(label.into(), false)
}

/// [`text`] for a part of the Viewer, which says it over the Viewer. Only Gasho Canary has a Viewer of files, and neither
/// on the web nor on Android.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub(in crate::ui) fn text_on_viewer(
    label: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    said(label.into(), true)
}

/// [`text`] for a part that is drawn on the Viewer (`on_viewer`), as [`text_on_viewer`], or not.
pub(in crate::ui) fn said(label: SharedString, on_viewer: bool) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| {
        if !on_viewer && is_covered(cx) {
            return cx.new(|_| Nothing).into();
        }
        #[cfg(all(test, target_os = "linux"))]
        SAID.set(Some(label.clone()));
        let label = label.clone();
        cx.new(|_| Tip { label, on_viewer }).into()
    }
}

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// What the tooltip drawn last says.
    static SAID: std::cell::RefCell<Option<SharedString>> = const { std::cell::RefCell::new(None) };
}

/// What `selector` says of itself once the pointer rests on it, and how large its tooltip is.
#[cfg(all(test, target_os = "linux"))]
pub(in crate::ui) fn said_over(
    cx: &mut gpui::VisualTestContext,
    selector: &'static str,
) -> Option<(String, gpui::Bounds<gpui::Pixels>)> {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center();
    SAID.take();
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    let said = SAID.take().map(String::from).zip(cx.debug_bounds("tooltip"));
    cx.simulate_mouse_move(gpui::point(px(1.), px(1.)), None, gpui::Modifiers::none());
    cx.run_until_parked();
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tooltip_s_shadow_is_blurred_as_css_blurs_shadow_lg() {
        let mut face = face("移動".into());
        // `shadow-lg`'s blurs, 6 and 15 (the first drawn over the other), as gpui's σ: half of each.
        let blurs: Vec<f32> = face
            .style()
            .box_shadow
            .clone()
            .expect("it has a shadow")
            .iter()
            .map(|shadow| f32::from(shadow.blur_radius))
            .collect();
        assert_eq!(blurs, [3., 7.5]);
    }
}

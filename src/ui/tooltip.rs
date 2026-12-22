// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Tooltips, as gasho-web's sidebar draws them (`components/ui/sidebar.tsx`): white, with the text dark, small and of
//! medium weight. [`text`] is gasho-web's `title` of a button or a mark, which the browser draws: here it has the
//! sidebar's look, and shows under the pointer once it has rested there (gpui's `tooltip`, after its 500ms), on any
//! part that has an id: `.tooltip(tooltip::text("…"))`.

use crate::ui::theme::rgb;
use gpui::{AnyView, App, Context, Div, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use super::theme::*;

/// gasho-web's `bg-white text-neutral-900` of its dark look.
const FACE: u32 = 0xffffff;
const TEXT: u32 = 0x171717;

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
    /// The label goes on to other lines at [`WRAPS_AT`].
    wraps: bool,
}

/// How wide a long label is before it wraps, as a browser wraps a long `title`.
const WRAPS_AT: f32 = 480.;

/// gpui puts a tooltip 1 to the right of the pointer and 1 below it, over the pointer: a browser's `title`, below it.
const UNDER_POINTER: f32 = 20.;

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        SAID.set(Some(self.label.clone()));
        let face = face(self.label.clone()).when(self.wraps, |face| {
            face.flex().flex_col().max_w(px(WRAPS_AT)).whitespace_normal()
        });
        div().flex().flex_col().items_start().pt(px(UNDER_POINTER)).child(face)
    }
}

/// gasho-web's `title`: `label` by the pointer once it rests on the part.
pub(in crate::ui) fn text(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    tip(label.into(), false)
}

/// [`text`] of a label that may be long, such as a skill's description: it wraps.
pub(in crate::ui) fn wrapped(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    tip(label.into(), true)
}

fn tip(label: SharedString, wraps: bool) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| {
        let label = label.clone();
        cx.new(|_| Tip { label, wraps }).into()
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

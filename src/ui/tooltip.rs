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

struct Tip(SharedString);

/// gpui puts a tooltip 1 to the right of the pointer and 1 below it, over the pointer: a browser's `title`, below it.
const UNDER_POINTER: f32 = 20.;

/// The widest a tooltip is drawn: a longer label goes on in lines under the first, as a browser's `title` does.
const MAX_WIDTH: f32 = 480.;

impl Render for Tip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let room = window.viewport_size().width - px(16.);
        div()
            .pt(px(UNDER_POINTER))
            .child(face(self.0.clone()).whitespace_normal().max_w(room.min(px(MAX_WIDTH))))
    }
}

/// gasho-web's `title`: `label` by the pointer once it rests on the part.
pub(in crate::ui) fn text(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label = label.into();
    move |_, cx| cx.new(|_| Tip(label.clone())).into()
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

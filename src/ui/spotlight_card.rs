// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `SpotlightCard` (`components/ui/spotlight-card.tsx`): egpui's, with a card whose 1px border lights up
//! around the pointer in the plugins screen's accent (emerald-400).

use egpui::SpotlightCard;
use gpui::{ElementId, Hsla, IntoElement, ParentElement, Styled, px};

use super::theme::{EMERALD_400, RADIUS_2XL, SURFACE, border, rgb};

/// The radius of the card's face, inside its 1px border.
const FACE_RADIUS: f32 = 15.;

/// gasho-web's `ACCENT` (emerald-400, `52, 211, 153`) at `alpha`.
fn accent(alpha: f32) -> Hsla {
    Hsla::from(rgb(EMERALD_400)).opacity(alpha)
}

/// A spotlight card holding `content`: style it as gasho-web's caller does (`className="h-full"`).
pub(super) fn spotlight_card(id: impl Into<ElementId>, content: impl IntoElement) -> SpotlightCard {
    SpotlightCard::new(id)
        .light_on_border(true)
        // No light on the face, unlike gasho-web's (the accent at 0.07): the app has not shown one.
        .spotlight_color(accent(0.))
        .metrics(|m| {
            m.radius = px(RADIUS_2XL);
            m.face_radius = px(FACE_RADIUS);
            m.border_light_size = 260.;
            m.fade = 0.7;
        })
        .colors(|c| {
            c.background = SURFACE().into();
            c.border = border().into();
            c.border_light = accent(0.55);
        })
        .content_style(|s| s.flex().flex_col().flex_1())
        .flex()
        .flex_col()
        .p_0()
        .child(content)
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, Window, div, prelude::*};

    use super::*;

    /// A card 300 by 200.
    struct Grid;

    impl Render for Grid {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let content = div().debug_selector(|| "card-content".into()).size_full();
            div().size_full().p_10().child(
                div()
                    .debug_selector(|| "card".into())
                    .flex()
                    .flex_col()
                    .w(px(300.))
                    .h(px(200.))
                    .child(spotlight_card("card", content).flex_1()),
            )
        }
    }

    // `p-px`: what the card holds lies 1px in from its border.
    #[gpui::test]
    fn what_it_holds_lies_1px_in_from_its_border(app: &mut TestAppContext) {
        let (_, cx) = app.add_window_view(|_, _| Grid);
        cx.run_until_parked();
        let card = cx.debug_bounds("card").expect("drawn");
        let content = cx.debug_bounds("card-content").expect("drawn");
        assert_eq!(content, card.inset(px(1.)));
    }
}

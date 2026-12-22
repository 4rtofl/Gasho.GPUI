// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `PeekCard` (`components/ui/peek-card.tsx`): egpui's, a small card that opens from the button it is
//! about, with the pointer on the button, with the focus on it, or as it is pressed. It opens below the button, unless
//! it would run off the bottom of the window while there is more room above.

use egpui::motion::{Easing, Tween};
use egpui::peek_card::{PeekAlign, PeekCard, PeekPlacement};
use gpui::{AnyElement, IntoElement, ParentElement, SharedString, px};

use super::theme::{FOREGROUND, RADIUS_XL, SURFACE_RAISED};

/// `w-64`.
const WIDTH: f32 = 256.;

/// `button`, dressed by the caller, with the card `id` it opens holding what `content` draws. Its focus is the card's
/// own: Tab reaches it.
pub(super) fn peek_card(
    id: impl Into<SharedString>,
    button: impl IntoElement,
    content: impl FnOnce() -> AnyElement + 'static,
) -> PeekCard {
    PeekCard::new(id.into())
        .render_content(move |_, _| content())
        .placement(PeekPlacement::PreferBottom)
        .align(PeekAlign::Start)
        .toggle_on_click(false)
        .hover_on_card(false)
        .metrics(|m| {
            m.width = Some(WIDTH);
            // `p-3 rounded-xl`, at 96% from 6px towards the button.
            m.padding = 12.;
            m.radius = px(RADIUS_XL);
            m.scale = 0.96;
            m.enter_travel = 6.;
            m.exit_travel = 0.;
        })
        .colors(|c| {
            c.background = SURFACE_RAISED().into();
            c.text = FOREGROUND().into();
            // Its ring is drawn by what is around it, as gasho-web's: egpui's is thinner and further out.
            c.focus_ring = gpui::transparent_black();
        })
        .motion(|m| {
            // framer-motion's `{ duration: 0.12 }` without an `ease`: easeOut for an opacity, by which the browser runs
            // it, and easeInOut for a transform.
            m.exit = Tween::ease_in_out(0.12).into();
            m.exit_fade = Some(Tween::new(0.12, Easing::EASE_OUT).into());
        })
        .child(button)
}

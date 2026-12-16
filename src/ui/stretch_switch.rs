// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `StretchSwitch` (`components/ui/stretch-switch.tsx`): egpui's, a switch whose thumb stretches while it
//! is pressed, in Gasho's two sizes.

use egpui::motion::{Easing, Spring, Tween};
use egpui::stretch_switch::{StretchSwitch, StretchSwitchColors, StretchSwitchMetrics};
use gpui::{ElementId, StyleRefinement, Styled, px};

use super::theme::{NEUTRAL_400, NEUTRAL_700, PRIMARY, PRIMARY_FG, RADIUS_LG, RING, alpha};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SwitchSize {
    Sm,
    Md,
}

/// A switch that is `on`, in `size`: `button` styles what is pressed, the track in it. The caller gives it its focus
/// and what it does.
pub(super) fn stretch_switch(
    id: impl Into<ElementId>,
    on: bool,
    size: SwitchSize,
    enabled: bool,
    button: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
) -> StretchSwitch {
    StretchSwitch::new(id)
        .checked(on)
        .disabled(!enabled)
        .focusable_when_disabled(true)
        .button_style(move |style| {
            let style = button(style);
            if enabled { style } else { style.cursor_not_allowed() }
        })
        .metrics(move |m| metrics(size, m))
        .colors(colors)
        .motion(|m| {
            m.stretch = Some(Spring::SNAPPY);
            // The ring comes at once.
            m.focus_ring = Tween::new(0., Easing::Linear);
        })
}

fn metrics(size: SwitchSize, m: &mut StretchSwitchMetrics) {
    (m.width, m.height, m.thumb, m.padding) = match size {
        SwitchSize::Sm => (28., 16., 12., 2.),
        SwitchSize::Md => (40., 24., 18., 3.),
    };
    m.border = 0.;
    m.disabled_opacity = 0.4;
    m.focus_ring_width = 2.;
    m.focus_ring_offset = 0.;
    m.focus_ring_radius = px(RADIUS_LG);
}

fn colors(c: &mut StretchSwitchColors) {
    c.track_off = NEUTRAL_700().into();
    c.track_on = PRIMARY().into();
    c.thumb_off = NEUTRAL_400().into();
    c.thumb_on = PRIMARY_FG().into();
    c.focus_ring = alpha(RING(), 0x80).into();
}

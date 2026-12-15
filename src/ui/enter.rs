// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How gasho-web's dialogs, menus and palettes come onto the screen: `animate-in fade-in-0 zoom-in-95` (tw-animate-css,
//! `dialog-styles.ts`), over [`Tween::ANIMATE_IN`]; its image viewers, by `fade-in-0` alone. They go at once, as on
//! gasho-web, which animates nothing as they close. An entrance runs once each time what enters is drawn anew, as
//! gasho-web's runs each time Radix mounts it.
//!
//! gpui cannot scale a div. What enters is drawn as a face (its background, border, corners and shadow) behind what it
//! holds: the face is drawn in from each side by the part of its size the zoom takes off, which puts its edges where
//! gasho-web's are, and what it holds keeps its size and place, so that its text is not laid out again as it grows.

use gasho_gpui::motion::{ENTER_SCALE, Tween};
use gpui::{AnimationExt as _, AnyElement, App, Div, ElementId, Hsla, RenderOnce, Window, prelude::*, relative};

/// What an entrance shows `delta` of the way through its curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Entrance {
    /// Of what enters, and of its backdrop's colour.
    pub opacity: f32,
    /// How far in from each side the face is drawn, as a part of its width and of its height.
    pub inset: f32,
}

impl Entrance {
    pub(super) fn at(delta: f32) -> Self {
        let scale = ENTER_SCALE + (1. - ENTER_SCALE) * delta;
        Self {
            opacity: delta,
            inset: (1. - scale) / 2.,
        }
    }
}

/// A dialog's, a menu's or a palette's panel coming in: `frame` places and sizes it, `face` is drawn behind `body`.
/// `id` names this entrance: another id is another entrance, which runs from the start.
pub(super) fn panel(id: impl Into<ElementId>, frame: Div, face: Div, body: impl IntoElement) -> impl IntoElement {
    Panel {
        frame,
        face,
        body: body.into_any_element(),
        delta: 0.,
    }
    .with_animation(id, Tween::ANIMATE_IN.animation(), |panel, delta| Panel {
        delta,
        ..panel
    })
}

/// The backdrop under a dialog or a palette coming in: its `color` fades in from transparent, as gasho-web's
/// `DIALOG_OVERLAY` does.
pub(super) fn backdrop<E>(id: impl Into<ElementId>, backdrop: E, color: impl Into<Hsla>) -> impl IntoElement
where
    E: Styled + IntoElement + 'static,
{
    let color = color.into();
    backdrop.with_animation(id, Tween::ANIMATE_IN.animation(), move |backdrop, delta| {
        backdrop.bg(color.opacity(Entrance::at(delta).opacity))
    })
}

/// What a viewer over the whole window shows, coming in: `fade-in-0`, without a dialog's zoom.
pub(super) fn fade_in<E>(id: impl Into<ElementId>, shown: E) -> impl IntoElement
where
    E: Styled + IntoElement + 'static,
{
    shown.with_animation(id, Tween::ANIMATE_IN.animation(), |shown, delta| {
        shown.opacity(Entrance::at(delta).opacity)
    })
}

#[derive(IntoElement)]
struct Panel {
    frame: Div,
    face: Div,
    body: AnyElement,
    delta: f32,
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Entrance { opacity, inset } = Entrance::at(self.delta);
        self.frame
            .relative()
            .opacity(opacity)
            .child(self.face.absolute().inset(relative(inset)))
            .child(self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_in_from_transparent_and_from_ninety_five_percent() {
        let start = Entrance::at(0.);
        assert_eq!(start.opacity, 0.);
        assert!((start.inset - 0.025).abs() < 1e-6, "{start:?}");
        assert_eq!(Entrance::at(1.), Entrance { opacity: 1., inset: 0. });

        let half = Entrance::at(0.5);
        assert_eq!(half.opacity, 0.5);
        // At 97.5% of its size, a 2.5% less is taken off its two sides together.
        assert!((1. - 2. * half.inset - 0.975).abs() < 1e-6, "{half:?}");
    }

    #[test]
    fn the_face_grows_as_it_fades_in() {
        let mut last = Entrance::at(0.);
        for i in 1..=100 {
            let next = Entrance::at(i as f32 / 100.);
            assert!(
                next.opacity > last.opacity && next.inset < last.inset,
                "{last:?} then {next:?}"
            );
            last = next;
        }
    }
}

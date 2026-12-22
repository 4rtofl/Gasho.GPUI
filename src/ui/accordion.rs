// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's fold of its own (`SmoothAccordionItem`, `components/ui/smooth-accordion.tsx`): egpui's, which opens and
//! folds its height and opacity by springGentle, and turns its chevron by springSnappy; where the OS asks for less
//! motion, it does so at once.

use egpui::SmoothAccordionItem;
use gpui::{App, ClickEvent, ElementId, Hsla, IntoElement, Window};

use super::anim::motion_reduced;
use super::theme::{FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_XL, RING, SURFACE, SURFACE_HOVER, alpha, border};

/// A fold of its own (`SmoothAccordionItem`): `title` on one line, cut with an ellipsis (`text-sm font-medium` unless
/// it sets its own), and a chevron at its right, turned 180° by springSnappy while it is open; `body`, drawn while it is
/// open and while it folds, opens and folds its height and opacity by springGentle. `bare`, it has no frame, to sit in
/// what holds it. `on_toggle` opens and folds it, as its title is pressed or, with the focus, Enter or Space is.
pub(super) fn smooth_accordion(
    id: impl Into<ElementId>,
    title: impl IntoElement,
    open: bool,
    bare: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    body: impl IntoElement,
    cx: &App,
) -> SmoothAccordionItem {
    SmoothAccordionItem::new(id, title, body)
        .open(open)
        .bare(bare)
        .animated(!motion_reduced(cx))
        .on_toggle(on_toggle)
        .colors(|c| {
            c.background = SURFACE().into();
            c.border = border().into();
            c.hover = SURFACE_HOVER().into();
            c.bare_hover = Hsla::from(FOREGROUND()).opacity(0.04);
            c.title = FOREGROUND().into();
            c.chevron = MUTED_FG().into();
            c.chevron_hover = FOREGROUND().into();
            c.body = FOREGROUND().into();
            // `focus-visible:ring-2 focus-visible:ring-ring/50`.
            c.focus_ring = alpha(RING(), 0x80).into();
        })
        .metrics(|m| {
            m.radius = Some(RADIUS_XL);
            m.bare_radius = Some(RADIUS_LG);
        })
        .selectors(|s| {
            s.root = Some("accordion".into());
            s.button = Some("accordion-button".into());
        })
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Modifiers, Render, TestAppContext, div, prelude::*, px};

    use super::super::anim::set_motion_reduced;
    use super::*;

    /// A fold of its own, 400px wide, its title a line of 14px.
    struct Smooth {
        open: bool,
        bare: bool,
    }

    impl Render for Smooth {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let fold = smooth_accordion(
                "smooth",
                "書いた文",
                self.open,
                self.bare,
                cx.listener(|this, _, _, cx| {
                    this.open = !this.open;
                    cx.notify();
                }),
                div().h(px(100.)).debug_selector(|| "content".into()),
                cx,
            );
            div()
                .size_full()
                .p_10()
                .child(div().w(px(400.)).flex().flex_col().child(fold))
        }
    }

    // `components/ui/smooth-accordion.tsx`: framed, `rounded-xl border` with a `p-4` button over `px-4 pt-1 pb-4`;
    // bare, a `py-1` button 6px past its place on each side over `pt-1`.
    #[gpui::test]
    fn a_fold_of_its_own_opens_under_its_title_framed_or_bare(app: &mut TestAppContext) {
        for (bare, closed, open) in [
            (false, 2. + 16. + 20. + 16., 54. + 4. + 100. + 16.),
            (true, 4. + 20. + 4., 28. + 4. + 100.),
        ] {
            let (smooth, cx) = app.add_window_view(|_, _| Smooth { open: false, bare });
            cx.update(|_, cx| set_motion_reduced(cx, true));
            smooth.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            let item = cx.debug_bounds("accordion").expect("drawn");
            assert_eq!(item.size, gpui::size(px(400.), px(closed)), "bare: {bare}");
            // Framed, inside its border; bare, 6px past its place on each side.
            let (x, width) = if bare { (-6., 412.) } else { (1., 398.) };
            let button = cx.debug_bounds("accordion-button").expect("drawn");
            assert_eq!(
                (button.origin.x - item.origin.x, button.size.width),
                (px(x), px(width)),
                "bare: {bare}"
            );
            assert_eq!(cx.debug_bounds("content"), None);
            cx.simulate_click(item.center(), Modifiers::none());
            for _ in 0..2 {
                smooth.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let item = cx.debug_bounds("accordion").expect("drawn");
            assert_eq!(item.size.height, px(open), "bare: {bare}");
            let content = cx.debug_bounds("content").expect("drawn open");
            assert_eq!(
                content.size.width,
                px(if bare { 400. } else { 400. - 2. - 32. }),
                "bare: {bare}"
            );
        }
    }
}

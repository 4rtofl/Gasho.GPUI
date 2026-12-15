// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `SplitButton` (`components/ui/split-button.tsx`, EasyUI's): one pill holding the main action and, past
//! a line, a ▾ that opens the other actions in a menu over it. It is bordered, or in the accent for an update; an
//! action of the menu can be shown as dangerous. The ▾ turns by springSnappy while the menu is open.
//!
//! The caller keeps whether the menu is open, as it does a popover's: the ▾ opens and closes it as it is pressed (Radix
//! opens a menu on `pointerdown`), and a press outside the menu or on an action closes it.

use crate::ui::theme::Tint;
use crate::ui::theme::rgb;
use std::f32::consts::PI;
use std::rc::Rc;

use gasho_gpui::motion::Spring;
use gpui::{
    Anchor, App, Div, FontWeight, MouseButton, Radians, SharedString, Transformation, Window, anchored, deferred, div,
    point, prelude::*, px,
};

use super::anim::{HoverColors, HoverColorsExt, Timing, TransitionExt};
use super::enter;
use super::icons::icon;
use super::theme::{
    DESTRUCTIVE, EMERALD_400, FOREGROUND, RADIUS_LG, RADIUS_XL, SURFACE, SURFACE_RAISED, TwShadow, TwText, alpha,
    border, border_hover,
};

/// What is done as a part of it is pressed.
pub(super) type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// What opens (`true`) and closes the menu.
pub(super) type Open = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// An action of the menu (`SplitButtonOption`).
#[derive(Clone)]
pub(super) struct SplitOption {
    pub(super) label: SharedString,
    pub(super) on_select: Act,
    /// Shown as dangerous (`text-red-400`).
    pub(super) danger: bool,
}

/// How it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SplitLook {
    /// `border-border-hover text-foreground`.
    Plain,
    /// For an update: `border-emerald-400/45 text-emerald-400`.
    Accent,
}

impl SplitLook {
    /// Its border and the line before the ▾, and its text.
    fn colors(self) -> (gpui::Rgba, gpui::Rgba) {
        match self {
            // `/45`: 45% of 255.
            Self::Accent => (alpha(EMERALD_400, 115), rgb(EMERALD_400)),
            Self::Plain => (border_hover(), FOREGROUND()),
        }
    }
}

/// A split button: its main action, and the menu of the others.
pub(super) struct SplitButton {
    pub(super) label: SharedString,
    pub(super) on_click: Act,
    pub(super) options: Vec<SplitOption>,
    pub(super) look: SplitLook,
    pub(super) enabled: bool,
    /// Whether the menu is open.
    pub(super) open: bool,
    /// Opens (`true`) and closes it.
    pub(super) on_open: Open,
}

/// How far over the ▾ the menu opens (`sideOffset={8}`).
const MENU_OFFSET: f32 = 8.;
/// How near the edges of the window the menu comes at most (`collisionPadding={12}`).
const MENU_MARGIN: f32 = 12.;

impl SplitButton {
    /// The button, `id` among what it is drawn with.
    pub(super) fn render(self, id: &'static str) -> Div {
        let Self {
            label,
            on_click,
            options,
            look,
            enabled,
            open,
            on_open,
        } = self;
        let (line, text) = look.colors();
        // `inline-flex h-9 items-center justify-center transition-colors hover:bg-surface-raised
        // disabled:cursor-not-allowed`.
        let part = |part: &'static str| {
            div()
                .id(SharedString::from(format!("{id}-{part}")))
                .debug_selector(move || format!("{id}-{part}"))
                .flex()
                .h_9()
                .items_center()
                .justify_center()
                .when_else(enabled, |b| b.cursor_pointer(), |b| b.cursor_not_allowed())
                .hover_colors(HoverColors::default().bg(alpha(SURFACE_RAISED(), 0), SURFACE_RAISED()))
        };
        let main = part("main")
            .px_4()
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .when(enabled, |b| b.on_click(move |_, window, cx| on_click(window, cx)))
            .child(label);
        let toggle = on_open.clone();
        let chevron = part("chevron")
            .w_9()
            .border_l_1()
            .border_color(line)
            .when(enabled, |b| {
                b.on_mouse_down(MouseButton::Left, move |_, window, cx| toggle(!open, window, cx))
            })
            .child(chevron(id, open, text));
        // `inline-flex overflow-hidden rounded-full border`, `opacity-50` disabled.
        let pill = div()
            .debug_selector(move || id.into())
            .flex()
            .overflow_hidden()
            .rounded_full()
            .border_1()
            .border_color(line)
            .text_color(rgb(text))
            .when(!enabled, |b| b.opacity(0.5))
            .child(main)
            .child(chevron);
        div()
            .relative()
            .flex_none()
            .child(pill)
            .when(open && enabled, |b| b.child(menu(id, options, on_open)))
    }
}

/// The ▾, turned over while the menu is `open` (`animate={{ rotate: open ? 180 : 0 }}`, springSnappy).
fn chevron(id: &'static str, open: bool, color: impl Tint) -> impl IntoElement {
    div()
        .flex()
        .child(icon("chevron-down", 16., color.tint()).with_transition(
            SharedString::from(format!("{id}-turn")),
            if open { 180. } else { 0. },
            Timing::Spring(Spring::SNAPPY),
            |icon, degrees| {
                #[cfg(test)]
                tests::TURN.set(Some(degrees));
                icon.with_transformation(Transformation::rotate(Radians(degrees * PI / 180.)))
            },
        ))
}

/// The menu over the ▾, its right edge at the ▾'s (`side="top" align="end"`), in the look of Gasho's menus (`MENU`,
/// `MENU_ITEM`), coming in as they do.
fn menu(id: &'static str, options: Vec<SplitOption>, on_open: Open) -> impl IntoElement {
    let close = on_open.clone();
    let items = options.into_iter().enumerate().map(move |(i, option)| {
        let close = on_open.clone();
        let SplitOption {
            label,
            on_select,
            danger,
        } = option;
        // `flex w-full items-center gap-2.5 rounded-lg px-2.5 py-1.5 data-[highlighted]:bg-surface-raised`.
        div()
            .id((id, i))
            .debug_selector(move || format!("{id}-option-{i}"))
            .flex()
            .w_full()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(RADIUS_LG))
            .cursor_pointer()
            .when(danger, |b| b.text_color(DESTRUCTIVE()))
            .hover_now(|b| b.bg(SURFACE_RAISED()))
            .on_click(move |_, window, cx| {
                close(false, window, cx);
                on_select(window, cx);
            })
            .child(label)
    });
    // At the ▾'s top right, as the pill's.
    div().absolute().top_0().right_0().child(deferred(
        anchored()
            .anchor(Anchor::BottomRight)
            .offset(point(px(0.), px(-MENU_OFFSET)))
            .snap_to_window_with_margin(px(MENU_MARGIN))
            .child(enter::panel(
                SharedString::from(format!("{id}-menu-enter")),
                // `min-w-52 max-w-[min(18rem,calc(100vw-24px))]`.
                div().min_w(px(208.)).max_w(px(288.)).flex().flex_col(),
                div()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .bg(SURFACE())
                    .shadow(TwShadow::Xl.layers()),
                div()
                    .id(SharedString::from(format!("{id}-menu")))
                    .debug_selector(move || format!("{id}-menu"))
                    .occlude()
                    .p(px(6.))
                    // The face draws the border: this keeps its place.
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .on_mouse_down_out(move |_, window, cx| close(false, window, cx))
                    .children(items),
            )),
    ))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::time::Duration;

    use gpui::{Bounds, Context, Entity, Modifiers, Pixels, Render, TestAppContext, VisualTestContext};

    use super::*;

    thread_local! {
        /// How far the ▾ was drawn turned last, in degrees.
        pub(super) static TURN: Cell<Option<f32>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// A split button at the bottom of a window 600 by 400, which keeps whether its menu is open and what was done.
    struct Card {
        open: bool,
        enabled: bool,
        done: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Card {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity().downgrade();
            let on_open: Open = Rc::new(move |open, _, cx| {
                this.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })
                .ok();
            });
            let act = |what: &'static str| -> Act {
                let done = self.done.clone();
                Rc::new(move |_, _| done.borrow_mut().push(what))
            };
            let option = |label: &'static str, danger: bool| SplitOption {
                label: label.into(),
                on_select: act(label),
                danger,
            };
            div().size_full().flex().items_end().justify_end().p(px(40.)).child(
                SplitButton {
                    label: "更新".into(),
                    on_click: act("main"),
                    options: vec![option("止める", false), option("外す", true)],
                    look: SplitLook::Accent,
                    enabled: self.enabled,
                    open: self.open,
                    on_open,
                }
                .render("split"),
            )
        }
    }

    fn card(app: &mut TestAppContext, enabled: bool) -> (Entity<Card>, &mut VisualTestContext) {
        let (card, cx) = app.add_window_view(|_, _| Card {
            open: false,
            enabled,
            done: Rc::default(),
        });
        cx.simulate_resize(gpui::size(px(600.), px(400.)));
        redraw(&card, cx);
        (card, cx)
    }

    fn redraw(card: &Entity<Card>, cx: &mut VisualTestContext) {
        card.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    fn done(card: &Entity<Card>, cx: &mut VisualTestContext) -> Vec<&'static str> {
        card.read_with(cx, |card, _| card.done.borrow().clone())
    }

    fn open(card: &Entity<Card>, cx: &mut VisualTestContext) -> bool {
        card.read_with(cx, |card, _| card.open)
    }

    // `h-9 px-4` and `w-9 border-l` in a pill with a 1px border.
    #[gpui::test]
    fn the_main_action_and_the_chevron_sit_side_by_side_in_a_bordered_pill(app: &mut TestAppContext) {
        let (_, cx) = card(app, true);
        let (pill, main, chevron) = (
            bounds(cx, "split"),
            bounds(cx, "split-main"),
            bounds(cx, "split-chevron"),
        );
        assert_eq!(pill.size.height, px(1. + 36. + 1.));
        assert_eq!(main.origin, pill.origin + point(px(1.), px(1.)));
        assert_eq!(chevron.left(), main.right());
        assert_eq!(chevron.size, gpui::size(px(36.), px(36.)));
        assert_eq!(pill.right() - chevron.right(), px(1.));
        assert_eq!(
            SplitLook::Accent.colors(),
            (alpha(rgb(EMERALD_400), 115), rgb(EMERALD_400))
        );
        assert_eq!(SplitLook::Plain.colors(), (border_hover(), FOREGROUND()));
    }

    #[gpui::test]
    fn a_click_on_the_main_part_does_its_action(app: &mut TestAppContext) {
        let (card, cx) = card(app, true);
        let at = bounds(cx, "split-main").center();
        cx.simulate_click(at, Modifiers::none());
        redraw(&card, cx);
        assert_eq!(done(&card, cx), ["main"]);
        assert!(!open(&card, cx));
    }

    // `side="top" align="end" sideOffset={8}`; the ▾ by springSnappy to 180°.
    #[gpui::test]
    fn the_chevron_opens_the_menu_8px_over_it_at_its_right_and_turns_over(app: &mut TestAppContext) {
        let (card, cx) = card(app, true);
        assert_eq!(TURN.get(), Some(0.));
        let chevron = bounds(cx, "split-chevron");
        cx.simulate_mouse_move(chevron.center(), None, Modifiers::none());
        cx.simulate_mouse_down(chevron.center(), MouseButton::Left, Modifiers::none());
        redraw(&card, cx);
        assert!(open(&card, cx));
        cx.executor().advance_clock(MS * 60);
        redraw(&card, cx);
        let turned = TURN.get().expect("drawn");
        let want = Spring::SNAPPY.set_off(0., 180., 0.).value(0.06);
        assert!((turned - want).abs() < 0.5, "{turned} not {want}");
        cx.executor().advance_clock(MS * 1000);
        redraw(&card, cx);
        assert_eq!(TURN.get(), Some(180.));
        let menu = bounds(cx, "split-menu");
        assert_eq!(menu.bottom(), chevron.top() - px(1. + 8.), "8px over the pill");
        assert_eq!(menu.right(), chevron.right() + px(1.), "at the pill's right");
        assert_eq!(menu.size.width, px(208.), "at its least");
    }

    // Radix: an item's `onSelect` once the menu closes; a press outside it closes it.
    #[gpui::test]
    fn an_action_of_the_menu_closes_it_and_is_done_and_a_press_outside_closes_it(app: &mut TestAppContext) {
        let (card, cx) = card(app, true);
        let chevron = bounds(cx, "split-chevron");
        cx.simulate_click(chevron.center(), Modifiers::none());
        redraw(&card, cx);
        let at = bounds(cx, "split-option-1").center();
        cx.simulate_click(at, Modifiers::none());
        redraw(&card, cx);
        assert_eq!(done(&card, cx), ["外す"]);
        assert!(!open(&card, cx));

        cx.simulate_click(chevron.center(), Modifiers::none());
        redraw(&card, cx);
        assert!(open(&card, cx));
        cx.simulate_click(point(px(20.), px(20.)), Modifiers::none());
        redraw(&card, cx);
        assert!(!open(&card, cx));
        // Pressed again while open, the ▾ closes it.
        cx.simulate_click(chevron.center(), Modifiers::none());
        redraw(&card, cx);
        cx.simulate_click(chevron.center(), Modifiers::none());
        redraw(&card, cx);
        assert!(!open(&card, cx));
        assert_eq!(done(&card, cx), ["外す"]);
    }

    #[gpui::test]
    fn disabled_neither_part_does_anything(app: &mut TestAppContext) {
        let (card, cx) = card(app, false);
        let at = bounds(cx, "split-main").center();
        cx.simulate_click(at, Modifiers::none());
        let at = bounds(cx, "split-chevron").center();
        cx.simulate_click(at, Modifiers::none());
        redraw(&card, cx);
        assert!(done(&card, cx).is_empty());
        assert!(!open(&card, cx));
    }
}

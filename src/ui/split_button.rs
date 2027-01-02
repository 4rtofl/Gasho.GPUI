// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `SplitButton` (`components/ui/split-button.tsx`): egpui's, outlined, holding the main action and a ▾
//! that opens the other actions in a menu over it. It is bordered, or in the accent for an update; an action of the
//! menu can be shown as dangerous.
//!
//! egpui's button is an entity, kept here by the `id` it is drawn with: what it is given is set on it as it changes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use egpui::motion::{Spring, Tween};
use egpui::split_button::{
    SplitButton as EgpuiSplitButton, SplitButtonColors, SplitButtonMenuSide, SplitButtonMetrics, SplitButtonMotion,
    SplitButtonOption, SplitButtonVariant,
};
use gpui::{App, Div, Entity, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};

use super::theme::{
    DESTRUCTIVE_ON_RED, EMERALD_400, FOREGROUND, HIGHLIGHT, SURFACE, TwShadow, alpha, border, border_hover, rgb,
    selected_bg, selected_fg,
};

/// An action of the button or its menu.
pub(super) type Act = Rc<dyn Fn(&mut Window, &mut App)>;

thread_local! {
    /// The button whose menu is open, by its `id`.
    static OPEN: Cell<Option<&'static str>> = const { Cell::new(None) };
}

/// Whether the menu of a split button is open, which has the keys from the frame it opens in: gpui counts a focus in
/// what it is drawn in by the frame drawn last, so its own only once it is drawn (4rtofl/Gasho.Epic#1546). As it
/// opens, [`super::Root`] is drawn, and would give the keys to another field.
pub(super) fn menu_open() -> bool {
    OPEN.with(|open| open.get().is_some())
}

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// egpui's buttons, by the `id` they were drawn with last.
    static DRAWN: RefCell<std::collections::HashMap<&'static str, gpui::WeakEntity<EgpuiSplitButton>>> =
        RefCell::default();
}

/// The focus of the main action of the button `id` drawn last.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn main_focus(id: &str, cx: &App) -> Option<gpui::FocusHandle> {
    let button = DRAWN.with(|drawn| drawn.borrow().get(id).and_then(|button| button.upgrade()));
    button.map(|button| gpui::Focusable::focus_handle(button.read(cx), cx))
}

/// The width of the ▾ (egpui's `chevron_width`, given in [`metrics`]).
const CHEVRON: f32 = 36.;

/// The menu of `id` is closed.
fn closed(id: &'static str) {
    OPEN.with(|open| {
        if open.get() == Some(id) {
            open.set(None);
        }
    });
}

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
}

impl SplitButton {
    /// The button, `id` among what it is drawn with.
    pub(super) fn render(self, id: &'static str) -> Div {
        let enabled = self.enabled;
        div()
            .debug_selector(move || id.into())
            .relative()
            .flex_none()
            // egpui's disabled button names no cursor.
            .when(!enabled, |b| b.cursor_not_allowed())
            .child(Host { id, button: self })
            // Over the ▾, taking no press from it: a press that opens the menu leaves it the keys, as Radix's. egpui
            // gives the menu the focus as the ▾ goes down, and gpui would then give it to the ▾ it was pressed on
            // (`track_focus`), unless the press is `prevent_default`. One that closes the menu leaves them on the ▾.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(px(CHEVRON))
                    .capture_any_mouse_down(move |_, window, _| {
                        if OPEN.with(|open| open.get() != Some(id)) {
                            window.prevent_default();
                        }
                    }),
            )
    }
}

#[derive(IntoElement)]
struct Host {
    id: &'static str,
    button: SplitButton,
}

/// What is shown on egpui's button, apart from the actions: it is set again only as this changes.
#[derive(Clone, PartialEq)]
struct Shown {
    label: SharedString,
    options: Vec<(SharedString, bool)>,
    look: SplitLook,
    enabled: bool,
}

/// The actions egpui's button runs: the latest the caller gave, as it can be drawn again with others.
struct Actions {
    main: Act,
    options: Vec<Act>,
}

struct Kept {
    id: &'static str,
    button: Entity<EgpuiSplitButton>,
    actions: Rc<RefCell<Actions>>,
    shown: Option<Shown>,
}

/// A button no longer drawn has no menu open.
impl Drop for Kept {
    fn drop(&mut self) {
        closed(self.id);
    }
}

impl RenderOnce for Host {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, button } = self;
        let SplitButton {
            label,
            on_click,
            options,
            look,
            enabled,
        } = button;
        let shown = Shown {
            label,
            options: options
                .iter()
                .map(|option| (option.label.clone(), option.danger))
                .collect(),
            look,
            enabled,
        };
        let actions = Actions {
            main: on_click,
            options: options.into_iter().map(|option| option.on_select).collect(),
        };

        let kept = window.use_keyed_state(id, cx, |_, cx| {
            let actions = Rc::new(RefCell::new(Actions {
                main: actions.main.clone(),
                options: actions.options.clone(),
            }));
            let run = actions.clone();
            let button = cx.new(|cx| {
                EgpuiSplitButton::new("", cx)
                    .variant(SplitButtonVariant::Outline)
                    .menu_side(SplitButtonMenuSide::Top)
                    .open_on_press(true)
                    // As Radix's menu: no row is picked out until the pointer is over one or a key is pressed.
                    .highlight_on_pointer_open(false)
                    .metrics(metrics)
                    .motion(motion)
                    .on_open_change(move |open, _, _| {
                        if *open {
                            OPEN.with(|o| o.set(Some(id)));
                        } else {
                            closed(id);
                        }
                    })
                    .on_click(move |_, window, cx| {
                        let main = run.borrow().main.clone();
                        main(window, cx);
                    })
            });
            Kept {
                id,
                button,
                actions,
                shown: None,
            }
        });
        let (entity, cell, drawn) = {
            let kept = kept.read(cx);
            (kept.button.clone(), kept.actions.clone(), kept.shown.clone())
        };
        *cell.borrow_mut() = actions;
        #[cfg(all(test, target_os = "linux"))]
        DRAWN.with(|drawn| drawn.borrow_mut().insert(id, entity.downgrade()));
        if drawn.as_ref() != Some(&shown) {
            let options: Vec<_> = shown
                .options
                .iter()
                .enumerate()
                .map(|(i, (label, danger))| {
                    let run = cell.clone();
                    SplitButtonOption::new(i.to_string(), label.clone())
                        .danger(*danger)
                        .on_select(move |window, cx| {
                            let act = run.borrow().options.get(i).cloned();
                            if let Some(act) = act {
                                act(window, cx);
                            }
                        })
                })
                .collect();
            let (label, look, enabled) = (shown.label.clone(), shown.look, shown.enabled);
            entity.update(cx, |button, cx| {
                button.set_label(label, cx);
                button.set_options(options, cx);
                button.set_disabled(!enabled, cx);
                button.set_colors(move |c| colors(look, c), cx);
                if !enabled {
                    button.set_open(false, window, cx);
                    closed(id);
                }
            });
            kept.update(cx, |kept, _| kept.shown = Some(shown));
        }
        entity
    }
}

fn metrics(m: &mut SplitButtonMetrics) {
    // `min-w-52 max-w-[min(18rem,calc(100vw-24px))]`, `sideOffset={8}`, `collisionPadding={12}`.
    m.menu_min_width = 208.;
    m.menu_max_width = Some(288.);
    m.menu_padding = 6.;
    m.menu_offset = 8.;
    m.window_margin = Some(12.);
    // egpui's, as high as the button (`size-9`).
    m.chevron_width = Some(CHEVRON);
    // `gap-2.5 px-2.5 py-1.5`.
    m.item_padding_x = 10.;
    m.item_padding_y = 6.;
    m.item_gap = 10.;
    m.item_weight = FontWeight::NORMAL;
}

fn colors(look: SplitLook, c: &mut SplitButtonColors) {
    let (line, text) = look.colors();
    c.border = Some(line.into());
    c.text = text.into();
    c.background = alpha(HIGHLIGHT(), 0).into();
    c.background_hover = HIGHLIGHT().into();
    c.menu_background = SURFACE().into();
    c.menu_border = border().into();
    c.menu_shadow = TwShadow::Xl.layers();
    c.item_text = FOREGROUND().into();
    c.item_text_active = selected_fg(FOREGROUND()).into();
    c.item_background_active = selected_bg(HIGHLIGHT()).into();
    c.item_text_danger = DESTRUCTIVE_ON_RED().into();
}

fn motion(m: &mut SplitButtonMotion) {
    m.chevron = Spring::SNAPPY;
    m.hover = Tween::TAILWIND;
    // As Gasho's menus come in, from 95% about their middle; they close at once.
    m.enter = Tween::css(0.15).into();
    m.enter_scale = 0.95;
    m.scale_from_center = true;
    m.enter_shift = 0.;
    m.exit = None;
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Modifiers, Render, TestAppContext, point, px};

    use super::*;

    #[test]
    fn a_plain_button_is_bordered_and_an_update_s_is_in_the_accent() {
        assert_eq!(SplitLook::Plain.colors(), (border_hover(), FOREGROUND()));
        assert_eq!(SplitLook::Accent.colors(), (alpha(EMERALD_400, 115), rgb(EMERALD_400)));
    }

    /// A split button whose main action says `main`, and what was done.
    struct Card {
        main: &'static str,
        done: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Card {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (done, main) = (self.done.clone(), self.main);
            div().p_10().flex().child(
                SplitButton {
                    label: "更新".into(),
                    on_click: Rc::new(move |_, _| done.borrow_mut().push(main)),
                    options: Vec::new(),
                    look: SplitLook::Plain,
                    enabled: true,
                }
                .render("split"),
            )
        }
    }

    // egpui's button is kept from frame to frame: it runs what the caller gives now, not what it gave first.
    #[gpui::test]
    fn the_main_part_runs_the_action_given_last(app: &mut TestAppContext) {
        let (card, cx) = app.add_window_view(|_, _| Card {
            main: "first",
            done: Rc::default(),
        });
        cx.run_until_parked();
        let press = |cx: &mut gpui::VisualTestContext| {
            let bounds = cx.debug_bounds("split").expect("drawn");
            cx.simulate_click(
                point(bounds.left() + px(12.), bounds.top() + px(12.)),
                Modifiers::default(),
            );
        };
        press(cx);
        card.update(cx, |card, cx| {
            card.main = "second";
            cx.notify();
        });
        cx.run_until_parked();
        press(cx);
        assert_eq!(
            card.read_with(cx, |card, _| card.done.borrow().clone()),
            ["first", "second"]
        );
    }
}

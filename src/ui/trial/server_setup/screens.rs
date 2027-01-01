// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of the setup, one at a time over the whole window: 「始める」, 「セットアップの方法」, the machines and the
//! software; and the buttons the dialogs share with them.

use gasho_gpui::server_setup::install::State;
use gasho_gpui::server_setup::machines::Machine;
use gasho_gpui::server_setup::software::{At, Card};
use gpui::{
    Div, ElementId, FontWeight, Hsla, KeyDownEvent, MouseButton, MouseDownEvent, Stateful, anchored, deferred,
    prelude::*, relative,
};

use super::flow::unreachable_ssh;
use super::*;
use crate::ui::anim::{self, HoverColors, HoverColorsExt};
use crate::ui::icons::icon;
use crate::ui::tab_stops::{reveal, step};
use crate::ui::theme::{
    BACKGROUND, DESTRUCTIVE, FOREGROUND, HIGHLIGHT, MONO, NEUTRAL_300, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_MD,
    RADIUS_XL, SURFACE, SURFACE_HOVER, SURFACE_RAISED, TwShadow, alpha, border, border_hover, rgb,
};
use crate::ui::touch::ScrollsDown as _;
use crate::ui::{focus_ring, tooltip};

/// How wide the pages are at most.
pub(super) const LIST_WIDTH: f32 = 688.;
const WIDE: f32 = 880.;
/// A card of 「セットアップの方法」: two stand side by side in [`WIDE`].
const WAY_WIDTH: f32 = 408.;
/// The button of a product's card, and of it the part that opens the list of machines.
const ACT_WIDTH: f32 = 172.;
const ACT_MORE: f32 = 32.;
const MENU_WIDTH: f32 = 272.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Primary,
    Outline,
    /// No line and no ground: what leaves things as they are.
    Ghost,
}

/// A text that is pressed, underlined.
pub(super) fn link(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    div().id(id).cursor_pointer().underline().child(label.into())
}

/// The box of a button, 40px high, with `label` in it.
fn face(id: SharedString, look: Look, usable: bool, label: AnyElement) -> Stateful<Div> {
    div()
        .debug_selector(|| id.to_string())
        .id(id)
        .flex_none()
        .h(px(40.))
        .px(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(if look == Look::Outline {
            Hsla::from(border())
        } else {
            gpui::transparent_black()
        })
        .whitespace_nowrap()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(match look {
            Look::Primary => PRIMARY_FG(),
            Look::Outline => FOREGROUND(),
            Look::Ghost => MUTED_FG(),
        })
        .when(look == Look::Primary, |b| b.bg(PRIMARY()))
        .when(usable, |b| b.cursor_pointer())
        .when(!usable, |b| b.opacity(0.5))
        .child(label)
}

impl Setup {
    /// `f` on the setup, as what a press does.
    pub(super) fn act_on(
        cx: &Context<Self>,
        f: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let setup = cx.weak_entity();
        move |_, cx| {
            setup.update(cx, |setup, cx| f(setup, cx)).ok();
        }
    }

    /// `control`, which the keys come to as `id`, doing `f` when pressed while it is `usable`.
    pub(super) fn pressed(
        &self,
        id: impl Into<SharedString>,
        control: impl StatefulInteractiveElement + Styled + IntoElement + 'static,
        usable: bool,
        cx: &Context<Self>,
        f: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let stop = self.stops.stop_in(id, &self.scroll, cx);
        let drawn = stop.button(control, usable.then(|| Self::act_on(cx, f)));
        self.controls.keep(Control::Button(stop, usable));
        drawn.into_any_element()
    }

    /// A button 40px high.
    pub(super) fn button(
        &self,
        id: &'static str,
        look: Look,
        label: impl Into<SharedString>,
        usable: bool,
        cx: &Context<Self>,
        f: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let label = label.into().into_any_element();
        self.pressed(
            id,
            hovered(face(id.into(), look, usable, label), look, usable),
            usable,
            cx,
            f,
        )
    }

    /// A button that waits for what it did: turning, and named `doing` meanwhile.
    pub(super) fn waiting_button(
        &self,
        id: &'static str,
        labels: (&'static str, &'static str),
        busy: bool,
        cx: &Context<Self>,
        f: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        if !busy {
            return self.button(id, Look::Primary, i18n::text(labels.0), true, cx, f);
        }
        let turning = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(anim::spinner(
                SharedString::from(format!("{id}-turns")),
                "loader-circle",
                14.,
                PRIMARY_FG(),
            ))
            .child(i18n::text(labels.1));
        self.pressed(
            id,
            face(id.into(), Look::Primary, false, turning.into_any_element()),
            false,
            cx,
            f,
        )
    }

    /// A button 32px high, in a line.
    pub(super) fn small_button(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        usable: bool,
        cx: &Context<Self>,
        f: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let id = id.into();
        let control = face(id.clone(), Look::Outline, usable, label.into().into_any_element())
            .h(px(32.))
            .px(px(12.))
            .rounded(px(RADIUS_MD))
            .text_size(px(13.));
        self.pressed(id, hovered(control, Look::Outline, usable), usable, cx, f)
    }
}

/// `button` with the ground it has under the pointer.
fn hovered(button: Stateful<Div>, look: Look, usable: bool) -> impl StatefulInteractiveElement + Styled + IntoElement {
    let (rest, over) = match look {
        Look::Primary => (Hsla::from(PRIMARY()), Hsla::from(NEUTRAL_300())),
        Look::Outline | Look::Ghost => (Hsla::from(alpha(HIGHLIGHT(), 0)), Hsla::from(HIGHLIGHT())),
    };
    button.hover_colors(HoverColors::default().bg(rest, if usable { over } else { rest }))
}

/// What is wrong, in the red of it.
pub(super) fn wrong(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .line_height(relative(1.7))
        .text_color(DESTRUCTIVE())
        .child(text.into())
}

/// The title of a page, with what is said under it.
fn title(text: &str, note: Option<&str>) -> Div {
    title_of(i18n::text(text), note)
}

pub(super) fn title_of(text: impl Into<SharedString>, note: Option<&str>) -> Div {
    div()
        .child(
            div()
                .text_size(px(24.))
                .line_height(relative(1.35))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text.into()),
        )
        .children(note.map(|note| {
            div()
                .mt(px(8.))
                .text_size(px(14.))
                .line_height(relative(1.7))
                .text_color(MUTED_FG())
                .child(i18n::text(note))
        }))
}

/// A turning wheel and what is done meanwhile.
pub(super) fn going(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(MUTED_FG())
        .child(anim::spinner(id, "loader-circle", 14., MUTED_FG()))
        .child(text.into())
}

impl Setup {
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        if self.host.read(cx).is_open() {
            return;
        }
        match keys.key.as_str() {
            "tab" if !(keys.modifiers.control || keys.modifiers.alt || keys.modifiers.platform) => {
                step(keys.modifiers.shift, window, cx);
                focus_ring::moved_by_key(window, cx);
                if let Some(stop) = self.stops.focused_stop(window) {
                    reveal(stop.bounds(), [&self.scroll]);
                }
                cx.stop_propagation();
            }
            "escape" if self.menu.is_some() => {
                self.menu = None;
                cx.stop_propagation();
            }
            _ => return,
        }
        cx.notify();
    }

    fn welcome(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(art::logo(112.))
            .child(
                div()
                    .mt(px(16.))
                    .text_size(px(36.))
                    .line_height(relative(1.3))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Gasho"),
            )
            .child(
                div().mt(px(40.)).child(
                    self.pressed(
                        "setup-start",
                        hovered(
                            face(
                                "setup-start".into(),
                                Look::Primary,
                                true,
                                i18n::text("setup-start").into_any_element(),
                            )
                            .min_w(px(160.)),
                            Look::Primary,
                            true,
                        ),
                        true,
                        cx,
                        |this, cx| this.go(Page::Choose, cx),
                    ),
                ),
            )
            .into_any_element()
    }

    /// A way to set Gasho up: its picture, its name and what it does.
    pub(super) fn way(
        &self,
        id: &'static str,
        picture: impl IntoElement,
        (name, note): (&str, &str),
        cx: &Context<Self>,
        f: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let card = div()
            .debug_selector(|| id.into())
            .id(id)
            .flex_1()
            .min_w_0()
            .max_w(px(WAY_WIDTH))
            .flex()
            .flex_col()
            .rounded(px(16.))
            .border_1()
            .bg(SURFACE())
            .overflow_hidden()
            .cursor_pointer()
            .hover_colors(HoverColors::default().border(border(), border_hover()))
            .child(
                div()
                    .h(px(184.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_b_1()
                    .border_color(border())
                    .child(picture),
            )
            .child(
                div()
                    .pt(px(20.))
                    .px(px(22.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(i18n::text(name)),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(relative(1.6))
                            .text_color(MUTED_FG())
                            .child(i18n::text(note)),
                    ),
            );
        self.pressed(id, card, true, cx, f)
    }

    fn choose(&self, cx: &Context<Self>) -> AnyElement {
        let have = link("setup-have-server", i18n::text("setup-have-server"))
            .debug_selector(|| "setup-have-server".into())
            .text_size(px(14.));
        let page = div()
            .w_full()
            .max_w(px(WIDE))
            .my_auto()
            .pt(px(32.))
            .px(px(24.))
            .pb(px(56.))
            .child(title("setup-method", Some("setup-method-note")))
            .child(
                (div().mt(px(28.)).flex().gap(px(16.)))
                    .children(self.quick_way(cx))
                    .child(self.way(
                        "setup-servers",
                        art::servers(quick::is_laptop()),
                        ("setup-servers", "setup-servers-note"),
                        cx,
                        |this, cx| this.go(Page::Machines, cx),
                    )),
            )
            .child(div().mt(px(24.)).flex().child(self.pressed(
                "setup-have-server",
                have,
                true,
                cx,
                Self::ask_for_server,
            )));
        div()
            .id("setup-choose")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .scroll_down()
            .track_scroll(&self.scroll)
            .child(page)
            .into_any_element()
    }

    /// The two steps, with the one now.
    fn steps(&self) -> Div {
        let now = usize::from(self.page == Page::Software);
        let step = |at: usize, name: &str| {
            let (is_now, done) = (at == now, at < now);
            let number = match done {
                true => icon("check", 14., BACKGROUND()).into_any_element(),
                false => (at + 1).to_string().into_any_element(),
            };
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(9.))
                .text_size(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if is_now || done { FOREGROUND() } else { MUTED_FG() })
                .child(
                    div()
                        .p(px(4.))
                        .border_1()
                        .rounded_full()
                        .border_color(if is_now {
                            Hsla::from(rgb(0x404040))
                        } else {
                            gpui::transparent_black()
                        })
                        .child(
                            div()
                                .size(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .border_1()
                                .border_color(if is_now || done {
                                    Hsla::from(FOREGROUND())
                                } else {
                                    Hsla::from(border())
                                })
                                .text_size(px(12.))
                                .when(done, |b| b.bg(FOREGROUND()))
                                .child(number),
                        ),
                )
                .child(i18n::text(name))
        };
        div()
            .flex_none()
            .w_full()
            .pt(px(20.))
            .px(px(24.))
            .pb(px(8.))
            .flex()
            .justify_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(370.))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(step(0, "setup-step-machines"))
                    .child(div().flex_1().h(px(1.)).bg(if now > 0 {
                        Hsla::from(FOREGROUND())
                    } else {
                        border().into()
                    }))
                    .child(step(1, "setup-step-software")),
            )
    }

    /// A page with the steps over it, where there are any, and its buttons under it: what is between scrolls.
    pub(super) fn stepped(&self, width: f32, page: Div, under: Div) -> AnyElement {
        let in_width = move |b: Div| b.w_full().max_w(px(width)).mx_auto().px(px(24.));
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(!self.quick.is_shown(), |b| b.child(self.steps()))
            .child(
                div()
                    .id("setup-page")
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    .track_scroll(&self.scroll)
                    .child(in_width(page).pt(px(32.)).pb(px(48.))),
            )
            .child(
                div().flex_none().border_t_1().border_color(border()).child(
                    in_width(under)
                        .min_h(px(68.))
                        .py(px(14.))
                        .flex()
                        .items_center()
                        .gap(px(8.)),
                ),
            )
            .into_any_element()
    }

    fn machine_row(&self, machine: &Machine, last: bool, cx: &Context<Self>) -> Div {
        let id = machine.id;
        let place = &machine.place;
        let check = div()
            .size(px(18.))
            .mr(px(4.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .border_1()
            .border_color(if machine.added {
                Hsla::from(PRIMARY())
            } else {
                border_hover().into()
            })
            .when(machine.added, |b| {
                b.bg(PRIMARY()).child(icon("check", 14., PRIMARY_FG()))
            });
        let os: SharedString = match place.os.as_str() {
            "" => i18n::text("setup-os-unknown").into(),
            os => os.to_owned().into(),
        };
        let row = div()
            .debug_selector(move || format!("setup-machine-{id}"))
            .id(("setup-machine", id))
            .flex_1()
            .min_w_0()
            .min_h(px(62.))
            .pl(px(20.))
            .pr(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .cursor_pointer()
            .child(check)
            .child(
                div()
                    .id(("setup-machine-os", id))
                    .mr(px(4.))
                    .flex_none()
                    .tooltip(tooltip::text(os))
                    .child(art::system_mark(&place.os, 22.)),
            )
            .child(named(place.shown(), &place.address()))
            .when(self.connects(id), |b| {
                b.child(going(("setup-joins", id), i18n::text("setup-connecting")))
            });
        let edit = div()
            .debug_selector(move || format!("setup-edit-{id}"))
            .id(("setup-edit", id))
            .size(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_MD))
            .cursor_pointer()
            .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
            .tooltip(tooltip::text(i18n::text("setup-edit")))
            .child(icon("dots-vertical", 16., MUTED_FG()));
        let line = div()
            .flex()
            .items_center()
            .pr(px(10.))
            .child(self.pressed(format!("machine-{id}"), row, true, cx, move |this, cx| {
                this.flip_machine(id, cx);
            }))
            .child(self.pressed(format!("edit-{id}"), edit, true, cx, move |this, cx| {
                this.open_edit(id, cx)
            }));
        div()
            .when(!last, |b| b.border_b_1().border_color(border()))
            .child(line)
            .when(self.lost.contains(&id), |b| {
                b.child(
                    div()
                        .pl(px(92.))
                        .pr(px(20.))
                        .pb(px(18.))
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(12.))
                        .child(wrong(unreachable_ssh(&place.host)))
                        .child(self.small_button(
                            format!("setup-again-{id}"),
                            i18n::text("common-retry"),
                            true,
                            cx,
                            move |this, cx| this.flip_machine(id, cx),
                        )),
                )
            })
    }

    fn machines_page(&self, cx: &Context<Self>) -> AnyElement {
        let machines: Vec<_> = self.machines.shown().collect();
        let count = machines.len();
        let list = if count == 0 {
            div()
                .p(px(20.))
                .text_size(px(14.))
                .text_color(MUTED_FG())
                .child(i18n::text("setup-machines-none"))
        } else {
            let rows = machines.into_iter().enumerate();
            div().children(rows.map(|(i, machine)| self.machine_row(machine, i + 1 == count, cx)))
        };
        let add = self.pressed(
            "setup-machine-add",
            add_face("setup-machine-add"),
            true,
            cx,
            |this, cx| {
                this.open_add(false, cx);
            },
        );
        let page = title("setup-machines-title", Some("setup-machines-note"))
            .child(
                list.mt(px(24.))
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .bg(SURFACE()),
            )
            .child(div().mt(px(16.)).ml(px(-13.)).flex().child(add));
        let under = div()
            .child(div().ml(px(-19.)).child(self.button(
                "setup-back-to-choose",
                Look::Ghost,
                i18n::text("common-back"),
                true,
                cx,
                |this, cx| {
                    if this.from_app {
                        this.back_to_app(cx);
                    } else {
                        this.go(Page::Choose, cx);
                    }
                },
            )))
            .child(div().flex_1())
            .child(self.button(
                "setup-next",
                Look::Primary,
                i18n::text("setup-next"),
                self.machines.any_added(),
                cx,
                Self::confirm,
            ));
        self.stepped(LIST_WIDTH, page, under)
    }
}

/// 「＋ マシンを追加する」.
fn add_face(id: &'static str) -> impl StatefulInteractiveElement + Styled + IntoElement + 'static {
    let label = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon("plus", 16., MUTED_FG()))
        .child(i18n::text("setup-machine-add"))
        .into_any_element();
    hovered(face(id.into(), Look::Ghost, true, label).px(px(12.)), Look::Ghost, true)
}

/// A machine's name over its address.
pub(super) fn named(name: &str, address: &str) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .py(px(11.))
        .child(
            div()
                .truncate()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .child(name.to_owned()),
        )
        .child(
            div()
                .truncate()
                .font_family(MONO)
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(MUTED_FG())
                .child(address.to_owned()),
        )
}

// The software.
impl Setup {
    /// What the button of a product's card does, as it says it.
    fn act_label(&self, product: Product, card: Card) -> &'static str {
        match card {
            Card::Login if product == Product::Git => "setup-git-set",
            Card::Login => "setup-login",
            _ if self.software.lacks(product).len() > 1 => "setup-install-all",
            _ => "setup-install",
        }
    }

    fn acts(&self, product: Product, card: Card, cx: &Context<Self>) -> AnyElement {
        let id = product.id();
        let label = i18n::text(self.act_label(product, card));
        let act = move |this: &mut Self, cx: &mut Context<Self>| this.act(product, None, cx);
        let base = |id: String, label: AnyElement| {
            face(id.into(), Look::Outline, true, label)
                .h(px(36.))
                .px(px(6.))
                .rounded(px(RADIUS_MD))
                .text_size(px(13.))
        };
        if self.software.on(product).count() < 2 {
            let id = format!("setup-act-{id}");
            if self.quick.is_shown() {
                return self.small_button(id, label, true, cx, act);
            }
            let sole = base(id.clone(), label.into_any_element()).w(px(ACT_WIDTH));
            return self.pressed(id, hovered(sole, Look::Outline, true), true, cx, act);
        }
        let more = format!("setup-more-{id}");
        let main = format!("setup-act-{id}");
        let whole = base(main.clone(), label.into_any_element())
            .w(px(ACT_WIDTH - ACT_MORE + 1.))
            .rounded_r_none();
        let opens = base(more.clone(), icon("chevron-down", 14., FOREGROUND()).into_any_element())
            .w(px(ACT_MORE))
            .ml(px(-1.))
            .rounded_l_none()
            .tooltip(tooltip::text(i18n::text_with(
                "setup-choose-machine",
                [("product", product.name().into())],
            )));
        let menu = (self.menu == Some(product)).then(|| {
            // In the middle under an agent's button, and as far as the end of the line under the others'.
            let beside = (ACT_WIDTH - MENU_WIDTH) / if product.is_agent() { 2. } else { 1. };
            div().absolute().top(px(40.)).left(px(beside)).child(deferred(
                anchored()
                    .snap_to_window_with_margin(px(8.))
                    .child(self.machine_menu(product, cx)),
            ))
        });
        div()
            .relative()
            .w(px(ACT_WIDTH))
            .flex()
            .child(self.pressed(main, hovered(whole, Look::Outline, true), true, cx, act))
            .child(
                self.pressed(more, hovered(opens, Look::Outline, true), true, cx, move |this, cx| {
                    this.menu = (this.menu != Some(product)).then_some(product);
                    cx.notify();
                }),
            )
            .children(menu)
            .into_any_element()
    }

    fn machine_menu(&self, product: Product, cx: &Context<Self>) -> Stateful<Div> {
        let rows = self.software.on(product).map(|(id, name, at)| {
            let does = match at {
                At::Missing => Some("setup-do-install"),
                At::Login if product == Product::Git => Some("setup-do-git"),
                At::Login => Some("setup-do-login"),
                _ => None,
            };
            let state = match at {
                At::Done if product == Product::Git => Some("setup-git-done"),
                At::Done => Some("setup-logged-in"),
                At::Failed(_) | At::Manual(_) => Some("setup-failed"),
                At::Running => Some("setup-installing"),
                At::Waiting => Some("setup-waiting"),
                At::Missing | At::Login => None,
            };
            let label: SharedString = match does {
                Some(does) => i18n::text_with(does, [("machine", name.into())]).into(),
                None => name.to_owned().into(),
            };
            let os = (self.machines.get(id)).map_or("", |machine| machine.place.os.as_str());
            let key = format!("setup-menu-{}-{id}", product.id());
            let row = div()
                .debug_selector({
                    let key = key.clone();
                    move || key
                })
                .id(SharedString::from(key.clone()))
                .h(px(44.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(12.))
                .rounded(px(RADIUS_MD))
                .when(does.is_none(), |b| b.opacity(0.5))
                .when(does.is_some(), |b| b.cursor_pointer())
                .hover_colors(HoverColors::default().bg(
                    alpha(SURFACE_HOVER(), 0),
                    alpha(SURFACE_HOVER(), if does.is_some() { 0xff } else { 0 }),
                ))
                .child(art::system_mark(os, 18.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(label),
                )
                .children(state.map(|state| {
                    div()
                        .flex_none()
                        .text_size(px(12.))
                        .text_color(MUTED_FG())
                        .child(i18n::text(state))
                }));
            self.pressed(key, row, does.is_some(), cx, move |this, cx| {
                this.act(product, Some(id), cx)
            })
        });
        div()
            .id("setup-menu")
            .occlude()
            .w(px(MENU_WIDTH))
            .p(px(4.))
            .rounded(px(12.))
            .border_1()
            .border_color(border_hover())
            .bg(SURFACE_RAISED())
            .shadow(TwShadow::Xl.layers())
            .children(rows)
            .on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                // The button that opened it closes it itself.
                let more = this.stops.stop(format!("setup-more-{}", product.id()), cx);
                if !more.bounds().contains(&event.position) {
                    this.menu = None;
                    cx.notify();
                }
            }))
    }

    /// The card of a product: its mark, its name, and its button or how far it is.
    fn product_card(&self, product: Product, cx: &Context<Self>) -> Div {
        let card = self.software.card(product);
        let id = product.id();
        let agent = product.is_agent();
        let state = |text: &str| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(i18n::text(text))
        };
        let body = match card {
            Card::Failed if self.quick.is_shown() => {
                let again = i18n::text("common-retry");
                self.small_button(format!("setup-again-{id}"), again, true, cx, move |this, cx| {
                    this.act_again(product, cx);
                })
            }
            Card::Failed => {
                let key = format!("setup-again-{id}");
                let again = face(
                    key.clone().into(),
                    Look::Outline,
                    true,
                    i18n::text("common-retry").into_any_element(),
                )
                .h(px(36.))
                .w(px(ACT_WIDTH))
                .rounded(px(RADIUS_MD))
                .text_size(px(13.));
                self.pressed(key, hovered(again, Look::Outline, true), true, cx, move |this, cx| {
                    this.act_again(product, cx);
                })
            }
            Card::Login | Card::Missing => self.acts(product, card, cx),
            Card::Running => going(
                SharedString::from(format!("setup-goes-{id}")),
                i18n::text("setup-installing"),
            )
            .into_any_element(),
            Card::Waiting => state("setup-waiting").into_any_element(),
            Card::Done => {
                let done = if product == Product::Git {
                    "setup-git-done"
                } else {
                    "setup-logged-in"
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icon("check", 14., MUTED_FG()))
                    .child(state(done))
                    .into_any_element()
            }
        };
        // Where only some of the machines are on their way, or left.
        let running: Vec<&str> = (self.software.on(product))
            .filter(|(_, _, at)| *at == At::Running)
            .map(|(_, name, _)| name)
            .collect();
        let (left, all) = (self.software.lacks(product).len(), self.software.on(product).count());
        let some = match card {
            Card::Login | Card::Missing if !running.is_empty() => Some(i18n::text_with(
                "setup-installing-on",
                [("machines", i18n::listed(running).into())],
            )),
            Card::Login | Card::Missing if left > 0 && left < all => {
                Some(i18n::text_with("setup-left", [("count", left.into())]))
            }
            _ => None,
        };
        let name = div()
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .child(product.name());
        let frame = div()
            .debug_selector(move || format!("setup-card-{id}"))
            .min_w_0()
            .flex()
            .items_center()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(SURFACE());
        let under = some.map(|some| {
            div()
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(MUTED_FG())
                .child(some)
        });
        if agent {
            return frame
                .flex_col()
                .pt(px(24.))
                .px(px(8.))
                .pb(px(20.))
                .child(art::product_mark(product, 56.))
                .child(name.mt(px(16.)))
                .child(
                    div()
                        .mt(px(12.))
                        .min_h(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(body),
                )
                .children(under.map(|under| under.mt(px(8.)).text_center()));
        }
        frame
            .py(px(20.))
            .px(px(18.))
            .gap(px(12.))
            .child(art::product_mark(product, 40.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().flex().items_baseline().gap(px(8.)).child(name).when(
                        product == Product::GitHub || self.quick.is_shown(),
                        |b| {
                            b.child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(20.))
                                    .text_color(MUTED_FG())
                                    .child(i18n::text("setup-optional")),
                            )
                        },
                    ))
                    .children(under.map(|under| under.mt(px(2.)))),
            )
            .child(div().flex_none().min_h(px(36.)).flex().items_center().child(body))
    }

    /// What failed of the products, and the commands the person is to run first.
    fn product_troubles(&self) -> Vec<Div> {
        let mut troubles = Vec::new();
        for product in Product::ALL {
            for (_, machine, at) in self.software.on(product) {
                match at {
                    At::Failed(why) => troubles.push(wrong(not_installed(product.name(), machine, &why)).text_center()),
                    At::Manual(command) => troubles.push(at_terminal(machine, &[&command]).items_center()),
                    _ => {}
                }
            }
        }
        troubles
    }

    /// How the installation of Gasho itself is, at the left of the bottom.
    fn core_state(&self, cx: &Context<Self>) -> Div {
        let Some(install) = self.install.as_ref().filter(|install| !install.is_done()) else {
            return div().flex_1();
        };
        let failed = core_troubles(install);
        let runs = (install.jobs().iter()).any(|job| job.state == State::Running);
        let state = div().flex_1().min_w_0().flex().items_center().gap(px(12.));
        if failed.is_empty() {
            return state.child(going("setup-core-goes", i18n::text("setup-core-installing")));
        }
        state
            .child(div().min_w_0().children(failed.into_iter().map(wrong)))
            .child(self.small_button(
                "setup-core-again",
                i18n::text("common-retry"),
                !runs,
                cx,
                Self::install_again,
            ))
    }

    fn software_page(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let width = f32::from(window.viewport_size().width);
        let (agents, tools) = match width {
            860.0.. => (4, 2),
            480.0.. => (2, 1),
            _ => (1, 1),
        };
        let note = (!self.software.has_agent()).then_some("setup-software-none");
        let page = self.software_cards(title("setup-software-title", note), (agents, tools), cx);
        let leave = self.may_leave().then(|| {
            div().ml(px(-19.)).child(self.button(
                "setup-leave",
                Look::Ghost,
                i18n::text("common-back"),
                true,
                cx,
                Self::back_to_app,
            ))
        });
        let under = div()
            .children(leave)
            .child(self.core_state(cx))
            .child(self.open_button(cx));
        self.stepped(WIDE, page, under)
    }

    /// 「Gasho を開く」.
    pub(super) fn open_button(&self, cx: &Context<Self>) -> AnyElement {
        self.button(
            "setup-open",
            Look::Primary,
            i18n::text("setup-open"),
            self.may_open(),
            cx,
            Self::open_gasho,
        )
    }

    /// The cards of the software under `title`, in so many columns of agents and of the others, and what failed of it.
    pub(super) fn software_cards(&self, title: Div, (agents, tools): (u16, u16), cx: &Context<Self>) -> Div {
        let cards = |products: Vec<Product>, columns: u16| {
            div()
                .mt(px(12.))
                .grid()
                .grid_cols(columns)
                .gap(px(12.))
                .children(products.into_iter().map(|product| self.product_card(product, cx)))
        };
        let (of_agents, others) = Product::ALL.into_iter().partition(|product| product.is_agent());
        title
            .child(cards(of_agents, agents).mt(px(24.)))
            .child(cards(others, tools))
            .children(self.product_troubles().into_iter().map(|trouble| trouble.mt(px(12.))))
    }
}

/// What of Gasho itself failed, each with why. What kept this app from the relay is said once, and not again of the
/// machines it kept from it too.
pub(super) fn core_troubles(install: &Install) -> Vec<String> {
    let of_app = (install.failed()).find_map(|(job, why)| (job.part == Part::App).then_some(why));
    (install.failed())
        .map(|(job, why)| {
            let part = match job.part {
                Part::Relay => i18n::text("setup-relay"),
                Part::Daemon => "Daemon".into(),
                // Why says it whole: where it was to register.
                Part::App => return why.to_owned(),
            };
            let why = if of_app == Some(why) { "" } else { why };
            not_installed(&part, install.name(job.machine), why)
        })
        .collect()
}

/// That `what` was not installed on `machine`, with why as the machine said it.
pub(in crate::ui) fn not_installed(what: &str, machine: &str, why: &str) -> String {
    let args = [("product", what.into()), ("machine", machine.into())];
    let text = i18n::text_with("setup-not-installed", args);
    match why.trim() {
        "" => text,
        why => format!("{text}\n{why}"),
    }
}

/// What the person is to run at the terminal of `machine`.
pub(in crate::ui) fn at_terminal(machine: &str, commands: &[&str]) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .text_size(px(13.))
        .line_height(relative(1.7))
        .child(
            div()
                .text_color(MUTED_FG())
                .child(i18n::text_with("setup-terminal-run", [("machine", machine.into())])),
        )
        .children(commands.iter().map(|command| {
            div()
                .max_w_full()
                .px(px(12.))
                .py(px(8.))
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .font_family(MONO)
                .text_size(px(12.5))
                .child((*command).to_owned())
        }))
}

impl Render for Setup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_dialog(window, cx);
        if self.over.is_some() {
            return div().size_full().child(self.host.clone());
        }
        // The keys are the setup's, whatever the screen under it had them in.
        if !self.host.read(cx).is_open() && !self.focus.contains_focused(window, cx) {
            window.focus(&self.focus, cx);
        }
        let page = self.own_page(window, cx).unwrap_or_else(|| match self.page {
            Page::Welcome => self.welcome(cx),
            Page::Choose => self.choose(cx),
            Page::Machines => self.machines_page(cx),
            Page::Software => self.software_page(window, cx),
        });
        div()
            .debug_selector(|| "setup".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            // A press beside the controls takes the keys from them, as a page does.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| window.focus(&this.focus, cx)),
            )
            .relative()
            .size_full()
            .bg(BACKGROUND())
            .text_color(FOREGROUND())
            .child(page)
            .child(self.host.clone())
    }
}

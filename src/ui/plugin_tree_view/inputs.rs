// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a plugin's view the person presses, opens and types in.

use std::rc::Rc;

use gasho_gpui::plugin_tree::{Align, FieldKind, MenuEntry, Part, Press, SelectOption};
use gpui::{AnyElement, App, BoxShadow, Div, Pixels, Stateful, div, point, prelude::*, px};

use super::super::anim::{self, HoverColorsExt};
use super::super::detail::place;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{BUTTON_KEYS, LINK_KEYS};
use super::super::theme::*;
use super::super::tooltip;
use super::choices::{Choice, Opens};
use super::layout::filling;
use super::{
    Act, ButtonStyle, Drawing, NodeId, field_stop, framed, hugged, icon_color, mark_color, marked_button, plugin_icon,
    press_key, small_button,
};

/// What the list of a select shows, and the value each of its lines picks: the options of a group are under its name.
fn select_choices(options: &[SelectOption], value: &str) -> (Vec<Choice>, Rc<[Option<String>]>) {
    let mut choices = Vec::new();
    let mut values = Vec::new();
    let mut group = None;
    for option in options {
        if option.group != group {
            group = option.group.clone();
            if let Some(name) = &group {
                choices.push(Choice::Heading(name.clone()));
                values.push(None);
            }
        }
        choices.push(Choice::Item {
            label: option.label.clone(),
            hint: option.hint.clone(),
            icon: None,
            danger: false,
            enabled: !option.disabled,
            picked: option.value == value,
        });
        values.push(Some(option.value.clone()));
    }
    (choices, values.into())
}

/// A button that is on.
fn turned_on<E: Styled>(button: E, style: ButtonStyle) -> E {
    match style {
        // `ring-2 ring-ring/50`.
        ButtonStyle::Primary => button.shadow(vec![BoxShadow {
            color: alpha(RING(), 0x80).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(2.),
            inset: false,
        }]),
        ButtonStyle::Secondary => button.bg(SURFACE_RAISED()).border_color(border_hover()),
        ButtonStyle::Ghost => button.bg(SECONDARY()),
        ButtonStyle::Danger => button.bg(soft(rgb(RED_400))),
    }
}

/// `control` under its `label`.
fn labelled(label: &str, control: impl IntoElement) -> Div {
    div()
        .min_w_0()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .when(!label.is_empty(), |b| {
            b.child(div().tw_text_xs().text_color(MUTED_FG()).child(label.to_owned()))
        })
        .child(control)
}

/// How high a button is: in revision 2, as high as one with a border, or as the field it is beside.
const EVEN: f32 = 30.;
pub(super) const BESIDE: f32 = 34.;
/// How narrow a field beside its form's buttons gets, before they go under it.
const FIELD_LEAST: f32 = 160.;

impl Drawing {
    /// The least height of the button of the node `id`.
    fn button_height(&self, id: NodeId) -> Pixels {
        let beside = || {
            let holder = self.tree.holding(id).next()?;
            self.tree.only_field(holder)
        };
        px(match self.tree.revision {
            ..2 => 28.,
            _ if beside().is_some() => BESIDE,
            _ => EVEN,
        })
    }

    /// The icon of `named` for a button of `style`, or a spinner in its place while it waits.
    fn mark(&self, what: &str, id: NodeId, named: Option<&str>, style: ButtonStyle, waits: bool) -> Option<AnyElement> {
        if waits {
            let spin = anim::spinner(
                self.id(&format!("{what}-spin"), id),
                "loader-circle",
                14.,
                mark_color(style),
            );
            return Some(place(spin, Some(&self.kept.moving)));
        }
        plugin_icon(self.icon_name(named?), 14., mark_color(style))
    }

    /// What the button of a press is marked with: a spinner once it has waited for a while, and that it was copied a
    /// moment ago, in the place of its icon.
    fn press_mark(&self, id: NodeId, named: Option<&str>, style: ButtonStyle, busy: bool) -> Option<AnyElement> {
        if !busy && self.kept.copied.borrow().as_deref() == Some(press_key(self.tree.state_key(id)).as_str()) {
            return Some(icon("check", 14., mark_color(style)).into_any_element());
        }
        self.mark(
            "button",
            id,
            named,
            style,
            busy || self.slow.contains(self.tree.state_key(id)),
        )
    }

    /// What is under a control: what is wrong with it, or else its hint.
    fn under(&self, hint: Option<&str>, wrong: Option<&str>) -> Option<Div> {
        let (says, color) = match (wrong, hint) {
            (Some(wrong), _) => (wrong, rgb(RED_400)),
            (None, Some(hint)) => (hint, MUTED_FG()),
            (None, None) => return None,
        };
        Some(div().min_w_0().tw_text_xs().text_color(color).child(says.to_owned()))
    }

    /// The buttons of the form `id`, and what is beside them.
    fn form_buttons(self: &Rc<Self>, id: NodeId, cx: &App) -> Vec<AnyElement> {
        let Part::Form {
            submits,
            trailing,
            busy,
            ..
        } = &self.tree.nodes[id].part
        else {
            return Vec::new();
        };
        let slow = *busy || self.slow.contains(self.tree.state_key(id));
        let height = match self.tree.only_field(id) {
            Some(_) => BESIDE,
            None if self.tree.revision >= 2 => EVEN,
            None => 28.,
        };
        let submits = submits.iter().enumerate().map(|(at, submit)| {
            let what = format!("submit{at}");
            let usable = self.tree.submit_of(id, at).is_some();
            let button = marked_button(
                self.id(&what, id),
                submit.label.clone(),
                self.mark(&what, id, submit.icon.as_deref(), submit.style, slow),
                submit.style,
                usable && !self.waits(id),
            )
            .min_h(px(height));
            if usable {
                self.sends(button, (&what, id), move || Act::Submit(id, at), cx)
            } else {
                button.into_any_element()
            }
        });
        submits.chain(self.children(trailing, cx)).collect()
    }

    pub(super) fn input_part(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        match part {
            Part::Button {
                label,
                press,
                style,
                icon,
                tooltip,
                badge,
                pressed,
                busy,
                disabled,
                ..
            } => {
                let waits = self.waits(id) && matches!(press, Press::Action(_));
                let nowhere = matches!(press, Press::Open(target) if !target.leads());
                let off = *disabled || *busy || nowhere;
                let says = tooltip.clone().or_else(|| icon.clone().filter(|_| label.is_empty()));
                // One of a name this app has no icon for says what it is, in words.
                let drawn =
                    (icon.as_deref()).is_some_and(|name| plugin_icon(self.icon_name(name), 14., MUTED_FG()).is_some());
                let words = if label.is_empty() && !drawn {
                    says.clone().unwrap_or_default()
                } else {
                    label.clone()
                };
                let mark = self.press_mark(id, icon.as_deref(), *style, *busy);
                let button = marked_button(self.id("button", id), words, mark, *style, !off && !waits)
                    .min_h(self.button_height(id))
                    .when(*pressed == Some(true), |b| turned_on(b, *style))
                    .children(badge.as_ref().filter(|badge| !badge.is_empty()).map(|badge| {
                        div()
                            .flex_none()
                            .px(px(4.))
                            .rounded(px(RADIUS_SM))
                            .bg(alpha(FOREGROUND(), 0x1a))
                            .text_size(px(10.))
                            .child(badge.clone())
                    }))
                    .when_some(says, |b, says| b.tooltip(tooltip::text(says)));
                let button = if off && tooltip.is_some() && !nowhere {
                    // It says why it is not pressed: the keys come to it too.
                    self.keyed(button, ("button", id), BUTTON_KEYS, None::<fn() -> Act>, cx)
                } else if off {
                    button.into_any_element()
                } else if matches!(press, Press::Action(_)) {
                    self.sends(button, ("button", id), move || Act::Press(id, None), cx)
                } else {
                    self.changes(button, ("button", id), move || Act::Press(id, None), cx)
                };
                hugged(button).into_any_element()
            }
            Part::Link { label, icon, press } => {
                let mark = (icon.as_deref()).and_then(|name| plugin_icon(self.icon_name(name), 14., FOREGROUND()));
                let words = |b: Stateful<Div>| {
                    b.when(mark.is_some(), |b| b.flex().items_center().gap(px(4.)))
                        .children(mark)
                        .child(label.clone())
                };
                if let Press::Open(target) = press
                    && !target.leads()
                {
                    // Nowhere this app goes.
                    return words(div().id(self.id("link", id)))
                        .tw_text_sm()
                        .text_color(FOREGROUND())
                        .into_any_element();
                }
                let waits = self.waits(id) && matches!(press, Press::Action(_));
                let link = words(div().id(self.id("link", id)))
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .underline()
                    .when_else(waits, |b| b.opacity(0.5), |b| b.cursor_pointer());
                let act = (!waits).then_some(move || Act::Press(id, None));
                let link = self.keyed(link, ("link", id), LINK_KEYS, act, cx);
                let copied = self.kept.copied.borrow().as_deref() == Some(press_key(self.tree.state_key(id)).as_str());
                hugged(link)
                    .when(copied, |b| {
                        b.child(div().tw_text_xs().text_color(MUTED_FG()).child("コピーしました"))
                    })
                    .into_any_element()
            }
            Part::Menu {
                label,
                icon,
                style,
                tooltip,
                disabled,
                entries,
            } => {
                let usable = !*disabled && !self.waits(id);
                let drawn =
                    (icon.as_deref().map(|name| self.icon_name(name))).or(label.is_empty().then_some("ellipsis"));
                let says = (tooltip.clone()).or_else(|| label.is_empty().then(|| "メニュー".to_owned()));
                let button = small_button(self.id("menu", id), label.clone(), drawn, *style, usable)
                    .min_h(self.button_height(id))
                    .when_some(says, |b, says| b.tooltip(tooltip::text(says)));
                let choices = (entries.iter())
                    .map(|entry| match entry {
                        MenuEntry::Item(item) => Choice::Item {
                            label: item.label.clone(),
                            hint: item.hint.clone(),
                            icon: item.icon.clone(),
                            danger: item.danger,
                            enabled: !item.disabled,
                            picked: item.checked == Some(true),
                        },
                        MenuEntry::Heading(text) => Choice::Heading(text.clone()),
                        MenuEntry::Text(text, tone) => Choice::Text(text.clone(), *tone),
                        MenuEntry::Divider => Choice::Divider,
                    })
                    .collect();
                let opens = Opens {
                    what: "menu",
                    node: id,
                    choices,
                    at_end: true,
                    usable,
                };
                let menu = self.opens(button, opens, move |i| Act::Press(id, Some(i)), cx);
                hugged(menu).into_any_element()
            }
            Part::Tabs { tabs, .. } => {
                let shown = self.state.tab(&self.tree, id);
                let child = (tabs.iter().find(|t| Some(&t.id) == shown.as_ref())).and_then(|t| t.child);
                let heads = tabs.iter().enumerate().map(|(i, tab)| {
                    let on = Some(&tab.id) == shown.as_ref();
                    let picks = tab.id.clone();
                    let what = format!("tab{i}");
                    let head = div()
                        .id(self.id(&what, id))
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(10.))
                        .py(px(6.))
                        .tw_text_xs()
                        .cursor_pointer()
                        .border_b_2()
                        .border_color(if on { FOREGROUND() } else { alpha(FOREGROUND(), 0) })
                        .text_color(if on { FOREGROUND() } else { MUTED_FG() })
                        .hover_now(|s| s.text_color(FOREGROUND()))
                        .children(
                            (tab.icon.as_ref())
                                .and_then(|icon| plugin_icon(self.icon_name(&icon.name), 14., icon_color(icon.tone))),
                        )
                        .child(tab.label.clone())
                        .children(tab.badge.clone().map(|badge| {
                            div()
                                .px(px(4.))
                                .rounded(px(RADIUS_SM))
                                .bg(SURFACE_RAISED())
                                .text_size(px(10.))
                                .child(badge)
                        }));
                    self.changes(head, (&what, id), move || Act::PickTab(id, picks.clone()), cx)
                });
                let tall = self.tall(id);
                let shown = child.map(|child| {
                    if !tall || self.tall(child) {
                        return self.node(child, cx);
                    }
                    let scroll = self.kept.scroll_of(self.tree.state_key(id), 0);
                    filling(div().id(self.id("tab", id)), true)
                        .w_full()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .child(self.node(child, cx))
                        .scrollbars()
                        .handle(&scroll)
                        .into_any_element()
                });
                filling(div(), tall)
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_wrap()
                            .gap(px(2.))
                            .border_b_1()
                            .border_color(border())
                            .children(heads),
                    )
                    .children(shown)
                    .into_any_element()
            }
            Part::Disclosure {
                summary,
                icon: named,
                image,
                trailing,
                children,
                ..
            } => {
                let open = self.state.is_open(&self.tree, id);
                let heading = div()
                    .id(self.id("disclosure", id))
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .hover_now(|s| s.text_color(FOREGROUND()))
                    .child(icon(
                        if open { "chevron-down" } else { "chevron-right" },
                        14.,
                        MUTED_FG(),
                    ))
                    .children(
                        (named.as_ref())
                            .and_then(|named| plugin_icon(self.icon_name(&named.name), 14., icon_color(named.tone))),
                    )
                    .children(self.small_picture(image.as_deref(), 14.))
                    .child(div().min_w_0().child(summary.clone()));
                div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(self.changes(heading, ("disclosure", id), move || Act::Toggle(id), cx))
                            .when(!trailing.is_empty(), |b| b.child(self.at_the_end(trailing, cx))),
                    )
                    .when(open, |b| {
                        b.child(
                            div()
                                .min_w_0()
                                .pl(px(18.))
                                .child(self.column(id, children, 4., Align::Stretch, cx)),
                        )
                    })
                    .into_any_element()
            }
            Part::Form { children, .. } => {
                let form = div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(self.column(id, children, 8., Align::Stretch, cx));
                if self.tree.only_field(id).is_some() {
                    return form.into_any_element();
                }
                let buttons = self.form_buttons(id, cx);
                form.when(!buttons.is_empty(), |form| {
                    form.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(if self.tree.revision >= 2 { 6. } else { 8. }))
                            .children(buttons),
                    )
                })
                .into_any_element()
            }
            Part::Field {
                label,
                kind,
                hint,
                error,
                disabled,
                ..
            } => {
                let key = self.tree.state_key(id);
                let Some(input) = self.kept.inputs.borrow().get(key).cloned() else {
                    return div().into_any_element();
                };
                let problem = self.kept.problems.borrow().get(key).cloned();
                let wrong = problem.as_ref().or(error.as_ref());
                let form = (self.tree.holding(id).next()).filter(|&form| self.tree.only_field(form) == Some(id));
                let stop = self.kept.stops.stop(field_stop(key), cx);
                let control = stop
                    .drawn(framed().id(self.id("field", id)))
                    .py(px(6.))
                    .bg(BACKGROUND())
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(matches!(kind, FieldKind::Multiline), |b| b.min_h(px(74.)).items_start())
                    .when(matches!(kind, FieldKind::Search), |b| {
                        b.child(icon("search", 14., MUTED_FG()))
                    })
                    .child(div().flex_1().min_w_0().child(input))
                    .when(wrong.is_some(), |b| b.border_color(alpha(rgb(RED_500), 0x99)))
                    .when(*disabled, |b| b.opacity(0.5))
                    .when(form.is_some(), |b| {
                        b.h(px(BESIDE)).min_w_0().flex_grow_1().flex_basis(px(FIELD_LEAST))
                    });
                let control = match form {
                    Some(form) => div()
                        .min_w_0()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(6.))
                        .child(control)
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.))
                                .children(self.form_buttons(form, cx)),
                        )
                        .into_any_element(),
                    None => control.into_any_element(),
                };
                labelled(label, control)
                    .children(self.under(hint.as_deref(), wrong.map(String::as_str)))
                    .into_any_element()
            }
            Part::Select {
                label,
                options,
                hint,
                error,
                disabled,
                ..
            } => {
                let value = self.state.text(&self.tree, id);
                let newer = self.tree.revision >= 2;
                // A value none of the options has shows none, as it is: in revision 2, that there is one to pick.
                let shown = options.iter().find(|option| option.value == value);
                let says = match shown {
                    Some(option) => match option.hint.as_ref().filter(|_| newer) {
                        Some(hint) => format!("{}（{hint}）", option.label),
                        None => option.label.clone(),
                    },
                    None if newer => "選んでください".to_owned(),
                    None => String::new(),
                };
                let in_row = (self.tree.holding(id).next())
                    .is_some_and(|at| newer && matches!(self.tree.nodes[at].part, Part::Stack { row: true, .. }));
                let control = framed()
                    .id(self.id("select", id))
                    .py(px(6.))
                    .bg(BACKGROUND())
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .tw_text_sm()
                    .text_color(if shown.is_some() { FOREGROUND() } else { MUTED_FG() })
                    .when(error.is_some(), |b| b.border_color(alpha(rgb(RED_500), 0x99)))
                    .when_else(*disabled, |b| b.opacity(0.5), |b| b.cursor_pointer())
                    .child(div().flex_1().min_w_0().min_h(px(20.)).truncate().child(says))
                    .child(icon("chevron-down", 14., MUTED_FG()));
                let (choices, values) = select_choices(options, &value);
                let opens = Opens {
                    what: "select",
                    node: id,
                    choices,
                    at_end: false,
                    usable: !options.is_empty() && !*disabled,
                };
                let pick = move |i: usize| match values.get(i) {
                    Some(Some(value)) => Act::Pick(id, value.clone()),
                    _ => Act::CloseList,
                };
                labelled(if in_row { "" } else { label }, self.opens(control, opens, pick, cx))
                    .children(self.under(hint.as_deref(), error.as_deref()))
                    .into_any_element()
            }
            Part::Checkbox {
                label,
                switch,
                hint,
                disabled,
                ..
            } => {
                let checked = self.state.checked(&self.tree, id);
                let mark = if *switch {
                    super::super::theme::switch(self.id("switch", id), checked, true).into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(16.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(if checked { PRIMARY() } else { input_border() })
                        .when(checked, |b| b.bg(PRIMARY()).child(icon("check", 12., PRIMARY_FG())))
                        .into_any_element()
                };
                let checkbox = div()
                    .id(self.id("checkbox", id))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .child(mark)
                    .child(
                        div()
                            .min_w_0()
                            .child(label.clone())
                            .children(self.under(hint.as_deref(), None)),
                    )
                    .when(hint.is_some(), |b| b.items_start());
                if *disabled {
                    return checkbox.opacity(0.5).into_any_element();
                }
                self.changes(checkbox.cursor_pointer(), ("checkbox", id), move || Act::Check(id), cx)
            }
            _ => div().into_any_element(),
        }
    }
}

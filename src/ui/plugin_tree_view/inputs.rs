// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a plugin's view the person presses, opens and types in.

use std::rc::Rc;

use gasho_gpui::plugin_tree::{Align, FieldKind, MenuEntry, Part, Press};
use gpui::{AnyElement, App, Div, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::LINK_KEYS;
use super::super::theme::*;
use super::super::tooltip;
use super::choices::{Choice, Opens};
use super::layout::filling;
use super::{Act, Drawing, NodeId, field_stop, framed, hugged, icon_color, plugin_icon, small_button};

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

impl Drawing {
    pub(super) fn input_part(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        match part {
            Part::Button {
                label,
                press,
                style,
                icon,
                tooltip,
                disabled,
                ..
            } => {
                let waits = self.waits(id) && matches!(press, Press::Action(_));
                let says = tooltip.clone().or_else(|| icon.clone().filter(|_| label.is_empty()));
                let button = small_button(
                    self.id("button", id),
                    label.clone(),
                    icon.as_deref().map(|name| self.icon_name(name)),
                    *style,
                    !*disabled && !waits,
                )
                .when_some(says, |b, says| b.tooltip(tooltip::text(says)));
                let button = if *disabled {
                    button.into_any_element()
                } else if matches!(press, Press::Action(_)) {
                    self.sends(button, ("button", id), move || Act::Press(id, None), cx)
                } else {
                    self.changes(button, ("button", id), move || Act::Press(id, None), cx)
                };
                hugged(button).into_any_element()
            }
            Part::Link { label, press, .. } => {
                if let Press::Open(target) = press
                    && !target.leads()
                {
                    // Nowhere this app goes.
                    return div()
                        .tw_text_sm()
                        .text_color(FOREGROUND())
                        .child(label.clone())
                        .into_any_element();
                }
                let link = div()
                    .id(self.id("link", id))
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .underline()
                    .cursor_pointer()
                    .child(label.clone());
                let link = self.keyed(link, ("link", id), LINK_KEYS, Some(move || Act::Press(id, None)), cx);
                hugged(link).into_any_element()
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
            Part::Form {
                children,
                submits,
                trailing,
                ..
            } => {
                let submits = submits.iter().enumerate().map(|(at, submit)| {
                    let what = format!("submit{at}");
                    let usable = self.tree.submit_of(id, at).is_some();
                    let button = small_button(
                        self.id(&what, id),
                        submit.label.clone(),
                        submit.icon.as_deref().map(|name| self.icon_name(name)),
                        submit.style,
                        usable && !self.waits(id),
                    );
                    if usable {
                        self.sends(button, (&what, id), move || Act::Submit(id, at), cx)
                    } else {
                        button.into_any_element()
                    }
                });
                div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(self.column(id, children, 8., Align::Stretch, cx))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.))
                            .children(submits)
                            .children(self.children(trailing, cx)),
                    )
                    .into_any_element()
            }
            Part::Field { label, kind, .. } => {
                let key = self.tree.state_key(id);
                let Some(input) = self.kept.inputs.borrow().get(key).cloned() else {
                    return div().into_any_element();
                };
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
                    .child(div().flex_1().min_w_0().child(input));
                labelled(label, control).into_any_element()
            }
            Part::Select { label, options, .. } => {
                let value = self.state.text(&self.tree, id);
                // A value none of the options has shows none, as it is.
                let shown = options.iter().find(|option| option.value == value);
                let control = framed()
                    .id(self.id("select", id))
                    .py(px(6.))
                    .bg(BACKGROUND())
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(20.))
                            .truncate()
                            .child(shown.map_or(String::new(), |option| option.label.clone())),
                    )
                    .child(icon("chevron-down", 14., MUTED_FG()));
                let values: Rc<[String]> = options.iter().map(|option| option.value.clone()).collect();
                let opens = Opens {
                    what: "select",
                    node: id,
                    choices: (options.iter())
                        .map(|option| Choice::Item {
                            label: option.label.clone(),
                            hint: option.hint.clone(),
                            icon: None,
                            danger: false,
                            enabled: !option.disabled,
                            picked: option.value == value,
                        })
                        .collect(),
                    at_end: false,
                    usable: !options.is_empty(),
                };
                let pick = move |i: usize| match values.get(i) {
                    Some(value) => Act::Pick(id, value.clone()),
                    None => Act::CloseList,
                };
                labelled(label, self.opens(control, opens, pick, cx)).into_any_element()
            }
            Part::Checkbox { label, switch, .. } => {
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
                    .cursor_pointer()
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .child(mark)
                    .child(div().min_w_0().child(label.clone()));
                self.changes(checkbox, ("checkbox", id), move || Act::Check(id), cx)
            }
            _ => div().into_any_element(),
        }
    }
}

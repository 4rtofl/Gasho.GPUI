// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a plugin's view the person presses, opens and types in.

use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::{Align, FieldKind, MenuEntry, Part, Press, SelectOption};
use gpui::{
    Animation, AnyElement, App, BoxShadow, Div, FocusHandle, KeyDownEvent, MouseButton, Pixels, Stateful, Window, div,
    point, prelude::*, px, relative,
};

use super::super::anim::{self, HoverColorsExt, Motion};
use super::super::icons::icon;
use super::super::reading;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{BUTTON_KEYS, LINK_KEYS, pressable_itself};
use super::super::theme::*;
use super::super::tooltip;
use super::super::touch::ScrollsDown as _;
use super::choices::{Choice, Opens};
use super::layout::filling;
use super::windows::Opener;
use super::{
    Act, ButtonStyle, Drawing, NodeId, field_stop, framed, hugged, icon_color, mark_color, marked_button, plugin_icon,
    press_key, words_color,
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
            default: false,
            icon: None,
            check: None,
            danger: false,
            enabled: !option.disabled,
            picked: option.value == value,
        });
        values.push(Some(option.value.clone()));
    }
    (choices, values.into())
}

/// A button that is on.
pub(super) fn turned_on<E: Styled>(button: E, style: ButtonStyle) -> E {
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
pub(super) const EVEN: f32 = 30.;
pub(super) const BESIDE: f32 = 34.;
/// How narrow a field beside its form's buttons gets, before they go under it.
const FIELD_LEAST: f32 = 160.;

impl Drawing {
    /// The least height of the button of the node `id`.
    pub(super) fn button_height(&self, id: NodeId) -> Pixels {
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
    pub(super) fn mark(
        &self,
        what: &str,
        id: NodeId,
        named: Option<&str>,
        style: ButtonStyle,
        waits: bool,
    ) -> Option<AnyElement> {
        if waits {
            let spin = anim::spinner(
                self.id(&format!("{what}-spin"), id),
                "loader-circle",
                14.,
                mark_color(style),
            );
            return Some(self.moves(id, spin));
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

    /// How long the key of the button `id` was held down for it: a line that grows along its lower edge.
    fn held(&self, id: NodeId, style: ButtonStyle) -> Option<Div> {
        let (_, ms) = (self.holding.as_ref()).filter(|(of, _)| of == self.tree.state_key(id))?;
        let color = words_color(style);
        let line = Motion::new(
            self.id("holding", id),
            Animation::new(Duration::from_millis(u64::from(*ms))),
            move |held| {
                div()
                    .w_full()
                    .h(px(2.))
                    .child(div().h_full().w(relative(held)).bg(color))
                    .into_any_element()
            },
        );
        let named = format!("holding-{}", self.tree.state_key(id));
        let place = div()
            .debug_selector(move || named)
            .absolute()
            .left_0()
            .right_0()
            .bottom_0();
        Some(place.child(self.moves(id, line)))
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

    /// `control`, that of `at`, which opens the menu `id`: its own button, or the card or the row that opens it.
    pub(super) fn menu_of<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        self: &Rc<Self>,
        id: NodeId,
        control: E,
        at: (&'static str, NodeId),
        cx: &App,
    ) -> AnyElement {
        let Part::Menu { entries, .. } = &self.tree.nodes[id].part else {
            return control.into_any_element();
        };
        let nowhere =
            |press: &Press| self.tree.revision >= 2 && matches!(press, Press::Open(target) if !target.leads());
        let choices = (entries.iter())
            .map(|entry| match entry {
                MenuEntry::Item(item) => Choice::Item {
                    label: item.label.clone(),
                    hint: item.hint.clone(),
                    default: false,
                    icon: item.icon.clone(),
                    check: item.checked,
                    danger: item.danger,
                    enabled: !item.disabled && !nowhere(&item.press),
                    picked: item.checked == Some(true),
                },
                MenuEntry::Heading(text) => Choice::Heading(text.clone()),
                MenuEntry::Text(text, tone) => Choice::Text(text.clone(), *tone),
                MenuEntry::Divider => Choice::Divider,
            })
            .collect();
        let own = at.1 == id;
        let opens = Opens {
            what: at.0,
            control: at.1,
            node: id,
            part: "",
            choices,
            at_end: own,
            wide: !own,
            usable: self.is_usable(id),
        };
        self.opens(control, opens, move |i| Act::Press(id, Some(i)), cx)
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
                    .relative()
                    .min_h(self.button_height(id))
                    .when(*pressed == Some(true) || self.leads_here(press, cx), |b| {
                        turned_on(b, *style)
                    })
                    .children(badge.as_ref().filter(|badge| !badge.is_empty()).map(|badge| {
                        div()
                            .flex_none()
                            .px(px(4.))
                            .rounded(px(RADIUS_SM))
                            .bg(alpha(FOREGROUND(), 0x1a))
                            .text_size(px(10.))
                            .child(badge.clone())
                    }))
                    .when_some(says, |b, says| b.tooltip(tooltip::text(says)))
                    .children(self.held(id, *style));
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
                        .tw_text_sm_by(self.scale)
                        .text_color(FOREGROUND())
                        .into_any_element();
                }
                let waits = self.waits(id) && matches!(press, Press::Action(_));
                let link = words(div().id(self.id("link", id)))
                    .tw_text_sm_by(self.scale)
                    .text_color(FOREGROUND())
                    .underline()
                    .when_else(waits, |b| b.opacity(0.5), |b| b.cursor_pointer());
                let act = (!waits).then_some(move || Act::Press(id, None));
                let link = self.keyed(link, ("link", id), LINK_KEYS, act, cx);
                let copied = self.kept.copied.borrow().as_deref() == Some(press_key(self.tree.state_key(id)).as_str());
                hugged(link)
                    .when(copied, |b| {
                        b.child(
                            div()
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(i18n::text("conversation-copied")),
                        )
                    })
                    .into_any_element()
            }
            Part::Menu {
                label,
                icon,
                style,
                tooltip,
                ..
            } => {
                let key = self.tree.state_key(id);
                let usable = self.is_usable(id);
                let opener = Opener {
                    what: "menu",
                    label,
                    icon: icon.as_deref(),
                    style: *style,
                    tooltip: tooltip.as_deref(),
                    fallback: "plugins-view-menu",
                    usable,
                    slow: self.slow.contains(key),
                    open: false,
                };
                let button = self.opener(id, opener);
                hugged(self.apart(id, self.menu_of(id, button, ("menu", id), cx))).into_any_element()
            }
            Part::Tabs { tabs, .. } => {
                let shown = self.state.tab(&self.tree, id);
                let child = (tabs.iter().find(|t| Some(&t.id) == shown.as_ref())).and_then(|t| t.child);
                let newer = self.tree.revision >= 2;
                let at = tabs.iter().position(|tab| Some(&tab.id) == shown.as_ref());
                let heads = tabs.iter().enumerate().map(|(i, tab)| {
                    let on = Some(i) == at;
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
                        .border_color(if on {
                            selected_fg(FOREGROUND())
                        } else {
                            alpha(FOREGROUND(), 0)
                        })
                        .text_color(if on { selected_fg(FOREGROUND()) } else { MUTED_FG() })
                        .hover_now(|s| if on { s } else { s.text_color(FOREGROUND()) })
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
                    let act = move || Act::PickTab(id, picks.clone());
                    if !newer {
                        return self.changes(head, (&what, id), act, cx);
                    }
                    // Tab comes to the one shown alone: the arrows go from there.
                    let (stop, on_act) = (self.stop(&what, id, cx), self.act.clone());
                    let act = move |_: &mut Window, cx: &mut App| on_act(act(), cx);
                    let focus = stop.focus.clone().tab_stop(on);
                    self.apart(id, pressable_itself(stop.drawn(head), &focus, BUTTON_KEYS, Some(act)))
                });
                let ids: Rc<[(String, FocusHandle)]> = (tabs.iter().enumerate())
                    .map(|(i, tab)| (tab.id.clone(), self.stop(&format!("tab{i}"), id, cx).focus))
                    .collect();
                let act = self.act.clone();
                let keys = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let modifiers = event.keystroke.modifiers;
                    let Some(at) = at.filter(|_| !modifiers.control && !modifiers.alt && !modifiers.platform) else {
                        return;
                    };
                    let to = match reading::along(&event.keystroke.key) {
                        "right" => (at + 1) % ids.len(),
                        "left" => (at + ids.len() - 1) % ids.len(),
                        "home" => 0,
                        "end" => ids.len() - 1,
                        _ => return,
                    };
                    let (tab, focus) = &ids[to];
                    act(Act::PickTab(id, tab.clone()), cx);
                    window.focus(focus, cx);
                    cx.stop_propagation();
                };
                let tall = self.tall(id);
                let waits = (newer && child.is_none() && at.is_some()).then(|| {
                    let spin = anim::spinner(self.id("tab-spin", id), "loader-circle", 14., MUTED_FG());
                    div().flex().justify_center().py(px(16.)).child(self.moves(id, spin))
                });
                let shown = child.map(|child| {
                    if !tall || self.tall(child) {
                        return self.node(child, cx);
                    }
                    let scroll = self.kept.scroll_of(self.tree.state_key(id), 0);
                    filling(div().id(self.id("tab", id)), true)
                        .w_full()
                        .scroll_down()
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
                            .when(newer, |b| b.on_key_down(keys))
                            .children(heads),
                    )
                    .children(shown)
                    .children(waits)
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
                    .tw_text_sm_by(self.scale)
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
                let heading = self.changes(heading, ("disclosure", id), move || Act::Toggle(id), cx);
                // The chevron, the icon and the picture, 4 px from what is after each.
                let marks = 1 + usize::from(named.is_some()) + usize::from(image.is_some());
                let before = 18. * marks as f32;
                div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(self.titled(heading, before, trailing, cx))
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
                let pressed = input.clone();
                let control = stop
                    .drawn(framed().id(self.id("field", id)))
                    .when(!*disabled, |b| {
                        b.cursor_text()
                            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                pressed.update(cx, |input, cx| input.mouse_down(event, window, cx));
                                // What is around it takes the keys else.
                                window.prevent_default();
                            })
                    })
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
                    .when(self.focused == Some(id), |b| {
                        b.border_color(input_focus_border(border()))
                    })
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
                let field = labelled(label, control).children(self.under(hint.as_deref(), wrong.map(String::as_str)));
                self.apart(id, field.into_any_element())
            }
            Part::Select {
                label,
                options,
                hint,
                error,
                disabled,
                on_change,
                ..
            } => {
                let disabled = *disabled || self.holds(on_change.as_ref());
                let value = self.state.text(&self.tree, id);
                let newer = self.tree.revision >= 2;
                // A value none of the options has shows none, as it is: in revision 2, that there is one to pick.
                let shown = options.iter().find(|option| option.value == value);
                let says = match shown {
                    Some(option) => match option.hint.as_ref().filter(|_| newer) {
                        Some(hint) => i18n::text_with(
                            "plugins-view-option",
                            [("option", option.label.as_str().into()), ("hint", hint.as_str().into())],
                        ),
                        None => option.label.clone(),
                    },
                    None if newer => i18n::text("plugins-view-choose").into(),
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
                    .when_else(disabled, |b| b.opacity(0.5), |b| b.cursor_pointer())
                    .child(div().flex_1().min_w_0().min_h(px(20.)).truncate().child(says))
                    .child(icon("chevron-down", 14., MUTED_FG()));
                let (choices, values) = select_choices(options, &value);
                let opens = Opens {
                    what: "select",
                    control: id,
                    node: id,
                    part: "",
                    choices,
                    at_end: false,
                    wide: true,
                    usable: !options.is_empty() && !disabled,
                };
                let pick = move |i: usize| match values.get(i) {
                    Some(Some(value)) => Act::Pick(id, value.clone()),
                    _ => Act::CloseList,
                };
                let select = labelled(if in_row { "" } else { label }, self.opens(control, opens, pick, cx))
                    .children(self.under(hint.as_deref(), error.as_deref()));
                self.apart(id, select.into_any_element())
            }
            Part::Checkbox {
                label,
                switch,
                hint,
                disabled,
                on_change,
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
                if self.holds(on_change.as_ref()) {
                    // The focus stays on it meanwhile.
                    return self.keyed(
                        checkbox.opacity(0.5),
                        ("checkbox", id),
                        BUTTON_KEYS,
                        None::<fn() -> Act>,
                        cx,
                    );
                }
                self.changes(checkbox.cursor_pointer(), ("checkbox", id), move || Act::Check(id), cx)
            }
            _ => div().into_any_element(),
        }
    }
}

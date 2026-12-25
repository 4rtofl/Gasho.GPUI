// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A plugin's view drawn from its tree (plugin API 2's parts, revision 1: gasho_gpui::plugin_tree) with the app's own
//! pieces, in its looks: the same tree from whichever part made it (the app part, the daemon part, the hub part). What
//! the app keeps of it by itself (the tab shown, a disclosure open, the text typed, a box checked, the option picked)
//! is the view's [`ViewState`]; what the person does goes to `act` ([`Act`]), which sends the part its `ui-event`. Tab
//! comes to each of its controls, which Enter and Space press.

use crate::ui::touch::ScrollsDown as _;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gasho_gpui::i18n;
pub(super) use gasho_gpui::plugin_tree::ButtonStyle;
use gasho_gpui::plugin_tree::{Align, FieldKind, Gap, NodeId, Part, TextStyle, Tone, Tree, ViewState, unknown_part};
use gpui::{AnyElement, App, Div, Entity, FontWeight, MouseButton, Rgba, SharedString, Window, div, prelude::*, px};

use super::anim::{HoverColorsExt, Hovered};
use super::icons::{self, icon};
use super::input::TextInput;
use super::reading;
use super::tab_stops::{BUTTON_KEYS, LINK_KEYS, Stops, pressable};
use super::theme::*;

/// What the person did in a view.
pub(super) enum Act {
    /// An event for the part (protocol's `PluginUiEvent`).
    Event(serde_json::Value),
    /// A button's event, sent once the person says yes to `text` (its `confirm`): `label` and `danger` are the button's.
    Ask {
        text: String,
        label: String,
        danger: bool,
        event: serde_json::Value,
    },
    /// The tab `tab` of the tabs `id` picked.
    PickTab(NodeId, String),
    /// The disclosure (or group) `id` opened or closed.
    Toggle(NodeId),
    /// The checkbox `id` checked or unchecked.
    Check(NodeId),
    /// The option `value` of the select `id` picked.
    Pick(NodeId, String),
    /// The form `id` sent.
    Submit(NodeId),
    /// A link: opened outside Gasho.
    Open(String),
}

pub(super) type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// What draws a view's tree: its state, the fields' inputs by node ([`Tree::state_key`]), and where what is done goes.
pub(super) struct Drawing<'a> {
    pub(super) tree: &'a Tree,
    pub(super) state: &'a ViewState,
    pub(super) inputs: &'a HashMap<String, Entity<TextInput>>,
    /// The view's own key, for the ids of its controls.
    pub(super) key: SharedString,
    pub(super) act: OnAct,
    /// ms since the epoch, and the seconds east of UTC, for its times.
    pub(super) now: f64,
    pub(super) offset: i64,
    /// The focus of its controls, each by its node ([`Tree::state_key`]), kept as the tree is drawn again.
    pub(super) stops: &'a Stops,
    /// The controls drawn so far, by what they are kept by: two of the same get one each.
    pub(super) drawn: RefCell<HashMap<String, usize>>,
    /// A button was pressed, and its part has not answered: none is pressed until it does.
    pub(super) busy: bool,
    pub(super) cx: &'a App,
}

fn tone_color(tone: Tone) -> Rgba {
    match tone {
        Tone::Neutral => FOREGROUND(),
        Tone::Accent => rgb(SKY_400),
        Tone::Success => rgb(EMERALD_400),
        Tone::Warning => rgb(AMBER_400),
        Tone::Danger => rgb(RED_400),
    }
}

fn gap_px(gap: Gap) -> f32 {
    match gap {
        Gap::None => 0.,
        Gap::Small => 6.,
        Gap::Medium => 10.,
        Gap::Large => 16.,
    }
}

fn plugin_icon(name: &str, size: f32, color: Rgba) -> Option<AnyElement> {
    named(name).map(|n| icon(n, size, color).into_any_element())
}

/// A box around something: `rounded-lg border`.
fn framed() -> Div {
    div()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .px(px(10.))
        .py(px(8.))
}

/// A button of a tree: its icon (a name of [`named`]) left of its label, as gasho-web's and this app's other buttons.
pub(super) fn small_button(
    id: SharedString,
    label: String,
    icon: Option<&str>,
    style: ButtonStyle,
    enabled: bool,
) -> Hovered<gpui::Stateful<Div>> {
    let (ground, words) = match style {
        ButtonStyle::Primary => (Some(PRIMARY()), PRIMARY_FG()),
        ButtonStyle::Secondary => (Some(SECONDARY()), FOREGROUND()),
        ButtonStyle::Ghost => (None, FOREGROUND()),
        ButtonStyle::Danger => (Some(rgb(RED_600)), rgb(0xffffff)),
    };
    div()
        .id(id.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(28.))
        .px(px(10.))
        .rounded(px(RADIUS_MD))
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(words)
        .when_some(ground, |b, g| b.bg(g))
        .hover_now(move |s| match style {
            ButtonStyle::Ghost => s.bg(SECONDARY()),
            _ => s.opacity(0.9),
        })
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.opacity(0.5))
        .children(icon.and_then(|i| plugin_icon(i, 14., words)).map(|i| {
            let id = id.clone();
            div()
                .flex()
                .flex_none()
                .debug_selector(move || format!("{id}-icon"))
                .child(i)
        }))
        .when(!label.is_empty(), |b| {
            b.child(div().debug_selector(move || format!("{id}-label")).child(label))
        })
}

impl Drawing<'_> {
    fn id(&self, what: &str, node: NodeId) -> SharedString {
        format!("{}-{what}-{node}", self.key).into()
    }

    /// `control` (the `what` of the node `id`), which the keys come to, doing `act` as it is pressed or as one of `keys`
    /// is.
    fn keyed<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        (what, id): (&str, NodeId),
        keys: &'static [&'static str],
        act: Option<impl Fn() -> Act + 'static>,
    ) -> AnyElement {
        let mut name = format!("{what}-{}", self.tree.state_key(id));
        let mut drawn = self.drawn.borrow_mut();
        let before = drawn.entry(name.clone()).or_default();
        if *before > 0 {
            name = format!("{name} {before}");
        }
        *before += 1;
        let stop = self.stops.stop(name, self.cx);
        let act = act.map(|act| {
            let on = self.act.clone();
            move |window: &mut Window, cx: &mut App| on(act(), window, cx)
        });
        pressable(stop.drawn(control), &stop.focus, keys, act)
    }

    /// `control`, which changes what the view keeps: done at once.
    fn changes<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        at: (&str, NodeId),
        act: impl Fn() -> Act + 'static,
    ) -> AnyElement {
        self.keyed(control, at, BUTTON_KEYS, Some(act))
    }

    /// `control`, which sends its part an event: not pressed while one before is not answered, and the focus stays on it
    /// meanwhile.
    fn sends<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        at: (&str, NodeId),
        act: impl Fn() -> Act + 'static,
    ) -> AnyElement {
        self.keyed(control, at, BUTTON_KEYS, (!self.busy).then_some(act))
    }

    /// The tree, from its root; an empty one draws nothing.
    pub(super) fn root(&self) -> Option<AnyElement> {
        self.tree.root().map(|r| self.node(r))
    }

    fn children(&self, ids: &[NodeId]) -> Vec<AnyElement> {
        ids.iter().map(|&c| self.node(c)).collect()
    }

    fn node(&self, id: NodeId) -> AnyElement {
        let Some(node) = self.tree.nodes.get(id) else {
            return div().into_any_element();
        };
        match &node.part {
            Part::Stack {
                row,
                gap,
                align,
                spread,
                children,
            } => {
                let b = div().flex().gap(px(gap_px(*gap)));
                let b = if *row { b.flex_row().flex_wrap() } else { b.flex_col() };
                let b = match align {
                    Align::Start => b.items_start(),
                    Align::Center => b.items_center(),
                    Align::End => b.items_end(),
                    Align::Stretch if *row => b.items_center(),
                    Align::Stretch => b,
                };
                b.when(*spread, |b| b.justify_between())
                    .children(self.children(children))
                    .into_any_element()
            }
            Part::Scroll { max_height, child } => div()
                .id(self.id("scroll", id))
                .scroll_down()
                .when_some(*max_height, |b, h| b.max_h(px(h as f32)))
                .child(self.node(*child))
                .into_any_element(),
            Part::Section {
                title,
                trailing,
                children,
            } => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .tw_text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(FOREGROUND())
                                .child(title.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .children(self.children(trailing)),
                        ),
                )
                .children(self.children(children))
                .into_any_element(),
            Part::Divider => div().h(px(1.)).bg(border()).into_any_element(),
            Part::Text {
                text,
                style,
                tone,
                max_lines,
                ..
            } => {
                let b = div().text_color(tone_color(*tone));
                let b = match style {
                    TextStyle::Normal => b.tw_text_sm(),
                    TextStyle::Muted => b.tw_text_sm().text_color(MUTED_FG()),
                    TextStyle::Strong => b.tw_text_sm().font_weight(FontWeight::SEMIBOLD),
                    TextStyle::Small => b.tw_text_xs().text_color(MUTED_FG()),
                    TextStyle::Heading => b.text_size(px(16.)).font_weight(FontWeight::SEMIBOLD),
                };
                b.when_some(*max_lines, |b, n| b.line_clamp(n as usize))
                    .child(text.clone())
                    .into_any_element()
            }
            Part::Markdown(text) => reading::as_it_reads(
                text,
                div()
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .whitespace_normal()
                    .child(text.clone()),
            ),
            Part::Code { text, max_lines, .. } => reading::left_to_right(
                framed()
                    .bg(BACKGROUND())
                    .font_family(MONO)
                    .text_size(px(12.))
                    .text_color(FOREGROUND())
                    .when_some(*max_lines, |b, n| b.line_clamp(n as usize))
                    .child(text.clone()),
            ),
            Part::Diff(text) => reading::left_to_right(
                framed()
                    .bg(BACKGROUND())
                    .font_family(MONO)
                    .text_size(px(12.))
                    .flex()
                    .flex_col()
                    .children(text.lines().map(|line| {
                        let color = match line.chars().next() {
                            Some('+') => rgb(EMERALD_400),
                            Some('-') => rgb(RED_400),
                            Some('@') => rgb(SKY_400),
                            _ => MUTED_FG(),
                        };
                        div().text_color(color).child(line.to_owned())
                    })),
            ),
            Part::Image { alt, max_width, .. } => framed()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .when_some(*max_width, |b, w| b.max_w(px(w as f32)))
                .child(alt.clone())
                .into_any_element(),
            Part::Badge { label, tone, icon } => div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .px(px(8.))
                .h(px(20.))
                .rounded_full()
                .border_1()
                .border_color(border())
                .tw_text_xs()
                .text_color(tone_color(*tone))
                .children(icon.as_deref().and_then(|i| plugin_icon(i, 12., tone_color(*tone))))
                .child(label.clone())
                .into_any_element(),
            Part::Icon(name) => plugin_icon(name, 16., FOREGROUND()).unwrap_or_else(|| div().into_any_element()),
            Part::Time { at, format } => div()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(gasho_gpui::plugin_tree::time_text(*at, *format, self.now, self.offset))
                .into_any_element(),
            Part::Progress { label, value } => div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .when_some(label.clone(), |b, l| {
                    b.child(div().tw_text_xs().text_color(MUTED_FG()).child(l))
                })
                .child(
                    div().h(px(4.)).w_full().rounded_full().bg(SECONDARY()).child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(FOREGROUND())
                            .w(gpui::relative(value.unwrap_or(0.3).clamp(0., 1.))),
                    ),
                )
                .into_any_element(),
            Part::Empty { title, body, action } => div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .py(px(12.))
                .child(div().tw_text_sm().text_color(FOREGROUND()).child(title.clone()))
                .when_some(body.clone(), |b, t| {
                    b.child(div().tw_text_xs().text_color(MUTED_FG()).child(t))
                })
                .children(action.map(|a| self.node(a)))
                .into_any_element(),
            Part::Callout {
                tone,
                title,
                body,
                actions,
            } => framed()
                .flex()
                .flex_col()
                .gap(px(4.))
                .border_color(gpui::Hsla::from(tone_color(*tone)).opacity(0.4))
                .when_some(title.clone(), |b, t| {
                    b.child(
                        div()
                            .tw_text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tone_color(*tone))
                            .child(t),
                    )
                })
                .child(div().tw_text_sm().text_color(FOREGROUND()).child(body.clone()))
                .when(!actions.is_empty(), |b| {
                    b.child(div().flex().gap(px(6.)).mt(px(4.)).children(self.children(actions)))
                })
                .into_any_element(),
            Part::Button {
                label,
                style,
                icon,
                disabled,
                ..
            } => {
                let event = self.state.button_event(self.tree, id, None);
                let ask = self.tree.confirm_of(id).map(str::to_owned);
                let (asked, danger) = (label.clone(), matches!(style, ButtonStyle::Danger));
                let button = small_button(
                    self.id("button", id),
                    label.clone(),
                    icon.as_deref(),
                    *style,
                    !*disabled && !self.busy,
                );
                match event {
                    Some(e) => self.sends(button, ("button", id), move || match &ask {
                        Some(text) => Act::Ask {
                            text: text.clone(),
                            label: asked.clone(),
                            danger,
                            event: e.clone(),
                        },
                        None => Act::Event(e.clone()),
                    }),
                    None => button.into_any_element(),
                }
            }
            Part::Link { label, url } => {
                let url = url.clone();
                let link = div()
                    .id(self.id("link", id))
                    .tw_text_sm()
                    .text_color(rgb(SKY_400))
                    .cursor_pointer()
                    .hover_now(|s| s.underline())
                    .child(label.clone());
                self.keyed(link, ("link", id), LINK_KEYS, Some(move || Act::Open(url.clone())))
            }
            Part::Menu { label, icon, items } => div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(4.))
                .when(!label.is_empty(), |b| {
                    b.child(div().tw_text_xs().text_color(MUTED_FG()).child(label.clone()))
                })
                .children(icon.as_deref().and_then(|i| plugin_icon(i, 14., MUTED_FG())))
                .children(items.iter().enumerate().map(|(i, item)| {
                    let event = self.state.button_event(self.tree, id, Some(i));
                    let style = if item.danger {
                        ButtonStyle::Danger
                    } else {
                        ButtonStyle::Ghost
                    };
                    let what = format!("menu{i}");
                    let button = small_button(
                        self.id(&what, id),
                        item.label.clone(),
                        item.icon.as_deref(),
                        style,
                        !item.disabled && !self.busy,
                    );
                    match event {
                        Some(e) => self.sends(button, (&what, id), move || Act::Event(e.clone())),
                        None => button.into_any_element(),
                    }
                }))
                .into_any_element(),
            Part::Tabs { tabs, .. } => {
                let shown = self.state.tab(self.tree, id);
                let child = tabs.iter().find(|t| Some(&t.id) == shown.as_ref()).map(|t| t.child);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(div().flex().gap(px(2.)).border_b_1().border_color(border()).children(
                        tabs.iter().enumerate().map(|(i, t)| {
                            let on = Some(&t.id) == shown.as_ref();
                            let tab = t.id.clone();
                            let what = format!("tab{i}");
                            let shown = div()
                                .id(self.id(&what, id))
                                .px(px(10.))
                                .py(px(6.))
                                .tw_text_xs()
                                .cursor_pointer()
                                .text_color(if on { FOREGROUND() } else { MUTED_FG() })
                                .when(on, |b| b.border_b_2().border_color(FOREGROUND()))
                                .child(match &t.badge {
                                    Some(badge) => format!("{} {badge}", t.label),
                                    None => t.label.clone(),
                                });
                            self.changes(shown, (&what, id), move || Act::PickTab(id, tab.clone()))
                        }),
                    ))
                    .children(child.map(|c| self.node(c)))
                    .into_any_element()
            }
            Part::Disclosure { summary, children, .. } => {
                let open = self.state.is_open(self.tree, id);
                let heading = div()
                    .id(self.id("disclosure", id))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .child(icon(
                        if open { "chevron-down" } else { "chevron-right" },
                        14.,
                        MUTED_FG(),
                    ))
                    .child(summary.clone());
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(self.changes(heading, ("disclosure", id), move || Act::Toggle(id)))
                    .when(open, |b| {
                        b.child(
                            div()
                                .pl(px(18.))
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .children(self.children(children)),
                        )
                    })
                    .into_any_element()
            }
            Part::Form {
                submit_label, children, ..
            } => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(self.children(children))
                .child(self.sends(
                    small_button(
                        self.id("submit", id),
                        submit_label.clone(),
                        None,
                        ButtonStyle::Primary,
                        !self.busy,
                    ),
                    ("submit", id),
                    move || Act::Submit(id),
                ))
                .into_any_element(),
            Part::Field {
                label,
                kind,
                placeholder,
                ..
            } => {
                let key = self.tree.state_key(id);
                let input = self.inputs.get(&key).cloned();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .when(!label.is_empty(), |b| {
                        b.child(div().tw_text_xs().text_color(MUTED_FG()).child(label.clone()))
                    })
                    .child(match input {
                        Some(input) => (self.stops.stop(field_stop(&key), self.cx))
                            .drawn(framed().id(self.id("field", id)))
                            .when(matches!(kind, FieldKind::Multiline), |b| b.min_h(px(64.)))
                            .child(input)
                            .into_any_element(),
                        None => framed()
                            .tw_text_sm()
                            .text_color(SUBTLE_FG())
                            .child(placeholder.clone().unwrap_or_default())
                            .into_any_element(),
                    })
                    .into_any_element()
            }
            Part::Select { label, options, .. } => {
                let value = self.state.text(self.tree, id);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .when(!label.is_empty(), |b| {
                        b.child(div().tw_text_xs().text_color(MUTED_FG()).child(label.clone()))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(4.))
                            .children(options.iter().enumerate().map(|(i, o)| {
                                let on = o.value == value;
                                let picked = o.value.clone();
                                let what = format!("option{i}");
                                let option = small_button(
                                    self.id(&what, id),
                                    o.label.clone(),
                                    None,
                                    if on { ButtonStyle::Secondary } else { ButtonStyle::Ghost },
                                    true,
                                )
                                .when(on, |b| b.border_1().border_color(FOREGROUND()));
                                self.changes(option, (&what, id), move || Act::Pick(id, picked.clone()))
                            })),
                    )
                    .into_any_element()
            }
            Part::Checkbox { label, switch, .. } => {
                let checked = self.state.checked(self.tree, id);
                let mark = if *switch {
                    super::theme::switch(self.id("switch", id), checked, true).into_any_element()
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
                    .child(label.clone());
                self.changes(checkbox, ("checkbox", id), move || Act::Check(id))
            }
            Part::Rows(children) => div()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .children(children.iter().enumerate().map(|(i, &c)| {
                    div()
                        .when(i > 0, |b| b.border_t_1().border_color(border()))
                        .child(self.node(c))
                }))
                .into_any_element(),
            Part::Row {
                title,
                subtitle,
                icon,
                trailing,
                selected,
                ..
            } => {
                let event = self.state.button_event(self.tree, id, None);
                let pressed = event.is_some();
                let row = div()
                    .id(self.id("row", id))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(8.))
                    .when(*selected, |b| b.bg(SECONDARY()))
                    .children(icon.as_deref().and_then(|i| plugin_icon(i, 16., MUTED_FG())))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .tw_text_sm()
                                    .text_color(FOREGROUND())
                                    .truncate()
                                    .child(title.clone()),
                            )
                            .when_some(subtitle.clone(), |b, s| {
                                b.child(div().tw_text_xs().text_color(MUTED_FG()).truncate().child(s))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            // A button in the row is pressed alone, and not the row with it.
                            .when(pressed, |b| {
                                b.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            })
                            .children(self.children(trailing)),
                    )
                    .when(pressed && !self.busy, |b| b.cursor_pointer())
                    .hover_now(move |s| if pressed { s.bg(SECONDARY()) } else { s });
                match event {
                    Some(e) => self.sends(row, ("row", id), move || Act::Event(e.clone())),
                    None => row.into_any_element(),
                }
            }
            Part::Table { columns, rows } => div()
                .flex()
                .flex_col()
                .tw_text_xs()
                .child(
                    div()
                        .flex()
                        .border_b_1()
                        .border_color(border())
                        .text_color(MUTED_FG())
                        .children(columns.iter().map(|c| {
                            div()
                                .flex_1()
                                .px(px(6.))
                                .py(px(4.))
                                .when(c.numeric, |b| b.flex().justify_end())
                                .child(c.label.clone())
                        })),
                )
                .children(rows.iter().map(|row| {
                    div()
                        .flex()
                        .border_b_1()
                        .border_color(border())
                        .children(row.iter().enumerate().map(|(i, &c)| {
                            let numeric = columns.get(i).is_some_and(|c| c.numeric);
                            div()
                                .flex_1()
                                .px(px(6.))
                                .py(px(4.))
                                .when(numeric, |b| b.flex().justify_end())
                                .child(self.node(c))
                        }))
                }))
                .into_any_element(),
            Part::Board { columns, .. } => div()
                .flex()
                .gap(px(8.))
                .children(columns.iter().map(|c| {
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(div().tw_text_xs().text_color(MUTED_FG()).child(c.title.clone()))
                        .children(c.cards.iter().map(|&card| framed().child(self.node(card))))
                }))
                .into_any_element(),
            Part::Terminal(s) | Part::Transcript(s) | Part::SessionItem(s) => framed()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(i18n::text_with(
                    "plugins-view-session",
                    [("id", s.session_id.as_str().into())],
                ))
                .into_any_element(),
            Part::MessageInput { placeholder, .. } => framed()
                .tw_text_sm()
                .text_color(SUBTLE_FG())
                .child(placeholder.clone().unwrap_or_default())
                .into_any_element(),
            Part::WorktreeItem(w) => framed()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(w.path.clone())
                .into_any_element(),
            Part::Group {
                title, icon, children, ..
            } => {
                let open = self.state.is_open(self.tree, id);
                let heading = div()
                    .id(self.id("group", id))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .cursor_pointer()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .children(icon.as_deref().and_then(|i| plugin_icon(i, 14., MUTED_FG())))
                    .child(title.clone());
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(self.changes(heading, ("group", id), move || Act::Toggle(id)))
                    .when(open, |b| b.children(self.children(children)))
                    .into_any_element()
            }
            Part::Unknown(_) => framed()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(unknown_part())
                .into_any_element(),
        }
    }
}

/// What the box around the field `key` ([`Tree::state_key`]) is kept by among the view's stops, for its place.
pub(super) fn field_stop(key: &str) -> SharedString {
    format!("field-{key}").into()
}

/// The icon of `name` (a plugin's, given as text), when this app has one of that name.
pub(super) fn named(name: &str) -> Option<&'static str> {
    icons::ICONS.iter().find(|(n, _)| *n == name).map(|(n, _)| *n)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;

    /// A button of a plugin's view, with the icon 「home」 and a label.
    struct Shown;

    impl Render for Shown {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().p_10().flex().child(small_button(
                "b".into(),
                "消す".into(),
                Some("home"),
                ButtonStyle::Danger,
                true,
            ))
        }
    }

    // 4rtofl/Gasho.GPUI#809 (3), as gasho-web's: a button's icon is drawn left of its label.
    #[gpui::test]
    fn a_button_s_icon_is_left_of_its_label(app: &mut TestAppContext) {
        let (_, cx) = app.add_window_view(|_, _| Shown);
        cx.run_until_parked();
        let icon = cx.debug_bounds("b-icon").expect("its icon is drawn");
        let label = cx.debug_bounds("b-label").expect("its label is drawn");
        assert!(icon.right() <= label.left(), "the icon {icon:?}, the label {label:?}");
    }
}

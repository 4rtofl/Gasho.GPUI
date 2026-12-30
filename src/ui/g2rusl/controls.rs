// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a card that set its values: moved, picked, checked, stepped and written in, with the mouse, by touch and
//! with the keys. Each is a stop of Tab; the arrows go from one option to the next, and Enter and Space pick.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use egpui::WaveSlider;
use g2rusl::tree::{Checkbox, Checklist, Choices, Choosable, Field, FieldKind, Play, Press, Slider, Step, Tone};
use g2rusl::{Refused, Scalar, State, Value};
use gasho_gpui::i18n;
use gasho_gpui::reply_visual::cards::layout;
use gasho_gpui::reply_visual::cards::ticks::snap;
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, FontWeight, KeyDownEvent, Pixels, SharedString, Stateful, Subscription,
    TouchPhase, Window, div, prelude::*, px, relative,
};

use super::card::Card;
use super::parts::{Ui, color, number, wave};
use super::picture::wide;
use super::touch::{FINGER, touched};
use crate::ui::anim::{HoverColorsExt, mix_oklab};
use crate::ui::focus_ring::FocusRingExt;
use crate::ui::icons::icon;
use crate::ui::input::{InputEvent, Placeholder, TextInput};
use crate::ui::select::{OnPick, Select, SelectOption};
use crate::ui::tab_stops::{BUTTON_KEYS, on_keys};

/// The most letters a field takes: a text of a card's state is no longer than 16 KB.
const LETTERS: usize = 4000;

/// `value` as it is written, with its unit.
fn with_unit(value: f64, unit: Option<&str>) -> SharedString {
    match unit {
        Some(unit) => format!("{} {unit}", number(value)).into(),
        None => number(value).into(),
    }
}

/// Lines from edge to edge of the card, one over the other; beside a picture, in a frame.
pub(super) fn rows(ui: &Ui, rows: Vec<AnyElement>) -> Div {
    let line = ui.colors.line;
    let rows = rows.into_iter().enumerate().map(move |(i, row)| {
        div()
            .min_w_0()
            .when(i > 0, |row| row.border_t_1().border_color(line))
            .child(row)
    });
    let list = div().min_w_0().flex().flex_col().border_color(line).children(rows);
    if ui.beside {
        list.border_1().rounded(px(12.)).overflow_hidden()
    } else {
        list.mx(px(-ui.pad)).border_t_1().border_b_1()
    }
}

/// How far a row's words are from its edge.
fn row_room(ui: &Ui) -> f32 {
    if ui.beside { 14. } else { ui.pad }
}

/// A row of [`rows`].
pub(super) fn row(ui: &Ui) -> Div {
    div()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(row_room(ui)))
        .py(px(13.))
}

/// The slider a finger moves.
pub(super) struct Slid {
    id: SharedString,
    /// Where its first value is, across the window.
    start: Pixels,
    /// Its value before the finger took it, and now.
    before: f64,
    value: f64,
}

/// The room egpui's slider has around it.
const AROUND: f32 = 16.;

/// Where a finger takes `slider`, `wide` as its bars are: about its value, which it then moves as the mouse does.
/// Elsewhere on it a tap sets the value, as a press, and a finger that moves scrolls the conversation.
fn thumb(ui: &Ui, id: &SharedString, slider: &Slider, step: f64, wide: f32) -> impl IntoElement + use<> {
    let (min, max, value) = (slider.min, slider.max, slider.value);
    let along = (((value - min) / (max - min)) as f32).clamp(0., 1.);
    let (card, name, id) = (ui.card.clone(), slider.name.clone(), id.clone());
    let finger = format!("{id}-finger");
    div()
        .absolute()
        .top(px(AROUND))
        .bottom(px(AROUND))
        .left(px(AROUND + along * wide - FINGER / 2.))
        .w(px(FINGER))
        .child(touched(finger, move |event, bounds, cx| {
            let (before, after) = {
                let mut slid = card.slid.borrow_mut();
                if event.phase == TouchPhase::Started {
                    *slid = Some(Slid {
                        id: id.clone(),
                        start: bounds.center().x - px(along * wide),
                        before: value,
                        value,
                    });
                }
                let Some(held) = slid.as_mut().filter(|slid| slid.id == id) else {
                    return false;
                };
                let before = held.value;
                held.value = if event.phase == TouchPhase::Cancelled {
                    held.before
                } else {
                    let along = f64::from(f32::from(event.position.x - held.start) / wide);
                    snap(min + along * (max - min), min, max, step)
                };
                let after = held.value;
                if matches!(event.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    *slid = None;
                }
                (before, after)
            };
            if after != before {
                card.change(cx, |state| state.set(&name, after));
            }
            true
        }))
}

/// The most stops of a slider: egpui goes from one to the next, by the keys, in numbers of f32.
const STOPS: f64 = 1e6;
/// The size of a slider's value.
const VALUE: f32 = 16.;

pub(super) fn slider(ui: &Ui, slider: &Slider) -> AnyElement {
    let (min, max) = (slider.min, slider.max.max(slider.min));
    let step = if slider.step > 0. {
        slider.step
    } else {
        (max - min) / 100.
    };
    // egpui counts in f32: the slider goes by the number of the step, which the value is made of, or of several at a
    // time where there are more than f32 tells apart.
    let steps = if step > 0. { (max - min) / step } else { 0. };
    let each = step * (steps / STOPS).ceil().max(1.);
    let steps = if step > 0. { (max - min) / each } else { 0. };
    let (id, _) = ui.id(&slider.name);
    let (card, name) = (ui.card.clone(), slider.name.clone());
    // As wide as its longest value, so that it stays as it is while it is moved.
    let unit = slider.unit.as_deref();
    let longest = wide(&with_unit(min, unit)).max(wide(&with_unit(max, unit))) as f32 * VALUE;
    let bars = layout::bars(ui.room.get(), longest);
    let holder = ui.reply.detail.figures.stop(id.clone(), ui.md.cx);
    let wave = wave(
        ui,
        WaveSlider::new(SharedString::from(format!("{id}-wave")))
            .min(0.)
            .max(steps.max(1.) as f32)
            .step(1.)
            .value(if step > 0. {
                ((slider.value - min) / each) as f32
            } else {
                0.
            })
            .bars(bars)
            .wake(0.)
            .show_value(false)
            .label(slider.label.to_string())
            .disabled(ui.sent || steps <= 0.)
            .on_change(move |at, _, cx| {
                let value = snap(min + f64::from(*at) * each, min, max, step);
                card.change(cx, |state| state.set(&name, value));
            }),
    );
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .child(ui.label(&slider.label, slider.assumed))
        .child(
            div()
                .min_w_0()
                .flex()
                // Under it where there is no room beside it.
                .flex_wrap()
                .items_center()
                .gap_x(px(layout::SLIDER_VALUE))
                .child(
                    ui.held(holder.around(div().id(id.clone())))
                        .relative()
                        .flex_none()
                        .m(px(-AROUND))
                        .child(wave)
                        .child(
                            ui.mark(div(), format!("g2-slider-{}", slider.name))
                                .absolute()
                                .inset(px(AROUND)),
                        )
                        .when(!ui.sent && steps > 0., |holder| {
                            // Each bar is 3px wide, 4px from the next.
                            holder.child(thumb(ui, &id, slider, step, bars as f32 * 7. - 4.))
                        }),
                )
                .child(
                    ui.mark(div(), format!("g2-at-{}", slider.name))
                        .flex_none()
                        .whitespace_nowrap()
                        .text_size(px(VALUE))
                        .font_weight(FontWeight::BOLD)
                        .child(with_unit(slider.value, unit)),
                ),
        )
        .into_any_element()
}

/// What a field writes to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    State,
    /// A Choice's 「その他」.
    Other,
}

/// A field a card has, kept as long as the card is.
pub(super) struct Written {
    field: Entity<TextInput>,
    /// The value it was drawn with last: none after it was written in, whose value comes with the next drawing. The
    /// field takes a value that changed otherwise.
    last: Rc<RefCell<Option<Arc<str>>>>,
    _heard: Subscription,
}

#[derive(IntoElement)]
struct Writes {
    card: Rc<Card>,
    id: SharedString,
    name: Arc<str>,
    value: Arc<str>,
    placeholder: Placeholder,
    multiline: bool,
    of: Of,
    sent: bool,
}

impl RenderOnce for Writes {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let known = (self.card.written.borrow().get(&self.id)).map(|w| (w.field.clone(), w.last.clone()));
        let (field, last) = known.unwrap_or_else(|| {
            let field = cx.new(|cx| {
                TextInput::new(self.multiline, &self.value, self.placeholder.clone(), cx)
                    .form()
                    .pass_tab()
                    .max_chars(LETTERS)
            });
            let last = Rc::new(RefCell::new(Some(self.value.clone())));
            let (card, name, of, written) = (Rc::downgrade(&self.card), self.name.clone(), self.of, last.clone());
            let heard = cx.subscribe(&field, move |field, event, cx| {
                let (InputEvent::Edited, Some(card)) = (event, card.upgrade()) else {
                    return;
                };
                let text = field.read(cx).text().to_owned();
                *written.borrow_mut() = None;
                card.change(cx, |state| match of {
                    // A number's state takes a text that is one; until then, it stays as it was.
                    Of::State => state.set(&name, text.as_str()),
                    Of::Other => state.set_other(&name, &text),
                });
            });
            let written = Written {
                field: field.clone(),
                last: last.clone(),
                _heard: heard,
            };
            self.card.written.borrow_mut().insert(self.id.clone(), written);
            (field, last)
        });
        let before = last.replace(Some(self.value.clone()));
        if before.is_some_and(|before| before != self.value) {
            field.update(cx, |field, cx| field.set_text(&self.value, cx));
        }
        field.update(cx, |field, _| field.set_read_only(self.sent));
        field
    }
}

fn writes(ui: &Ui, name: &str, of: Of, field: &Field) -> AnyElement {
    let (id, selector) = ui.id(name);
    let holder = ui.reply.detail.figures.stop(id.clone(), ui.md.cx);
    ui.held(ui.mark(holder.around(div().id(id.clone())), selector))
        .min_w_0()
        // The fields' own colors, on any ground.
        .rounded(px(10.))
        .child(Writes {
            card: ui.card.clone(),
            id,
            name: field.name.clone(),
            value: field.value.clone(),
            placeholder: match of {
                Of::State => field.placeholder.as_deref().unwrap_or_default().to_owned().into(),
                Of::Other => Placeholder::Text("g2rusl-other-answer"),
            },
            multiline: field.kind == FieldKind::Multiline,
            of,
            sent: ui.sent,
        })
        .into_any_element()
}

pub(super) fn field(ui: &Ui, field: &Field) -> AnyElement {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(ui.label(&field.label, field.assumed))
        .child(writes(ui, &field.name, Of::State, field))
        .into_any_element()
}

/// Which option is picked.
fn picked(choices: &Choices) -> Option<usize> {
    choices.options.iter().position(|option| option.value == choices.value)
}

pub(super) fn select(ui: &Ui, choices: &Choices) -> AnyElement {
    let (id, selector) = ui.id(&choices.name);
    let stop = ui.md.stops.stop(id.clone(), ui.md.cx);
    let options = choices
        .options
        .iter()
        .map(|option| SelectOption::new(option.label.to_string()));
    let values: Vec<Scalar> = choices.options.iter().map(|option| option.value.clone()).collect();
    let (card, name) = (ui.card.clone(), choices.name.clone());
    let pick: OnPick = Rc::new(move |at: usize, _: &mut Window, cx: &mut App| {
        if let Some(value) = values.get(at) {
            card.change(cx, |state| state.set(&name, value.clone()));
        }
    });
    let holder = stop.drawn(div().id(SharedString::from(format!("{id}-holder"))));
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(ui.label(&choices.label, choices.assumed))
        .child(ui.held(ui.mark(holder, selector)).min_w_0().child(Select::new(
            id,
            stop.focus.clone(),
            options.collect(),
            picked(choices),
            (!ui.sent).then_some(pick),
        )))
        .children(omitted(ui, choices.omitted))
        .into_any_element()
}

/// How many more there are than are shown.
pub(super) fn omitted(ui: &Ui, omitted: usize) -> Option<Div> {
    (omitted > 0).then(|| {
        let more = i18n::text_with("g2rusl-omitted", [("count", omitted.into())]);
        ui.text(&more, 12., ui.colors.soft)
    })
}

type Set = Rc<dyn Fn(&mut State) -> Result<(), Refused>>;

/// Options that are picked one of: what each sets, and its focus, for the arrows to go from one to the next.
struct Options {
    each: Rc<Vec<(FocusHandle, Set)>>,
}

impl Options {
    /// `control`, the option `at`, with the arrows.
    fn arrows(&self, ui: &Ui, control: Stateful<Div>, at: usize) -> Stateful<Div> {
        if ui.sent {
            return control;
        }
        let (each, card, way) = (self.each.clone(), ui.card.clone(), ui.way);
        control.on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let last = each.len() - 1;
            let to = match way.key(&event.keystroke.key) {
                "down" | "right" => {
                    if at == last {
                        0
                    } else {
                        at + 1
                    }
                }
                "up" | "left" => at.checked_sub(1).unwrap_or(last),
                "home" => 0,
                "end" => last,
                _ => return,
            };
            let (focus, set) = &each[to];
            window.focus(focus, cx);
            card.change(cx, |state| set(state));
            cx.stop_propagation();
        })
    }
}

/// `control`, pressed with the mouse or a key to change the card by `set`, but once a message was sent from it.
fn pressed(ui: &Ui, id: &SharedString, control: Stateful<Div>, set: Set) -> Stateful<Div> {
    let control = ui.held(control);
    if ui.sent {
        return control;
    }
    let card = ui.card.clone();
    let stop = ui.md.stops.stop(id.clone(), ui.md.cx);
    stop.presses(control, BUTTON_KEYS, move |_, cx| card.change(cx, |state| set(state)))
        .cursor_pointer()
}

fn setter(name: &Arc<str>, value: impl Into<Value>) -> Set {
    let (name, value) = (name.clone(), value.into());
    Rc::new(move |state: &mut State| state.set(&name, value.clone()))
}

/// The mark of a row that is picked: round for one of several, square for each on its own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    One,
    Each,
}

/// What a row that is picked says: its label, what is beside it and what is under it.
struct Says<'a> {
    label: &'a str,
    badge: Option<(&'a str, Tone)>,
    note: Option<&'a str>,
}

impl<'a> Says<'a> {
    fn of(option: &'a Choosable) -> Self {
        Self {
            label: &option.label,
            badge: (option.badge.as_deref()).map(|badge| (badge, option.tone.unwrap_or(Tone::Neutral))),
            note: option.note.as_deref(),
        }
    }
}

/// A row that is picked, from edge to edge.
fn pick(
    ui: &Ui,
    (id, selector): (SharedString, String),
    (mark, on): (Mark, bool),
    says: Says,
    set: Set,
    options: Option<(&Options, usize)>,
) -> AnyElement {
    let colors = ui.colors;
    let row = row(ui).items_start().id(id.clone());
    let row = pressed(ui, &id, ui.mark(row, selector), set);
    let row = match options {
        Some((options, at)) => options.arrows(ui, row, at),
        None => row,
    };
    let words = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(8.))
                .gap_y(px(4.))
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(13.))
                        .line_height(relative(1.4))
                        .font_weight(FontWeight::MEDIUM)
                        .child(SharedString::from(says.label.to_owned())),
                )
                .children(says.badge.map(|(badge, tone)| ui.badge(badge, tone, None, 20.))),
        )
        .children(says.note.map(|note| {
            div()
                .min_w_0()
                .text_size(px(12.))
                .line_height(relative(1.6))
                .text_color(colors.soft)
                .child(SharedString::from(note.to_owned()))
        }));
    let sent = ui.sent;
    let row = row.hover_along(move |row, along| {
        let round = mark == Mark::One;
        let mark = div()
            .flex_none()
            .mt(px(1.))
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(if round { 9. } else { 5. }))
            .border(px(1.5))
            .border_color(if on { colors.ink } else { colors.soft })
            .when(on, |mark| {
                mark.bg(colors.ink).child(if round {
                    div().size(px(8.)).rounded_full().bg(colors.ground).into_any_element()
                } else {
                    icon("check", 12., colors.ground).into_any_element()
                })
            });
        let ground = if on {
            colors.lit
        } else {
            colors.fill.opacity(if sent { 0. } else { along })
        };
        row.bg(ground).child(mark).child(words)
    });
    let stop = ui.md.stops.stop(id, ui.md.cx);
    row.focus_ring((!sent).then_some(&stop.focus))
        .ring_color(colors.accent)
        .inset()
        .into_any_element()
}

pub(super) fn choice(ui: &Ui, choices: &Choices) -> AnyElement {
    let at = picked(choices);
    let other = choices.other.is_some();
    let ids: Vec<(SharedString, String)> = (0..choices.options.len())
        .map(|i| ui.id(&format!("{}-{i}", choices.name)))
        .chain((choices.takes_other).then(|| ui.id(&format!("{}-other", choices.name))))
        .collect();
    let name = choices.name.clone();
    let written = choices.other.clone().unwrap_or_default();
    let set_other: Set = Rc::new(move |state: &mut State| state.set_other(&name, &written));
    let sets = (choices.options.iter())
        .map(|option| setter(&choices.name, option.value.clone()))
        .chain((choices.takes_other).then_some(set_other));
    let each = ids.iter().zip(sets).map(|((id, _), set)| {
        let stop = ui.md.stops.stop(id.clone(), ui.md.cx);
        (stop.focus, set)
    });
    let options = Options {
        each: Rc::new(each.collect()),
    };
    let drawn = ids.into_iter().enumerate().map(|(i, id)| {
        let set = options.each[i].1.clone();
        match choices.options.get(i) {
            Some(option) => {
                let on = (Mark::One, at == Some(i) && !other);
                pick(ui, id, on, Says::of(option), set, Some((&options, i)))
            }
            None => {
                let label = i18n::text("g2rusl-other");
                let says = Says {
                    label: &label,
                    badge: None,
                    note: None,
                };
                let row = pick(ui, id, (Mark::One, other), says, set, Some((&options, i)));
                let field = choices.other.as_ref().map(|text| {
                    let field = Field {
                        name: choices.name.clone(),
                        label: (&*label).into(),
                        kind: FieldKind::Text,
                        value: text.clone(),
                        placeholder: None,
                        assumed: false,
                    };
                    div()
                        .pl(px(row_room(ui) + 30.))
                        .pr(px(row_room(ui)))
                        .pt(px(4.))
                        .pb(px(14.))
                        .child(writes(ui, &format!("{}-written", choices.name), Of::Other, &field))
                });
                div().min_w_0().child(row).children(field).into_any_element()
            }
        }
    });
    let drawn: Vec<AnyElement> = drawn.collect();
    labelled(ui, &choices.label, choices.assumed)
        .child(rows(ui, drawn))
        .children(omitted(ui, choices.omitted))
        .into_any_element()
}

/// What is under a label, where there is one.
fn labelled(ui: &Ui, label: &str, assumed: bool) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .when(!label.is_empty(), |part| part.child(ui.label(label, assumed)))
}

pub(super) fn checklist(ui: &Ui, checklist: &Checklist) -> AnyElement {
    let drawn = checklist.options.iter().enumerate().map(|(i, option)| {
        let (name, value) = (checklist.name.clone(), option.value.clone());
        // In or out of the list, the others staying.
        let set: Set = Rc::new(move |state: &mut State| state.press(&name, value.clone()));
        let on = checklist.value.contains(&option.value);
        let id = ui.id(&format!("{}-{i}", checklist.name));
        pick(ui, id, (Mark::Each, on), Says::of(option), set, None)
    });
    let drawn: Vec<AnyElement> = drawn.collect();
    labelled(ui, &checklist.label, false)
        .child(rows(ui, drawn))
        .children(omitted(ui, checklist.omitted))
        .into_any_element()
}

pub(super) fn checkbox(ui: &Ui, checkbox: &Checkbox) -> AnyElement {
    let id = ui.id(&checkbox.name);
    let set = setter(&checkbox.name, !checkbox.checked);
    if !checkbox.switch {
        let says = Says {
            label: &checkbox.label,
            badge: None,
            note: None,
        };
        let row = pick(ui, id, (Mark::Each, checkbox.checked), says, set, None);
        return if ui.beside {
            div().rounded(px(12.)).overflow_hidden().child(row).into_any_element()
        } else {
            div().mx(px(-ui.pad)).child(row).into_any_element()
        };
    }
    let (id, selector) = id;
    let colors = ui.colors;
    let on = checkbox.checked;
    let row = ui.mark(div().id(id.clone()), selector);
    let row = pressed(ui, &id, row, set)
        .min_h(px(44.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(ui.label(&checkbox.label, false))
        .child(
            div()
                .flex_none()
                .w(px(44.))
                .h(px(26.))
                .p(px(3.))
                .flex()
                .rounded_full()
                .bg(if on { colors.ink } else { colors.edge })
                .when(on, |switch| switch.justify_end())
                .child(
                    div()
                        .size(px(20.))
                        .rounded_full()
                        .bg(if on { colors.ground } else { colors.soft }),
                ),
        );
    let stop = ui.md.stops.stop(id, ui.md.cx);
    row.rounded(px(8.))
        .focus_ring((!ui.sent).then_some(&stop.focus))
        .ring_color(colors.accent)
        .into_any_element()
}

pub(super) fn segment(ui: &Ui, choices: &Choices) -> AnyElement {
    let colors = ui.colors;
    let at = picked(choices);
    let ids: Vec<(SharedString, String)> = (0..choices.options.len())
        .map(|i| ui.id(&format!("{}-{i}", choices.name)))
        .collect();
    let each = ids.iter().zip(&choices.options).map(|((id, _), option)| {
        let stop = ui.md.stops.stop(id.clone(), ui.md.cx);
        (stop.focus, setter(&choices.name, option.value.clone()))
    });
    let options = Options {
        each: Rc::new(each.collect()),
    };
    let buttons = ids.into_iter().enumerate().map(|(i, (id, selector))| {
        let option = &choices.options[i];
        let on = at == Some(i);
        let button = ui.mark(div().id(id.clone()), selector);
        let button = pressed(ui, &id, button, options.each[i].1.clone())
            .min_h(px(36.))
            .max_w_full()
            .px(px(13.))
            .flex()
            .items_center()
            .gap(px(7.))
            .rounded(px(10.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM);
        let dot = option.color.and_then(|c| c.rgb(colors.theme)).map(color);
        let label = SharedString::from(option.label.to_string());
        let stop = ui.md.stops.stop(id, ui.md.cx);
        options
            .arrows(ui, button, i)
            .hover_along(move |button, along| {
                let text = if on {
                    colors.ground
                } else {
                    mix_oklab(colors.soft, colors.ink, along)
                };
                button
                    .when(on, |button| button.bg(colors.ink))
                    .text_color(text)
                    .children(dot.map(|dot| div().flex_none().size(px(9.)).rounded_full().bg(dot)))
                    .child(div().min_w_0().child(label))
            })
            .focus_ring((!ui.sent).then_some(&stop.focus))
            .ring_color(colors.accent)
            .into_any_element()
    });
    let buttons: Vec<AnyElement> = buttons.collect();
    div()
        .min_w_0()
        .flex()
        .child(
            div()
                .max_w_full()
                .flex()
                .flex_wrap()
                .gap(px(2.))
                .p(px(4.))
                .rounded(px(14.))
                .bg(colors.fill)
                .children(buttons),
        )
        .into_any_element()
}

pub(super) fn step(ui: &Ui, step: &Step) -> AnyElement {
    let (colors, way) = (ui.colors, ui.way);
    let button = |name: &str, mark: &'static str, to: f64, can: bool| {
        let (id, selector) = ui.id(&format!("{}-{name}", step.name));
        let button = ui.mark(div().id(id.clone()), selector);
        let button = if can {
            pressed(ui, &id, button, setter(&step.name, to))
        } else {
            ui.held(button)
        };
        let stop = ui.md.stops.stop(id, ui.md.cx);
        button
            .flex_none()
            .size(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(colors.edge)
            .when(!can, |button| button.opacity(0.35))
            .hover_along(move |button, along| {
                button
                    .bg(colors.fill.opacity(if can { along } else { 0. }))
                    .child(way.icon(mark, 16., colors.ink))
            })
            .focus_ring((can && !ui.sent).then_some(&stop.focus))
            .ring_color(colors.accent)
            .into_any_element()
    };
    let back = button(
        "back",
        "chevron-left",
        (step.value - 1.).max(step.min),
        step.value > step.min,
    );
    let next = button(
        "next",
        "chevron-right",
        (step.value + 1.).min(step.max),
        step.value < step.max,
    );
    let value = with_unit(step.value, step.unit.as_deref());
    div()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(back)
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(6.))
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .child(SharedString::from(format!("{}\u{3000}{value}", step.label)))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(colors.soft)
                        .child(SharedString::from(format!("/ {}", number(step.max)))),
                ),
        )
        .child(next)
        .into_any_element()
}

pub(super) fn play(ui: &Ui, play: &Play) -> AnyElement {
    let set = setter(&play.name, !play.on);
    let mark = if play.on { "pause" } else { "play" };
    turns(ui, &play.name, &play.label, mark, move |card, cx| {
        card.change(cx, |state| set(state));
    })
}

/// The button that turns `name` on and off, by `press`.
pub(super) fn turns(
    ui: &Ui,
    name: &str,
    label: &str,
    mark: &'static str,
    press: impl Fn(&Card, &mut App) + 'static,
) -> AnyElement {
    let colors = ui.colors;
    let (id, selector) = ui.id(name);
    let button = ui.held(ui.mark(div().id(id.clone()), selector));
    let (stop, sent) = (ui.md.stops.stop(id, ui.md.cx), ui.sent);
    let button = if sent {
        button
    } else {
        let card = ui.card.clone();
        stop.presses(button, BUTTON_KEYS, move |_, cx| press(&card, cx))
            .cursor_pointer()
    };
    let label = SharedString::from(label.to_owned());
    let button = button
        .max_w_full()
        .min_h(px(44.))
        .pl(px(12.))
        .pr(px(16.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(11.))
        .border_1()
        .border_color(colors.edge)
        .font_weight(FontWeight::MEDIUM)
        .hover_along(move |button, along| {
            button
                .bg(colors.fill.opacity(if sent { 0. } else { along }))
                .child(icon(mark, 18., colors.ink))
                .child(div().min_w_0().child(label))
        })
        .focus_ring((!sent).then_some(&stop.focus))
        .ring_color(colors.accent);
    div().min_w_0().flex().child(button).into_any_element()
}

/// What is pressed in a drawing, the `order`th of it, for the keys: the mouse presses it where it is drawn
/// ([`super::picture`]), which moves.
pub(super) fn press(ui: &Ui, press: &Press, order: usize) -> (Stateful<Div>, FocusHandle) {
    let (id, selector) = ui.id(&format!("press-{}-{order}", press.name));
    let control = ui.mark(div().id(id.clone()), selector);
    let stop = ui.md.stops.stop(id, ui.md.cx);
    if ui.sent {
        return (control, stop.focus);
    }
    let (card, name, value) = (ui.card.clone(), press.name.clone(), press.value.clone());
    let control = on_keys(
        stop.drawn(control).track_focus(&stop.focus),
        BUTTON_KEYS,
        move |_, cx| card.change(cx, |state| state.press(&name, value.clone())),
    );
    (control, stop.focus)
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a card's tree, in the card's five colors: words, values, marks and lists here, and the others in the
//! modules beside this one.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use egpui::{AnimatedNumber, WaveSlider};
use g2rusl::tree::{Align, Callout, Direction, Gap, Look, NodeId, Part, Shown, Stack, Theme, TimeFormat, Tone};
use g2rusl::{Format, Piece, Tree, format_number};
use gasho_gpui::reply_visual::cards::layout;
use gasho_gpui::usage::{now_ms, parse_iso, relative_time};
use gasho_gpui::{i18n, local_time};
use gpui::{
    Animation, AnyElement, App, Div, ElementId, FontWeight, Hsla, MouseButton, Pixels, Point, Rgba, SharedString, Svg,
    Window, div, prelude::*, px, relative,
};

use super::card::Card;
use super::themed::themed;
use super::{STILL, controls, picture, scene, send, sound};
use crate::ui::anim::{HoverColorsExt, Motion, mix_oklab, motion_reduced};
use crate::ui::conversation_pick::{Kind, Path};
use crate::ui::detail::place;
use crate::ui::focus_ring::FocusRingExt;
use crate::ui::fonts::sans;
use crate::ui::icons::{self, icon};
use crate::ui::markdown_view::{Md, Reply};
use crate::ui::reading;
use crate::ui::reply_visuals::{self, figure, said};
use crate::ui::tab_stops::{BUTTON_KEYS, LINK_KEYS};
use crate::ui::theme::{BACKGROUND, FOREGROUND, MUTED_FG, NEUTRAL_700, RADIUS_XL, is_light, rgb};

/// The colors of a card: its theme's five, and those made of them.
#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) theme: Theme,
    pub(super) ground: Hsla,
    pub(super) ink: Hsla,
    pub(super) soft: Hsla,
    pub(super) faint: Hsla,
    pub(super) accent: Hsla,
    /// The lines between rows, and the edges of what is pressed.
    pub(super) line: Hsla,
    pub(super) edge: Hsla,
    /// The grounds of what is pressed, and of what is picked.
    pub(super) fill: Hsla,
    pub(super) lit: Hsla,
    good: Hsla,
    warn: Hsla,
    bad: Hsla,
    /// Its ground is dark, and egpui's parts on it are drawn as on a dark one.
    dark: bool,
}

/// A color of g2rusl's as gpui has it.
pub(super) fn color([r, g, b]: [u8; 3]) -> Hsla {
    rgb(u32::from_be_bytes([0, r, g, b])).into()
}

/// `n` as it is written, with no unit.
pub(super) fn number(n: f64) -> String {
    let pieces = format_number(Some(n), &Format::default());
    pieces.into_iter().map(|piece| piece.text).collect()
}

impl Palette {
    pub(super) fn of(theme: Theme) -> Self {
        Self::made(theme, theme.colors().map(color))
    }

    /// Of a card that names no theme and has nothing drawn: what is around it.
    pub(super) fn of_the_screen() -> Self {
        // For what has a color of its own, and the accent, which no theme of Gasho's has.
        let theme = if is_light() { Theme::Paper } else { Theme::Ink };
        let accent = color(theme.colors()[4]);
        let colors = [BACKGROUND(), FOREGROUND(), MUTED_FG(), NEUTRAL_700()].map(Hsla::from);
        let [ground, ink, soft, faint] = colors;
        Self::made(theme, [ground, ink, soft, faint, accent])
    }

    fn made(theme: Theme, [ground, ink, soft, faint, accent]: [Hsla; 5]) -> Self {
        let on = Rgba::from(ground);
        let light = on.r * 0.3 + on.g * 0.59 + on.b * 0.11;
        // On a colored ground, in light tints; on a light one, in dark ones.
        let (good, warn, bad) = match light {
            0.6.. => (0x04704f, 0x8f4a05, 0xb91c1c),
            0.12.. => (0xb9f6d8, 0xffe39a, 0xffc2c2),
            _ => (0x34d399, 0xfbbf24, 0xff6467),
        };
        let mixed = |part: f32| mix_oklab(ground, ink, part);
        Self {
            theme,
            ground,
            ink,
            soft,
            faint,
            accent,
            line: mixed(0.12),
            edge: mixed(0.26),
            fill: mixed(0.06),
            lit: mixed(0.13),
            good: rgb(good).into(),
            warn: rgb(warn).into(),
            bad: rgb(bad).into(),
            dark: light <= 0.6,
        }
    }

    pub(super) fn tone(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.ink,
            Tone::Accent => self.accent,
            Tone::Success => self.good,
            Tone::Warning => self.warn,
            Tone::Danger => self.bad,
        }
    }

    /// egpui's theme on it.
    pub(super) fn egpui(&self, text: Hsla) -> egpui::Theme {
        let theme = if self.dark {
            egpui::Theme::dark()
        } else {
            egpui::Theme::light()
        };
        egpui::Theme {
            bg: self.ground,
            surface: self.fill,
            surface_hover: self.lit,
            surface_raised: self.lit,
            border: self.line,
            border_hover: self.edge,
            text_primary: text,
            text_secondary: self.soft,
            accent_ring: self.accent,
            font_sans: sans().into(),
            // The figures are in the text's own font, whose digits are as wide as each other.
            font_mono: sans().into(),
            ..theme
        }
    }
}

/// The way a card goes: that its words are read, whichever way the screen is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// As the screen, from the left or from the right.
    Screen,
    /// From the left, on a screen that is read from the right.
    FromLeft,
}

impl Way {
    /// Of a card of these `words`: as a figure of a reply, one with none read from the right starts at the left.
    pub(super) fn of(words: &str) -> Self {
        if i18n::reads_right_to_left() && !reading::has_right_to_left(words) {
            Self::FromLeft
        } else {
            Self::Screen
        }
    }

    /// `child`, drawn this way. What is drawn over the conversation is out of the card, and told of its own.
    pub(super) fn drawn(self, child: impl IntoElement) -> AnyElement {
        match self {
            Self::Screen => child.into_any_element(),
            Self::FromLeft => reading::left_to_right(child),
        }
    }

    /// The key that does in a card from left to right what `key` does in this one.
    pub(super) fn key(self, key: &str) -> &str {
        match self {
            Self::Screen => reading::along(key),
            Self::FromLeft => key,
        }
    }

    /// The icon `name`, whose arrow goes with the card.
    pub(super) fn icon(self, name: &'static str, size: f32, color: Hsla) -> Svg {
        let icon = icon(name, size, color);
        match self {
            Self::Screen => icon,
            Self::FromLeft => icon.path(format!("icons/{name}.svg")),
        }
    }
}

/// A card being drawn.
pub(super) struct Ui<'a> {
    pub(super) card: &'a Rc<Card>,
    pub(super) md: &'a Md<'a>,
    pub(super) reply: &'a Reply<'a>,
    /// What its ids start with.
    pub(super) key: &'a str,
    pub(super) path: &'a Path,
    pub(super) colors: Palette,
    pub(super) tree: Rc<Tree>,
    /// How wide what is being drawn is.
    pub(super) room: Cell<f32>,
    /// How far rows go out to the card's edges: not at all beside a picture.
    pub(super) pad: f32,
    pub(super) beside: bool,
    /// How far the card's edges are from what it holds.
    pub(super) edge: f32,
    /// Its sliders are in two columns.
    pub(super) columns: bool,
    pub(super) narrow: bool,
    pub(super) sent: bool,
    pub(super) way: Way,
    /// What became of its message was said at a button: under the card, where none is drawn to say it.
    pub(super) answered: Cell<bool>,
    pub(super) ids: RefCell<HashSet<String>>,
    pub(super) counts: RefCell<HashMap<&'static str, usize>>,
}

impl Ui<'_> {
    /// The id of a control `name`: another of the same name in the card has its order after it.
    pub(super) fn id(&self, name: &str) -> (SharedString, String) {
        let mut ids = self.ids.borrow_mut();
        let mut own = format!("g2-{name}");
        let mut again = 0;
        while !ids.insert(own.clone()) {
            again += 1;
            own = format!("g2-{name}-again-{again}");
        }
        (format!("{}-{own}", self.key).into(), own)
    }

    /// How many of `what` were drawn before.
    pub(super) fn count(&self, what: &'static str) -> usize {
        let mut counts = self.counts.borrow_mut();
        let count = counts.entry(what).or_default();
        *count += 1;
        *count - 1
    }

    /// `part`, found by the tests as `selector`.
    pub(super) fn mark<E: InteractiveElement>(&self, part: E, selector: impl Into<String>) -> E {
        let selector = selector.into();
        #[cfg(all(test, target_os = "linux"))]
        self.card.selectors.borrow_mut().push(selector.clone());
        part.debug_selector(move || selector)
    }

    /// `text` to be picked from.
    pub(super) fn said(&self, kind: Kind, name: &str, text: impl Into<SharedString>) -> AnyElement {
        said(self.md, self.path, kind, format!("{}-{name}", self.key), text)
    }

    /// `text` in `color` and `size`, to be picked from, on as many lines as it takes.
    pub(super) fn text(&self, text: &str, size: f32, color: Hsla) -> Div {
        let name = format!("text-{}", self.count("text"));
        div()
            .min_w_0()
            .text_size(px(size))
            .text_color(color)
            .child(self.said(Kind::Block, &name, text.to_owned()))
    }

    /// The label of a control, with 「仮の値」 while its value is a guess.
    pub(super) fn label(&self, label: &str, assumed: bool) -> Div {
        div()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(8.))
            .text_size(px(13.))
            .line_height(relative(1.4))
            .font_weight(FontWeight::MEDIUM)
            .child(div().min_w_0().child(SharedString::from(label.to_owned())))
            .when(assumed, |label| {
                label.child(
                    div()
                        .flex_none()
                        .text_size(px(12.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(self.colors.warn)
                        .child(SharedString::from(i18n::text("g2rusl-guess"))),
                )
            })
    }

    fn nodes(&self, nodes: &[NodeId]) -> Vec<AnyElement> {
        nodes.iter().map(|&id| self.node(id)).collect()
    }

    /// `control`, which is worked with the mouse: a press on it is none of the text near it, which a drag from it would
    /// pick.
    pub(super) fn held<E: InteractiveElement>(&self, control: E) -> E {
        let picks = self.md.picks.clone();
        control.on_mouse_down(MouseButton::Left, move |event, window, _| {
            picks.hold(in_window(event.position, window));
        })
    }

    /// The part `id` of the card.
    pub(super) fn node(&self, id: NodeId) -> AnyElement {
        let tree = self.tree.clone();
        let Some(node) = tree.node(id) else {
            return div().into_any_element();
        };
        if let Some(values) = layout::values(&tree, id) {
            return self.values(&tree, &values);
        }
        let colors = self.colors;
        match &node.part {
            // One card is not in another.
            Part::Card(_) => div().into_any_element(),
            Part::Stack(stack) => self.stack(stack),
            Part::Section(section) => div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    self.text(&section.title, 13., colors.ink)
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(self.column(&section.children, 16.))
                .into_any_element(),
            Part::Disclosure(disclosure) => self.disclosure(&disclosure.summary, disclosure.open, &disclosure.children),
            Part::Divider => div().h(px(1.)).bg(colors.line).into_any_element(),
            Part::Text(text) => {
                let (size, tint) = match text.style {
                    Look::Normal | Look::Strong => (14., colors.ink),
                    Look::Muted => (13., colors.soft),
                    Look::Small => (12., colors.soft),
                    Look::Heading => (16., colors.ink),
                };
                let tint = if text.tone == Tone::Neutral {
                    tint
                } else {
                    colors.tone(text.tone)
                };
                self.text(&text.text, size, tint)
                    .when(matches!(text.style, Look::Strong | Look::Heading), |text| {
                        text.font_weight(FontWeight::BOLD)
                    })
                    .into_any_element()
            }
            Part::Value(_) => self.values(&tree, &[id]),
            Part::Badge(badge) => self
                .badge(&badge.label, badge.tone, badge.icon.as_deref(), 24.)
                .into_any_element(),
            Part::Callout(callout) => self.callout(callout),
            Part::Progress(progress) => {
                let value = progress.value.unwrap_or(0.).clamp(0., 1.) as f32;
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(self.label(&progress.label, false))
                    .child(
                        div()
                            .h(px(4.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(colors.lit)
                            .child(div().h_full().w(relative(value)).rounded_full().bg(colors.accent)),
                    )
                    .into_any_element()
            }
            Part::Code(code) => self.code(code.language.as_deref().unwrap_or(""), &code.text),
            Part::Diff(diff) => self.code("diff", &diff.text),
            Part::Time(time) => self
                .text(&time_text(&time.at, time.format), 13., colors.soft)
                .into_any_element(),
            Part::Link(link) => self.link(&link.label, &link.url),
            Part::Rows(rows) => {
                let rows = self.nodes(&rows.children);
                self.mark(controls::rows(self, rows), "g2-rows").into_any_element()
            }
            Part::Row(row) => {
                let mark = row.icon.as_deref().and_then(known_icon);
                let row_words = div()
                    .flex_1()
                    .min_w(px(96.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(self.text(&row.title, 13., colors.ink).font_weight(FontWeight::MEDIUM))
                    .children(row.subtitle.as_ref().map(|text| self.text(text, 12., colors.soft)));
                controls::row(self)
                    .children(mark.map(|name| self.way.icon(name, 16., colors.soft)))
                    .child(row_words)
                    .when(!row.trailing.is_empty(), |line| {
                        line.child(
                            div()
                                .min_w_0()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_end()
                                .gap(px(8.))
                                .children(self.nodes(&row.trailing)),
                        )
                    })
                    .into_any_element()
            }
            Part::Slider(slider) => controls::slider(self, slider),
            Part::Field(field) => controls::field(self, field),
            Part::Select(choices) => controls::select(self, choices),
            Part::Segment(choices) => controls::segment(self, choices),
            Part::Choice(choices) => controls::choice(self, choices),
            Part::Checkbox(checkbox) => controls::checkbox(self, checkbox),
            Part::Checklist(checklist) => controls::checklist(self, checklist),
            Part::Step(step) => controls::step(self, step),
            Part::Play(play) => controls::play(self, play),
            Part::Send(button) => send::send(self, id, button),
            Part::Reset(reset) => send::reset(self, reset),
            Part::Canvas(canvas) => picture::canvas(self, id, canvas),
            Part::Plot(plot) => picture::plot(self, id, plot),
            Part::Scene(solids) => scene::scene(self, id, solids),
            Part::Sound(played) => sound::sound(self, played),
            Part::Figure(spec) => self.figure(spec),
        }
    }

    fn column(&self, children: &[NodeId], gap: f32) -> Div {
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(gap))
            .children(self.nodes(children))
    }

    fn stack(&self, stack: &Stack) -> AnyElement {
        let gap = |small, medium, large| match stack.gap {
            Gap::None => 0.,
            Gap::Small => small,
            Gap::Medium => medium,
            Gap::Large => large,
        };
        if stack.direction == Direction::Column {
            let column = self.column(&stack.children, gap(8., 16., 22.));
            return match stack.align {
                Align::Start => column.items_start(),
                Align::Center => column.items_center(),
                Align::End => column.items_end(),
                Align::Stretch => column,
            }
            .into_any_element();
        }
        // What is written in or slid is as wide as there is room for; the others as wide as they are.
        let room = self.room.get();
        let each = layout::each(room, self.beside);
        let children = stack.children.iter().map(|&id| {
            let grows = matches!(
                self.tree.node(id).map(|node| &node.part),
                Some(
                    Part::Slider(_)
                        | Part::Field(_)
                        | Part::Select(_)
                        | Part::Progress(_)
                        | Part::Choice(_)
                        | Part::Checklist(_)
                        | Part::Canvas(_)
                        | Part::Scene(_)
                        | Part::Plot(_)
                        | Part::Figure(_)
                        | Part::Stack(_)
                        | Part::Section(_)
                )
            );
            if !grows {
                return div().min_w_0().max_w_full().child(self.node(id)).into_any_element();
            }
            self.room.set(each);
            let part = div().w(px(each)).max_w_full().flex_grow(1.).child(self.node(id));
            self.room.set(room);
            part.into_any_element()
        });
        let children: Vec<AnyElement> = children.collect();
        let row = div()
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap_x(px(gap(8., 14., 24.)))
            .gap_y(px(gap(8., 12., 14.)));
        let row = match stack.align {
            Align::Start => row.items_start(),
            Align::End => row.items_end(),
            Align::Center | Align::Stretch => row.items_center(),
        };
        row.when(stack.spread, |row| row.justify_between())
            .children(children)
            .into_any_element()
    }

    fn disclosure(&self, summary: &str, open: bool, children: &[NodeId]) -> AnyElement {
        let at = self.count("open");
        let open = self.card.unfolded.borrow().get(&at).copied().unwrap_or(open);
        let (id, selector) = self.id(&format!("open-{at}"));
        let stop = self.md.stops.stop(id.clone(), self.md.cx);
        let (card, colors) = (self.card.clone(), self.colors);
        let head = self.held(self.mark(div().id(id), selector));
        let summary = SharedString::from(summary.to_owned());
        let pad = self.pad;
        let head = stop
            .presses(head, BUTTON_KEYS, move |_, cx| {
                card.unfolded.borrow_mut().insert(at, !open);
                card.redraw(cx);
            })
            .min_h(px(48.))
            .px(px(pad))
            .py(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover_along(move |head, along| {
                head.bg(colors.fill.opacity(along))
                    .child(div().min_w_0().child(summary))
                    .child(icon(if open { "chevron-up" } else { "chevron-down" }, 16., colors.soft))
            })
            .focus_ring(Some(&stop.focus))
            .ring_color(colors.accent)
            .inset();
        // Rows end with a line of their own.
        let last = children
            .last()
            .and_then(|&id| self.tree.node(id))
            .map(|node| &node.part);
        let lined = open && matches!(last, Some(Part::Rows(_)));
        div()
            .min_w_0()
            .mx(px(-pad))
            .border_t_1()
            .when(!lined, |part| part.border_b_1())
            .border_color(colors.line)
            .child(head)
            .when(open, |part| {
                part.child(
                    div()
                        .px(px(pad))
                        .pb(px(if lined { 0. } else { 16. }))
                        .text_size(px(13.))
                        .text_color(colors.soft)
                        .child(self.column(children, 12.)),
                )
            })
            .into_any_element()
    }

    pub(super) fn badge(&self, label: &str, tone: Tone, mark: Option<&str>, height: f32) -> Div {
        let tint = self.colors.tone(tone);
        let ground = if tone == Tone::Neutral {
            self.colors.lit
        } else {
            mix_oklab(self.colors.ground, tint, 0.14)
        };
        div()
            .flex_none()
            .max_w_full()
            .min_h(px(height))
            .px(px(if height < 24. { 8. } else { 10. }))
            .flex()
            .items_center()
            .gap(px(5.))
            .rounded(px(height / 2.))
            .bg(ground)
            .text_size(px(12.))
            .line_height(relative(1.3))
            .font_weight(FontWeight::MEDIUM)
            .text_color(tint)
            .children(mark.and_then(known_icon).map(|name| self.way.icon(name, 13., tint)))
            .child(div().min_w_0().child(SharedString::from(label.to_owned())))
    }

    fn callout(&self, callout: &Callout) -> AnyElement {
        let colors = self.colors;
        let tint = if callout.tone == Tone::Neutral {
            colors.soft
        } else {
            colors.tone(callout.tone)
        };
        let mark = match callout.tone {
            Tone::Neutral | Tone::Accent => "info",
            Tone::Success => "circle-check",
            Tone::Warning => "triangle-alert",
            Tone::Danger => "circle-alert",
        };
        div()
            .min_w_0()
            .flex()
            .gap(px(12.))
            .px(px(16.))
            .py(px(14.))
            .rounded(px(14.))
            .bg(mix_oklab(colors.ground, tint, 0.11))
            .child(div().mt(px(1.)).child(icon(mark, 18., tint)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .children(
                        (callout.title.as_ref())
                            .map(|title| self.text(title, 13., colors.ink).font_weight(FontWeight::BOLD)),
                    )
                    .child(self.text(&callout.body, 13., colors.ink)),
            )
            .into_any_element()
    }

    fn code(&self, language: &str, text: &str) -> AnyElement {
        let key = format!("{}-code-{}", self.key, self.count("code"));
        self.md.code_block(&key, language, text, self.path).into_any_element()
    }

    fn link(&self, label: &str, url: &str) -> AnyElement {
        let colors = self.colors;
        let label = SharedString::from(label.to_owned());
        let (id, selector) = self.id("link");
        if !opens(url) {
            return div().text_color(colors.soft).child(label).into_any_element();
        }
        let stop = self.md.stops.stop(id.clone(), self.md.cx);
        let url = url.to_owned();
        let link = self.held(self.mark(div().id(id), selector));
        let link = stop
            .presses(link, LINK_KEYS, move |_, cx| cx.open_url(&url))
            .max_w_full()
            .rounded(px(4.))
            .underline()
            .text_color(colors.ink)
            .cursor_pointer()
            .child(label)
            .focus_ring(Some(&stop.focus))
            .ring_color(colors.accent);
        div().min_w_0().flex().child(link).into_any_element()
    }

    /// The same figures as a `gasho-ui` block's, drawn as those are.
    fn figure(&self, spec: &serde_json::Value) -> AnyElement {
        let key = format!("{}-figure-{}", self.key, self.count("figure"));
        let read = (self.reply.detail.transcript_cache).visual(&spec.to_string(), self.reply.data_table);
        let figure = match (&read.visual, &read.check.spec) {
            (Some(visual), Some(spec)) => figure(&key, visual, spec, self.md, self.reply, self.path),
            _ => reply_visuals::not_drawn(&key, &read, &spec.to_string(), self.md, self.reply, self.path),
        };
        if self.colors.dark != is_light() {
            return figure;
        }
        // It is in the colors of the screen, which are not read on this ground.
        div()
            .min_w_0()
            .p(px(16.))
            .rounded(px(RADIUS_XL))
            .bg(BACKGROUND())
            .text_color(FOREGROUND())
            .child(figure)
            .into_any_element()
    }

    /// The values `ids`, beside each other: the fewer they are, the larger.
    fn values(&self, tree: &Tree, ids: &[NodeId]) -> AnyElement {
        let size = layout::value_size(ids.len(), self.beside, self.narrow);
        let values = ids.iter().filter_map(|&id| match &tree.node(id)?.part {
            Part::Value(shown) => Some(self.value(id, shown, size)),
            _ => None,
        });
        let values: Vec<AnyElement> = values.collect();
        let (x, y) = if self.beside { (20., 14.) } else { (28., 18.) };
        div()
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap_x(px(x))
            .gap_y(px(y))
            .children(values)
            .into_any_element()
    }

    fn value(&self, id: NodeId, shown: &Shown, size: f32) -> AnyElement {
        let colors = self.colors;
        // Smaller where it would go out of the card: a digit is some 0.6 of its size wide, and other letters 1.
        let (mut numbers, mut units) = (0., 0.);
        for piece in &shown.pieces {
            let letters: f32 = piece.text.chars().map(|c| if c.is_ascii() { 0.62 } else { 1. }).sum();
            if piece.unit {
                units += letters;
                // The room around it.
                numbers += 0.35;
            } else {
                numbers += letters;
            }
        }
        let layout::Figures { size, unit, wide } = layout::figures(numbers, units, size, self.room.get());
        let tint = if self.sent {
            mix_oklab(colors.ground, colors.tone(shown.tone), 0.5)
        } else {
            colors.tone(shown.tone)
        };
        let soft = if self.sent {
            mix_oklab(colors.ground, colors.soft, 0.5)
        } else {
            colors.soft
        };
        let theme = colors.egpui(tint);
        let (card, key) = (self.card.clone(), format!("{}-g2-value-{id}", self.key));
        let (first, way) = (Rc::new(shown.pieces.clone()), self.way);
        let count = self.count("value");
        #[cfg(all(test, target_os = "linux"))]
        (self.card.selectors.borrow_mut()).extend(["figures", "unit"].map(|part| format!("g2-{part}-{count}")));
        let figures = Motion::new(SharedString::from(key.clone()), Animation::new(STILL), move |along| {
            // The one drawn over the conversation follows the card; the one that holds its place is as it was.
            let pieces = match card.tree().node(id).map(|node| &node.part) {
                Some(Part::Value(shown)) if along > 0. => Rc::new(shown.pieces.clone()),
                _ => first.clone(),
            };
            way.drawn(Figures {
                key: key.clone().into(),
                card: card.clone(),
                pieces,
                count,
                size,
                unit,
                tint,
                soft,
                theme: theme.clone(),
                rolls: along > 0.,
            })
        })
        .reduced_to(1.);
        self.mark(div(), format!("g2-value-{count}"))
            .flex_1()
            // Told, as gpui would keep the label on one line.
            .min_w(px(layout::value_room(&shown.label, wide).min(self.room.get())))
            .max_w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(colors.soft)
                    .child(SharedString::from(shown.label.to_string())),
            )
            .child(div().mt_auto().pt(px(6.)).flex().child(place(figures, self.md.layer)))
            .children((shown.note.as_ref()).map(|note| {
                div()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .text_color(colors.soft)
                    .child(SharedString::from(note.to_string()))
            }))
            .into_any_element()
    }
}

/// The pieces of a value, its numbers large, each digit rolling to the next as egpui's `AnimatedNumber` has it, and its
/// units small. While a clock moves them, or where the OS asks for less motion, they stand as they are.
#[derive(IntoElement)]
struct Figures {
    key: SharedString,
    card: Rc<Card>,
    pieces: Rc<Vec<Piece>>,
    /// Which of the card's values it is.
    count: usize,
    size: f32,
    unit: f32,
    tint: Hsla,
    soft: Hsla,
    theme: egpui::Theme,
    /// Not the one that holds the place, whose frames would be the conversation's.
    rolls: bool,
}

impl RenderOnce for Figures {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let still = !self.rolls || motion_reduced(cx) || self.card.is_running();
        let (size, unit, count) = (self.size, self.unit, self.count);
        let pieces = self.pieces.iter().enumerate().map(|(i, piece)| {
            let text = piece.text.trim();
            if piece.unit {
                return div()
                    .flex_none()
                    .ml(px(if i == 0 { 0. } else { unit * 0.2 }))
                    .mr(px(unit * 0.14))
                    // Set up to the numbers' baseline: the less, the larger it is to them.
                    .mb(px((size - unit) * 0.155 / (1. - layout::UNIT)))
                    .text_size(px(unit))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.soft)
                    .child(SharedString::from(text.to_owned()))
                    .debug_selector(move || format!("g2-unit-{count}"))
                    .into_any_element();
            }
            match number_of(text).filter(|_| !still) {
                Some((value, decimals, grouped)) => {
                    let id = ElementId::from(SharedString::from(format!("{}-{i}", self.key)));
                    let number = AnimatedNumber::new(id, value).decimals(decimals).use_grouping(grouped);
                    // Its digits are each a part of their own.
                    reading::left_to_right(number)
                }
                None => SharedString::from(text.to_owned()).into_any_element(),
            }
        });
        let line = div()
            .flex()
            .items_end()
            .whitespace_nowrap()
            .font_family(sans())
            .text_size(px(size))
            .line_height(relative(1.15))
            .font_weight(FontWeight::BOLD)
            .text_color(self.tint)
            .debug_selector(move || format!("g2-figures-{count}"))
            .children(pieces);
        themed(self.theme, line)
    }
}

/// `text` as a number that `AnimatedNumber` writes the same: its value, its decimals and whether it is grouped.
fn number_of(text: &str) -> Option<(f64, usize, bool)> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    let plain = !whole.is_empty()
        && whole.bytes().all(|b| b.is_ascii_digit() || b == b',')
        && decimals.bytes().all(|b| b.is_ascii_digit())
        && digits.len() <= 18
        && !digits.ends_with('.');
    let value: f64 = text.replace(',', "").parse().ok().filter(|_| plain)?;
    Some((value, decimals.len(), whole.contains(',')))
}

/// `at`, an ISO 8601 time, as `format` has it here; as it is written where it is no time.
fn time_text(at: &str, format: TimeFormat) -> String {
    let Some(ms) = parse_iso(at) else {
        return at.to_owned();
    };
    let offset = local_time::offset_seconds((ms / 1000.) as i64);
    let whole = local_time::date_time(ms, offset);
    match format {
        TimeFormat::Relative => relative_time(ms, now_ms()),
        TimeFormat::Date => whole.split(' ').next().unwrap_or(&whole).to_owned(),
        TimeFormat::DateTime => whole,
        TimeFormat::TimeOfDay => local_time::clock_time(ms, offset),
    }
}

/// The icon an agent named, where there is one of the name.
fn known_icon(name: &str) -> Option<&'static str> {
    icons::ICONS
        .iter()
        .map(|(known, _)| *known)
        .find(|known| *known == name)
}

/// Where `position` in what is drawn now is in the conversation around it, whose text is picked by that: other than here
/// where only one of them goes from right to left.
pub(super) fn in_window(position: Point<Pixels>, window: &Window) -> Point<Pixels> {
    (window.horizontal_map()).point_in(window.outer_horizontal_map(), position)
}

/// Whether a card's link opens: an https address alone.
pub(super) fn opens(url: &str) -> bool {
    url.starts_with("https://") && url::Url::parse(url).is_ok_and(|url| url.scheme() == "https" && url.has_host())
}

/// A slider of egpui's in the card's colors.
pub(super) fn wave(ui: &Ui, slider: WaveSlider) -> AnyElement {
    let slider = themed(ui.colors.egpui(ui.colors.ink), slider);
    match ui.way {
        Way::Screen => reading::keys_along(slider),
        Way::FromLeft => slider.into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{self, builtin::BuiltinTheme};

    #[test]
    fn a_value_is_rolled_only_where_it_is_written_as_it_is() {
        assert_eq!(number_of("4,333"), Some((4333., 0, true)));
        assert_eq!(number_of("17"), Some((17., 0, false)));
        assert_eq!(number_of("-1.50"), Some((-1.5, 2, false)));
        for text in ["", "-", ".5", "1.", "+3", "1e3", "そのまま", "9:07", "—", "１"] {
            assert_eq!(number_of(text), None, "{text}");
        }
    }

    #[test]
    fn the_colors_are_the_theme_s_and_egpui_s_parts_are_light_on_a_light_ground() {
        assert!(Palette::of(Theme::Ink).dark && Palette::of(Theme::Ocean).dark);
        assert!(!Palette::of(Theme::Paper).dark && !Palette::of(Theme::Rose).dark);
        assert_eq!(Palette::of(Theme::Ink).tone(Tone::Success), rgb(0x34d399).into());
        assert_eq!(Palette::of(Theme::Paper).tone(Tone::Danger), rgb(0xb91c1c).into());
    }

    /// WCAG 2.1's contrast of `text` on `ground`.
    fn contrast(text: Hsla, ground: Hsla) -> f32 {
        let light = |color: Hsla| {
            let color = gpui::Rgba::from(color);
            let line = |part: f32| match part {
                0.04045.. => ((part + 0.055) / 1.055).powf(2.4),
                _ => part / 12.92,
            };
            0.2126 * line(color.r) + 0.7152 * line(color.g) + 0.0722 * line(color.b) + 0.05
        };
        let (text, ground) = (light(text), light(ground));
        text.max(ground) / text.min(ground)
    }

    #[test]
    fn the_colors_of_the_screen_are_read_in_each_theme_of_the_settings() {
        let ink = Palette::of(Theme::Ink);
        let own = Palette::of_the_screen();
        for (own, ink) in [
            (own.ground, ink.ground),
            (own.ink, ink.ink),
            (own.soft, ink.soft),
            (own.accent, ink.accent),
            (own.line, ink.line),
            (own.fill, ink.fill),
        ] {
            assert_eq!(own, ink, "Gasho's own are those a card always had");
        }
        for theme in BuiltinTheme::ALL {
            theme::set(&theme.values());
            let own = Palette::of_the_screen();
            assert_eq!(own.ground, BACKGROUND().into());
            assert_eq!(own.dark, !is_light(), "{theme:?}");
            let tones = [Tone::Neutral, Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger];
            for text in tones.map(|tone| own.tone(tone)) {
                let ratio = contrast(text, own.ground);
                assert!(ratio >= 4.5, "{theme:?}: {ratio:.2}");
            }
            assert_eq!(own.soft, MUTED_FG().into(), "{theme:?}");
        }
    }

    #[test]
    fn a_time_is_written_in_the_form_asked_for() {
        assert_eq!(time_text("近いうち", TimeFormat::Date), "近いうち");
        let day = time_text("2026-12-23T03:00:00Z", TimeFormat::Date);
        assert!(day.starts_with("2026/12/2"), "{day}");
    }
}

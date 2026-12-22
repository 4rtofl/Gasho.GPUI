// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The effort level picked on a slider that opens over its button, as gasho-web's `EffortSlider`
//! (`components/session-controls.tsx`, the SDK's MessageInput, 4rtofl/Gasho.Epic#649): the levels lowest first, from
//! left to right, with the name of each under them. It takes the keys as Radix's slider does (←→↑↓, Home, End, Page Up
//! and Page Down), a press or a drag on it, and a click on a level's name.

use crate::ui::theme::rgb;
use gasho_gpui::i18n;
use gpui::{
    ClickEvent, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, deferred, div, prelude::*, px,
    relative, rgba,
};

use super::Root;
use super::anim::{HoverColors, HoverColorsExt, Listeners};
use super::composer::picker_face;
use super::reading;
use super::settings::agent_effort;
use super::theme::*;

/// The width of the popover (`w-72`), its padding (`p-3`), and the slider's thumb (`size-4`).
const WIDTH: f32 = 288.;
const PADDING: f32 = 12.;
const THUMB: f32 = 16.;

/// An effort level of the slider.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Level {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) description: Option<String>,
}

impl Level {
    /// The level `id`, with gasho-web's name for it and what it does (`effortChoices`), or named by its id.
    pub(super) fn of(id: &str) -> Self {
        let (name, description) = agent_effort(id);
        Self {
            id: id.into(),
            name: name.into(),
            description: (!description.is_empty()).then(|| description.into()),
        }
    }
}

/// What the slider shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Slider {
    /// Lowest first.
    pub(super) levels: Vec<Level>,
    /// The one picked, or the session's.
    pub(super) value: Option<String>,
    /// The session's.
    pub(super) current: Option<String>,
}

impl Slider {
    /// Where `value` is among the levels.
    fn at(&self) -> Option<usize> {
        self.levels.iter().position(|l| Some(&l.id) == self.value.as_ref())
    }

    /// Where the thumb is: on the first while `value` is none of the levels, as Radix's slider places it.
    fn shown(&self) -> usize {
        self.at().unwrap_or(0)
    }

    pub(super) fn selected(&self) -> Option<&Level> {
        self.at().map(|at| &self.levels[at])
    }

    /// The one picked differs from the session's: it is switched to when the next message is sent.
    pub(super) fn pending(&self) -> bool {
        self.value.is_some() && self.value != self.current
    }

    /// A slider of one level does not move.
    fn movable(&self) -> bool {
        self.levels.len() > 1
    }

    /// Where `key` moves the thumb, as Radix's slider takes it (ten steps with Page Up and Page Down, or with Shift):
    /// `None` for a key it does not take.
    pub(super) fn step(&self, key: &str, shift: bool) -> Option<usize> {
        let last = self.levels.len().checked_sub(1)?;
        let at = self.shown();
        let steps = if shift || key.starts_with("page") { 10 } else { 1 };
        Some(match reading::along(key) {
            "home" => 0,
            "end" => last,
            "left" | "down" | "pagedown" => at.saturating_sub(steps),
            "right" | "up" | "pageup" => (at + steps).min(last),
            _ => return None,
        })
    }

    /// The level the thumb moved `to`, while it is another than the one shown: what is picked then.
    pub(super) fn moved(&self, to: usize) -> Option<&Level> {
        (self.movable() && to != self.shown())
            .then(|| self.levels.get(to))
            .flatten()
            .filter(|level| Some(&level.id) != self.value.as_ref())
    }
}

/// What picking a level does: `Root`'s, given the level's id.
pub(super) type Change = fn(&mut Root, String, &mut Context<Root>);

/// The slider, over its button (`side="top" align="start" sideOffset={8}`).
pub(super) fn render(slider: &Slider, change: Change, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let shown = slider.shown();
    let last = slider.levels.len().saturating_sub(1);
    let along = if last == 0 { 0. } else { shown as f32 / last as f32 };
    let selected = slider.selected();
    let now = selected.is_some_and(|level| Some(&level.id) == slider.current.as_ref());
    let name = selected.map_or_else(|| i18n::text("common-unknown").into(), |level| level.name.clone());
    let description = selected.and_then(|level| level.description.clone());
    let moved = |i: usize| slider.moved(i).map(|level| level.id.clone());
    let press = |i: usize| {
        let level = moved(i);
        on.listener(move |this: &mut Root, _: &MouseDownEvent, _, cx| {
            if let Some(level) = level.clone() {
                change(this, level, cx);
            }
        })
    };
    let drag = |i: usize| {
        let level = moved(i);
        on.listener(move |this: &mut Root, event: &MouseMoveEvent, _, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && let Some(level) = level.clone()
            {
                change(this, level, cx);
            }
        })
    };
    // A level's name picks it but where it is picked already, wherever the thumb is.
    let click = |i: usize| {
        let level = slider
            .levels
            .get(i)
            .filter(|level| Some(&level.id) != slider.value.as_ref())
            .map(|level| level.id.clone());
        on.listener(move |this: &mut Root, _: &ClickEvent, _, cx| {
            if let Some(level) = level.clone() {
                change(this, level, cx);
            }
        })
    };
    // Radix's slider takes the step nearest to where it is pressed: each step has the part of it nearest to it.
    let zones = slider.movable().then(|| {
        (0..=last).map(move |i| {
            let half = 0.5 / last as f32;
            let from = (i as f32 / last as f32 - half).max(0.);
            let to = (i as f32 / last as f32 + half).min(1.);
            div()
                .id(("effort-step", i))
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(from))
                .w(relative(to - from))
                .on_mouse_down(MouseButton::Left, press(i))
                .on_mouse_move(drag(i))
        })
    });
    let labels = slider.levels.iter().enumerate().map(|(i, level)| {
        let on_it = Some(i) == slider.at();
        div()
            .id(("effort-level", i))
            .debug_selector(move || format!("effort-level-{i}"))
            .rounded(px(RADIUS_MD))
            .px_1()
            .py(px(2.))
            .text_size(px(11.))
            .when(on_it, |b| b.font_weight(FontWeight::MEDIUM))
            .hover_colors(HoverColors::default().text(if on_it { NEUTRAL_100() } else { SUBTLE_FG() }, NEUTRAL_100()))
            .duration(0.1)
            .on_click(click(i))
            .child(level.name.clone())
    });
    deferred(
        div()
            .id("effort-slider")
            .debug_selector(|| "effort-slider".into())
            .absolute()
            .bottom_full()
            .left_0()
            .mb_2()
            .w(px(WIDTH))
            .p(px(PADDING))
            .flex()
            .flex_col()
            .tw_text_sm()
            .occlude()
            .on_mouse_down_out(on.listener(|this: &mut Root, _, _, cx| this.dismiss_popover(cx)))
            .child(picker_face().absolute().inset_0().rounded(px(16.)))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .px(px(2.))
                    .child(div().tw_text_xs().text_color(SUBTLE_FG()).child("Effort"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(now, |b| b.child(now_badge()))
                            .child(
                                div()
                                    .debug_selector(|| "effort-name".into())
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(NEUTRAL_100())
                                    .child(name),
                            ),
                    ),
            )
            .child(
                div()
                    .debug_selector(|| "effort-track".into())
                    .relative()
                    .mt_3()
                    .h_5()
                    .w_full()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .h(px(6.))
                            .overflow_hidden()
                            .rounded_full()
                            .bg(rgba(0xffffff1a))
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .w(relative(along))
                                    .rounded_full()
                                    .bg(NEUTRAL_300()),
                            ),
                    )
                    // Radix keeps the thumb in the slider: its middle goes from half a thumb in to half a thumb in.
                    .child(
                        div().absolute().top_0().bottom_0().left_0().right(px(THUMB)).child(
                            div()
                                .debug_selector(|| "effort-thumb".into())
                                .absolute()
                                .top(px(2.))
                                .left(relative(along))
                                .size(px(THUMB))
                                .rounded_full()
                                .bg(rgb(0xffffff))
                                .border_1()
                                .border_color(rgba(0x00000033))
                                .shadow(TwShadow::Md.layers()),
                        ),
                    )
                    .children(zones.into_iter().flatten()),
            )
            .child(div().mt(px(6.)).flex().justify_between().children(labels))
            .when_some(description, |b, description| {
                b.child(
                    div()
                        .mt_2()
                        .px(px(2.))
                        .text_size(px(12.))
                        .text_color(NEUTRAL_400())
                        .child(description),
                )
            }),
    )
    .with_priority(1)
}

/// What the session uses now (gasho-web's `NowBadge`).
fn now_badge() -> impl IntoElement {
    div()
        .debug_selector(|| "effort-now".into())
        .rounded_full()
        .bg(rgba(0xffffff14))
        .px(px(6.))
        .py(px(1.))
        .text_size(px(10.5))
        .text_color(NEUTRAL_400())
        .child(i18n::text("composer-now"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slider(value: Option<&str>) -> Slider {
        Slider {
            levels: ["low", "medium", "high", "xhigh", "max"].map(Level::of).into(),
            value: value.map(Into::into),
            current: Some("high".into()),
        }
    }

    #[test]
    fn the_keys_move_the_slider_as_radix_s_do() {
        let high = slider(Some("high"));
        let keys = ["right", "up", "left", "down", "home", "end", "pageup", "pagedown"];
        assert_eq!(
            keys.map(|key| high.step(key, false)),
            [Some(3), Some(3), Some(1), Some(1), Some(0), Some(4), Some(4), Some(0)]
        );
        assert_eq!(high.step("left", true), Some(0));
        assert_eq!(high.step("enter", false), None);
        // What is picked already is not picked again.
        assert_eq!(high.moved(2), None);
        assert_eq!(high.moved(3).map(|level| level.id.as_str()), Some("xhigh"));
        assert!(!high.pending());
        assert!(slider(Some("max")).pending());
    }

    #[test]
    fn a_level_none_of_the_slider_s_shows_on_the_first_and_a_slider_of_one_level_does_not_move() {
        let unknown = slider(Some("ultra"));
        assert_eq!(unknown.selected(), None);
        assert_eq!(unknown.step("home", false).and_then(|to| unknown.moved(to)), None);
        assert_eq!(
            unknown
                .step("right", false)
                .and_then(|to| unknown.moved(to))
                .map(|level| level.id.as_str()),
            Some("medium")
        );
        let one = Slider {
            levels: vec![Level::of("high")],
            value: None,
            current: None,
        };
        assert_eq!(one.step("right", false), Some(0));
        assert_eq!(one.moved(0), None);
    }

    #[test]
    fn a_level_is_named_as_gasho_web_names_it_or_by_its_id() {
        assert_eq!(
            Level::of("xhigh"),
            Level {
                id: "xhigh".into(),
                name: "xHigh".into(),
                description: Some("さらにじっくり考える".into()),
            }
        );
        assert_eq!(Level::of("ultra").name, "Ultra");
        assert_eq!(Level::of("turbo").name, "turbo");
        assert_eq!(Level::of("turbo").description, None);
    }
}

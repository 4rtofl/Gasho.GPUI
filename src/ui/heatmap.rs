// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's Activity Heatmap (`components/ui/activity-heatmap.tsx`): egpui's, a calendar with a cell for each day,
//! colored by the quarter of the days with use it is in, which the pointer or the arrow keys point at.

use crate::ui::theme::{Shade, is_light, overlay, rgb};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use egpui::motion::{Easing, Tween};
use egpui::{ActivityHeatmapColors, HeatDay};
use gasho_gpui::dashboard::compact;
use gasho_gpui::i18n::{self, dates};
use gasho_gpui::state::TokenDay;
use gpui::{AnyElement, App, Hsla, Window, div, prelude::*};
use web_time::Instant;

use super::ScrollFocus;
use super::reading;
use super::theme::{BACKGROUND, NEUTRAL_100, NEUTRAL_500};
use super::touch;

/// The colors of a cell with use, by the quarter of the days with use it is in.
const LEVELS: [Shade; 4] = [
    Shade::new(0x1c398e, 0xbedbff),
    Shade::new(0x1447e6, 0x51a2ff),
    Shade::new(0x2b7fff, 0x155dfc),
    Shade::new(0x8ec5ff, 0x193cb8),
];
/// How much white a cell without use has over its ground, which a theme colors (`fill-white/[0.06]`): in Light, black.
const EMPTY: f32 = 0.06;
const WEEKS: usize = 53;

/// The tokens of each day of `days`, of all working servers together, in the weeks up to `end` (YYYY-MM-DD), still
/// where the OS asks for less motion.
pub(super) fn activity_heatmap(
    days: &HashMap<String, Vec<TokenDay>>,
    end: String,
    focus: ScrollFocus,
    reduced: bool,
) -> AnyElement {
    let days = days
        .values()
        .flatten()
        .map(|TokenDay(date, tokens)| HeatDay::new(date.clone(), *tokens as f64))
        .collect();
    let heatmap = calendar(
        "token-heatmap",
        days,
        end,
        WEEKS,
        i18n::text("home-heatmap-unit").into(),
        !reduced,
    )
    .format(|value| compact(value as u64))
    .focus_handle(&focus.handle);
    touch::stays(
        div()
            .id("heatmap")
            .debug_selector(|| "heatmap".into())
            .w_full()
            .min_w_0()
            .track_scroll(&focus.layout)
            .child(reading::keys_along(growing("token-heatmap-born", heatmap))),
    )
    .into_any_element()
}

/// The width of the names of the weekdays beside the cells: of one letter in Japanese, of three in English, of more in
/// some languages, and whole in Arabic, which does not shorten them and joins its letters.
pub(super) fn label_width() -> f32 {
    let letters = dates::weekdays().iter().map(|name| name.chars().count()).max();
    match letters {
        None | Some(0 | 1) => 20.,
        Some(4..) if i18n::reads_right_to_left() => 44.,
        Some(letters) => 30. + 6. * letters.saturating_sub(3) as f32,
    }
}

/// `names` as the heatmap takes them, as many as there are of them.
fn named<const N: usize>(names: Vec<String>) -> [String; N] {
    let mut names = names.into_iter();
    std::array::from_fn(|_| names.next().unwrap_or_default())
}

pub(super) fn calendar(
    id: impl Into<gpui::ElementId>,
    days: Vec<HeatDay>,
    end: String,
    weeks: usize,
    unit: String,
    animate: bool,
) -> egpui::ActivityHeatmap {
    egpui::ActivityHeatmap::new(id)
        .data(days)
        .end_date(end)
        .weeks(weeks)
        .label_width(label_width())
        .unit(unit.clone())
        .month_names(named(dates::months()))
        .weekday_names(named(dates::weekdays()))
        .legend_labels(i18n::text("home-heatmap-less"), i18n::text("home-heatmap-more"))
        .summary(move |total, weeks| summary(total, weeks, &unit))
        .best_prefix(|date| i18n::text_with("home-heatmap-best", [("date", date.into())]))
        .day_title(|year, month, day, weekday| dates::year_month_day_weekday(year, month.into(), day.into(), weekday))
        .skip_short_first_month(true)
        .cursor_motion(Tween::new(if animate { 0.12 } else { 0. }, Easing::EASE_OUT))
        .animated(animate)
        .tooltip_in_window(false)
        .scroll_weeks(true)
        .colors(colors)
}

pub(super) fn growing(key: impl Into<gpui::ElementId>, map: egpui::ActivityHeatmap) -> AnyElement {
    GrowingCells(key.into(), map).into_any_element()
}

/// The heatmap, the cell of each day growing in from when it was first drawn: a new day grows alone.
#[derive(IntoElement)]
struct GrowingCells(gpui::ElementId, egpui::ActivityHeatmap);

impl RenderOnce for GrowingCells {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Kept while the heatmap is drawn, for the days drawn the last time.
        let born = window.use_keyed_state(self.0, cx, |_, _| {
            Rc::new(RefCell::new(HashMap::<String, Instant>::new()))
        });
        let born = born.read(cx).clone();
        let before = born.take();
        self.1.appeared_at(move |date| {
            let at = before.get(date).copied().unwrap_or_else(Instant::now);
            born.borrow_mut().insert(date.to_owned(), at);
            at
        })
    }
}

/// What the line over the cells says of `total` in `weeks`.
fn summary(total: &str, weeks: usize, unit: &str) -> String {
    let (id, count) = if weeks >= 52 {
        ("home-heatmap-year", 1)
    } else if weeks >= 8 {
        ("home-heatmap-months", (weeks as f32 / 4.345).round() as usize)
    } else {
        ("home-heatmap-weeks", weeks)
    };
    i18n::text_with(
        id,
        [
            ("count", i18n::plain(count)),
            ("total", total.into()),
            ("unit", unit.into()),
        ],
    )
}

fn colors(c: &mut ActivityHeatmapColors) {
    let [low, middle, high, top] = LEVELS.map(|color| Hsla::from(rgb(color)));
    let empty = if is_light() { gpui::black() } else { gpui::white() };
    c.levels = [empty.opacity(EMPTY), low, middle, high, top];
    c.summary = NEUTRAL_100().into();
    c.muted = NEUTRAL_500().into();
    c.cursor = overlay(0xff).into();
    c.focus_ring = overlay(0x4d).into();
    c.focus_outline = gpui::transparent_black();
    c.edge = BACKGROUND().into();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_over_the_cells_says_how_long_they_go_back() {
        assert_eq!(summary("1.2億", 53, "トークン"), "過去1年で 1.2億 トークン");
        assert_eq!(summary("3", 26, "トークン"), "過去 6 か月で 3 トークン");
        assert_eq!(summary("3", 5, "トークン"), "過去 5 週間で 3 トークン");
    }

    // 4rtofl/Gasho.Epic#1239 (4-18): gasho-web's `fill-white/[0.06]`, over whatever ground a theme gives.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_day_without_use_is_white_at_6_percent_over_its_ground(app: &mut gpui::TestAppContext) {
        struct Weeks;
        impl gpui::Render for Weeks {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let days = vec![HeatDay::new("2026-12-21", 3.)];
                let map = calendar("weeks", days, "2026-12-22".into(), 8, "件".into(), false);
                div().size_full().child(map)
            }
        }
        let (_, cx) = app.add_window_view(|_, _| Weeks);
        cx.run_until_parked();
        let boxes = crate::ui::parts::painted_boxes(cx);
        // Seven weeks and the days of this one, but the day with use.
        let empty = boxes.iter().filter(|b| b.ground == 0xffffff0f).count();
        assert!(empty >= 7 * 7, "{empty} of {boxes:?}");
    }
}

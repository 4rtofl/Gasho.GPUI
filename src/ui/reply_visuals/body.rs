// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of Web's `Body`, from the spec already normalized by `check_visual`.

use egpui::{DonutChart, DonutChartVariant, DonutDatum, GoodWhen, HeatDay, StatCard};
use gasho_gpui::reply_visual::{Format, MAX_SERIES};
use gasho_gpui::usage::parse_iso;
use gpui::{AnyElement, App, SharedString, Window, canvas, div, prelude::*, px};
use serde_json::Value;

use crate::ui::detail::VisualTurn;
use crate::ui::markdown_view::Md;
use crate::ui::theme::rgb;
use crate::ui::{anim, focus_ring, heatmap, stat_card, tooltip};

const SERIES: [u32; MAX_SERIES] = [
    0x338ced, 0xe76624, 0x00a888, 0xd28e05, 0xe24d8b, 0x0aac23, 0x9887ef, 0xeb6263,
];

fn animated(turn: VisualTurn, reduced: bool) -> bool {
    turn != VisualTurn::Past && !reduced
}

pub(super) fn draw(key: &str, spec: &Value, md: &Md) -> Option<AnyElement> {
    let animate = animated(md.visual_turn, anim::motion_reduced(md.cx));
    let id = SharedString::from(format!("{key}-part"));
    let part = match spec["component"].as_str()? {
        "stat-card" => {
            let cards = spec["stats"]
                .as_array()?
                .iter()
                .enumerate()
                .map(|(i, s)| stat(SharedString::from(format!("{key}-stat-{i}")), s, spec, animate))
                .collect();
            return Some(
                StatGrid {
                    id,
                    cards,
                    wide: md.wide,
                }
                .into_any_element(),
            );
        }
        "donut-chart" => {
            let format = Format::read(spec.get("format"))?;
            let data = spec["data"]
                .as_array()?
                .iter()
                .enumerate()
                .map(|(i, d)| DonutDatum::new(text(d, "label"), number(&d["value"])).color(rgb(SERIES[i])))
                .collect();
            DonutChart::new(id)
                .data(data)
                .variant(if spec["variant"] == "semi" {
                    DonutChartVariant::Semi
                } else {
                    DonutChartVariant::Donut
                })
                .center_label(spec["centerLabel"].as_str().unwrap_or("合計").to_owned())
                .format_value(move |n| format.full(n))
                .size(200.)
                .animated(animate)
                .into_any_element()
        }
        "activity-heatmap" => {
            let format = Format::read(spec.get("format"))?;
            let days = spec["days"].as_array()?;
            let end = text(days.last()?, "date");
            let weeks = weeks(days.first()?["date"].as_str()?, &end)?;
            let data = days
                .iter()
                .map(|d| HeatDay::new(text(d, "date"), number(&d["value"])))
                .collect();
            let unit = spec["unit"].as_str().unwrap_or("件").to_owned();
            let map = heatmap::calendar(id.clone(), data, end, weeks, unit, animate).format(move |n| format.full(n));
            // EGPUI drops weeks that do not fit, including them neither in the cells nor in the total.
            div()
                .id(id)
                .overflow_x_scroll()
                .child(
                    div()
                        .min_w(px(20. + 14. * weeks as f32 - 3.))
                        .child(heatmap::growing(SharedString::from(format!("{key}-born")), map)),
                )
                .into_any_element()
        }
        _ => return None,
    };
    let component = text(spec, "component");
    Some(
        div()
            .debug_selector(move || format!("figure-{component}"))
            .min_w_0()
            .child(part)
            .into_any_element(),
    )
}

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// The focus of the last number tile drawn (a probe, to be removed).
    pub(in crate::ui) static LAST_TILE: std::cell::RefCell<Option<gpui::FocusHandle>> = const { std::cell::RefCell::new(None) };
}

fn weeks(first: &str, last: &str) -> Option<usize> {
    let midnight = |date: &str| parse_iso(&format!("{date}T00:00:00Z"));
    let span = midnight(last)? - midnight(first)?;
    Some(((span / (7. * 86_400_000.)).ceil() as usize + 1).clamp(4, 53))
}

fn text(item: &Value, field: &str) -> String {
    item[field].as_str().unwrap_or_default().to_owned()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_default()
}

fn trend_labels(s: &Value, count: usize) -> Vec<SharedString> {
    (0..count)
        .map(|i| match s["trendLabels"][i].as_str() {
            Some(label) => label.to_owned().into(),
            None => format!("{} 番目", i + 1).into(),
        })
        .collect()
}

fn delta(s: &Value) -> Option<f64> {
    // Without an explicit change EGPUI also infers one from the ends of the trend.
    s["delta"].as_f64().or_else(|| {
        let previous = s["previous"].as_f64().filter(|n| *n != 0.)?;
        Some((number(&s["value"]) - previous) / previous.abs() * 100.)
    })
}

/// A number tile, and whether its change is neither good nor bad.
struct Stat {
    id: SharedString,
    card: StatCard,
    neutral: bool,
}

fn stat(id: SharedString, s: &Value, spec: &Value, animate: bool) -> Stat {
    let format = Format::read(s.get("format").or_else(|| spec.get("format"))).unwrap_or_default();
    let mut card = StatCard::new(id.clone(), text(s, "label"), number(&s["value"]))
        .color(rgb(SERIES[0]))
        .format(move |n| format.full(n))
        .period(text(s, "period"))
        .animated(animate)
        .good_when(if s["goodWhen"] == "down" {
            GoodWhen::Down
        } else {
            GoodWhen::Up
        })
        .delta_pill(false);
    if let Some(delta) = delta(s) {
        card = card
            .delta(delta)
            .delta_pill(true)
            .delta_tooltip(tooltip::text("前の期間と比べて"));
    }
    if let Some(trend) = s["trend"].as_array() {
        card = card
            .trend(trend.iter().map(number).collect())
            .trend_labels(trend_labels(s, trend.len()));
    } else {
        // Replace the empty sparkline and cancel the footer's pt-3.
        card = card.footer(div().mt(px(-12.)));
    }
    Stat {
        id,
        card,
        neutral: s["goodWhen"] == "neither",
    }
}

const GAP: f32 = 12.;
fn columns(width: f32, count: usize) -> u16 {
    (((width + GAP) / (200. + GAP)).floor() as usize).min(count).max(1) as u16
}

#[derive(IntoElement)]
struct StatGrid {
    id: SharedString,
    cards: Vec<Stat>,
    wide: bool,
}

impl RenderOnce for StatGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // EGPUI's StatGrid uses 210px and 16px. Web fits 200px tiles with a 12px gap.
        let count = self.cards.len();
        let state = window.use_keyed_state(self.id, cx, |_, _| 1u16);
        let cols = *state.read(cx);
        let measure = canvas(
            move |bounds, window, cx| {
                let next = columns(f32::from(bounds.size.width), count);
                if next != cols {
                    state.update(cx, |value, cx| {
                        *value = next;
                        cx.notify();
                    });
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        div()
            .debug_selector(|| "figure-stat-card".to_owned())
            .relative()
            .min_w_0()
            .grid()
            .grid_cols(cols)
            .gap(px(GAP))
            .child(measure)
            .children(self.cards.into_iter().map(|Stat { id, card, neutral }| {
                // Its own handle, to find whether a key gave it the focus.
                let focus = window
                    .use_keyed_state(SharedString::from(format!("{id}-focus")), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                let keyed = focus_ring::focus_visible(&focus, window, cx);
                #[cfg(all(test, target_os = "linux"))]
                LAST_TILE.with(|last| *last.borrow_mut() = Some(focus.clone()));
                let tile = stat_card::framed_tile(
                    SharedString::from(format!("{id}-ring")),
                    keyed,
                    card.focus_handle(&focus),
                    self.wide,
                    move |c| {
                        if neutral {
                            stat_card::neutral_delta(c);
                        }
                    },
                );
                div()
                    .debug_selector(move || format!("figure-stat-{}", if keyed { "keyed" } else { "rest" }))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(tile)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_turns_seen_at_work_move_and_never_with_reduced_motion() {
        assert!(!animated(VisualTurn::Past, false));
        for turn in [VisualTurn::Streaming, VisualTurn::Seen] {
            assert!(animated(turn, false));
            assert!(!animated(turn, true));
        }
    }

    #[test]
    fn stats_fit_whole_tiles_and_do_not_infer_a_change_from_the_trend() {
        assert_eq!(columns(184., 4), 1);
        assert_eq!(columns(411., 3), 1);
        assert_eq!(columns(412., 3), 2);
        assert_eq!(columns(624., 4), 3);
        assert_eq!(columns(900., 2), 2);
        let stat = json!({"value": 9,"trend":[4,9],"trendLabels":["月"]});
        assert_eq!(delta(&stat), None);
        let labels = trend_labels(&stat, 2);
        assert_eq!(labels[0].as_ref(), "月");
        assert_eq!(labels[1].as_ref(), "2 番目");
        assert_eq!(delta(&json!({"value":4,"previous":0})), None);
        assert_eq!(delta(&json!({"value":-6,"previous":-8})), Some(25.));
        assert_eq!(delta(&json!({"value":4,"previous":8,"delta":0})), Some(0.));
    }

    #[test]
    fn the_calendar_counts_from_the_first_day_through_the_last() {
        assert_eq!(weeks("2024-02-08", "2024-02-29"), Some(4));
        assert_eq!(weeks("2024-02-08", "2024-03-01"), Some(5));
        assert_eq!(weeks("2025-02-08", "2025-03-01"), Some(4));
        assert_eq!(weeks("2024-02-08", "2026-03-01"), Some(53));
    }
}

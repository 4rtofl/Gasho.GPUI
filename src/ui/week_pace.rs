// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the week of a weekly limit is now, in the usage details of the session's footer (the trial feature week-pace,
//! 4rtofl/Gasho.Epic#1223, Gasho Canary's alone): a line over the limit's bar, and 「現在：7日中3日目」 beside its reset.
//! A bar that ends left of the line has used less than an even use of the week would have, one past it more.

use gasho_gpui::usage::{LimitKind, LimitRow, span_name};
use gpui::{Div, div, prelude::*, px, relative};

use super::footer::small;
use super::theme::{FOREGROUND, SURFACE};

const DAY_MS: f64 = 86_400_000.;
const WEEK_MS: f64 = 7. * DAY_MS;

/// The line's width, the gap on each side of it, in the details' ground, that parts it from the bar's color, and how
/// far it stands out over and under the bar.
const LINE: f32 = 2.;
const LINE_GAP: f32 = 1.;
const LINE_OUT: f32 = 3.;

/// How much of a limit's week has passed.
#[derive(Debug, Clone, Copy, PartialEq)]
struct WeekPace {
    /// The share of it, 0-1.
    passed: f32,
    /// The day it is in, 1-7, each 24 hours from the week's start.
    day: u32,
}

impl WeekPace {
    /// None for a limit that is not a week's, and once its week has ended or while its end is not known.
    fn of(row: &LimitRow, now: f64) -> Option<Self> {
        let resets_at = row.resets_at.filter(|&at| at > now && is_weekly(row))?;
        let passed = (now - (resets_at - WEEK_MS)).max(0.);
        Some(Self {
            passed: (passed / WEEK_MS) as f32,
            day: (passed / DAY_MS) as u32 + 1,
        })
    }

    fn label(self) -> String {
        format!("現在：7日中{}日目", self.day)
    }
}

/// Codex's windows are told by their length alone, which the row has in words.
fn is_weekly(row: &LimitRow) -> bool {
    match row.kind {
        LimitKind::SevenDay | LimitKind::SevenDaySonnet | LimitKind::Model => true,
        LimitKind::Window => row.span == Some(span_name(WEEK_MS / 60_000.)),
        LimitKind::FiveHour => false,
    }
}

/// `meter`, the bar of the limit `row`, with the line over it.
pub(super) fn over_meter(row: &LimitRow, now: f64, meter: Div) -> Div {
    let Some(pace) = WeekPace::of(row, now) else {
        return meter;
    };
    div()
        .debug_selector(|| "week-pace-meter".into())
        .relative()
        .child(meter)
        .child(
            div()
                .debug_selector(|| "week-pace-line".into())
                .absolute()
                .top(px(-LINE_OUT))
                .bottom(px(-LINE_OUT))
                .left(relative(pace.passed))
                .ml(px(-(LINE / 2. + LINE_GAP)))
                .w(px(LINE + 2. * LINE_GAP))
                .px(px(LINE_GAP))
                .bg(SURFACE())
                .child(div().size_full().bg(FOREGROUND())),
        )
}

/// `reset`, when the limit `row` starts again, with the day of its week at the line's right end.
pub(super) fn beside_reset(row: &LimitRow, now: f64, reset: Div) -> Div {
    let Some(pace) = WeekPace::of(row, now) else {
        return reset;
    };
    div()
        .flex()
        .justify_between()
        .gap_2()
        .child(reset.debug_selector(|| "week-pace-reset".into()))
        .child(
            small(pace.label())
                .flex_none()
                .debug_selector(|| "week-pace-day".into()),
        )
}

#[cfg(test)]
mod tests {
    use gasho_gpui::state::{
        AntigravityUsage, AntigravityUsageGroup, CodexLimitWindow, CodexLimits, ModelUsageWindow, PlanUsage,
        PlanUsageWindow,
    };
    use gasho_gpui::usage::{antigravity_rows, codex_limit_rows, limits_view, parse_iso};

    use super::*;

    const HOUR: f64 = 3_600_000.;

    fn time(iso: &str) -> f64 {
        parse_iso(iso).expect("a time")
    }

    fn window(resets_at: Option<f64>) -> Option<PlanUsageWindow> {
        Some(PlanUsageWindow {
            percent: 28.,
            resets_at,
        })
    }

    /// The rows of Claude Code's plan: the 5-hour limit, and the weekly ones of all models, of Sonnet and of Fable.
    fn claude_rows(resets_at: Option<f64>) -> Vec<LimitRow> {
        let usage = PlanUsage {
            available: true,
            five_hour: window(resets_at),
            seven_day: window(resets_at),
            seven_day_sonnet: window(resets_at),
            models: vec![ModelUsageWindow {
                name: "Fable".into(),
                percent: 28.,
                resets_at,
            }],
            ..PlanUsage::default()
        };
        limits_view(Some(&usage), None).expect("the limits").rows().to_vec()
    }

    /// The weekly limit of all models.
    fn week(resets_at: Option<f64>) -> LimitRow {
        claude_rows(resets_at).swap_remove(1)
    }

    fn label(resets_at: f64, now: f64) -> Option<String> {
        WeekPace::of(&week(Some(resets_at)), now).map(WeekPace::label)
    }

    #[test]
    fn the_third_day_of_the_week_is_about_35_percent_into_it() {
        let resets_at = time("2026-12-26T23:00:00+09:00");
        let now = time("2026-12-22T10:34:00+09:00");
        let pace = WeekPace::of(&week(Some(resets_at)), now).expect("in the week");
        assert!((pace.passed - 0.3546).abs() < 0.0001, "{pace:?}");
        assert_eq!(pace.label(), "現在：7日中3日目");
    }

    #[test]
    fn the_days_are_24_hours_each_from_seven_days_before_the_reset() {
        let resets_at = time("2026-12-26T23:00:00+09:00");
        let start = resets_at - 7. * 24. * HOUR;
        for (now, day) in [
            // The working server's clock is a little ahead: the week has not begun here yet.
            (start - 1000., 1),
            (start, 1),
            (start + 24. * HOUR - 1., 1),
            (start + 24. * HOUR, 2),
            (resets_at - 24. * HOUR, 7),
            (resets_at - 1., 7),
        ] {
            assert_eq!(
                label(resets_at, now),
                Some(format!("現在：7日中{day}日目")),
                "{} hours in",
                (now - start) / HOUR
            );
        }
        let passed = |now| WeekPace::of(&week(Some(resets_at)), now).expect("in the week").passed;
        assert_eq!(passed(start - 1000.), 0.);
        assert_eq!(passed(start), 0.);
    }

    #[test]
    fn a_week_without_its_reset_or_past_it_is_nowhere() {
        let resets_at = time("2026-12-26T23:00:00+09:00");
        assert_eq!(WeekPace::of(&week(None), resets_at), None);
        assert_eq!(label(resets_at, resets_at), None);
        assert_eq!(label(resets_at, resets_at + HOUR), None);
    }

    #[test]
    fn only_the_weekly_limits_of_each_agent_have_a_week() {
        let now = time("2026-12-22T10:34:00+09:00");
        let resets_at = Some(now + HOUR);
        let with_a_week = |rows: Vec<LimitRow>| -> Vec<String> {
            rows.into_iter()
                .filter(|row| WeekPace::of(row, now).is_some())
                .map(|row| row.label)
                .collect()
        };
        assert_eq!(
            with_a_week(claude_rows(resets_at)),
            ["週の上限（すべてのモデル）", "週の上限（Sonnet）", "週の上限（Fable）"]
        );
        let codex = |minutes: [Option<f64>; 2]| {
            let [primary, secondary] = minutes.map(|minutes| {
                Some(CodexLimitWindow {
                    percent: 28.,
                    minutes,
                    resets_at,
                })
            });
            with_a_week(codex_limit_rows(Some(&CodexLimits {
                primary,
                secondary,
                ..CodexLimits::default()
            })))
        };
        assert_eq!(codex([Some(300.), Some(10_080.)]), ["週の上限"]);
        assert!(
            codex([Some(43_200.), None]).is_empty(),
            "30 days, and a length not told"
        );
        let agy = AntigravityUsage {
            at: 0.,
            groups: vec![AntigravityUsageGroup {
                name: "Gemini Models".into(),
                models: vec![],
                five_hour: window(resets_at),
                weekly: window(resets_at),
            }],
        };
        assert_eq!(
            with_a_week(antigravity_rows(Some(&agy), None)),
            ["週の上限（Gemini Models）"]
        );
    }
}

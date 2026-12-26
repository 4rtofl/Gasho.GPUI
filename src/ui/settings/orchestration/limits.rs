// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「利用枠が少ないとき」: the shares of a usage limit at which work goes to another model before the limit stops it
//! (4rtofl/Gasho.Epic#1737), of the work given out and of the orchestrator.

use std::cmp::Reverse;

use gasho_gpui::trial::orchestration::settings::{DefaultLimits, LimitOf};

use super::*;

const TITLE: &str = "利用枠が少ないとき";
const ABOUT: &str = concat!(
    "上限で止まる前に、ほかのモデルに替える割合です。",
    "任せた作業は自動で替わり、司令塔は確かめてから替わります。どの端末でも同じです。"
);
const WORKER_ABOUT: &str = "この割合まで使うと、作業を自動で役割の次の候補に替えます";
const COMMANDER_ABOUT: &str = "この割合まで使うと、ほかのモデルに引き継ぐかを、会話の画面で確かめます";
/// The width of the fields: 「90%（既定）」 is on one line in their lists too.
const SHARE: f32 = 136.;

/// The card; none where no gasho-daemon takes them, or gasho-hub does not keep them.
pub(super) fn card(drawn: &Drawn) -> Option<Div> {
    let built_in = drawn.defaults.limits.as_ref()?;
    Some(
        drawn
            .section(
                "orchestration-limits",
                ("gauge", TITLE),
                ABOUT,
                None,
                notes(drawn.unkept_at(&Place::Limits)),
            )
            .child(row(LimitOf::Worker, built_in, drawn).mx_2().pt_1().pb_3())
            .child(line())
            .child(row(LimitOf::Commander, built_in, drawn).mx_2().py_3()),
    )
}

fn row(of: LimitOf, built_in: &DefaultLimits, drawn: &Drawn) -> Div {
    let (key, name, about, usual) = match of {
        LimitOf::Worker => ("worker", "任せた作業", WORKER_ABOUT, built_in.worker),
        LimitOf::Commander => ("commander", COMMANDER, COMMANDER_ABOUT, built_in.commander),
    };
    let now = drawn.set.limit(built_in, of);
    // One set elsewhere may be any whole number.
    let mut shares: Vec<u32> = (1..=20).map(|i| i * 5).chain([now, usual]).collect();
    shares.sort_unstable_by_key(|&share| Reverse(share));
    shares.dedup();
    let options = (shares.iter())
        .map(|&share| {
            SelectOption::new(if share == usual {
                format!("{share}%（既定）")
            } else {
                format!("{share}%")
            })
        })
        .collect();
    let selected = shares.iter().position(|&share| share == now).unwrap_or_default();
    let field = drawn
        .select(
            format!("orchestration-limit-{key}"),
            options,
            selected,
            move |root, i, cx| root.set_orchestration_limit(of, shares[i], cx),
        )
        .small();
    labelled(
        div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(name),
        28.,
        div()
            .flex()
            .flex_col()
            .gap_1()
            .tw_text_xs()
            .child(
                drawn
                    .place(format!("orchestration-limit-{key}"), div().w(px(SHARE)))
                    .debug_selector(move || format!("orchestration-limit-{key}-{now}"))
                    .child(field),
            )
            .child(div().text_color(MUTED_FG()).child(about)),
        drawn.wide,
    )
}

impl Root {
    fn set_orchestration_limit(&mut self, of: LimitOf, percent: u32, cx: &mut Context<Self>) {
        self.change_orchestration(Place::Limits, cx, |set, defaults| {
            if let Some(built_in) = &defaults.limits {
                set.set_limit(built_in, of, percent);
            }
        });
    }
}

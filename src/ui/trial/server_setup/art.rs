// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pictures of the setup: Gasho's hands, the marks of the systems and the products, and what 「サーバーセットアップ」
//! does, drawn on its card.

use std::f32::consts::PI;
use std::time::Duration;

use gasho_gpui::server_setup::machines::System;
use gasho_gpui::server_setup::software::Product;
use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, CODEX};
use gpui::{Animation, AnyElement, IntoElement, div, img, prelude::*, px};

use crate::ui::anim::Motion;
use crate::ui::icons::{ANTIGRAVITY_COLOR, icon, setup_pictures};
use crate::ui::session_tabs::mark_of;
use crate::ui::theme::{FOREGROUND, MUTED_FG, rgb};

pub(in crate::ui) fn logo(size: f32) -> impl IntoElement {
    img(setup_pictures::LOGO).flex_none().size(px(size))
}

/// The mark of what a machine runs: Ubuntu's, Apple's, Windows', or a server of any other kind.
pub(in crate::ui) fn system_mark(os: &str, size: f32) -> AnyElement {
    if os.starts_with("Ubuntu") {
        icon("mark-ubuntu", size, rgb(0xe95420)).into_any_element()
    } else if System::of(os) == System::Mac {
        icon("mark-apple", size, FOREGROUND()).into_any_element()
    } else if os.starts_with("Windows") {
        icon("mark-windows", size, rgb(0x1a8fe3)).into_any_element()
    } else {
        icon("server", size, MUTED_FG()).into_any_element()
    }
}

pub(in crate::ui) fn product_mark(product: Product, size: f32) -> AnyElement {
    match product {
        Product::Antigravity => antigravity(size),
        Product::Git => icon("mark-git", size, rgb(0xf05032)).into_any_element(),
        Product::GitHub => icon("mark-github", size, FOREGROUND()).into_any_element(),
        _ => mark_of(product.id(), size).unwrap_or_else(div).into_any_element(),
    }
}

/// Antigravity's mark in its colors, whichever way the accounts are listed.
fn antigravity(size: f32) -> AnyElement {
    img(ANTIGRAVITY_COLOR).flex_none().size(px(size)).into_any_element()
}

const WIDTH: f32 = 304.;
const HEIGHT: f32 = 156.;
/// A machine is asked and answers in this time, and another agent speaks the next time round.
const ROUND: f32 = 8.;
const SPEAKERS: [&str; 3] = [CLAUDE, CODEX, ANTIGRAVITY];

/// The lines from this device to the two machines, as `servers.svg` has them: cubic curves, by their four points.
const LINES: [[(f32, f32); 4]; 2] = [
    [(104., 78.), (158., 78.), (158., 39.), (213., 39.)],
    [(104., 78.), (158., 78.), (158., 117.), (213., 117.)],
];
/// Where each machine's light is, and its bubble.
const LIGHTS: [(f32, f32); 2] = [(224., 31.), (250., 119.)];
const BUBBLES: [(f32, f32); 2] = [(263., 22.), (263., 100.)];

/// How far `at` is through `from..to`, where it is in it.
fn through(at: f32, from: f32, to: f32) -> Option<f32> {
    (from..to).contains(&at).then(|| (at - from) / (to - from))
}

fn along(line: [(f32, f32); 4], at: f32) -> (f32, f32) {
    let back = 1. - at;
    let of = |p: [f32; 4]| {
        back.powi(3) * p[0] + 3. * back.powi(2) * at * p[1] + 3. * back * at.powi(2) * p[2] + at.powi(3) * p[3]
    };
    (of(line.map(|p| p.0)), of(line.map(|p| p.1)))
}

/// What is moving, `at` in the round `round`: a light runs to each machine in turn, its lamp goes on, an agent speaks
/// beside it, and a light runs back.
fn moving(round: usize, at: f32) -> AnyElement {
    let mut picture = div().absolute().inset_0();
    for machine in 0..2 {
        // The second is half a round after the first.
        let at = (at + if machine == 1 { 0.5 } else { 0. }) % 1.;
        let runs = through(at, 0.02, 0.11)
            .map(|run| (run, false))
            .or_else(|| through(at, 0.42, 0.51).map(|run| (run, true)));
        if let Some((run, back)) = runs {
            let eased = (1. - (run * PI).cos()) / 2.;
            let (x, y) = along(LINES[machine], if back { 1. - eased } else { eased });
            let spark = div().absolute().size(px(6.)).rounded_full().bg(FOREGROUND());
            picture = picture.child(spark.left(px(x - 3.)).top(px(y - 3.)));
        }
        let lit = through(at, 0.11, 0.17).map_or(0.35, |gone| 1. - 0.65 * gone);
        let (x, y) = LIGHTS[machine];
        let lamp = div().absolute().left(px(x)).top(px(y)).size(px(4.)).rounded_full();
        picture = picture.child(lamp.bg(FOREGROUND()).opacity(lit));
        let shown = through(at, 0.12, 0.145)
            .or_else(|| through(at, 0.145, 0.395).map(|_| 1.))
            .or_else(|| through(at, 0.395, 0.42).map(|gone| 1. - gone));
        if let Some(shown) = shown {
            let (x, y) = BUBBLES[machine];
            let speaker = SPEAKERS[(round + machine) % SPEAKERS.len()];
            let mark = match speaker {
                ANTIGRAVITY => antigravity(20.),
                _ => mark_of(speaker, 20.).unwrap_or_else(div).into_any_element(),
            };
            picture = picture.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(41.))
                    .h(px(34.))
                    .opacity(shown)
                    .child(img(setup_pictures::BUBBLE).absolute().inset_0().size_full())
                    .child(div().absolute().left(px(13.)).top(px(7.)).child(mark)),
            );
        }
    }
    picture.into_any_element()
}

/// This device beside two machines it connects to, an agent at work on each.
pub(super) fn servers() -> impl IntoElement {
    let rounds = SPEAKERS.len();
    let whole = Animation::new(Duration::from_secs_f32(ROUND * rounds as f32)).repeat();
    let motion = Motion::new("setup-servers", whole, move |delta| {
        let at = delta * rounds as f32;
        moving((at as usize).min(rounds - 1), at.fract())
    });
    div()
        .relative()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .child(img(setup_pictures::SERVERS).absolute().inset_0().size_full())
        // Where less motion is asked for, it stands where both machines' agents can be seen in turn.
        .child(motion.reduced_to(0.05))
}

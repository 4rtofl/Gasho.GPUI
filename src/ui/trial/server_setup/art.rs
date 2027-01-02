// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pictures of the setup: Gasho's hands, the marks of the systems and the products, and what 「クイックセットアップ」
//! and 「サーバーセットアップ」 do, drawn on their cards.

use std::f32::consts::PI;
use std::time::Duration;

use gasho_gpui::server_setup::machines::System;
use gasho_gpui::server_setup::software::Product;
use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, CODEX};
use gpui::{Animation, AnyElement, IntoElement, div, img, prelude::*, px};
#[cfg(all(any(unix, windows), not(target_os = "android")))]
use gpui::{PathBuilder, canvas, point};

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

/// This device, with a lid or none, beside two machines it connects to, an agent at work on each.
pub(super) fn servers(is_laptop: bool) -> impl IntoElement {
    let picture = if is_laptop {
        setup_pictures::SERVERS
    } else {
        setup_pictures::SERVERS_DESK
    };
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
        .child(img(picture).absolute().inset_0().size_full())
        // Where less motion is asked for, it stands where both machines' agents can be seen in turn.
        .child(motion.reduced_to(0.05))
}

/// The picture of the quick setup: this machine, Gasho in it, and the lines from Gasho to its agents.
#[cfg(all(any(unix, windows), not(target_os = "android")))]
mod here {
    use super::*;

    const WIDTH: f32 = 200.;
    /// The lid's height, and how far down its hinge is.
    const LID: f32 = 108.;
    /// How far the eye is, and how far over the hinge.
    const EYE: f32 = 900.;
    const EYE_OVER: f32 = 80.;
    /// The lid shut and open, in degrees from upright.
    const SHUT: f32 = -107.;

    /// The lines of `agents.svg`, as cubic curves by their four points.
    const LINES: [[(f32, f32); 4]; 3] = [
        [(0., 44.), (28., 44.), (28., 13.), (56., 13.)],
        [(0., 44.), (19., 44.), (37., 44.), (56., 44.)],
        [(0., 44.), (28., 44.), (28., 75.), (56., 75.)],
    ];
    /// When a light leaves along each line, twice in a round.
    const LEAVES: [f32; 2] = [0.19, 0.46];

    fn eased(at: f32) -> f32 {
        (1. - (at * PI).cos()) / 2.
    }

    /// 0 before `from`, 1 after `to`, and how far between.
    fn past(at: f32, from: f32, to: f32) -> f32 {
        ((at - from) / (to - from)).clamp(0., 1.)
    }

    /// What is on the screen: Gasho, the lines as far as they have grown, a light along each in turn, and the agents, each
    /// larger for a moment as its light comes.
    fn screen(at: f32, grown: f32) -> AnyElement {
        let mut lines = div().relative().flex_none().w(px(56.)).h(px(88.)).child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h(px(88.))
                .w(px(56. * grown))
                .overflow_hidden()
                .child(img(setup_pictures::AGENTS).flex_none().w(px(56.)).h(px(88.))),
        );
        let mut marks = div().flex().flex_col().gap(px(5.));
        for (line, agent) in SPEAKERS.into_iter().enumerate() {
            let mut size = 26.;
            for leaves in LEAVES {
                let leaves = leaves + 0.08 * line as f32;
                if let Some(run) = through(at, leaves, leaves + 0.09) {
                    let (x, y) = along(LINES[line], eased(run));
                    let seen = past(run, 0., 0.11) - past(run, 0.89, 1.);
                    let spark = div().absolute().size(px(6.)).rounded_full().bg(FOREGROUND());
                    lines = lines.child(spark.left(px(x - 3.)).top(px(y - 3.)).opacity(seen));
                }
                let comes = leaves + 0.08;
                size += 26. * 0.18 * (past(at, comes, comes + 0.02) - past(at, comes + 0.02, comes + 0.07));
            }
            let mark = match agent {
                ANTIGRAVITY => antigravity(size),
                _ => mark_of(agent, size).unwrap_or_else(div).into_any_element(),
            };
            let over = (26. - size) / 2.;
            marks = marks.child(
                div()
                    .relative()
                    .size(px(26.))
                    .child(div().absolute().left(px(over)).top(px(over)).child(mark)),
            );
        }
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .child(logo(44.))
            .child(lines)
            .child(marks)
            .into_any_element()
    }

    /// The lid on its way, `angle` degrees from upright: its back while it is nearer to shut, and the screen after.
    fn lid(angle: f32) -> impl IntoElement {
        let (sin, cos) = angle.to_radians().sin_cos();
        let nearer = EYE / (EYE + LID * sin);
        let end = (EYE_OVER - LID * cos) * nearer - EYE_OVER;
        let half = WIDTH / 2. * nearer;
        let (ground, line) = if end > 0. {
            (rgb(0x4a4a4a), rgb(0x6b6b6b))
        } else {
            (rgb(0x0a0a0a), rgb(0x6b6b6b))
        };
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let at = |x: f32, y: f32| bounds.origin + point(px(WIDTH / 2. + x), px(LID + y));
                let corners = [at(-WIDTH / 2., 0.), at(-half, end), at(half, end), at(WIDTH / 2., 0.)];
                for (mut path, color) in [(PathBuilder::fill(), ground), (PathBuilder::stroke(px(1.5)), line)] {
                    path.add_polygon(&corners, true);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                }
            },
        )
        .absolute()
        .inset_0()
    }

    /// The laptop, `at` in its round: it opens, Gasho works on it, and it shuts.
    fn laptop(at: f32) -> AnyElement {
        let open = eased(past(at, 0.02, 0.13)) - eased(past(at, 0.83, 0.94));
        let seen = past(at, 0.11, 0.14) - past(at, 0.79, 0.83);
        let picture = div().absolute().inset_0().child(
            img(setup_pictures::LAPTOP)
                .absolute()
                .left(px(-12.))
                .top(px(LID))
                .w(px(224.))
                .h(px(48.)),
        );
        if open < 1. {
            return picture.child(lid(SHUT * (1. - open))).into_any_element();
        }
        picture
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(WIDTH))
                    .h(px(LID))
                    .rounded_t(px(9.))
                    .rounded_b(px(3.))
                    .border(px(1.5))
                    .border_color(rgb(0x6b6b6b))
                    .bg(rgb(0x0a0a0a))
                    .child(
                        div()
                            .size_full()
                            .opacity(seen)
                            .child(screen(at, eased(past(at, 0.13, 0.18)))),
                    ),
            )
            .into_any_element()
    }

    fn desktop(at: f32) -> AnyElement {
        div()
            .absolute()
            .inset_0()
            .child(img(setup_pictures::DESKTOP).absolute().inset_0().size_full())
            .child(
                div()
                    .absolute()
                    .left(px(5.))
                    .top(px(17.))
                    .w(px(190.))
                    .h(px(103.))
                    .child(screen(at, 1.)),
            )
            .into_any_element()
    }

    pub(in super::super) fn quick(is_laptop: bool) -> impl IntoElement {
        let round = Animation::new(Duration::from_secs_f32(ROUND)).repeat();
        let motion = Motion::new("setup-quick-picture", round, move |at| {
            if is_laptop { laptop(at) } else { desktop(at) }
        });
        div()
            .relative()
            .flex_none()
            .w(px(WIDTH))
            .h(px(HEIGHT))
            // Where less motion is asked for, it stands open, with no light under way.
            .child(motion.reduced_to(0.76))
    }
}

#[cfg(all(any(unix, windows), not(target_os = "android")))]
pub(super) use here::quick;

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The line at the bottom of the session screen, as gasho-web's `components/session-footer.tsx` draws it: the
//! connection, the machine's memory, the session's context and the plan's limits, opening on their details. Narrow, the
//! line is a phone's: numbers only, the memory opening the details too. What does not fit its width wraps onto a
//! second line, which its height keeps out of sight.

use crate::ui::theme::{AMBER, AMBER_400, RED_400, alpha, rgb};
use std::borrow::Cow;

use gasho_gpui::i18n::{self, grouped};
use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, MachineInfo, MachineMemory, MachineUsage, SessionInfo};
use gasho_gpui::usage::{
    LimitRow, LimitSource, LimitsView, Tone, agy_model_name, antigravity_rows, clamp_percent, codex_plan_name,
    footer_rows, latest_reported, limits_view, memory_amount, memory_percent, memory_tone, now_ms, on_claude_plan,
    relative_time, reset_label, session_limit_rows, short_reset, short_tokens, tone,
};
use gpui::{
    AnyElement, Context, FontWeight, LineCap, PathBuilder, PathStyle, StrokeOptions, canvas, deferred, div, point,
    prelude::*, px,
};

use super::anim::HoverColorsExt;
use super::stat_card::{CHART_AMBER, CHART_BLUE, CHART_RED};
use super::theme::*;
use super::tooltip;
use super::touch::{self, ScrollsDown as _};
use super::trial;
use super::{Link, Live, Popover, Root, reads_agy_usage};

/// The footer's widths from which it shows more (gasho-web's container queries): the context's tokens (`@4xl`), the
/// memory's amount (`@5xl`) and when the limits start again (`@6xl`).
const TOKENS_FROM: f32 = 896.;
const MEMORY_AMOUNT_FROM: f32 = 1024.;
const RESETS_FROM: f32 = 1152.;

/// How far the details keep from the window's edge (`collisionPadding`), and from the footer (`sideOffset`).
const DETAILS_MARGIN: f32 = 12.;
const DETAILS_OFFSET: f32 = 6.;

/// Where the footer is.
#[derive(Debug, Clone, Copy)]
pub struct Room {
    /// The footer's width.
    pub width: f32,
    /// The footer reaches the window's right edge, which the details keep [`DETAILS_MARGIN`] from: no panel is docked
    /// beside it.
    pub at_edge: bool,
}

/// What the footer is drawn for.
pub struct FooterView<'a> {
    pub popover: Option<Popover>,
    /// The window is narrow: the footer is a phone's (gasho-web's below `DESKTOP`).
    pub phone: bool,
    pub room: Room,
    /// This device's name, as it is signed in.
    pub device: &'a str,
}

/// The footer's height, and its words' size (`h-7 text-[11.5px]`, a phone's `h-9 text-[13px]`).
fn line(phone: bool) -> (f32, f32) {
    if phone { (36., 13.) } else { (28., 11.5) }
}

/// The line between the footer's items (`border-border/70`).
fn divider() -> gpui::Rgba {
    alpha(border(), 0xb3)
}

fn tone_text(tone: Tone) -> gpui::Rgba {
    match tone {
        Tone::Normal => FOREGROUND(),
        Tone::Warn => rgb(AMBER_400),
        Tone::Danger => rgb(RED_400),
    }
}

fn tone_bar(tone: Tone) -> gpui::Rgba {
    match tone {
        Tone::Normal => alpha(FOREGROUND(), 0x99),
        Tone::Warn => rgb(AMBER),
        Tone::Danger => rgb(RED_500),
    }
}

/// The bar of the memory in use, in the colors gasho-web writes for it (`MEMORY_LEVELS`, `memory-meters.tsx`).
fn memory_bar(tone: Tone) -> gpui::Rgba {
    match tone {
        Tone::Normal => rgb(CHART_BLUE),
        Tone::Warn => rgb(CHART_AMBER),
        Tone::Danger => rgb(CHART_RED),
    }
}

/// A short bar of a share.
fn bar(percent: u32, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex_none()
        .w(px(32.))
        .h(px(4.))
        .rounded_full()
        .bg(alpha(FOREGROUND(), 0x1a))
        .child(
            div()
                .h_full()
                .w(px(32. * percent as f32 / 100.))
                .rounded_full()
                .bg(color),
        )
}

fn percent_text(percent: u32, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex_none()
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .child(format!("{percent}%"))
}

/// The share of the context window in use, as a ring 12 wide drawn with a line 2 wide, from its top clockwise (the
/// usage plugin's), over its track at a quarter of the color.
fn ring(percent: u32) -> impl IntoElement {
    let color = tone_text(tone(percent as f64));
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let center = bounds.center();
            let r = px(5.);
            let at = |share: f32| {
                let angle = std::f32::consts::TAU * share;
                point(center.x + r * angle.sin(), center.y - r * angle.cos())
            };
            let stroke = |cap| {
                PathBuilder::stroke(px(2.)).with_style(PathStyle::Stroke(StrokeOptions {
                    line_width: 2.,
                    line_cap: cap,
                    ..StrokeOptions::default()
                }))
            };
            // An arc from a point back to itself draws nothing: a whole circle is two halves.
            let arc = |path: &mut PathBuilder, share: f32| {
                path.move_to(at(0.));
                if share > 0.5 {
                    path.arc_to(point(r, r), px(0.), false, true, at(0.5));
                }
                path.arc_to(point(r, r), px(0.), false, true, at(share.min(0.9999)));
            };
            let mut track = stroke(LineCap::Butt);
            arc(&mut track, 1.);
            if let Ok(track) = track.build() {
                window.paint_path(track, alpha(color, 0x40));
            }
            if percent > 0 {
                let mut used = stroke(LineCap::Round);
                arc(&mut used, percent as f32 / 100.);
                if let Ok(used) = used.build() {
                    window.paint_path(used, color);
                }
            }
        },
    )
    .flex_none()
    .size(px(12.))
}

fn dot(connected: bool) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(8.))
        .rounded_full()
        .bg(rgb(if connected { EMERALD } else { RED_500 }))
}

/// "接続中 · この端末", as the footer and a phone's details say it.
fn connection_text(connected: bool, device: &str) -> String {
    let state = i18n::text(if connected {
        "common-connected"
    } else {
        "usage-reconnecting"
    });
    if device.is_empty() {
        state.into()
    } else {
        i18n::in_a_row([&state, device])
    }
}

/// What gasho-hub knows of the usage of the Claude Code account the session runs with.
fn known_usage<'a>(live: &'a Live, machine: &MachineInfo, session: &SessionInfo) -> Option<&'a MachineUsage> {
    live.machines.usage_of(&machine.id, CLAUDE, machine.account_of(session))
}

/// The limits of the session's plan, as the footer and the details show them: of the Claude.ai plan in a session of
/// Claude Code (`view`), of the plan Codex uses in a session of Codex, and in a session of Antigravity those of its
/// model's group, as `agy usage` told them of its account (4rtofl/Gasho.Epic#1053).
pub(super) struct Limits<'a> {
    claude: bool,
    /// When gasho-daemon read Antigravity's, in a session of Antigravity whose account's are read.
    agy_at: Option<f64>,
    known: Option<&'a MachineUsage>,
    view: Option<LimitsView>,
    pub(super) rows: Vec<LimitRow>,
}

impl<'a> Limits<'a> {
    pub(super) fn of(live: &'a Live, machine: &MachineInfo, session: &SessionInfo) -> Self {
        if reads_agy_usage(machine, session) {
            let known = live
                .machines
                .usage_of(&machine.id, ANTIGRAVITY, machine.account_of(session));
            let read = known.and_then(|k| k.antigravity.as_ref());
            return Self {
                claude: false,
                agy_at: read.map(|r| r.at),
                known,
                view: None,
                rows: antigravity_rows(read, agy_model_name(machine, session)),
            };
        }
        let claude = on_claude_plan(machine, session);
        let known = claude.then(|| known_usage(live, machine, session)).flatten();
        let read = known.and_then(|k| k.usage.as_ref());
        Self {
            claude,
            agy_at: None,
            known,
            view: claude
                .then(|| limits_view(read, latest_reported(machine, session)))
                .flatten(),
            rows: session_limit_rows(machine, session, read),
        }
    }
}

pub fn render(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    view: &FooterView<'_>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let now = now_ms();
    let phone = view.phone;
    let wide = |from: f32| !phone && view.room.width >= from;
    let open = view.popover == Some(Popover::Usage);
    let connected = matches!(live.link, Link::Online);
    let device = view.device.to_owned();
    let memory = machine
        .connected
        .then(|| live.machines.memory.get(&machine.id))
        .flatten();
    let limits = Limits::of(live, machine, session);
    let shown = footer_rows(&limits.rows, now);
    let (height, size) = line(phone);
    let item = |first: bool| {
        div()
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .px(px(6.))
            .when(!first, |b| b.border_l_1().border_color(divider()))
    };
    let opener = |id: &'static str| {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .min_w_0()
            .whitespace_nowrap()
            .h(px(height - 6.))
            .mx(px(-4.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px_1()
            .rounded(px(4.))
            .cursor_pointer()
            .hover_now(|b| b.bg(SURFACE_HOVER()).text_color(FOREGROUND()))
            .when(open, |b| b.text_color(FOREGROUND()))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::Usage, cx)))
    };
    let limit_items: Vec<AnyElement> = shown
        .iter()
        .enumerate()
        .map(|(i, &(row, percent))| {
            let t = tone(f64::from(percent));
            div()
                .debug_selector(move || format!("footer-limit-{i}"))
                .flex_none()
                .h_full()
                .flex()
                .items_center()
                .gap(px(6.))
                .whitespace_nowrap()
                .when(i > 0, |b| {
                    b.border_l_1()
                        .border_color(divider())
                        .px(px(6.))
                        .when(i == shown.len() - 1, |b| b.pr_0())
                })
                .when(i == 0 && shown.len() > 1, |b| b.pr(px(6.)))
                .child(row.short_label(phone))
                .when(!phone, |b| b.child(bar(percent, tone_bar(t))))
                .child(percent_text(percent, tone_text(t)))
                .when_some(row.resets_at.filter(|_| wide(RESETS_FROM)), |b, at| {
                    b.child(
                        div()
                            .debug_selector(move || format!("footer-reset-{i}"))
                            .child(short_reset(row.kind, at, now)),
                    )
                })
                .into_any_element()
        })
        .collect();
    let mut limit_items = limit_items.into_iter();
    let first_limit = limit_items.next();
    let later_limits: Vec<_> = limit_items.collect();
    div()
        .debug_selector(|| "session-footer".into())
        .relative()
        .flex_none()
        .h(px(height))
        .flex()
        .flex_wrap()
        .content_start()
        .items_center()
        .overflow_hidden()
        .px_2()
        .text_size(px(size))
        .tabular_nums()
        .text_color(MUTED_FG())
        .map(|b| {
            if phone {
                let mut memory_item = opener("footer-memory").child(dot(connected)).child("MEM");
                memory_item = match memory {
                    Some(memory) => {
                        let percent = memory_percent(memory);
                        memory_item.child(percent_text(percent, tone_text(memory_tone(percent))))
                    }
                    None if machine.connected => memory_item.child("–"),
                    None => memory_item.child(i18n::text("common-offline")),
                };
                b.child(item(true).child(memory_item))
            } else {
                b.child(
                    item(true).child(
                        div()
                            .id("footer-connection")
                            .debug_selector(|| "footer-connection".into())
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .tooltip(tooltip::text(i18n::text(if connected {
                                "usage-connected-tip"
                            } else {
                                "usage-reconnecting-tip"
                            })))
                            .child(dot(connected))
                            .child(
                                div()
                                    .max_w(px(192.))
                                    .truncate()
                                    .child(connection_text(connected, &device)),
                            ),
                    ),
                )
                .child(item(false).child(memory_item(machine, memory, wide(MEMORY_AMOUNT_FROM))))
            }
        })
        .child(
            div()
                .h_full()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .when(!phone, |b| b.justify_end())
                .when_some(session.context.as_ref(), |b, context| {
                    let percent = clamp_percent(context.percent);
                    b.child(
                        item(false).child(
                            opener("footer-context")
                                .child(ring(percent))
                                .when(!phone, |b| b.child(i18n::text("usage-context")))
                                .child(percent_text(percent, tone_text(tone(context.percent))))
                                .when(wide(TOKENS_FROM), |b| {
                                    b.child(div().debug_selector(|| "footer-tokens".into()).child(format!(
                                        "{} / {}",
                                        short_tokens(context.used),
                                        short_tokens(context.size)
                                    )))
                                }),
                        ),
                    )
                })
                .when_some(first_limit, |b, first| {
                    b.child(
                        div()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .border_l_1()
                            .border_color(divider())
                            .px(px(6.))
                            .child(
                                opener("footer-limits").child(
                                    div()
                                        .h_full()
                                        .min_w_0()
                                        .flex()
                                        .child(first)
                                        // The limits after the first wrap out of sight, one by one, as the room
                                        // runs short.
                                        .when(!later_limits.is_empty(), |b| {
                                            b.child(
                                                div()
                                                    .h_full()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_wrap()
                                                    .content_start()
                                                    .overflow_hidden()
                                                    .child(div().h_full())
                                                    .children(later_limits),
                                            )
                                        }),
                                ),
                            ),
                    )
                }),
        )
        .when(open, |b| {
            b.child(render_details(live, machine, session, &limits, view, now, cx))
        })
}

/// The working server's memory as the home screen's tile shows it: the share and the amount (`amount`), the level by
/// color. An offline server shows no old value, and one whose gasho-daemon does not tell its memory says so.
fn memory_item(machine: &MachineInfo, memory: Option<&MachineMemory>, amount: bool) -> impl IntoElement + use<> {
    let name = div().max_w(px(160.)).truncate().child(i18n::text_with(
        "usage-machine-memory",
        [("machine", machine.name.as_str().into())],
    ));
    let item = div().flex().items_center().gap(px(6.)).child(name);
    match memory {
        Some(memory) => {
            let percent = memory_percent(memory);
            let tone = memory_tone(percent);
            item.child(bar(percent, memory_bar(tone)))
                .child(percent_text(percent, tone_text(tone)))
                .when(amount, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "footer-memory-amount".into())
                            .child(memory_amount(memory)),
                    )
                })
        }
        None => item.child(i18n::text(if machine.connected {
            "usage-memory-unsupported"
        } else {
            "common-offline"
        })),
    }
}

fn heading(label: String, percent: Option<u32>, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex()
        .items_baseline()
        .justify_between()
        .gap_3()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(div().flex_1().min_w_0().truncate().child(label))
        .children(percent.map(|p| div().flex_none().text_color(color).child(format!("{p}%"))))
}

fn meter(percent: u32, color: gpui::Rgba) -> gpui::Div {
    div()
        .w_full()
        .h(px(6.))
        .rounded_full()
        .bg(alpha(FOREGROUND(), 0x1a))
        .child(
            div()
                .h_full()
                .w(gpui::relative(percent as f32 / 100.))
                .rounded_full()
                .bg(color),
        )
}

pub(super) fn small(text: impl Into<gpui::SharedString>) -> gpui::Div {
    div().tw_text_xs().text_color(MUTED_FG()).child(text.into())
}

/// Where values are from, the text `id`, and how long before `now` they were told: at `at`.
fn told(id: &str, at: f64, now: f64) -> String {
    i18n::text_with(id, [("when", relative_time(at, now).into())])
}

/// One limit: its share, and when it starts again; dimmed, without its share, once it has.
fn render_limit(row: &LimitRow, now: f64) -> AnyElement {
    let percent = row.shown_percent(now);
    div()
        .debug_selector(|| format!("usage-limit-{}", row.label))
        .flex()
        .flex_col()
        .gap_1()
        .when(percent.is_none(), |b| b.opacity(0.6))
        .child(heading(row.label.clone(), percent, FOREGROUND()))
        .children(percent.map(|p| trial::limit_meter(row, now, meter(p, tone_bar(tone(f64::from(p)))))))
        .children(
            row.resets_at
                .map(|at| trial::limit_reset(row, now, small(reset_label(at, now)))),
        )
        .into_any_element()
}

/// What the details say of the limits of the Claude.ai plan, besides them (gasho-web's `UsageDetails`): a note while
/// there are none to show or the models' are missing, and why they could not be read.
struct Notes {
    note: Option<Cow<'static, str>>,
    problem: Option<String>,
    /// Reading them again can help: the last read failed.
    reread: bool,
}

impl Notes {
    fn of(machine: &MachineInfo, known: Option<&MachineUsage>, view: Option<&LimitsView>) -> Self {
        let reading = known.is_some_and(|k| k.reading);
        let outdated = machine.connected && !machine.can_read_usage;
        let error = known.and_then(|k| k.error.clone());
        let mut problem = if outdated {
            Some(i18n::text("usage-models-outdated").into())
        } else {
            error.clone()
        };
        let (from_usage, older) = match view {
            Some(LimitsView::Shown { source, rows, .. }) => {
                (*source == LimitSource::Usage, rows.iter().any(|r| r.at.is_some()))
            }
            _ => (false, false),
        };
        let has_usage = from_usage || older;
        let models_note = if has_usage || problem.is_some() {
            None
        } else if known.and_then(|k| k.usage.as_ref()).is_some_and(|u| !u.available) {
            Some("usage-models-by-login")
        } else if reading {
            Some("usage-reading-models")
        } else {
            None
        };
        let note = match view {
            None if problem.is_some() => None,
            None if reading => Some("usage-reading"),
            None => Some("usage-none-yet"),
            Some(LimitsView::NoPlan) => Some("usage-no-plan"),
            Some(LimitsView::Shown { .. }) => models_note,
        };
        if let Some(problem) = &mut problem
            && matches!(view, Some(LimitsView::Shown { .. }))
            && !has_usage
            && !outdated
        {
            *problem = i18n::text_with("usage-models-not-shown", [("problem", problem.as_str().into())]);
        }
        Self {
            note: note.map(i18n::text),
            problem,
            reread: error.is_some() && !outdated && machine.connected,
        }
    }
}

/// The details: the context window and the plan's limits, as the usage plugin's popover showed them, over the
/// footer's right end; on a phone, over its middle, with the connection and the memory, which its footer shows only
/// by a dot and a share.
fn render_details(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    limits: &Limits,
    view: &FooterView<'_>,
    now: f64,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let phone = view.phone;
    let connected = matches!(live.link, Link::Online);
    let memory = machine
        .connected
        .then(|| live.machines.memory.get(&machine.id))
        .flatten()
        .filter(|_| phone);
    let section = |divided: bool| {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .when(divided, |b| b.pt_3().border_t_1().border_color(border()))
    };
    let connection = phone.then(|| {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(dot(connected))
            .child(connection_text(connected, view.device))
    });
    let memory_part = memory.map(|memory| {
        let percent = memory_percent(memory);
        section(false)
            .debug_selector(|| "usage-memory".into())
            .child(heading(
                i18n::text_with("usage-memory-of", [("machine", machine.name.as_str().into())]),
                Some(percent),
                tone_text(memory_tone(percent)),
            ))
            .child(small(memory_amount(memory)))
    });
    let context_part = session.context.as_ref().map(|context| {
        let percent = clamp_percent(context.percent);
        section(memory.is_some())
            .child(heading(i18n::text("usage-context").into(), Some(percent), FOREGROUND()))
            .child(meter(percent, tone_bar(tone(context.percent))))
            .child(small(i18n::text_with(
                "usage-context-tokens",
                [
                    ("used", grouped(context.used).into()),
                    ("size", grouped(context.size).into()),
                ],
            )))
            .child(small(told("usage-from-reply", context.at, now)))
    });
    let divided = session.context.is_some() || memory.is_some();
    let offline = (!machine.connected).then(|| small(i18n::text("usage-offline")));
    let limits_part = if limits.claude {
        Some(claude_limits(machine, limits, divided, now, cx).into_any_element())
    } else if let Some(at) = limits.agy_at.filter(|_| !limits.rows.is_empty()) {
        Some(
            section(divided)
                .gap_2()
                .children(limits.rows.iter().map(|row| render_limit(row, now)))
                .child(small(told("usage-from-agy", at, now)))
                .into_any_element(),
        )
    } else {
        let codex = session.codex_limits.as_ref().filter(|_| !limits.rows.is_empty());
        codex.map(|codex| {
            let source = match codex_plan_name(codex.plan.as_deref()) {
                Some(plan) => i18n::text_with(
                    "usage-from-codex-plan",
                    [("plan", plan.into()), ("when", relative_time(codex.at, now).into())],
                ),
                None => told("usage-from-codex", codex.at, now),
            };
            section(divided)
                .gap_2()
                .children(limits.rows.iter().map(|row| render_limit(row, now)))
                .child(small(source))
                .into_any_element()
        })
    };
    let bottom = line(phone).0 + DETAILS_OFFSET;
    let panel = div()
        .id("usage-details")
        .debug_selector(|| "usage-details".into())
        .w(px(320.))
        // `max-w-[calc(100vw-24px)]`: a phone's footer is as wide as the window.
        .when(phone, |b| b.max_w(px(view.room.width - 2. * DETAILS_MARGIN)))
        .when(touch::on(), |b| {
            b.max_h(touch::at_most(f32::MAX, bottom + DETAILS_MARGIN)).scroll_down()
        })
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .shadow(TwShadow::Xl.layers())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .occlude()
        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.dismiss_popover(cx)))
        .children(connection)
        .children(memory_part)
        .children(context_part)
        .children(limits_part)
        // The Claude.ai plan's section says it under its notes.
        .when(!limits.claude, |b| b.children(offline));
    let bottom = px(bottom);
    deferred(if phone {
        div()
            .absolute()
            .bottom(bottom)
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(panel)
    } else {
        div()
            .absolute()
            .bottom(bottom)
            .right(px(if view.room.at_edge { DETAILS_MARGIN } else { 0. }))
            .child(panel)
    })
    .with_priority(1)
}

/// The limits of the Claude.ai plan in the details: those of the latest values with where they come from, then those
/// read before them with when, and what keeps any from showing.
fn claude_limits(
    machine: &MachineInfo,
    limits: &Limits,
    divided: bool,
    now: f64,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let reading = limits.known.is_some_and(|k| k.reading);
    let notes = Notes::of(machine, limits.known, limits.view.as_ref());
    let (latest, older): (Vec<_>, Vec<_>) = limits.rows.iter().partition(|r| r.at.is_none());
    let source = match &limits.view {
        Some(LimitsView::Shown { source, at, .. }) => Some(match source {
            LimitSource::Usage => told("usage-from-claude", *at, now),
            LimitSource::StatusLine => told("usage-from-reply", *at, now),
        }),
        _ => None,
    };
    let older_at = older.first().and_then(|r| r.at);
    div()
        .flex()
        .flex_col()
        .gap_2()
        .when(divided, |b| b.pt_3().border_t_1().border_color(border()))
        .children(latest.into_iter().map(|row| render_limit(row, now)))
        .when(older.len() < limits.rows.len() || older.is_empty(), |b| {
            b.children(source.map(small))
        })
        .children(older.into_iter().map(|row| render_limit(row, now)))
        .children(older_at.map(|at| small(told("usage-from-claude", at, now))))
        .children(notes.note.map(small))
        .when_some(notes.problem, |b, problem| {
            b.child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(div().min_w_0().tw_text_xs().text_color(rgb(AMBER_400)).child(problem))
                    .when(notes.reread, |b| {
                        b.child(
                            div()
                                .id("usage-reread")
                                .debug_selector(|| "usage-reread".into())
                                .flex_none()
                                .h(px(24.))
                                .flex()
                                .items_center()
                                .px_2()
                                .rounded(px(RADIUS_SM))
                                .border_1()
                                .border_color(border())
                                .bg(SURFACE())
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(FOREGROUND())
                                .when(reading, |b| b.opacity(0.5))
                                .hover_now(move |b| {
                                    if reading {
                                        b
                                    } else {
                                        b.border_color(border_hover()).bg(SURFACE_HOVER())
                                    }
                                })
                                .when(!reading, |b| {
                                    b.cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| this.reread_usage(cx)))
                                })
                                .child(i18n::text("usage-read-again")),
                        )
                    }),
            )
        })
        .when(!machine.connected, |b| b.child(small(i18n::text("usage-offline"))))
}

#[cfg(test)]
mod notes_tests {
    use gasho_gpui::state::{MachineInfo, MachineUsage, PlanLimits, PlanUsage, UsageWindow};
    use gasho_gpui::usage::{LimitsView, limits_view};

    use super::Notes;

    fn machine(connected: bool, can_read_usage: bool) -> MachineInfo {
        MachineInfo {
            connected,
            can_read_usage,
            ..MachineInfo::default()
        }
    }

    /// The limits a reply reported, with none read from Claude.ai.
    fn reported() -> Option<LimitsView> {
        let line = PlanLimits {
            five_hour: Some(UsageWindow {
                percent: 10.,
                resets_at: 0.,
            }),
            seven_day: None,
            at: 1.,
        };
        limits_view(None, Some(&line))
    }

    // gasho-web's `UsageDetails`: `note` and `modelsNote`.
    #[test]
    fn the_details_say_why_limits_are_missing() {
        let m = machine(true, true);
        let none = Notes::of(&m, None, None);
        assert_eq!(
            none.note.as_deref(),
            Some("使用量の上限は、Claude.ai のプランで使っているとき、最初の返答のあとに出ます。")
        );
        assert_eq!((none.problem, none.reread), (None, false));
        let reading = MachineUsage {
            reading: true,
            ..MachineUsage::default()
        };
        assert_eq!(
            Notes::of(&m, Some(&reading), None).note.as_deref(),
            Some("使用量の上限を読んでいます…")
        );
        assert_eq!(
            Notes::of(&m, Some(&reading), reported().as_ref()).note.as_deref(),
            Some("モデルごとの週の上限を読んでいます…")
        );
        assert_eq!(
            Notes::of(&m, None, Some(&LimitsView::NoPlan)).note.as_deref(),
            Some(
                "この working server の Claude Code は Claude.ai のプランで使っていないので、使用量の上限はありません。"
            )
        );
        let unavailable = MachineUsage {
            usage: Some(PlanUsage::default()),
            ..MachineUsage::default()
        };
        assert_eq!(
            Notes::of(&m, Some(&unavailable), reported().as_ref()).note.as_deref(),
            Some("この working server の Claude Code のログインでは、モデルごとの週の上限を読めません。")
        );
        // What was read from Claude.ai has the models' limits.
        let read = PlanUsage {
            available: true,
            ..PlanUsage::default()
        };
        let read_view = limits_view(Some(&read), None);
        assert_eq!(Notes::of(&m, Some(&reading), read_view.as_ref()).note, None);
    }

    // gasho-web's `UsageDetails`: the problem in amber, and 「読み直す」 only where reading again may help.
    #[test]
    fn a_failed_read_can_be_read_again_where_it_may_help() {
        let failed = MachineUsage {
            error: Some("読めませんでした。".into()),
            ..MachineUsage::default()
        };
        let notes = Notes::of(&machine(true, true), Some(&failed), reported().as_ref());
        assert_eq!(
            notes.problem.as_deref(),
            Some("読めませんでした。 モデルごとの週の上限は出せません。")
        );
        assert_eq!(notes.note, None);
        assert!(notes.reread);
        let notes = Notes::of(&machine(true, true), Some(&failed), None);
        assert_eq!(
            (notes.problem.as_deref(), notes.note),
            (Some("読めませんでした。"), None)
        );
        // Offline, reading again cannot help; an older gasho-daemon cannot read them at all.
        assert!(!Notes::of(&machine(false, true), Some(&failed), None).reread);
        let outdated = Notes::of(&machine(true, false), Some(&failed), reported().as_ref());
        assert_eq!(
            outdated.problem.as_deref(),
            Some("この working server の gasho-daemon は古いため、モデルごとの週の上限を読めません。")
        );
        assert!(!outdated.reread);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod footer_tests {
    use std::time::Duration;

    use gasho_gpui::state::MachineMemory;
    use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::{Screen, USAGE_ASK_EVERY};
    use super::*;

    const GB: f64 = 1024. * 1024. * 1024.;
    /// 2100-01-01: the limits are not reset meanwhile.
    const FAR: f64 = 4_102_444_800_000.;
    const LIMITS: [&str; 5] = [
        "footer-limit-0",
        "footer-limit-1",
        "footer-limit-2",
        "footer-limit-3",
        "footer-limit-4",
    ];

    /// The usage read from Claude.ai: the footer shows 5 of its limits (all but Sonnet's week).
    fn usage() -> Value {
        let window = |percent: u32| json!({"percent": percent, "resetsAt": FAR});
        json!({"usage": {
            "at": 0, "available": true,
            "fiveHour": window(12), "sevenDay": window(40), "sevenDaySonnet": window(5),
            "models": [
                {"name": "Fable", "percent": 7, "resetsAt": FAR},
                {"name": "Opus", "percent": 9, "resetsAt": FAR},
                {"name": "Haiku", "percent": 3, "resetsAt": FAR},
            ],
        }})
    }

    /// A window `width` wide on the session s1, its context half full, with what `session` says of it besides, its
    /// machine's memory and `usage` known.
    fn window(
        app: &mut TestAppContext,
        width: f32,
        session: Value,
        usage: Value,
    ) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut info = json!({
                "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle",
                "context": {"used": 100_000, "size": 200_000, "percent": 50, "at": 0},
            });
            info.as_object_mut()
                .expect("an object")
                .extend(session.as_object().expect("an object").clone());
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "canReadUsage": true,
                    "sessions": [info],
                }))
                .expect("a machine"),
            ]
            .into();
            live.machines.memory.insert(
                "m1".into(),
                MachineMemory {
                    total: 32. * GB,
                    used: 16. * GB,
                },
            );
            live.machines
                .usage
                .insert("m1".into(), serde_json::from_value(usage).expect("the usage"));
            live.follow_open_session();
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    /// Where `selector` is drawn, once what moves has come to rest.
    fn bounds(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.debug_bounds(selector)
    }

    /// Clicks the center of `selector` and waits for the window to settle.
    fn click(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) {
        let at = bounds(root, selector, cx).unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    // gasho-web's container queries on the footer: the context's tokens from 896px (`@4xl`), the memory's amount from
    // 1024px (`@5xl`), when the limits start again from 1152px (`@6xl`). The footer is the window less the sidebar.
    #[test]
    fn the_footer_says_more_as_it_widens() {
        for (width, shown) in [
            (1100., [false; 3]),
            (1200., [true, false, false]),
            (1300., [true, true, false]),
            (1500., [true; 3]),
        ] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, width, json!({}), usage());
            let footer = bounds(&root, "session-footer", cx).expect("the footer is drawn");
            assert_eq!(footer.size.height, px(28.), "h-7");
            let drawn =
                ["footer-tokens", "footer-memory-amount", "footer-reset-0"].map(|s| cx.debug_bounds(s).is_some());
            let room = footer.size.width;
            assert_eq!(drawn, [room >= px(896.), room >= px(1024.), room >= px(1152.)]);
            assert_eq!(drawn, shown, "a window {width} wide, its footer {room:?}");
        }
    }

    // gasho-web's limits: those after the first wrap onto a second line out of sight, one by one as the room runs
    // short; the first stays. With room, they end at the footer's right, inside its padding and the block's.
    #[test]
    fn the_limits_after_the_first_wrap_out_of_sight_as_the_room_runs_short() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1600., json!({}), usage());
        let footer = bounds(&root, "session-footer", cx).expect("the footer is drawn");
        let opener = cx.debug_bounds("footer-limits").expect("the limits open the details");
        let limits = LIMITS.map(|s| cx.debug_bounds(s).expect("each limit is laid out"));
        for limit in &limits {
            assert!(
                limit.top() >= opener.top() && limit.bottom() <= opener.bottom(),
                "{limit:?} on the line"
            );
        }
        assert_eq!(
            limits[4].right(),
            footer.right() - px(14.),
            "px-2, then the block's px-1.5"
        );

        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 800., json!({}), usage());
        bounds(&root, "session-footer", cx).expect("the footer is drawn");
        let opener = cx.debug_bounds("footer-limits").expect("the limits open the details");
        let seen = LIMITS.map(|s| {
            let limit = cx.debug_bounds(s).expect("each limit is laid out");
            if limit.top() >= opener.bottom() {
                false
            } else {
                assert!(
                    limit.bottom() <= opener.bottom(),
                    "{s} {limit:?} on the line, or under it"
                );
                true
            }
        });
        assert!(seen[0], "the first limit stays");
        assert!(!seen[4], "the last does not fit");
        assert!(
            seen.windows(2).all(|pair| pair[0] || !pair[1]),
            "those that fit are the first: {seen:?}"
        );
    }

    // gasho-web's details: over the footer's right end, 12px in from the window's (`collisionPadding`), 6px above it
    // (`sideOffset`); on a desktop, without the memory, which the footer shows.
    #[test]
    fn the_details_open_over_the_footer_s_right_end() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), usage());
        let footer = bounds(&root, "session-footer", cx).expect("the footer is drawn");
        root.update(cx, |root, cx| root.toggle_popover(Popover::Usage, cx));
        let details = bounds(&root, "usage-details", cx).expect("the details open");
        assert_eq!(details.size.width, px(320.));
        assert_eq!(details.right(), footer.right() - px(12.));
        assert_eq!(details.bottom(), footer.top() - px(6.));
        assert!(cx.debug_bounds("usage-memory").is_none());
        assert!(cx.debug_bounds("usage-reread").is_none(), "nothing failed");
    }

    // gasho-web's phone footer (below `DESKTOP`, 768px): h-9, the memory's share in place of the connection and the
    // memory, opening the connection and memory details over the footer's middle.
    #[test]
    fn a_phone_s_footer_opens_the_details_with_the_memory() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 600., json!({}), usage());
        let footer = bounds(&root, "session-footer", cx).expect("the footer is drawn");
        assert_eq!(footer.size.height, px(36.), "h-9");
        assert!(cx.debug_bounds("footer-connection").is_none());
        assert!(cx.debug_bounds("footer-memory").is_some());
        click(&root, "footer-memory", cx);
        let details = bounds(&root, "usage-details", cx).expect("the details open");
        assert_eq!(details.size.width, px(320.));
        assert_eq!(details.left() - footer.left(), footer.right() - details.right());
        assert_eq!(details.bottom(), footer.top() - px(6.));
        assert!(cx.debug_bounds("usage-connection").is_some());
        assert!(cx.debug_bounds("usage-memory").is_some());
    }

    /// The details open on a session of Claude Code whose last reply told the 5-hour limit and, with `week`, the
    /// weekly one, half of its week passed.
    fn details_window(app: &mut TestAppContext, week: bool) -> (Entity<Root>, &mut VisualTestContext) {
        let resets_at = now_ms() + 3.5 * 86_400_000.;
        let limit = json!({"percent": 28, "resetsAt": resets_at});
        let mut limits = json!({"at": now_ms(), "fiveHour": limit});
        if week {
            limits["sevenDay"] = limit;
        }
        let (root, cx) = window(app, 1200., json!({"limits": limits}), json!({}));
        root.update(cx, |root, cx| root.toggle_popover(Popover::Usage, cx));
        bounds(&root, "usage-details", cx).expect("the details open");
        (root, cx)
    }

    // week-pace (4rtofl/Gasho.Epic#1223), in Gasho Canary: the line stands out of the week's bar, which stays 6px high,
    // at its middle in the middle of the week; the day is on the reset's line, at its right end.
    #[cfg(feature = "canary")]
    #[test]
    fn the_details_mark_where_the_week_is_now() {
        let mut app = TestAppContext::single();
        let (_, cx) = details_window(&mut app, true);
        let [meter, line, reset, day] = ["week-pace-meter", "week-pace-line", "week-pace-reset", "week-pace-day"]
            .map(|s| cx.debug_bounds(s).unwrap_or_else(|| panic!("{s} is drawn")));
        assert_eq!(meter.size.height, px(6.));
        assert!(
            (line.center().x - meter.center().x).abs() <= px(1.),
            "{line:?} on {meter:?}"
        );
        assert!(line.top() < meter.top() && line.bottom() > meter.bottom());
        assert_eq!((day.top(), day.bottom()), (reset.top(), reset.bottom()));
        assert!(reset.right() < day.left(), "{reset:?}, then {day:?}");
        assert!((day.right() - meter.right()).abs() <= px(1.), "{day:?} under {meter:?}");
    }

    // The context's bar and the 5-hour limit's have no week.
    #[cfg(feature = "canary")]
    #[test]
    fn the_details_mark_no_week_without_a_weekly_limit() {
        let mut app = TestAppContext::single();
        let (_, cx) = details_window(&mut app, false);
        assert!(cx.debug_bounds("week-pace-line").is_none());
        assert!(cx.debug_bounds("week-pace-day").is_none());
    }

    // Gasho has no week-pace.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn in_gasho_the_details_do_not_mark_where_the_week_is_now() {
        let mut app = TestAppContext::single();
        let (_, cx) = details_window(&mut app, true);
        assert!(cx.debug_bounds("week-pace-line").is_none());
        assert!(cx.debug_bounds("week-pace-day").is_none());
    }

    // gasho-web's 「読み直す」: once a read failed, while the working server is online.
    #[test]
    fn a_failed_read_offers_to_read_again() {
        let mut app = TestAppContext::single();
        let failed = json!({"error": "Claude.ai に接続できませんでした。"});
        let (root, cx) = window(&mut app, 1200., json!({}), failed);
        root.update(cx, |root, cx| root.toggle_popover(Popover::Usage, cx));
        assert!(bounds(&root, "usage-reread", cx).is_some());
    }

    // gasho-web's `useUsageReads`: while the footer shows the limits of a Claude.ai plan, it asks for them each
    // minute, no older than 5 minutes, or than a minute while the details are open.
    #[test]
    fn the_footer_asks_for_the_usage_each_minute() {
        let (url, next) = ws_hub(&["usage.get"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), json!({}));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        cx.executor().advance_clock(USAGE_ASK_EVERY);
        cx.run_until_parked();
        assert_eq!(
            next(),
            json!({"type": "usage.get", "machine": "m1", "maxAgeMs": 300_000})
        );
        root.update(cx, |root, cx| root.toggle_popover(Popover::Usage, cx));
        assert_eq!(next()["maxAgeMs"], 60_000, "as the details open");
        cx.run_until_parked();
        cx.executor().advance_clock(USAGE_ASK_EVERY);
        cx.run_until_parked();
        assert_eq!(next()["maxAgeMs"], 60_000, "while they are open");
    }

    /// A window on the session s1 of Antigravity, on the model Gemini 4 Neon, its account's usage known as `usage`
    /// (that of `machine.usage` of agent antigravity).
    fn agy_window(app: &mut TestAppContext, usage: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.102.0", "canReadUsage": true,
                    "canReadAccountUsage": true, "canReadAntigravityUsage": true,
                    "agents": {"antigravity": {"status": "available", "models": [
                        {"id": "gemini-4-neon", "name": "Gemini 4 Neon", "efforts": []},
                    ]}},
                    "sessions": [{
                        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "agent": "antigravity",
                        "model": "gemini-4-neon",
                    }],
                }))
                .expect("a machine"),
            ]
            .into();
            live.machines.account_usage.insert(
                ("m1".into(), ANTIGRAVITY.into(), None),
                serde_json::from_value(usage).expect("the usage"),
            );
            live.follow_open_session();
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    /// What `agy usage` told of the account: the Gemini models' limits, and the others' (which Gemini 4 Neon is not of).
    fn agy_usage() -> Value {
        let window = |percent: u32| json!({"percent": percent, "resetsAt": FAR});
        json!({"antigravity": {"at": 0, "groups": [
            {"name": "Gemini Models", "models": ["Gemini 4 Neon"], "fiveHour": window(12), "weekly": window(40)},
            {"name": "Claude and GPT models", "models": ["Claude Opus 5.5"], "fiveHour": window(90), "weekly": window(95)},
        ]}})
    }

    // gasho-web's footer of a session of Antigravity (4rtofl/Gasho.Epic#1053): the 5-hour and weekly limits of its
    // model's group alone, in the footer and in its details.
    #[test]
    fn a_session_of_antigravity_shows_its_model_s_group_s_limits() {
        let mut app = TestAppContext::single();
        let (root, cx) = agy_window(&mut app, agy_usage());
        assert!(bounds(&root, "footer-limit-1", cx).is_some());
        assert!(cx.debug_bounds("footer-limit-2").is_none(), "not the other group's");
        root.update(cx, |root, cx| root.toggle_popover(Popover::Usage, cx));
        assert!(bounds(&root, "usage-details", cx).is_some());
        for (limit, shown) in [
            ("usage-limit-5時間の上限（Gemini Models）", true),
            ("usage-limit-週の上限（Gemini Models）", true),
            ("usage-limit-5時間の上限（Claude and GPT models）", false),
            ("usage-limit-週の上限（Claude and GPT models）", false),
        ] {
            assert_eq!(cx.debug_bounds(limit).is_some(), shown, "{limit}");
        }
    }

    // agy told no group (not logged in): nothing to show.
    #[test]
    fn a_session_of_antigravity_shows_no_limits_where_agy_told_none() {
        let mut app = TestAppContext::single();
        let (root, cx) = agy_window(&mut app, json!({"antigravity": {"at": 0, "groups": []}}));
        assert!(bounds(&root, "session-footer", cx).is_some());
        assert!(cx.debug_bounds("footer-limit-0").is_none());
    }

    // …asked for each minute, as Claude Code's.
    #[test]
    fn the_footer_asks_for_the_usage_of_antigravity_each_minute() {
        let (url, next) = ws_hub(&["usage.get"]);
        let mut app = TestAppContext::single();
        let (root, cx) = agy_window(&mut app, agy_usage());
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        cx.executor().advance_clock(USAGE_ASK_EVERY);
        cx.run_until_parked();
        assert_eq!(
            next(),
            json!({"type": "usage.get", "machine": "m1", "maxAgeMs": 300_000, "agent": "antigravity"})
        );
    }

    // A session of Codex shows no Claude.ai plan's limits to ask for.
    #[test]
    fn a_session_of_codex_does_not_ask_for_the_usage() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({"agent": "codex"}), json!({}));
        root.read_with(cx, |root, _| assert!(root.usage_tick.is_none()));
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), json!({}));
        root.read_with(cx, |root, _| assert!(root.usage_tick.is_some()));
    }

    // 4rtofl/Gasho.GPUI#1156 (1): Antigravity, Claude.ai and Codex usage limit details show no source/age line.
    #[test]
    fn usage_details_omit_source_lines_for_all_agents() {
        // The panel has p_3() (12px) and border_1() (1px), so the last limit sits 13px above its bottom when no
        // source/age line follows it.
        let assert_no_trailing_line = |root: &Entity<Root>, last_limit: &'static str, cx: &mut VisualTestContext| {
            let details = bounds(root, "usage-details", cx).expect("the details open");
            let last = cx
                .debug_bounds(last_limit)
                .unwrap_or_else(|| panic!("{last_limit} is drawn"));
            let pad = details.bottom() - last.bottom();
            assert!(
                (pad - px(13.)).abs() <= px(1.),
                "{last_limit}: expected 13px bottom padding without source line, got {pad:?}"
            );
        };

        // Antigravity
        let mut app = TestAppContext::single();
        let (root, cx) = agy_window(&mut app, agy_usage());
        click(&root, "footer-limits", cx);
        assert_no_trailing_line(&root, "usage-limit-週の上限（Gemini Models）", cx);

        // Claude.ai (read from Claude.ai)
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), usage());
        click(&root, "footer-limits", cx);
        assert_no_trailing_line(&root, "usage-limit-週の上限（Haiku）", cx);

        // Claude.ai (newer status-line limit followed by older model limits read from Claude.ai)
        let mut app = TestAppContext::single();
        let status_line = json!({"limits": {"at": 2_000, "fiveHour": {"percent": 20, "resetsAt": FAR}}});
        let older_usage = json!({"usage": {
            "at": 1_000, "available": true,
            "fiveHour": {"percent": 10, "resetsAt": FAR},
            "models": [{"name": "Opus", "percent": 9, "resetsAt": FAR}],
        }});
        let (root, cx) = window(&mut app, 1200., status_line, older_usage);
        click(&root, "footer-limits", cx);
        assert_no_trailing_line(&root, "usage-limit-週の上限（Opus）", cx);
        let latest = cx.debug_bounds("usage-limit-5時間の上限").expect("latest limit");
        let older = cx.debug_bounds("usage-limit-週の上限（Opus）").expect("older limit");
        let gap = older.top() - latest.bottom();
        assert!(
            (gap - px(8.)).abs() <= px(1.),
            "expected gap_2 (8px) without source line between latest and older limits, got {gap:?}"
        );

        // Codex (both with and without a plan name)
        for plan in [json!("plus"), Value::Null] {
            let mut app = TestAppContext::single();
            let session = json!({
                "agent": "codex",
                "codexLimits": {
                    "at": 0,
                    "plan": plan,
                    "primary": {"percent": 20, "minutes": 300, "resetsAt": FAR},
                    "secondary": {"percent": 40, "minutes": 10080, "resetsAt": FAR},
                },
            });
            let (root, cx) = window(&mut app, 1200., session, json!({}));
            click(&root, "footer-limits", cx);
            assert_no_trailing_line(&root, "usage-limit-週の上限", cx);
        }
    }

    // 4rtofl/Gasho.GPUI#1156 (2): clicking the footer's limits opens only the limits details.
    #[test]
    fn clicking_footer_limits_shows_only_limits_details() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), usage());
        click(&root, "footer-limits", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_some());
        assert!(cx.debug_bounds("usage-context").is_none());
        assert!(cx.debug_bounds("usage-memory").is_none());
        assert!(cx.debug_bounds("usage-connection").is_none());
    }

    // 4rtofl/Gasho.GPUI#1156 (3): clicking the footer's context opens only the context details, keeping its timestamp.
    #[test]
    fn clicking_footer_context_shows_only_context_details() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), usage());
        click(&root, "footer-context", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-context").is_some());
        assert!(cx.debug_bounds("usage-context-source").is_some());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_none());
        assert!(cx.debug_bounds("usage-memory").is_none());
        assert!(cx.debug_bounds("usage-connection").is_none());
    }

    // 4rtofl/Gasho.GPUI#1156 (4): clicking another footer item switches details, and clicking the same item closes it.
    #[test]
    fn footer_details_switch_between_items_and_toggle_off_on_second_click() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1200., json!({}), usage());

        click(&root, "footer-limits", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_some());
        assert!(cx.debug_bounds("usage-context").is_none());

        click(&root, "footer-context", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-context").is_some());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_none());

        click(&root, "footer-limits", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_some());
        assert!(cx.debug_bounds("usage-context").is_none());

        click(&root, "footer-limits", cx);
        assert!(bounds(&root, "usage-details", cx).is_none());

        click(&root, "footer-context", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        click(&root, "footer-context", cx);
        assert!(bounds(&root, "usage-details", cx).is_none());
    }

    // 4rtofl/Gasho.GPUI#1156 (5): on a phone, clicking MEM opens only connection and memory details.
    #[test]
    fn clicking_phone_footer_memory_shows_only_connection_and_memory() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 600., json!({}), usage());

        click(&root, "footer-memory", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-connection").is_some());
        assert!(cx.debug_bounds("usage-memory").is_some());
        assert!(cx.debug_bounds("usage-context").is_none());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_none());

        click(&root, "footer-context", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-context").is_some());
        assert!(cx.debug_bounds("usage-memory").is_none());
        assert!(cx.debug_bounds("usage-connection").is_none());
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_none());

        click(&root, "footer-memory", cx);
        assert!(bounds(&root, "usage-details", cx).is_some());
        assert!(cx.debug_bounds("usage-connection").is_some());
        assert!(cx.debug_bounds("usage-memory").is_some());
        assert!(cx.debug_bounds("usage-context").is_none());

        click(&root, "footer-memory", cx);
        assert!(bounds(&root, "usage-details", cx).is_none());
    }
}

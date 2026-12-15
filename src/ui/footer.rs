// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The line at the bottom of the session screen, as gasho-web's `components/session-footer.tsx` draws it: the
//! connection, the machine's memory, the session's context and the plan's limits, opening on their details.

use crate::ui::theme::rgb;
use gasho_gpui::state::{CLAUDE, MachineInfo, MachineUsage, SessionInfo, agent_name};
use gasho_gpui::usage::{
    LimitRow, Tone, clamp_percent, codex_plan_name, footer_rows, memory_amount, memory_percent, memory_tone, now_ms,
    relative_time, reset_label, session_limit_rows, short_tokens, tone,
};
use gpui::{AnyElement, Context, FontWeight, deferred, div, prelude::*, px, rgba};

use super::anim::HoverColorsExt;
use super::stat_card::CHART_BLUE;
use super::theme::*;
use super::{Link, Live, Popover, Root};

fn tone_text(tone: Tone) -> gpui::Rgba {
    match tone {
        Tone::Normal => FOREGROUND(),
        Tone::Warn => rgb(AMBER_400),
        Tone::Danger => DESTRUCTIVE(),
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
    rgb(match tone {
        Tone::Normal => CHART_BLUE,
        Tone::Warn => 0xf59e0b,
        Tone::Danger => 0xef4444,
    })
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

fn percent_text(percent: u32, tone: Tone) -> impl IntoElement {
    div()
        .flex_none()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(tone_text(tone)))
        .child(format!("{percent}%"))
}

/// The context in use, as a ring.
fn ring(percent: u32) -> impl IntoElement {
    let color = tone_text(tone(percent as f64));
    // GPUI draws no arcs: the ring is a circle of the color, its share told by the number beside it.
    div()
        .flex_none()
        .size(px(12.))
        .rounded_full()
        .border_2()
        .border_color(alpha(color, 0x40))
        .child(
            div()
                .size_full()
                .rounded_full()
                .border_t_2()
                .border_r_2()
                .when(percent >= 50, |b| b.border_b_2())
                .border_color(rgb(color)),
        )
}

/// What gasho-hub knows of the usage of the Claude Code account the session runs with.
fn known_usage<'a>(live: &'a Live, machine: &MachineInfo, session: &SessionInfo) -> Option<&'a MachineUsage> {
    let account = (session.agent() == CLAUDE)
        .then(|| machine.account_of(session))
        .flatten();
    live.machines.usage_of(&machine.id, CLAUDE, account)
}

pub fn render(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    popover: Option<Popover>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let now = now_ms();
    let connected = matches!(live.link, Link::Online);
    let memory = machine
        .connected
        .then(|| live.machines.memory.get(&machine.id))
        .flatten();
    let known = known_usage(live, machine, session);
    let rows = session_limit_rows(machine, session, known.and_then(|k| k.usage.as_ref()));
    let shown = footer_rows(&rows, now);
    let item = |first: bool| {
        div()
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(6.))
            .when(!first, |b| b.border_l_1().border_color(rgba(0xffffff12)))
    };
    let opener = |id: &'static str| {
        div()
            .id(id)
            .flex_none()
            .whitespace_nowrap()
            .h(px(22.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px_1()
            .rounded(px(4.))
            .cursor_pointer()
            .hover_now(|b| b.bg(SURFACE_HOVER()).text_color(FOREGROUND()))
            .when(popover == Some(Popover::Usage), |b| b.text_color(FOREGROUND()))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::Usage, cx)))
    };
    let device = live.connected.me.name.clone();
    div()
        .relative()
        .flex_none()
        .h(px(28.))
        .flex()
        .items_center()
        .px_2()
        .border_t_1()
        .border_color(border())
        .bg(BACKGROUND())
        .text_size(px(11.5))
        .tabular_nums()
        .text_color(MUTED_FG())
        .child(
            item(true)
                .child(
                    div()
                        .size(px(8.))
                        .rounded_full()
                        .bg(rgb(if connected { EMERALD } else { RED_500 })),
                )
                .child(
                    div()
                        .max_w(px(192.))
                        .truncate()
                        .child(format!("{} · {device}", if connected { "接続中" } else { "再接続中…" })),
                ),
        )
        .child(item(false).map(|b| {
            match memory {
                Some(memory) => {
                    let percent = memory_percent(memory);
                    let tone = memory_tone(percent);
                    b.child(
                        div()
                            .max_w(px(160.))
                            .truncate()
                            .child(format!("{} メモリ", machine.name)),
                    )
                    .child(bar(percent, memory_bar(tone)))
                    .child(percent_text(percent, tone))
                    .child(memory_amount(memory))
                }
                None => b
                    .child(
                        div()
                            .max_w(px(160.))
                            .truncate()
                            .child(format!("{} メモリ", machine.name)),
                    )
                    .child(if machine.connected {
                        "未対応"
                    } else {
                        "オフライン"
                    }),
            }
        }))
        .child(div().flex_1())
        .when_some(session.context.as_ref(), |b, context| {
            let percent = clamp_percent(context.percent);
            b.child(
                item(false).child(
                    opener("footer-context")
                        .child(ring(percent))
                        .child("コンテキスト")
                        .child(percent_text(percent, tone(context.percent)))
                        .child(format!(
                            "{} / {}",
                            short_tokens(context.used),
                            short_tokens(context.size)
                        )),
                ),
            )
        })
        .children(shown.iter().enumerate().map(|(i, row)| {
            let percent = clamp_percent(row.percent);
            let t = tone(row.percent);
            item(false).child(
                opener(if i == 0 { "footer-limit-0" } else { "footer-limit" })
                    .child(row.short.clone())
                    .child(bar(percent, tone_bar(t)))
                    .child(percent_text(percent, t)),
            )
        }))
        // Nothing read yet, or the first read failed: the details still open, to read again from there.
        .when(
            session.agent() == CLAUDE
                && session.context.is_none()
                && shown.is_empty()
                && machine.connected
                && machine.can_read_usage,
            |b| {
                let failed = known.is_some_and(|k| k.error.is_some());
                b.child(
                    item(false).child(
                        opener("footer-usage")
                            .when(failed, |b| b.text_color(rgb(AMBER_400)))
                            .child(if failed {
                                "使用量を読めません"
                            } else {
                                "使用量"
                            }),
                    ),
                )
            },
        )
        .when(popover == Some(Popover::Usage), |b| {
            b.child(render_details(live, machine, session, &rows, now, cx))
        })
}

fn heading(label: String, percent: Option<u32>, color: impl Tint) -> impl IntoElement {
    div()
        .flex()
        .items_baseline()
        .justify_between()
        .gap_3()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(div().flex_1().min_w_0().truncate().child(label))
        .children(percent.map(|p| div().flex_none().text_color(color.tint()).child(format!("{p}%"))))
}

fn meter(percent: u32, color: gpui::Rgba) -> impl IntoElement {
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

fn small(text: String) -> impl IntoElement {
    div().tw_text_xs().text_color(MUTED_FG()).child(text)
}

fn render_limit(row: &LimitRow, now: f64) -> AnyElement {
    let reset = row.resets_at.filter(|at| *at <= now).is_some();
    let percent = clamp_percent(row.percent);
    let t = tone(row.percent);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .when(reset, |b| b.opacity(0.6))
        .child(heading(row.label.clone(), (!reset).then_some(percent), tone_text(t)))
        .when(!reset, |b| b.child(meter(percent, tone_bar(t))))
        .children(row.resets_at.map(|at| small(reset_label(at, now))))
        .into_any_element()
}

/// The memory, the context and the limits in full, over the footer's right end.
fn render_details(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    rows: &[LimitRow],
    now: f64,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let memory = machine
        .connected
        .then(|| live.machines.memory.get(&machine.id))
        .flatten();
    let known = known_usage(live, machine, session);
    let reading = known.is_some_and(|k| k.reading);
    let read_at = known.and_then(|k| k.usage.as_ref()).map(|u| u.at);
    let problem = if machine.connected && !machine.can_read_usage {
        Some("この working server の gasho-daemon は古いため、モデルごとの週の上限を読めません。".to_owned())
    } else {
        known.and_then(|k| k.error.clone())
    };
    let note = if !rows.is_empty() {
        None
    } else if known.and_then(|k| k.usage.as_ref()).is_some_and(|u| !u.available) {
        Some("この working server の Claude Code は Claude.ai のプランで使っていないので、使用量の上限はありません。")
    } else if reading {
        Some("使用量の上限を読んでいます…")
    } else if problem.is_none() {
        Some("使用量の上限は、Claude.ai のプランで使っているとき、最初の返答のあとに出ます。")
    } else {
        None
    };
    let claude = session.agent() == CLAUDE;
    let section = |first: bool| {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .when(!first, |b| b.pt_3().border_t_1().border_color(border()))
    };
    let mut first = true;
    let mut take_first = || std::mem::replace(&mut first, false);
    let memory_part = memory.map(|memory| {
        let percent = memory_percent(memory);
        section(take_first())
            .child(heading(
                format!("{} のメモリ", machine.name),
                Some(percent),
                tone_text(memory_tone(percent)),
            ))
            .child(small(memory_amount(memory)))
    });
    let context_part = session.context.as_ref().map(|context| {
        let percent = clamp_percent(context.percent);
        section(take_first())
            .child(heading(
                "コンテキスト".into(),
                Some(percent),
                tone_text(tone(context.percent)),
            ))
            .child(meter(percent, tone_bar(tone(context.percent))))
            .child(small(format!(
                "{} / {} トークン",
                group_digits(context.used),
                group_digits(context.size)
            )))
            .child(small(format!("最後の返答の時点（{}）", relative_time(context.at, now))))
    });
    let codex_part = (!claude && !rows.is_empty()).then(|| {
        let limits = session.codex_limits.as_ref();
        let plan = codex_plan_name(limits.and_then(|l| l.plan.as_deref()));
        section(take_first())
            .gap_2()
            .children(rows.iter().map(|row| render_limit(row, now)))
            .children(limits.map(|l| {
                small(format!(
                    "{}{}から受け取った値（{}）",
                    agent_name(session.agent()),
                    plan.map_or_else(String::new, |p| format!("（{p} プラン）")),
                    relative_time(l.at, now)
                ))
            }))
    });
    let claude_part = claude.then(|| {
        section(take_first())
            .gap_2()
            .children(rows.iter().map(|row| render_limit(row, now)))
            .when_some(read_at.filter(|_| !rows.is_empty()), |b, at| {
                b.child(small(format!("Claude.ai から読んだ値（{}）", relative_time(at, now))))
            })
            .children(note.map(|n| small(n.to_owned())))
            .when_some(problem, |b, problem| {
                b.child(div().tw_text_xs().text_color(rgb(AMBER_400)).child(problem))
            })
            .when(machine.connected && machine.can_read_usage, |b| {
                b.child(
                    div().flex().justify_end().child(
                        div()
                            .id("usage-reread")
                            .px(px(10.))
                            .py_1()
                            .rounded(px(RADIUS_MD))
                            .bg(rgba(0xffffff14))
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(FOREGROUND())
                            .when(reading, |b| b.opacity(0.5))
                            .hover_now(move |b| if !reading { b.bg(rgba(0xffffff24)) } else { b })
                            .when(!reading, |b| {
                                b.cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| this.reread_usage(cx)))
                            })
                            .child(if reading {
                                "読んでいます…"
                            } else {
                                "読み直す"
                            }),
                    ),
                )
            })
    });
    deferred(
        div()
            .id("usage-details")
            .absolute()
            .bottom(px(34.))
            .right_2()
            .w(px(320.))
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
            .children(memory_part)
            .children(context_part)
            .children(claude_part)
            .children(codex_part),
    )
    .with_priority(1)
}

/// "64,000".
fn group_digits(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

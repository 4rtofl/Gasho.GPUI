// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Reactions screen (4rtofl/Gasho.Epic#823), as the prototype lays it out and gasho-web's Just Chat does its two
//! columns: on the left the list (「新しい Reaction」, 「記録」, and the Reactions under 作りかけ, 有効 and 停止中, each
//! with its blue dot while it has posts not read and a green one while it is at work); on the right the conversation
//! of the one picked (its heading with the switch, ▷ 「今すぐ動かす」, 「名前と絵文字を変える」 and 「削除」, and right
//! under it the conversation, its posts among its pages), the records of the runs, or the screen with none. While the
//! window is narrow, the list and the right take the whole width in turn, as Just Chat's do.

use crate::ui::touch::ScrollsDown as _;
use std::borrow::Cow;
use std::rc::Rc;

use gasho_gpui::automation::{Automation, glyph, side_by_side};
use gasho_gpui::i18n;
use gasho_gpui::state::CLAUDE;
use gasho_gpui::usage::now_ms;
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::anim::{self, GroupHoverExt, HoverColorsExt};
use super::super::automations::{self, Automations, RunRow};
use super::super::clock::Clock;
use super::super::detail;
use super::super::icons::icon;
use super::super::pages;
use super::super::reply_card;
use super::super::session_tabs::mark_of;
use super::super::sidebar;
use super::super::sidebar::reactions::row_glyph;
use super::super::tab_stops::{KeyedExt, REACTION_ACTIONS, Stops, act};
use super::super::theme::{
    AMBER_400, BACKGROUND, DESTRUCTIVE, DESTRUCTIVE_ON_RED, EMERALD, FOREGROUND, MUTED_FG, MUTED_ON_GRAY, RADIUS_LG,
    RADIUS_MD, RED_500, SECONDARY, SKY_400, SURFACE, SURFACE_HOVER, TwText, alpha, border, rgb, switch,
};
use super::super::window_controls;
use super::super::{Detail, INPUT, Link, Live, PAGE_QUERY, Root};
use super::{Listed, Pane, cannot_run, groups, key, listed};

/// The list's width (`flex: 0 0 288px`).
const LIST_WIDTH: f32 = 288.;
/// The records show as cards below this width of theirs, as the 「自動処理」 screen's (`cardBreakpoint`).
const CARDS_BELOW: f32 = 640.;

/// The screen, in a window `window_width` wide.
pub(in crate::ui) fn render(root: &Root, live: &Live, window_width: f32, cx: &Context<Root>) -> AnyElement {
    let narrow = sidebar::is_narrow(window_width);
    let wide = window_width >= reply_card::WIDE;
    let list = listed(live);
    let picked = root.reactions.picked(&list, narrow);
    let pane = &root.reactions.pane;
    let main = if !live.machines.received {
        note(i18n::text("common-loading")).into_any_element()
    } else {
        match (pane, picked) {
            // [`super::super::automations::AutomationsView`] draws them there ([`runs_pane`]).
            (Pane::Runs, _) => root.parts.screen(),
            (_, Some(r)) => chat_pane(root, live, &r, narrow, wide, cx),
            (Pane::Chat { machine, id }, None) if root.reactions.chats.contains_key(&key(machine, id)) => {
                preparing().into_any_element()
            }
            (Pane::Chat { .. }, None) => note(i18n::text("reactions-not-found")).into_any_element(),
            (Pane::Latest, None) => none_yet(live, &root.automations.read(cx).page.stops, cx),
        }
    };
    // Narrow, the right is shown in the list's place while something is picked.
    let main_alone = *pane != Pane::Latest;
    window_controls::page()
        .debug_selector(|| "reactions".into())
        .flex()
        .size_full()
        .min_h_0()
        .when(!narrow || !main_alone, |b| {
            b.child(reaction_list(root, live, &list, picked.as_ref(), narrow, cx))
        })
        .when(!narrow || main_alone, |b| {
            b.child(
                window_controls::vacant()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(main),
            )
        })
        .into_any_element()
}

/// The list on the left.
fn reaction_list(
    root: &Root,
    live: &Live,
    list: &[Listed<'_>],
    picked: Option<&Listed<'_>>,
    narrow: bool,
    cx: &Context<Root>,
) -> Div {
    let runs_open = root.reactions.pane == Pane::Runs;
    let picked = picked.map(Listed::key);
    let stops = &root.automations.read(cx).page.stops;
    let scroll = &root.reactions.list_scroll;
    let row = |r: &Listed<'_>| {
        let key = r.key();
        let current = picked.as_deref() == Some(key.as_str());
        let (text, emoji) = glyph(r.automation);
        let (machine, id) = (r.machine.id.clone(), r.automation.id.clone());
        let by_key = (machine.clone(), id.clone());
        let selector = format!("reaction-row-{key}");
        let stop = stops.stop_in(selector.clone(), scroll, cx);
        list_row(SharedString::from(selector.clone()), current)
            .debug_selector(move || selector.clone())
            .on_click(cx.listener(move |this, _, _, cx| this.open_reaction(&machine, &id, cx)))
            .child(row_glyph(&text, emoji, super::dim(r.automation)))
            .child(
                div()
                    .when(current, |b| b.debug_selector(|| "reaction-current".into()))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(r.automation.name.clone()),
            )
            .when(root.reactions.is_unread(r), |b| {
                b.child(
                    div()
                        .debug_selector(|| "reaction-row-unread".into())
                        .flex_none()
                        .size(px(6.))
                        .rounded_full()
                        .bg(rgb(SKY_400)),
                )
            })
            .when(super::at_work(live, r), |b| {
                b.child(detail::place(
                    anim::pulse(SharedString::from(format!("reaction-busy-{key}")), 1., || {
                        div().flex_none().size(px(6.)).rounded_full().bg(rgb(EMERALD))
                    }),
                    None,
                ))
            })
            .keyed(
                &stop,
                act(cx, move |this, _, cx| this.open_reaction(&by_key.0, &by_key.1, cx)),
            )
    };
    let groups = groups(list);
    window_controls::vacant()
        .debug_selector(|| "reaction-list".into())
        .flex()
        .flex_col()
        .flex_none()
        .h_full()
        .bg(SURFACE())
        .border_r_1()
        .border_color(border())
        .when(narrow, |b| b.w_full())
        .when(!narrow, |b| b.w(px(LIST_WIDTH)))
        .child(
            window_controls::vacant()
                .p_2()
                .child(new_button(live, "reaction-new", "square-pen", false, stops, cx)),
        )
        .child(
            div()
                .id("reaction-rows")
                .flex()
                .flex_col()
                .min_h_0()
                .flex_1()
                .scroll_down()
                .track_scroll(scroll)
                .px_2()
                .pb_2()
                .child(
                    list_row("reaction-runs", runs_open)
                        .debug_selector(|| "reaction-runs".into())
                        .on_click(cx.listener(|this, _, _, cx| this.open_reaction_runs(cx)))
                        .child(
                            div()
                                .flex_none()
                                .size(px(18.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon("history", 16., if runs_open { FOREGROUND() } else { MUTED_FG() })),
                        )
                        .child(div().flex_1().min_w_0().child(i18n::text("reactions-history")))
                        .keyed(
                            &stops.stop_in("reaction-runs", scroll, cx),
                            act(cx, |this, _, cx| this.open_reaction_runs(cx)),
                        ),
                )
                .when(!live.machines.received, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "reactions-list-reading".into())
                            .px_2()
                            .py_3()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text("common-loading")),
                    )
                })
                // Narrow, as there is no right to say so with its button (gasho-web's `md:hidden`).
                .when(narrow && live.machines.received && list.is_empty(), |b| {
                    b.child(
                        div()
                            .debug_selector(|| "reactions-list-none".into())
                            .px_2()
                            .py_3()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text("reactions-none-yet")),
                    )
                })
                .children(groups.into_iter().map(|(group, items)| {
                    div()
                        .debug_selector(move || format!("reaction-group-{group:?}"))
                        .mt_2()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(MUTED_FG())
                                .child(group.title()),
                        )
                        .child(div().flex().flex_col().gap(px(2.)).children(items.iter().map(row)))
                }))
                .children(older_note(live)),
        )
}

/// Where a working server's gasho-daemon is older than the Reactions: its automations are not here (gasho-web's).
fn older_note(live: &Live) -> Option<Div> {
    let older = super::older(live);
    if older.is_empty() {
        return None;
    }
    let names = side_by_side(older.iter().map(|m| m.name.clone()));
    Some(
        div()
            .debug_selector(|| "reactions-older".into())
            .mt_3()
            .flex()
            .items_start()
            .gap(px(6.))
            .px_2()
            .tw_text_xs()
            .line_height(gpui::relative(1.625))
            .text_color(MUTED_FG())
            .child(
                div()
                    .mt(px(2.))
                    .flex_none()
                    .child(icon("triangle-alert", 14., rgb(AMBER_400))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(i18n::text_with("reactions-older-daemon", [("names", names.into())])),
            ),
    )
}

/// A row of the list (`ritem`): lit while it is open.
fn list_row(id: impl Into<SharedString>, current: bool) -> anim::Hovered<gpui::Stateful<Div>> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py(px(6.))
        .rounded(px(RADIUS_MD))
        .tw_text_sm()
        .cursor_pointer()
        .when(current, |b| {
            b.bg(SURFACE_HOVER())
                .font_weight(FontWeight::MEDIUM)
                .text_color(FOREGROUND())
        })
        .when(!current, |b| b.text_color(MUTED_FG()))
        .hover_now(|b| b.bg(SURFACE_HOVER()).text_color(FOREGROUND()))
}

/// 「新しい Reaction」: at the list's top (`newbtn`, with the pen), or in the middle of the screen with none (`start`,
/// with the plus). Dim, and nothing to press, while no working server that keeps Reactions is connected (gasho-web's
/// `disabled`).
fn new_button(
    live: &Live,
    id: &'static str,
    mark: &'static str,
    start: bool,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let enabled = (live.machines.list.iter()).any(|m| m.can_reactions && m.connected);
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .when(start, |b| b.h_10().px_4().bg(SURFACE()))
        .when(!start, |b| b.h_9().w_full().bg(BACKGROUND()))
        .hover_now(|b| b.bg(SURFACE_HOVER()))
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| this.open_reaction_dialog(None, window, cx)))
        })
        .child(icon(mark, 16., FOREGROUND()))
        .child(i18n::text("reactions-new"))
        .keyed_if(
            &stops.stop(id, cx),
            enabled.then(|| act(cx, |this, window, cx| this.open_reaction_dialog(None, window, cx))),
        )
}

/// A line at the top left of the right, across it (gasho-web's `<p className="p-6 text-sm …">`).
fn note(text: Cow<'static, str>) -> Div {
    window_controls::words()
        .debug_selector(|| "reactions-note".into())
        .p_6()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(text)
}

/// A note in the middle of the right (Just Chat's `Notice`).
fn notice(text: impl IntoElement) -> Div {
    window_controls::vacant()
        .debug_selector(|| "reactions-notice".into())
        .mx_auto()
        .w_full()
        .max_w(px(512.))
        .p_6()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(text)
}

/// While a conversation is being had: a spinner before the words that say so.
fn preparing() -> Div {
    let spinner = anim::spinner("reaction-preparing-spinner", "loader-circle", 16., MUTED_FG()).reduced_to(0.);
    notice(
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .debug_selector(|| "reaction-preparing-spinner".into())
                    .flex_none()
                    .child(detail::place(spinner, None)),
            )
            .child(i18n::text("reactions-chat-preparing")),
    )
}

/// The right while there is no Reaction at all.
fn none_yet(live: &Live, stops: &Stops, cx: &Context<Root>) -> AnyElement {
    window_controls::vacant()
        .debug_selector(|| "reactions-none-yet".into())
        .flex()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .p_6()
        .text_center()
        .child(
            div()
                .text_size(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("reactions-none-yet")),
        )
        .child(
            div()
                .max_w(px(420.))
                .tw_text_sm()
                .line_height(gpui::relative(1.625))
                .text_color(MUTED_FG())
                .child(i18n::text("reactions-none-yet-how")),
        )
        .child(new_button(live, "reaction-start", "plus", true, stops, cx))
        .into_any_element()
}

/// The heading of the right (Just Chat's): a title and what is under it, and the buttons at the right.
fn pane_header(
    title: AnyElement,
    under: AnyElement,
    buttons: Option<AnyElement>,
    narrow: bool,
    stops: &Stops,
    cx: &Context<Root>,
) -> Div {
    window_controls::vacant()
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        // At the window's top right, it ends where the window's buttons begin.
        .when(!narrow && window_controls::shown(), |b| {
            b.pr(px(window_controls::WIDTH + 12.))
        })
        .py_2()
        .border_b_1()
        .border_color(border())
        .when(narrow, |b| b.child(back(stops, cx)))
        .child(window_controls::words().flex_1().min_w_0().child(title).child(under))
        .children(buttons)
}

/// The arrow back to the list, on a narrow window.
fn back(stops: &Stops, cx: &Context<Root>) -> impl IntoElement + use<> {
    let go = |this: &mut Root, cx: &mut Context<Root>| {
        this.reactions.pane = Pane::Latest;
        this.reactions.show_run = None;
        this.leave_reaction_chat(cx);
        cx.notify();
    };
    div()
        .id("reactions-back")
        .debug_selector(|| "reactions-back".into())
        .flex_none()
        .cursor_pointer()
        .hover_group("reactions-back")
        .child(icon("arrow-left", 16., MUTED_FG()).group_hover_now("reactions-back", |s| s.text_color(FOREGROUND())))
        .on_click(cx.listener(move |this, _, _, cx| go(this, cx)))
        .keyed(
            &stops.stop("reactions-back", cx),
            act(cx, move |this, _, cx| go(this, cx)),
        )
        .button_outline()
}

/// The records of the runs of every Reaction, a row opening its post: in the table `page` keeps, beside the list where
/// the screen, `width` wide, is not `narrow`.
pub(in crate::ui) fn runs_pane(
    live: &Live,
    page: &Automations,
    narrow: bool,
    width: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let machines: Vec<&str> = (live.machines.list.iter())
        .filter(|m| m.can_reactions)
        .map(|m| m.id.as_str())
        .collect();
    let connected: Vec<&str> = (live.machines.list.iter())
        .filter(|m| m.can_reactions && m.connected)
        .map(|m| m.id.as_str())
        .collect();
    let records = &live.reaction_records;
    // What was read shows without waiting for the others: 「読み込み中…」 only while there is nothing to show.
    let rows = Some(records.of(&machines)).filter(|rows| !rows.is_empty() || !records.loading(&connected));
    let errors: Vec<String> = (live.machines.list.iter())
        .filter(|m| m.can_reactions)
        .filter_map(|m| {
            let why = records.error(&m.id)?;
            Some(i18n::text_with(
                "reactions-history-failed",
                [("server", m.name.as_str().into()), ("why", why.into())],
            ))
        })
        .collect();
    let clock = &Clock::new(now_ms());
    let room = if narrow { width } else { width - LIST_WIDTH };
    let padding = pages::padding(narrow);
    let open: automations::OpenPost = |this, row: &RunRow, cx| {
        this.open_reaction_post(&row.machine, &row.run.automation_id, &row.run.id, cx);
    };
    let table = automations::records(
        live,
        page,
        rows,
        &errors,
        room - 2. * padding < CARDS_BELOW,
        clock,
        Some(open),
        cx,
    );
    window_controls::page()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(pane_header(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("reactions-history"))
                .into_any_element(),
            div()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(i18n::text("reactions-history-note"))
                .into_any_element(),
            None,
            narrow,
            &page.stops,
            cx,
        ))
        .child(
            div()
                .id("reaction-records")
                .debug_selector(|| "reaction-records".into())
                .flex_1()
                .min_h_0()
                .scroll_down()
                .child(div().w_full().max_w(px(768.)).mx_auto().p(px(padding)).child(table)),
        )
        .into_any_element()
}

/// The conversation of a Reaction.
fn chat_pane(root: &Root, live: &Live, r: &Listed<'_>, narrow: bool, wide: bool, cx: &Context<Root>) -> AnyElement {
    let a = r.automation;
    let key = r.key();
    let reactions = &root.reactions;
    let online = matches!(live.link, Link::Online) && r.machine.connected;
    let busy = reactions.busy(&key);
    let (text, emoji) = glyph(a);
    let title = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(6.))
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::SEMIBOLD)
        // As bright while it is paused, with no ground of its own (gasho-web's `ReactionGlyph` here).
        .child(row_glyph(&text, emoji, false).bg(gpui::transparent_black()))
        .child(
            div()
                .debug_selector(|| "reaction-name".into())
                .min_w_0()
                .truncate()
                .child(a.name.clone()),
        );
    let under = div()
        .flex()
        .items_center()
        .gap_1()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .children(mark_of(CLAUDE, 14.))
        .child(i18n::in_a_row([r.machine.name.as_str(), "Claude"]));
    let (machine, id) = (r.machine.id.clone(), a.id.clone());
    let stops = &root.automations.read(cx).page.stops;
    let actions = stops.stop(REACTION_ACTIONS, cx);
    let buttons = if reactions.confirm_remove.as_deref() == Some(key.as_str()) {
        let (m, i) = (machine.clone(), id.clone());
        actions
            .around(div().id(REACTION_ACTIONS))
            .debug_selector(|| "reaction-remove-confirm".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .child(
                div()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text("reactions-delete-note")),
            )
            .child(small_button(
                "reaction-remove-yes",
                i18n::text(if reactions.removing(&key) {
                    "common-deleting"
                } else {
                    "common-delete-now"
                }),
                true,
                online && !busy,
                stops,
                cx,
                move |this, cx| this.remove_reaction(&m, &i, cx),
            ))
            .child(small_button(
                "reaction-remove-no",
                i18n::text("common-stop-doing"),
                false,
                !busy,
                stops,
                cx,
                |this, cx| {
                    this.reactions.confirm_remove = None;
                    cx.notify();
                },
            ))
            .into_any_element()
    } else {
        let can_switch = !a.draft && !busy && online;
        let tip = i18n::text(if a.draft {
            "reactions-resume-undecided"
        } else if a.enabled {
            "reactions-pause"
        } else {
            "reactions-resume"
        });
        let (m, i, on) = (machine.clone(), id.clone(), a.enabled);
        let by_key = (machine.clone(), id.clone());
        let toggle = switch("reaction-switch", a.enabled, can_switch)
            .debug_selector(|| "reaction-switch".into())
            .rounded_full()
            .mr(px(6.))
            .tooltip(super::super::tooltip::text(tip))
            .when(can_switch, |b| {
                b.on_click(cx.listener(move |this, _, _, cx| this.switch_reaction(&m, &i, !on, cx)))
            })
            .keyed_if(
                &stops.stop("reaction-switch", cx),
                can_switch.then(|| {
                    act(cx, move |this, _, cx| {
                        this.switch_reaction(&by_key.0, &by_key.1, !on, cx)
                    })
                }),
            );
        // gasho-web's `runningNow`: while a post of it works, it is not run again.
        let running_now = (live.reaction_records.posts(&machine, &id).iter()).any(|run| run.working());
        let run = (!a.draft).then(|| {
            let why = cannot_run(a).or_else(|| running_now.then(|| i18n::text("reactions-running")));
            let can_run = why.is_none() && !busy && online;
            let face = if reactions.running(&key) {
                Face::Spinner
            } else {
                Face::Icon("play")
            };
            let (m, i) = (machine.clone(), id.clone());
            icon_button(
                "reaction-run",
                face,
                why.unwrap_or_else(|| i18n::text("reactions-run-now")),
                can_run,
                stops,
                cx,
                move |this, _, cx| this.run_reaction(&m, &i, cx),
            )
        });
        let (m, i) = (machine.clone(), id.clone());
        let edit = icon_button(
            "reaction-edit",
            Face::Icon("pencil"),
            i18n::text("reactions-edit"),
            online,
            stops,
            cx,
            move |this, window, cx| this.open_reaction_dialog(Some((m.clone(), i.clone())), window, cx),
        );
        let k = key.clone();
        let remove = icon_button(
            "reaction-remove",
            Face::Icon("trash-2"),
            i18n::text("common-delete"),
            online && !busy,
            stops,
            cx,
            move |this, _, cx| {
                this.reactions.confirm_remove = Some(k.clone());
                cx.notify();
            },
        );
        actions
            .around(div().id(REACTION_ACTIONS))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .child(toggle)
            .children(run)
            .child(edit)
            .child(remove)
            .into_any_element()
    };
    // What failed here, else what gasho-daemon tells failed of it (gasho-web's `error || a.error`).
    let error = reactions.error(&key).or(a.error.as_deref()).map(|e| {
        div()
            .debug_selector(|| "reaction-error".into())
            .flex_none()
            .border_b_1()
            .border_color(border())
            .px_3()
            .py(px(6.))
            .tw_text_xs()
            .text_color(DESTRUCTIVE())
            .child(e.to_owned())
    });
    let conversation = match live.detail.as_ref().filter(|d| root.reactions.shows(r, d)) {
        // Before the conversation open, as gasho-web's: what is written in its box stays with it.
        _ if !r.machine.connected => notice(i18n::text_with(
            "reactions-offline",
            [("server", r.machine.name.as_str().into())],
        ))
        .debug_selector(|| "reaction-offline".into())
        .into_any_element(),
        Some(detail) => conversation(root, live, detail, wide, cx),
        None => match reactions.chat_error(&key) {
            Some(why) => chat_failed(why, machine, id, stops, cx).into_any_element(),
            None => preparing().into_any_element(),
        },
    };
    window_controls::vacant()
        .debug_selector(|| "reaction-chat".into())
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(
            pane_header(
                title.into_any_element(),
                under.into_any_element(),
                Some(buttons),
                narrow,
                stops,
                cx,
            )
            .debug_selector(|| "reaction-chat-heading".into()),
        )
        .children(error)
        .child(
            div()
                .debug_selector(|| "reaction-conversation".into())
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(conversation),
        )
        .into_any_element()
}

/// The conversation, as the session screen draws it a page at a time, its posts among its pages.
fn conversation(root: &Root, live: &Live, detail: &Detail, wide: bool, cx: &Context<Root>) -> AnyElement {
    let detail_key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
    let pending = root.pending_inputs.get(&detail_key).map_or(&[][..], Vec::as_slice);
    let view = detail::View {
        header_open: false,
        controls_room: false,
        under_tabs: None,
        narrow: root.sidebar.narrow,
        popover: root.popover,
        slash: root.slash_matches(cx),
        emoji: root
            .emoji_matches()
            .zip(root.emoji_typed.as_ref().map(|t| t.name.len()))
            .filter(|_| !detail.left_box),
        pending,
        unsent: root.unsent_view(detail),
        outside_banner: None,
        page_query: Some(root.inputs[PAGE_QUERY].clone()),
        layers: root.parts.layers(),
        tabs: &root.tab_sort,
        wide,
        tall: px(root.sidebar.window_height),
        toolbar: &root.toolbar_focus,
        list_active: root.list_keys.active,
        list_scroll: &root.list_keys.scroll,
        plus: root.plus_items(),
        focus_within: !detail.left_box,
        panel: &root.panel,
        #[cfg(feature = "canary")]
        island: None,
    };
    let transcript = detail::TranscriptView {
        popover: root.popover,
        chat_text_size: root.chat_text_size,
        pending,
        working: None,
        page_query: Some(root.inputs[PAGE_QUERY].clone()),
        narrow: root.sidebar.narrow,
        window_height: px(root.sidebar.window_height),
        layer: None,
        cards: reply_card::cards_of(live),
        wide,
        ends: Default::default(),
        covered: 0.,
    };
    let transcript = detail::render_transcript_area(live, detail, &transcript, &Clock::new(now_ms()), cx);
    // Its pages go on under the message box's top corners, which takes the pointer there.
    let transcript = detail::hit_above(transcript, detail::under_composer(live));
    detail::render_conversation(live, detail, root.inputs[INPUT].clone(), &view, transcript, cx).into_any_element()
}

/// What a button of a conversation's heading shows.
#[derive(Clone, Copy)]
enum Face {
    Icon(&'static str),
    /// The `LoaderCircle` turning, while what it asked waits for its answer.
    Spinner,
}

/// Just Chat's `ICON_BUTTON`: an icon in a square of 28, named on hover, that brightens under the pointer.
fn icon_button(
    id: &'static str,
    face: Face,
    label: Cow<'static, str>,
    enabled: bool,
    stops: &Stops,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> impl IntoElement {
    let press = Rc::new(press);
    let by_key = press.clone();
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size_7()
        .rounded(px(RADIUS_MD))
        .tooltip(super::super::tooltip::text(label))
        .when(!enabled, |b| b.opacity(0.5))
        .hover_group(id)
        .hover_now(move |b| if enabled { b.bg(SURFACE_HOVER()) } else { b })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |root, _, window, cx| press(root, window, cx)))
        })
        .child(match face {
            Face::Icon(name) if enabled => icon(name, 16., MUTED_FG())
                .group_hover_now(id, |s| s.text_color(FOREGROUND()))
                .into_any_element(),
            Face::Icon(name) => icon(name, 16., MUTED_FG()).into_any_element(),
            Face::Spinner => div()
                .debug_selector(move || format!("{id}-spinner"))
                .child(detail::place(
                    anim::spinner(
                        SharedString::from(format!("{id}-spinner")),
                        "loader-circle",
                        16.,
                        MUTED_FG(),
                    ),
                    None,
                ))
                .into_any_element(),
        })
        .keyed_if(
            &stops.stop(id, cx),
            enabled.then(|| act(cx, move |root, window, cx| by_key(root, window, cx))),
        )
}

/// Where a Reaction's conversation would be, once it could not be had (gasho-web's `Conversation` with `error`): why,
/// and 「もう一度」, which asks for it again.
fn chat_failed(why: &str, machine: String, id: String, stops: &Stops, cx: &Context<Root>) -> Div {
    let by_key = (machine.clone(), id.clone());
    // `Notice`, whose lines stack.
    div()
        .debug_selector(|| "reaction-chat-failed".into())
        .mx_auto()
        .w_full()
        .max_w(px(512.))
        .p_6()
        .flex()
        .flex_col()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(i18n::text("reactions-chat-failed"))
        .child(
            div()
                .debug_selector(|| "reaction-chat-error".into())
                .mt_1()
                .text_color(DESTRUCTIVE())
                .child(why.to_owned()),
        )
        .child(
            div().mt_3().flex().child(
                super::super::dialogs::primary("reaction-chat-retry", i18n::text("common-retry"), true)
                    .debug_selector(|| "reaction-chat-retry".into())
                    .on_click(cx.listener(move |this, _, _, cx| this.retry_reaction_chat(&machine, &id, cx)))
                    .keyed(
                        &stops.stop("reaction-chat-retry", cx),
                        act(cx, move |this, _, cx| {
                            this.retry_reaction_chat(&by_key.0, &by_key.1, cx)
                        }),
                    ),
            ),
        )
}

/// Just Chat's `BUTTON` (`b7`), or its `DANGER` in red.
fn small_button(
    id: &'static str,
    label: Cow<'static, str>,
    danger: bool,
    enabled: bool,
    stops: &Stops,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> impl IntoElement {
    let press = Rc::new(press);
    let by_key = press.clone();
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .flex_none()
        .items_center()
        .h_7()
        .px_2()
        .rounded(px(RADIUS_MD))
        .border_1()
        .bg(BACKGROUND())
        .tw_text_xs()
        .whitespace_nowrap()
        .when(danger, |b| {
            b.border_color(alpha(RED_500, 0x66)).text_color(DESTRUCTIVE_ON_RED())
        })
        .when(!danger, |b| b.border_color(border()).text_color(FOREGROUND()))
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| match (enabled, danger) {
            (false, _) => b,
            (true, false) => b.bg(SURFACE_HOVER()),
            (true, true) => b.bg(alpha(RED_500, 0x1a)),
        })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |root, _, _, cx| press(root, cx)))
        })
        .child(label)
        .keyed_if(
            &stops.stop(id, cx),
            enabled.then(|| act(cx, move |root, _, cx| by_key(root, cx))),
        )
}

/// What the first screen of a conversation with no page yet says to write in it: of a draft, what to decide; of one
/// defined, what can be changed there (gasho-web's `empty`).
pub(super) fn intro_text(a: &Automation) -> Cow<'static, str> {
    i18n::text(if a.draft {
        "reactions-intro-draft"
    } else {
        "reactions-intro"
    })
}

/// The first screen of a conversation with no page yet: the Reaction's glyph and name, and what to write.
pub(in crate::ui) fn intro(a: &Automation) -> AnyElement {
    let (text, emoji) = glyph(a);
    div()
        .debug_selector(|| "reaction-intro".into())
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .pt(px(64.))
        .pb_6()
        .text_center()
        .child(
            div()
                .size(px(64.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(SECONDARY())
                .text_size(px(if emoji { 30. } else { 20. }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(MUTED_ON_GRAY())
                .child(text),
        )
        .child(
            div()
                .tw_text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(FOREGROUND())
                .child(a.name.clone()),
        )
        .child(
            div()
                .max_w(px(448.))
                .tw_text_sm()
                .line_height(gpui::relative(1.625))
                .text_color(MUTED_FG())
                .child(intro_text(a)),
        )
        .into_any_element()
}

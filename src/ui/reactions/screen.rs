// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Reactions screen (4rtofl/Gasho.Epic#823), as the prototype lays it out and gasho-web's Just Chat does its two
//! columns: on the left the list (「新しい Reaction」, 「記録」, and the Reactions under 作りかけ, 有効 and 停止中, each
//! with its blue dot while it has posts not read and a green one while it is at work); on the right the conversation
//! of the one picked (its heading with the switch, ▷ 「今すぐ動かす」, 「名前と絵文字を変える」 and 「削除」, the band
//! of what was decided, and the conversation, its posts among its pages), the records of the runs, or the screen with
//! none. While the window is narrow, the list and the right take the whole width in turn, as Just Chat's do.

use gasho_gpui::automation::glyph;
use gasho_gpui::state::CLAUDE;
use gasho_gpui::usage::now_ms;
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::anim::{self, GroupHoverExt, HoverColorsExt};
use super::super::automations::{self, RunRow};
use super::super::clock::Clock;
use super::super::detail;
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::reply_card;
use super::super::session_tabs::mark_of;
use super::super::sidebar;
use super::super::sidebar::reactions::row_glyph;
use super::super::theme::{
    AMBER_400, BACKGROUND, DESTRUCTIVE, EMERALD, FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_MD, RED_500, SKY_400, SURFACE,
    SURFACE_HOVER, TwText, alpha, border, rgb, switch,
};
use super::super::{Detail, INPUT, Link, Live, PAGE_QUERY, Root};
use super::{Listed, Pane, cannot_run, decided, groups, key, listed};

/// The list's width (`flex: 0 0 288px`).
const LIST_WIDTH: f32 = 288.;
/// The records show as cards below this width of theirs, as the 「自動処理」 screen's (`cardBreakpoint`).
const CARDS_BELOW: f32 = 640.;

/// The screen, in a window `window_width` wide whose room for it is `width`.
pub(in crate::ui) fn render(root: &Root, live: &Live, window_width: f32, width: f32, cx: &Context<Root>) -> AnyElement {
    let narrow = sidebar::is_narrow(window_width);
    let wide = window_width >= reply_card::WIDE;
    let list = listed(live);
    let picked = root.reactions.picked(&list);
    let pane = &root.reactions.pane;
    let main = if !live.machines.received {
        notice("読み込み中…").into_any_element()
    } else {
        match (pane, picked) {
            (Pane::Runs, _) => runs_pane(root, live, narrow, width, cx),
            (_, Some(r)) => chat_pane(root, live, &r, narrow, wide, cx),
            (Pane::Chat { machine, id }, None) if root.reactions.chats.contains_key(&key(machine, id)) => {
                notice("会話を用意しています…").into_any_element()
            }
            (Pane::Chat { .. }, None) => {
                notice("この Reaction は見つかりません。削除されたか、その working server がオフラインです。")
                    .into_any_element()
            }
            (Pane::Latest, None) => none_yet(cx),
        }
    };
    // Narrow, the right is shown in the list's place while something is picked.
    let main_alone = *pane != Pane::Latest;
    div()
        .debug_selector(|| "reactions".into())
        .flex()
        .size_full()
        .min_h_0()
        .when(!narrow || !main_alone, |b| {
            b.child(reaction_list(root, live, &list, picked.as_ref(), narrow, cx))
        })
        .when(!narrow || main_alone, |b| {
            b.child(div().flex().flex_col().flex_1().min_w_0().min_h_0().child(main))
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
    let row = |r: &Listed<'_>| {
        let key = r.key();
        let current = picked.as_deref() == Some(key.as_str());
        let (text, emoji) = glyph(r.automation);
        let (machine, id) = (r.machine.id.clone(), r.automation.id.clone());
        let selector = format!("reaction-row-{key}");
        list_row(SharedString::from(selector.clone()), current)
            .debug_selector(move || selector.clone())
            .on_click(cx.listener(move |this, _, _, cx| this.open_reaction(&machine, &id, cx)))
            .child(row_glyph(&text, emoji, super::dim(r.automation)))
            .child(div().flex_1().min_w_0().truncate().child(r.automation.name.clone()))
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
    };
    let groups = groups(list);
    div()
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
        .child(div().p_2().child(new_button("reaction-new", "square-pen", false, cx)))
        .child(
            div()
                .id("reaction-rows")
                .flex()
                .flex_col()
                .min_h_0()
                .flex_1()
                .overflow_y_scroll()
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
                        .child(div().flex_1().min_w_0().child("記録")),
                )
                .children(groups.into_iter().map(|(group, items)| {
                    div()
                        .debug_selector(move || format!("reaction-group-{}", group.title()))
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
    let names: Vec<&str> = older.iter().map(|m| m.name.as_str()).collect();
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
            .child(div().mt(px(2.)).flex_none().child(icon("triangle-alert", 14., rgb(AMBER_400))))
            .child(div().flex_1().min_w_0().child(format!(
                "{} の gasho-daemon は古いので、その自動処理はここに出ません。gasho-daemon を更新すると、Reaction として出ます。",
                names.join("・")
            ))),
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
/// with the plus).
fn new_button(id: &'static str, mark: &'static str, start: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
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
        .cursor_pointer()
        .when(start, |b| b.h_10().px_4().bg(SURFACE()))
        .when(!start, |b| b.h_9().w_full().bg(BACKGROUND()))
        .hover_now(|b| b.bg(SURFACE_HOVER()))
        .on_click(cx.listener(|this, _, window, cx| this.open_reaction_dialog(None, window, cx)))
        .child(icon(mark, 16., FOREGROUND()))
        .child("新しい Reaction")
}

/// A note in the middle of the right (Just Chat's `Notice`).
fn notice(text: &'static str) -> Div {
    div()
        .debug_selector(|| "reactions-notice".into())
        .mx_auto()
        .w_full()
        .max_w(px(512.))
        .p_6()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(text)
}

/// The right while there is no Reaction at all.
fn none_yet(cx: &Context<Root>) -> AnyElement {
    div()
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
                .child("Reaction はまだありません"),
        )
        .child(
            div()
                .max_w(px(420.))
                .tw_text_sm()
                .line_height(gpui::relative(1.625))
                .text_color(MUTED_FG())
                .child("絵文字と名前を決めて作り、そのあとの会話で、いつ何をするかを決めます。"),
        )
        .child(new_button("reaction-start", "plus", true, cx))
        .into_any_element()
}

/// The heading of the right (Just Chat's): a title and what is under it, and the buttons at the right.
fn pane_header(
    title: AnyElement,
    under: AnyElement,
    buttons: Option<AnyElement>,
    narrow: bool,
    cx: &Context<Root>,
) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(border())
        .when(narrow, |b| b.child(back(cx)))
        .child(div().flex_1().min_w_0().child(title).child(under))
        .children(buttons)
}

/// The arrow back to the list, on a narrow window.
fn back(cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .id("reactions-back")
        .debug_selector(|| "reactions-back".into())
        .flex_none()
        .cursor_pointer()
        .hover_group("reactions-back")
        .child(icon("arrow-left", 16., MUTED_FG()).group_hover_now("reactions-back", |s| s.text_color(FOREGROUND())))
        .on_click(cx.listener(|this, _, _, cx| {
            this.reactions.pane = Pane::Latest;
            this.leave_reaction_chat(cx);
            cx.notify();
        }))
}

/// The records of the runs of every Reaction, a row opening its post.
fn runs_pane(root: &Root, live: &Live, narrow: bool, width: f32, cx: &Context<Root>) -> AnyElement {
    let machines: Vec<&str> = (live.machines.list.iter())
        .filter(|m| m.can_reactions)
        .map(|m| m.id.as_str())
        .collect();
    let connected: Vec<&str> = (live.machines.list.iter())
        .filter(|m| m.can_reactions && m.connected)
        .map(|m| m.id.as_str())
        .collect();
    let records = &live.reaction_records;
    let rows = records.settled(&connected).then(|| records.of(&machines));
    let clock = &Clock::new(now_ms());
    let room = if narrow { width } else { width - LIST_WIDTH };
    let open: automations::OpenPost = |this, row: &RunRow, cx| {
        this.open_reaction_post(&row.machine, &row.run.automation_id, &row.run.id, cx);
    };
    let table = automations::records(
        live,
        &root.automations,
        rows,
        records.error(&machines),
        room - 48. < CARDS_BELOW,
        clock,
        Some(open),
        cx,
    );
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(pane_header(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("記録")
                .into_any_element(),
            div()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child("Reaction が動いたときの記録")
                .into_any_element(),
            None,
            narrow,
            cx,
        ))
        .child(
            div()
                .id("reaction-records")
                .debug_selector(|| "reaction-records".into())
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(div().w_full().max_w(px(768.)).mx_auto().p_6().child(table)),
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
        .child(
            div()
                .flex_none()
                .text_size(px(if emoji { 15. } else { 12. }))
                .text_color(MUTED_FG())
                .when(super::dim(a), |b| b.opacity(0.45))
                .child(text),
        )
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
        .child(format!("{} · Claude", r.machine.name));
    let (machine, id) = (r.machine.id.clone(), a.id.clone());
    let buttons = if reactions.confirm_remove.as_deref() == Some(key.as_str()) {
        let (m, i) = (machine.clone(), id.clone());
        div()
            .debug_selector(|| "reaction-remove-confirm".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .child(div().tw_text_xs().text_color(MUTED_FG()).child("会話も消えます。"))
            .child(small_button(
                "reaction-remove-yes",
                "削除する",
                true,
                online && !busy,
                cx,
                move |this, cx| this.remove_reaction(&m, &i, cx),
            ))
            .child(small_button(
                "reaction-remove-no",
                "やめる",
                false,
                !busy,
                cx,
                |this, cx| {
                    this.reactions.confirm_remove = None;
                    cx.notify();
                },
            ))
            .into_any_element()
    } else {
        let can_switch = !a.draft && !busy && online;
        let tip = if a.draft {
            "いつ何をするかが決まると入れられます"
        } else if a.enabled {
            "止める"
        } else {
            "動かす"
        };
        let (m, i, on) = (machine.clone(), id.clone(), a.enabled);
        let toggle = switch("reaction-switch", a.enabled, can_switch)
            .debug_selector(|| "reaction-switch".into())
            .mr(px(6.))
            .tooltip(super::super::tooltip::text(tip))
            .when(can_switch, |b| {
                b.on_click(cx.listener(move |this, _, _, cx| this.switch_reaction(&m, &i, !on, cx)))
            });
        let run = a.defined().is_some().then(|| {
            let why = cannot_run(a);
            let (m, i) = (machine.clone(), id.clone());
            icon_button(
                "reaction-run",
                "play",
                why.unwrap_or("今すぐ動かす"),
                why.is_none() && !busy && online,
                cx,
                move |this, _, cx| this.run_reaction(&m, &i, cx),
            )
        });
        let (m, i) = (machine.clone(), id.clone());
        let edit = icon_button(
            "reaction-edit",
            "pencil",
            "名前と絵文字を変える",
            online,
            cx,
            move |this, window, cx| this.open_reaction_dialog(Some((m.clone(), i.clone())), window, cx),
        );
        let k = key.clone();
        let remove = icon_button(
            "reaction-remove",
            "trash-2",
            "削除",
            online && !busy,
            cx,
            move |this, _, cx| {
                this.reactions.confirm_remove = Some(k.clone());
                cx.notify();
            },
        );
        div()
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
    let band = div()
        .debug_selector(|| "reaction-band".into())
        .flex_none()
        .flex()
        .flex_wrap()
        .gap_x_3()
        .gap_y(px(2.))
        .border_b_1()
        .border_color(border())
        .px_3()
        .py(px(6.))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .children(decided(a).into_iter().map(|d| {
            div()
                .flex()
                .min_w_0()
                .children(d.label.map(|label| format!("{label}：")))
                .child(if d.mono {
                    div().min_w_0().child(mono_text(d.text)).into_any_element()
                } else {
                    div().min_w_0().child(d.text).into_any_element()
                })
        }));
    let error = reactions.error(&key).map(|e| {
        div()
            .debug_selector(|| "reaction-error".into())
            .flex_none()
            .px_3()
            .py_1()
            .tw_text_xs()
            .text_color(DESTRUCTIVE())
            .child(e.to_owned())
    });
    let conversation = match live.detail.as_ref().filter(|d| root.reactions.shows(r, d)) {
        Some(detail) => conversation(root, live, detail, wide, cx),
        None => notice("会話を用意しています…").into_any_element(),
    };
    div()
        .debug_selector(|| "reaction-chat".into())
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(pane_header(
            title.into_any_element(),
            under.into_any_element(),
            Some(buttons),
            narrow,
            cx,
        ))
        .child(band)
        .children(error)
        .child(div().flex().flex_col().flex_1().min_h_0().child(conversation))
        .into_any_element()
}

/// The conversation, as the session screen draws it a page at a time, its posts among its pages.
fn conversation(root: &Root, live: &Live, detail: &Detail, wide: bool, cx: &Context<Root>) -> AnyElement {
    let detail_key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
    let pending = root.pending_inputs.get(&detail_key).map_or(&[][..], Vec::as_slice);
    let view = detail::View {
        header_open: false,
        narrow: root.sidebar.narrow,
        popover: root.popover,
        slash: root.slash_matches(cx),
        emoji: root
            .emoji_matches()
            .zip(root.emoji_typed.as_ref().map(|t| t.name.len()))
            .filter(|_| !detail.left_box),
        pending,
        unsent: None,
        outside_banner: None,
        page_query: Some(root.inputs[PAGE_QUERY].clone()),
        layers: root.parts.layers(),
        tabs: &root.tab_sort,
        wide,
        tall: px(root.sidebar.window_height),
        toolbar: &root.toolbar_focus,
        list_active: root.list_keys.active,
        typing: !detail.left_box,
        panel: &root.panel,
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
    };
    let transcript = detail::render_transcript_area(live, detail, &transcript, &Clock::new(now_ms()), cx);
    detail::render_conversation(live, detail, root.inputs[INPUT].clone(), &view, transcript, cx).into_any_element()
}

/// Just Chat's `ICON_BUTTON`: an icon in a square of 28, named on hover, that brightens under the pointer.
fn icon_button(
    id: &'static str,
    name: &'static str,
    label: &'static str,
    enabled: bool,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> impl IntoElement {
    let icon = icon(name, 16., MUTED_FG());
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
        .child(if enabled {
            icon.group_hover_now(id, |s| s.text_color(FOREGROUND()))
                .into_any_element()
        } else {
            icon.into_any_element()
        })
}

/// Just Chat's `BUTTON` (`b7`), or its `DANGER` in red.
fn small_button(
    id: &'static str,
    label: &'static str,
    danger: bool,
    enabled: bool,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> impl IntoElement {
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
            b.border_color(alpha(RED_500, 0x66)).text_color(DESTRUCTIVE())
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
}

/// The first screen of a conversation with no page yet: the Reaction's glyph and name, and what to write.
pub(in crate::ui) fn intro(a: &gasho_gpui::automation::Automation) -> AnyElement {
    let (text, emoji) = glyph(a);
    div()
        .debug_selector(|| "reaction-intro".into())
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .pt(px(72.))
        .pb_6()
        .text_center()
        .child(
            div()
                .size(px(64.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(alpha(FOREGROUND(), 0x0a))
                .border_1()
                .border_color(border())
                .text_size(px(if emoji { 30. } else { 20. }))
                .font_weight(FontWeight::MEDIUM)
                .text_color(MUTED_FG())
                .child(text),
        )
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(FOREGROUND())
                .child(a.name.clone()),
        )
        .child(
            div()
                .max_w(px(440.))
                .tw_text_sm()
                .line_height(gpui::relative(1.625))
                .text_color(MUTED_FG())
                .child(
                    "この会話で、いつ何をするかを決めます。たとえば「4rtofl/Gasho.Epic の PR に変更の要求のレビューが付いたら、その worktree で /auto-review-triage を流して」と書いてください。",
                ),
        )
        .into_any_element()
}

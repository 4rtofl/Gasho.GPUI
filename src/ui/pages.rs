// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The worktree landing page and the bands above the page.

use crate::ui::theme::rgb;
use gasho_gpui::hub::ProtocolMismatch;
use gasho_gpui::worktree::WorktreeEntry;
use gpui::{Context, Div, FontWeight, SharedString, div, prelude::*, px, rgba};

use super::anim::HoverColorsExt;
use super::icons::icon;
use super::parts::RootLayers;
use super::scrollbar::ScrollbarsExt;
use super::theme::*;
use super::{Live, OutsideBanner, Popover, Root, Route, session_tabs};

pub(super) fn render_worktree(
    live: &Live,
    route_machine: &str,
    entry: Option<&WorktreeEntry>,
    popover: Option<Popover>,
    outside_banner: Option<OutsideBanner>,
    layers: RootLayers,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machine = entry
        .and_then(|e| live.machines.list.iter().find(|m| m.id == e.machine_id))
        .or_else(|| live.machines.list.iter().find(|m| m.id == route_machine));
    // As gasho-web's `WorktreeView`: without the worktree in the sidebar, nothing but that; with it, its tabs, whose
    // 「＋」 and history start a session and open a past conversation again.
    let Some(entry) = entry else {
        return div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("worktree-page")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .mx_auto()
                            .w_full()
                            .max_w(px(768.))
                            .p_6()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .tw_text_sm()
                            .text_color(MUTED_FG())
                            .child(home_link(cx))
                            .child(if live.machines.received {
                                "この worktree はサイドバーにありません。"
                            } else {
                                "読み込み中…"
                            }),
                    )
                    .scrollbars(),
            )
            .into_any_element();
    };
    let registered = machine.and_then(|m| {
        m.repos
            .iter()
            .find(|repo| repo.worktrees.iter().any(|w| w.path == entry.path))
    });
    let key = entry.key.clone();
    div()
        .flex_1().min_w_0().h_full().flex().flex_col()
        .when_some(outside_banner, |b, banner| b.child(session_tabs::render_outside_banner(banner, cx)))
        .when_some(machine, |b, machine| b.child(session_tabs::render_worktree_tabs(live, machine, popover, layers, cx)))
        .child(div().id("worktree-page").flex_1().min_h_0().overflow_y_scroll().child(
            div().mx_auto().w_full().max_w(px(768.)).p_6().flex().flex_col().gap_4().tw_text_sm().text_color(MUTED_FG())
                .child(home_link(cx))
                .child(div().min_w_0()
                    .child(div().truncate().tw_text_lg().font_weight(FontWeight::SEMIBOLD).text_color(FOREGROUND()).child(entry.title().to_owned()))
                    .child(div().truncate().tw_text_xs().child(worktree_place(entry))))
                .child("この worktree にセッションはありません。タブの右の「＋」で新しいセッションを起動するか、左の履歴から過去の会話を開き直せます。")
                .map(|b| match registered {
                    Some(_) => {
                        let repo = entry.repo.as_ref().map_or_else(String::new, |r| format!("（{r}）"));
                        b.child(format!("登録したリポジトリ{repo}の worktree なので、git の一覧にあるあいだはサイドバーに出ます。"))
                    }
                    None => b.child(div().flex().child(
                        super::dialogs::secondary("worktree-forget", "サイドバーから外す", true).on_click(cx.listener(move |this, _, _, cx| {
                            this.forget_worktree(&key);
                            this.replacing(cx, |this, cx| this.go(Route::Home, cx));
                        })),
                    )),
                })
        ).scrollbars())
        .into_any_element()
}

/// 「ホーム」 above the page (gasho-web's `HomeLink`).
fn home_link(cx: &Context<Root>) -> impl IntoElement + use<> {
    div().flex().child(
        div()
            .id("worktree-home")
            .flex()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .tw_text_xs()
            .hover_now(|b| b.text_color(FOREGROUND()))
            .child(icon("arrow-left", 14., MUTED_FG()))
            .child("ホーム")
            .on_click(cx.listener(|this, _, _, cx| this.go(Route::Home, cx))),
    )
}

fn worktree_place(entry: &WorktreeEntry) -> String {
    let place = format!("{} · {}", entry.machine_name, entry.path);
    match &entry.name {
        None => place,
        Some(_) => format!("{} · {place}", entry.origin()),
    }
}

/// Tailwind 4's amber-500 at 30%, 40% and 10%: the border, a button's border and the ground of a band above the page.
const BAND_BORDER: u32 = 0xfe9a004d;
const BAND_BUTTON_BORDER: u32 = 0xfe9a0066;
const BAND_BG: u32 = 0xfe9a001a;
/// amber-200: a band's text.
const BAND_TEXT: u32 = 0xfee685;
/// amber-100: a band's buttons.
const BAND_BUTTON: u32 = 0xfef3c6;
/// The releases of this app, where a newer one is got.
const RELEASES: &str = "https://github.com/4rtofl/Gasho.GPUI/releases/latest";

/// A band above the page, as gasho-web's notices (`App.tsx`): 16 from the sides, 12 while the window is `narrow`.
fn band(narrow: bool) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .px(px(if narrow { 12. } else { 16. }))
        .py_2()
        .border_b_1()
        .border_color(rgba(BAND_BORDER))
        .bg(rgba(BAND_BG))
        .tw_text_xs()
}

/// What is said when gasho-hub and this app do not go together, as gasho-web's `MISMATCH_TEXT`. This app is updated
/// from its releases, not from the 端末 screen as gasho-web is.
fn protocol_text(mismatch: ProtocolMismatch) -> &'static str {
    match mismatch {
        ProtocolMismatch::HubTooOld(_) => {
            "Gasho サーバー（gasho-hub）が、このアプリより古いバージョンです。うまく動かないところがあります。「端末」の画面から Gasho サーバーを上げてください。"
        }
        ProtocolMismatch::HubTooNew(_) => {
            "GPUI アプリ（gasho-gpui）が、Gasho サーバーより古いバージョンです。うまく動かないところがあります。GPUI アプリを上げてください。"
        }
    }
}

/// The band that tells gasho-hub and this app do not go together: the screen is used all the same. Its button opens
/// the 端末 screen, where gasho-hub is updated (not shown there), or this app's releases.
pub(super) fn render_protocol(
    mismatch: ProtocolMismatch,
    route: &Route,
    narrow: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let button = |label: &'static str| {
        div()
            .id("protocol-action")
            .debug_selector(|| "protocol-action".into())
            .flex_none()
            .px(px(10.))
            .py_1()
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(rgba(BAND_BUTTON_BORDER))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(BAND_BUTTON))
            .cursor_pointer()
            .hover_now(|b| b.bg(rgba(BAND_BG)))
            .child(label)
    };
    let action = match mismatch {
        ProtocolMismatch::HubTooOld(_) => (*route != Route::Devices)
            .then(|| button("端末の画面を開く").on_click(cx.listener(|this, _, _, cx| this.go(Route::Devices, cx)))),
        ProtocolMismatch::HubTooNew(_) => {
            Some(button("GPUI アプリのリリースを開く").on_click(|_, _, cx| cx.open_url(RELEASES)))
        }
    };
    band(narrow)
        .flex_wrap()
        .gap_y_1()
        .debug_selector(|| "protocol".into())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(rgb(BAND_TEXT))
                .debug_selector(|| "protocol-text".into())
                .child(protocol_text(mismatch)),
        )
        .children(action)
}

/// What happened after the screen it belonged to went away, or a request that failed, until it is closed: one at a
/// time, as gasho-web's `showNotice`.
pub(super) fn render_notice(notice: SharedString, narrow: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    band(narrow)
        .debug_selector(|| "notice".into())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(rgb(BAND_TEXT))
                .debug_selector(|| "notice-text".into())
                .child(notice),
        )
        .child(
            div()
                .id("notice-close")
                .debug_selector(|| "notice-close".into())
                .flex_none()
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_MD))
                .cursor_pointer()
                .hover_now(|b| b.bg(rgba(BAND_BG)))
                .child(icon("x", 14., rgb(BAND_BUTTON)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.notice = None;
                    cx.notify();
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worktree_place_includes_the_original_branch_or_folder_only_when_named() {
        let mut entry = WorktreeEntry {
            key: "m1\u{1f}/work/tree".into(),
            machine_id: "m1".into(),
            machine_name: "build".into(),
            connected: true,
            path: "/work/tree".into(),
            label: "tree".into(),
            name: Some("review".into()),
            heading: None,
            repo: Some("repo".into()),
            branch: Some("topic".into()),
            git: true,
            repo_folder: None,
            launched_from: None,
            sessions: vec![],
        };
        assert_eq!(worktree_place(&entry), "ブランチ topic · build · /work/tree");

        entry.branch = None;
        assert_eq!(worktree_place(&entry), "フォルダー tree · build · /work/tree");

        entry.name = None;
        assert_eq!(worktree_place(&entry), "build · /work/tree");
    }
}

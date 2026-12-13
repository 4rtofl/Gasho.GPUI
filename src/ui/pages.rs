//! The worktree landing page and the bands above the page.

use gasho_gpui::hub::ProtocolMismatch;
use gasho_gpui::worktree::WorktreeEntry;
use gpui::{Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb, rgba};

use super::anim::{self, HoverColorsExt, Hovered, Slots};
use super::dialogs::secondary;
use super::icons::icon;
use super::parts::RootLayers;
use super::scrollbar::ScrollbarsExt;
use super::theme::*;
use super::{Live, OutsideBanner, Popover, Root, Route, session_tabs};

#[expect(
    clippy::too_many_arguments,
    reason = "the parts of the window the page is drawn from"
)]
pub(super) fn render_worktree(
    live: &Live,
    route_machine: &str,
    route_path: &str,
    entry: Option<&WorktreeEntry>,
    popover: Option<Popover>,
    outside_banner: Option<OutsideBanner>,
    layers: RootLayers,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machine = entry
        .and_then(|e| live.machines.list.iter().find(|m| m.id == e.machine_id))
        .or_else(|| live.machines.list.iter().find(|m| m.id == route_machine));
    let can_launch = live.tab_launch.is_none() && machine.is_some_and(|m| m.connected && m.can_launch);
    let can_resume = machine.is_some_and(|m| m.connected && m.can_resume);
    let fallback_title = route_path
        .rsplit(['/', '\\'])
        .find(|s| !s.is_empty())
        .unwrap_or(route_path)
        .to_owned();
    let fallback_place = machine
        .map(|m| format!("{} · {route_path}", m.name))
        .unwrap_or_else(|| route_path.to_owned());
    div()
        .flex_1().min_w_0().h_full().flex().flex_col()
        .when_some(outside_banner, |b, banner| b.child(session_tabs::render_outside_banner(banner, cx)))
        .when_some(machine, |b, machine| b.child(session_tabs::render_worktree_tabs(live, machine, popover, layers, cx)))
        .child(div().id("worktree-page").flex_1().min_h_0().overflow_y_scroll().child(
            div().mx_auto().w_full().max_w(px(768.)).p_6().flex().flex_col().gap_4().tw_text_sm().text_color(rgb(MUTED_FG))
                .child(div().flex().child(div().id("worktree-home").flex().items_center().gap_1().cursor_pointer()
                    .tw_text_xs().hover_now(|b| b.text_color(rgb(FOREGROUND)))
                    .child(icon("arrow-left", 14., rgb(MUTED_FG))).child("ホーム")
                    .on_click(cx.listener(|this, _, _, cx| this.go(Route::Home, cx)))))
                .when_none(&entry, |b| {
                    if machine.is_some() {
                        b.child(div().min_w_0()
                            .child(div().tw_text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgb(FOREGROUND)).child(fallback_title))
                            .child(div().tw_text_xs().child(fallback_place)))
                            .child("この worktree に開いているセッションはありません。")
                            .child(div().flex().flex_wrap().gap_2()
                                .child(launch_button(live, can_launch, layers.root, cx))
                                .child(quiet_button("worktree-resume", "過去の会話を開き直す", can_resume)
                                    .when(can_resume, |b| b.on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::History, cx))))))
                    } else {
                        b.child(if live.machines.received {
                            "この worktree はサイドバーにありません。"
                        } else {
                            "読み込み中…"
                        })
                    }
                })
                .when_some(entry, |b, entry| {
                    b.child(div().min_w_0()
                        .child(div().tw_text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgb(FOREGROUND)).child(entry.title().to_owned()))
                        .child(div().tw_text_xs().child(worktree_place(entry))))
                        .child("この worktree にセッションはありません。")
                        .child(div().flex().flex_wrap().gap_2()
                            .child(launch_button(live, can_launch, layers.root, cx))
                            .child(quiet_button("worktree-resume", "過去の会話を開き直す", can_resume)
                                .when(can_resume, |b| b.on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::History, cx))))))
                        .map(|b| {
                            let registered = machine.is_some_and(|m| m.repos.iter().any(|repo| repo.worktrees.iter().any(|w| w.path == entry.path)));
                            if registered {
                                let repo = entry.repo.as_ref().map_or_else(String::new, |r| format!("（{r}）"));
                                b.child(format!("登録したリポジトリ{repo}の worktree なので、git の一覧にあるあいだはサイドバーに出ます。"))
                            } else {
                                // Kept by this app once its sessions are gone: taken off, it goes home (gasho-web's
                                // `forgetWorktree` and `go(home, { replace })`).
                                let key = entry.key.clone();
                                b.child(div().flex().child(secondary("worktree-forget", "サイドバーから外す", true)
                                    .on_click(cx.listener(move |this, _, _, cx| this.unlist_worktree(&key, cx)))))
                            }
                        })
                })
        ).scrollbars())
}

/// 「この worktree で新しいセッションを起動」, which turns a loader before its label while a session starts (gasho-web's
/// `NoSession`), laid out `over` the window's layer.
fn launch_button(live: &Live, can_launch: bool, over: &Slots, cx: &Context<Root>) -> Hovered<Stateful<Div>> {
    let (label, mark) = match live.tab_launch {
        Some(_) => {
            let spinner = anim::spinner("worktree-launching", "loader-circle", 16., anim::dimmed(PRIMARY_FG));
            ("起動中…", Some(spinner.over(over).into_any_element()))
        }
        None => ("この worktree で新しいセッションを起動", None),
    };
    button_marked("worktree-launch", label, mark, can_launch).when(can_launch, |b| {
        b.on_click(cx.listener(|this, _, _, cx| this.launch_in_worktree(cx)))
    })
}

fn worktree_place(entry: &WorktreeEntry) -> String {
    let place = format!("{} · {}", entry.machine_name, entry.path);
    match (&entry.name, &entry.branch) {
        (None, _) => place,
        (Some(_), Some(branch)) => format!("ブランチ {branch} · {place}"),
        (Some(_), None) => format!("フォルダー {} · {place}", entry.label),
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

//! The worktree landing page and the connection banner.

use gasho_gpui::worktree::WorktreeEntry;
use gpui::{Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb, rgba};

use super::anim::{self, Slots};
use super::icons::icon;
use super::parts::RootLayers;
use super::session_tabs::icon_button;
use super::theme::*;
use super::{Link, Live, OutsideBanner, Popover, Root, Route, session_tabs};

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
            div().mx_auto().w_full().max_w(px(768.)).p_6().flex().flex_col().gap_4().text_sm().text_color(rgb(MUTED_FG))
                .child(div().flex().child(div().id("worktree-home").flex().items_center().gap_1().cursor_pointer()
                    .text_xs().hover(|b| b.text_color(rgb(FOREGROUND)))
                    .child(icon("arrow-left", 14., rgb(MUTED_FG))).child("ホーム")
                    .on_click(cx.listener(|this, _, _, cx| this.go(Route::Home, cx)))))
                .when_none(&entry, |b| {
                    if machine.is_some() {
                        b.child(div().min_w_0()
                            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgb(FOREGROUND)).child(fallback_title))
                            .child(div().text_xs().child(fallback_place)))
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
                        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgb(FOREGROUND)).child(entry.title().to_owned()))
                        .child(div().text_xs().child(worktree_place(entry))))
                        .child("この worktree にセッションはありません。")
                        .child(div().flex().flex_wrap().gap_2()
                            .child(launch_button(live, can_launch, layers.root, cx))
                            .child(quiet_button("worktree-resume", "過去の会話を開き直す", can_resume)
                                .when(can_resume, |b| b.on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::History, cx))))))
                        .when_some(machine.and_then(|m| m.repos.iter().find(|repo| repo.worktrees.iter().any(|w| w.path == entry.path))), |b, _| {
                            let repo = entry.repo.as_ref().map_or_else(String::new, |r| format!("（{r}）"));
                            b.child(format!("登録したリポジトリ{repo}の worktree なので、git の一覧にあるあいだはサイドバーに出ます。"))
                        })
                })
        ))
}

/// 「この worktree で新しいセッションを起動」, which turns a loader before its label while a session starts (gasho-web's
/// `NoSession`), laid out `over` the window's layer.
fn launch_button(live: &Live, can_launch: bool, over: &Slots, cx: &Context<Root>) -> Stateful<Div> {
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

fn link_text(link: &Link) -> (String, u32) {
    match link {
        Link::Connecting => ("接続中…".to_owned(), AMBER),
        Link::Online => ("オンライン".to_owned(), EMERALD),
        Link::Reconnecting(error) => (format!("再接続中（{error}）"), DESTRUCTIVE),
        Link::Stopped => ("切断".to_owned(), NEUTRAL_DOT),
    }
}

/// What is said above the page while the connection is not up, or after something failed.
pub(super) fn render_banner(live: &Live, message: Option<SharedString>) -> Option<impl IntoElement + use<>> {
    let link = match &live.link {
        Link::Online => None,
        other => Some(link_text(other)),
    };
    if link.is_none() && message.is_none() {
        return None;
    }
    Some(
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .px_6()
            .py_2()
            .border_b_1()
            .border_color(border())
            .text_xs()
            .when_some(link, |b, (text, color)| {
                b.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_color(rgb(MUTED_FG))
                        .child(div().flex_none().size(px(6.)).rounded_full().bg(rgb(color)))
                        .child(div().flex_1().min_w_0().child(text)),
                )
            })
            .when_some(message, |b, message| {
                b.child(div().text_color(rgb(DESTRUCTIVE)).child(message))
            })
            .text_color(rgb(FOREGROUND)),
    )
}

pub(super) fn render_notice(notice: SharedString, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .px_6()
        .py_2()
        .border_b_1()
        .border_color(rgba(0xf59e0b4d))
        .bg(rgba(0xf59e0b1a))
        .text_xs()
        .text_color(rgb(AMBER))
        .child(div().flex_1().min_w_0().child(notice))
        .child(
            icon_button("notice-close", "x", 24., 14.).on_click(cx.listener(|this, _, _, cx| {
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

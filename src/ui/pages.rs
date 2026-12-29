// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The worktree landing page, the page of a session that is not shown, the bands above the page, and the padding of
//! the pages.

use crate::ui::theme::rgb;
use crate::ui::touch::ScrollsDown as _;
use gasho_gpui::edition;
use gasho_gpui::hub::ProtocolMismatch;
use gasho_gpui::i18n;
use gasho_gpui::worktree::WorktreeEntry;
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px};
use std::borrow::Cow;
use std::time::Duration;

use super::anim::{HoverColorsExt, Hovered, spinner};
use super::devices::device_gone;
use super::icons::icon;
use super::parts::RootLayers;
use super::scrollbar::ScrollbarsExt;
use super::session_tabs::TabSort;
use super::tab_stops::{KeyedExt, Stops, act};
use super::theme::*;
use super::{Live, OutsideBanner, Popover, Root, Route, session_tabs, window_controls};

/// The padding round a page's content, gasho-web's `p-4 md:p-6` (the home, the automations, the accounts and the
/// Reactions' records): 16 in a window narrower than [`super::sidebar::NARROW`], 24 from there.
pub(super) fn padding(narrow: bool) -> f32 {
    if narrow { 16. } else { 24. }
}

/// The page of a worktree, in a window `narrow` or not.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_worktree(
    live: &Live,
    route_machine: &str,
    entry: Option<&WorktreeEntry>,
    tabs: &TabSort,
    popover: Option<Popover>,
    outside_banner: Option<OutsideBanner>,
    layers: RootLayers,
    narrow: bool,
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
                    .scroll_down()
                    .child(
                        window_controls::page()
                            .mx_auto()
                            .w_full()
                            .max_w(px(768.))
                            .p_6()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .tw_text_sm()
                            .text_color(MUTED_FG())
                            .child(home_link("worktree-home", LINE, &tabs.stops, cx))
                            .child(i18n::text(if live.machines.received {
                                "app-worktree-not-listed"
                            } else {
                                "common-loading"
                            })),
                    )
                    .scrollbars(),
            )
            .into_any_element();
    };
    let registered = machine.and_then(|m| {
        m.repos
            .iter()
            .flatten()
            .find(|repo| repo.worktrees.iter().any(|w| w.path == entry.path))
    });
    let key = entry.key.clone();
    let forget = act(cx, move |this, _, cx| {
        this.forget_worktree(&key);
        this.replacing(cx, |this, cx| this.go(Route::Home, cx));
    });
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .when_some(outside_banner, |b, banner| {
            b.child(session_tabs::render_outside_banner(
                banner,
                super::window_controls::shown(),
                cx,
            ))
        })
        .when_some(machine, |b, machine| {
            b.child(session_tabs::render_worktree_tabs(
                live, machine, tabs, popover, layers, narrow, cx,
            ))
        })
        .child(
            div()
                .id("worktree-page")
                .flex_1()
                .min_h_0()
                .scroll_down()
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
                        .child(home_link("worktree-home", SPACED, &tabs.stops, cx))
                        .child(
                            div()
                                .min_w_0()
                                .debug_selector(|| "worktree-name".into())
                                .child(
                                    div()
                                        .truncate()
                                        .tw_text_lg()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(FOREGROUND())
                                        .child(entry.title().to_owned()),
                                )
                                .child(div().truncate().tw_text_xs().child(worktree_place(entry))),
                        )
                        .children(super::trial::no_session(live, machine, tabs, cx))
                        .map(|b| match registered {
                            Some(_) => b.child(entry.repo.as_deref().map_or_else(
                                || i18n::text("app-worktree-of-registered").into(),
                                |repo| i18n::text_with("app-worktree-of-registered-named", [("repo", repo.into())]),
                            )),
                            None => b.child(div().flex().child(tabs.stops.stop("worktree-forget", cx).button(
                                super::dialogs::secondary("worktree-forget", i18n::text("app-worktree-forget"), true),
                                Some(forget),
                            ))),
                        }),
                )
                .scrollbars(),
        )
        .into_any_element()
}

/// Why a session's page does not show it (gasho-web's `SessionNotShown`).
#[derive(Debug, Clone, PartialEq)]
pub(super) enum NotShown {
    /// Started from here, and not listed by its working server yet: for the time left.
    Starting(Duration),
    /// Listed by its working server, which Gasho did not start.
    NotGasho,
    /// Not listed: it ended, or its working server's gasho-daemon is not connected. The working server's name, when it
    /// is known.
    Missing(Option<String>),
}

/// The page of a session that is not shown (gasho-web's `SessionNotShown`): 「ホーム」, and why.
pub(super) fn render_session_not_shown(
    why: &NotShown,
    stops: &Stops,
    layers: &RootLayers<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let said = match why {
        NotShown::Starting(_) => div()
            .debug_selector(|| "session-starting".into())
            .flex()
            .items_center()
            .gap_2()
            .child(spinner("session-starting", "loader-circle", 16., MUTED_FG()).over(layers.root))
            .child(i18n::text("app-session-starting")),
        NotShown::NotGasho => div()
            .debug_selector(|| "session-not-gasho".into())
            .child(i18n::text("app-session-not-gasho")),
        NotShown::Missing(name) => {
            div()
                .debug_selector(|| "session-missing".into())
                .child(name.as_deref().map_or_else(
                    || i18n::text("app-session-missing").into(),
                    |server| i18n::text_with("app-session-missing-on", [("server", server.into())]),
                ))
        }
    };
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(
            div()
                .id("session-not-shown")
                .debug_selector(|| "session-not-shown".into())
                .flex_1()
                .min_h_0()
                .scroll_down()
                .child(
                    window_controls::page()
                        .mx_auto()
                        .w_full()
                        .max_w(px(768.))
                        .p_6()
                        .tw_text_sm()
                        .text_color(MUTED_FG())
                        .child(home_link("session-home", LINE, stops, cx))
                        .child(said.mt_4()),
                )
                .scrollbars(),
        )
        .into_any_element()
}

/// The line 「ホーム」 is on where a paragraph follows it with `mt-4`: one of the page's `text-sm`.
const LINE: f32 = 20.;
/// …and where it is under `space-y-4`: the button's own margin ends the line, as high as the button.
const SPACED: f32 = 16.;

/// 「ホーム」 above the page (gasho-web's `HomeLink` and `BackLink`): an `inline-flex` button at the top of the line it
/// is on, `line` high.
fn home_link(id: &'static str, line: f32, stops: &Stops, cx: &Context<Root>) -> impl IntoElement + use<> {
    window_controls::vacant().flex().items_start().h(px(line)).child(
        div()
            .id(id)
            .debug_selector(move || id.into())
            .flex()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .tw_text_xs()
            .hover_now(|b| b.text_color(FOREGROUND()))
            .child(icon("arrow-left", 14., MUTED_FG()))
            .child(i18n::text("app-home"))
            .on_click(cx.listener(|this, _, _, cx| this.go(Route::Home, cx)))
            .keyed(&stops.stop(id, cx), act(cx, |this, _, cx| this.go(Route::Home, cx)))
            .button_outline(),
    )
}

fn worktree_place(entry: &WorktreeEntry) -> String {
    let place = i18n::in_a_row([&entry.machine_name, &entry.path]);
    match &entry.name {
        None => place,
        Some(_) => i18n::in_a_row([entry.origin().as_str(), &entry.machine_name, &entry.path]),
    }
}

/// A band above the page, as gasho-web's notices (`App.tsx`): 16 from the sides, 12 while the window is `narrow`. Its
/// ground and its line are those of any card: what it tells of colors only its icon (4rtofl/Gasho.Epic#1753).
pub(super) fn band(narrow: bool) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .px(px(if narrow { 12. } else { 16. }))
        // Atop the page's column, it ends where the window's buttons begin.
        .when(super::window_controls::shown(), |b| {
            b.pr(px(super::window_controls::WIDTH + if narrow { 12. } else { 16. }))
        })
        // In a narrow window it begins past the three buttons of macOS, which lie over the window's top left.
        .when(narrow && super::traffic_lights::over_window(), |b| {
            b.pl(px(super::traffic_lights::ROOM))
        })
        .py_2()
        .border_b_1()
        .border_color(border())
        .bg(SURFACE())
        .text_color(FOREGROUND())
        .tw_text_xs()
}

/// A [`band`] of something that went wrong or is to be seen to, `id` its selector, after an amber icon.
fn warning_band(id: &'static str, narrow: bool) -> Div {
    band(narrow)
        .debug_selector(move || id.into())
        .child(icon("circle-alert", 15., rgb(AMBER_400)).debug_selector(move || format!("{id}-icon")))
}

/// What is said when gasho-hub and this app do not go together, as gasho-web's `MISMATCH_TEXT`. This app's
/// newer version is got from its releases here, as a build that does not look for one has none in the 端末 screen.
fn protocol_text(mismatch: ProtocolMismatch) -> Cow<'static, str> {
    i18n::text(match mismatch {
        ProtocolMismatch::HubTooOld(_) => "app-hub-outdated",
        ProtocolMismatch::HubTooNew(_) => "app-outdated",
    })
}

/// A band's button, `id` its selector too, with the text `label`.
fn band_button(id: &'static str, label: &str) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .px(px(10.))
        .py_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(input_border())
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover_now(|b| b.bg(SURFACE_HOVER()))
        .child(i18n::text(label))
}

/// [`band_button`] to this app's releases.
fn releases_button(id: &'static str) -> Hovered<Stateful<Div>> {
    band_button(id, "app-open-releases").on_click(|_, _, cx| cx.open_url(edition::RELEASES))
}

/// The band that tells gasho-hub and this app do not go together: the screen is used all the same. Its button opens
/// the 端末 screen at its updates, where gasho-hub is updated (not shown there), or this app's releases.
pub(super) fn render_protocol(
    mismatch: ProtocolMismatch,
    route: &Route,
    narrow: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let id = "protocol-action";
    let action = match mismatch {
        ProtocolMismatch::HubTooOld(_) => (*route != Route::Devices)
            .then(|| band_button(id, "app-open-devices").on_click(cx.listener(|this, _, _, cx| this.open_updates(cx)))),
        ProtocolMismatch::HubTooNew(_) => Some(releases_button(id)),
    };
    warning_band("protocol", narrow)
        .flex_wrap()
        .gap_y_1()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .debug_selector(|| "protocol-text".into())
                .child(protocol_text(mismatch)),
        )
        .children(action)
}

/// What [`render_list_unread`] says: over the list `received` before, if one was; what to update is left to the band
/// that tells the versions do not go together, where it is `beside` this one.
fn list_unread_text(received: bool, beside: bool) -> String {
    let told = i18n::text(if received {
        "app-list-unread-newer"
    } else {
        "app-list-unread-first"
    });
    if beside {
        told.into()
    } else {
        i18n::text_with("app-list-unread-update", [("told", told.into())])
    }
}

/// The band that tells the list gasho-hub sent could not be read, until one is or the connection ends. Its button opens
/// this app's releases alone: without the list, the 端末 screen does not know what to update gasho-hub from.
pub(super) fn render_list_unread(live: &Live, narrow: bool) -> impl IntoElement + use<> {
    let beside = live.protocol.is_some();
    warning_band("list-unread", narrow)
        .flex_wrap()
        .gap_y_1()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(list_unread_text(live.machines.received, beside)),
        )
        .children((!beside).then(|| releases_button("list-unread-action")))
}

/// What happened after the screen it belonged to went away, or a request that failed, until it is closed: one at a
/// time, as gasho-web's `showNotice`. One with something to do next has a button that does it.
pub(super) fn render_notice(notice: SharedString, narrow: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let action = (notice.as_ref() == device_gone()).then(|| {
        band_button("notice-action", "devices-reload")
            .on_click(cx.listener(|this, _, _, cx| this.read_devices_again(cx)))
    });
    warning_band("notice", narrow)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .debug_selector(|| "notice-text".into())
                .child(notice),
        )
        .children(action)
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
                .hover_now(|b| b.bg(SURFACE_HOVER()))
                .child(icon("x", 14., MUTED_FG()))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.notice = None;
                    cx.notify();
                })),
        )
}

/// The band that tells Just Chat does not run on the working server its chats start on (`text`), until it does. Its
/// button opens the plugins, where it is seen to.
#[cfg(feature = "just-chat")]
pub(super) fn render_chat_stopped(text: String, narrow: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    warning_band("chat-stopped", narrow)
        .child(div().flex_1().min_w_0().child(text))
        .child(
            band_button("chat-stopped-action", "chat-open-plugins")
                .on_click(cx.listener(|this, _, _, cx| this.go(Route::Plugins, cx))),
        )
}

#[cfg(all(test, target_os = "linux"))]
mod key_tests;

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

    #[test]
    fn the_band_of_the_list_that_could_not_be_read_says_what_is_shown_and_what_to_update() {
        let update = "GPUI アプリと Gasho サーバーを、最新のバージョンに上げてください。";
        for (received, shown) in [
            (false, "working server とセッションを出せません。"),
            (true, "前に届いた一覧を出しているので、古いところがあります。"),
        ] {
            let alone = list_unread_text(received, false);
            assert!(alone.ends_with(&format!("{shown}{update}")), "{alone}");
            assert_eq!(format!("{}{update}", list_unread_text(received, true)), alone);
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod not_shown_tests {
    use std::time::Duration;

    use gasho_gpui::state::CommandResult;
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{STARTING_FOR, Screen};
    use super::*;

    /// A window on the session s1 of the working server "box", which lists `sessions`.
    fn window(app: &mut TestAppContext, connected: bool, sessions: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            list(&mut root, connected, sessions);
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    fn list(root: &mut Root, connected: bool, sessions: Value) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": connected, "daemonVersion": "1.60.0", "sessions": sessions,
            }))
            .expect("a machine"),
        ]
        .into();
        live.machines.received = true;
        live.forget_listed_starting();
    }

    /// What the page shows: that the session is starting, that Gasho did not start it, that it is not found, or the
    /// session's screen.
    fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> [bool; 4] {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        [
            "session-starting",
            "session-not-gasho",
            "session-missing",
            "message-box",
        ]
        .map(|s| cx.debug_bounds(s).is_some())
    }

    // gasho-web's `SessionNotShown`: one the working server does not list is not found, one Gasho did not start is
    // not shown, and 「ホーム」 goes home.
    #[test]
    fn a_session_not_listed_or_not_started_from_gasho_is_not_shown() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, json!([]));
        assert_eq!(shown(&root, cx), [false, false, true, false]);
        let now = cx.executor().now();
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            assert_eq!(live.not_shown(now), Some(NotShown::Missing(Some("box".into()))));
        });
        let session =
            |managed: bool| json!([{"sessionId": "s1", "cwd": "/repo", "managed": managed, "status": "idle"}]);
        root.update(cx, |root, _| list(root, true, session(false)));
        assert_eq!(shown(&root, cx), [false, true, false, false]);
        root.update(cx, |root, _| list(root, true, session(true)));
        assert_eq!(shown(&root, cx), [false, false, false, true]);

        root.update(cx, |root, _| list(root, true, json!([])));
        assert_eq!(shown(&root, cx), [false, false, true, false]);
        let home = cx.debug_bounds("session-home").expect("「ホーム」 is drawn");
        cx.simulate_click(home.center(), Modifiers::none());
        root.read_with(cx, |root, _| {
            assert!(matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home));
        });
    }

    // gasho-web's `BackLink` and `HomeLink` are `inline-flex` buttons on a line of the page's `text-sm`, 20px high, at
    // its top: what follows them (`mt-4`, `space-y-4`) begins 36px under the button's top.
    #[test]
    fn what_follows_home_begins_under_the_line_it_is_on() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, json!([]));
        assert_eq!(shown(&root, cx), [false, false, true, false]);
        let home = cx.debug_bounds("session-home").expect("「ホーム」 is drawn");
        let said = cx.debug_bounds("session-missing").expect("why it is not shown");
        assert_eq!(home.size.height, px(16.));
        assert_eq!(said.top() - home.top(), px(20. + 16.));
    }

    // gasho-web's `WorktreeView` of a worktree in the sidebar puts 「ホーム」 under `space-y-4`: the button's own
    // margin ends the line it is on, so the worktree's name begins 32px under the button's top, not 36.
    #[test]
    fn a_worktree_s_name_begins_under_home_and_its_margin() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, json!([]));
        root.update(cx, |root, cx| {
            let kept = gasho_gpui::worktree::Kept {
                worktrees: vec![gasho_gpui::worktree::Remembered {
                    machine: "m1".into(),
                    path: "/work/docs".into(),
                    label: "docs".into(),
                    repo: None,
                    git: true,
                    branch: Some("docs".into()),
                    repo_folder: None,
                }],
                parents: Vec::new(),
            };
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list.keep(kept.clone());
            live.route = Route::Worktree {
                machine: "m1".into(),
                path: "/work/docs".into(),
            };
            root.sidebar.kept = kept;
            cx.notify();
        });
        cx.run_until_parked();
        let home = cx.debug_bounds("worktree-home").expect("「ホーム」 is drawn");
        let name = cx.debug_bounds("worktree-name").expect("the worktree's name");
        assert_eq!(home.size.height, px(16.));
        assert_eq!(name.top() - home.top(), px(16. + 16.));
    }

    // gasho-web's `startingSession`: a session a start from here answered with says it is starting for 30 seconds
    // while its working server does not list it, and then that it is not found; an offline one's is not found at once.
    #[test]
    fn a_session_started_from_here_is_starting_for_30_seconds() {
        let started: CommandResult = serde_json::from_value(json!({"ok": true, "sessionId": "s1"})).expect("a result");
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, json!([]));
        root.update(cx, |root, cx| {
            let now = cx.background_executor().now();
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.remember_starting("m1", &started, now);
        });
        assert_eq!(shown(&root, cx), [true, false, false, false]);
        cx.executor().advance_clock(STARTING_FOR - Duration::from_secs(1));
        cx.run_until_parked();
        assert!(cx.debug_bounds("session-starting").is_some());
        // Drawn again as the 30 seconds end, with nothing else to draw it.
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        assert!(cx.debug_bounds("session-missing").is_some());

        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, json!([]));
        root.update(cx, |root, cx| {
            let now = cx.background_executor().now();
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.remember_starting("m1", &started, now);
        });
        assert_eq!(shown(&root, cx), [false, false, true, false], "offline");
    }
}

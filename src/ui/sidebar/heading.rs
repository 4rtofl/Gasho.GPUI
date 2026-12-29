// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The heading of a category of the worktrees, as gasho-web's (`renderGroup` of `components/ui/sidebar.tsx`, and
//! `worktreeGroups` of `App.tsx`). Open, it folds and unfolds the category, tells what it gathers under the pointer, how
//! many of its worktrees wait for an answer while it is folded, and has a 「＋」 that starts a session at once in its
//! repository's main worktree (its right-click picks the agent and the account); the heading of a repository has a menu
//! that takes it off its working server. Folded to icons, a folded category is one icon that opens the sidebar with it
//! unfolded, and an unfolded one is a line above its rows.

use crate::ui::theme::{Shade, rgb};
use gpui::{
    AnyElement, ClickEvent, Context, FontWeight, MouseButton, MouseDownEvent, Pixels, Point, SharedString, div,
    prelude::*, px,
};
use std::borrow::Cow;

use gasho_gpui::i18n;
use gasho_gpui::launch::{Launch, LaunchFlow, launch_account, launch_agent, launch_menu, launch_title};
use gasho_gpui::motion::Tween;
use gasho_gpui::state::{CLAUDE, CommandResult, MachineInfo, OTHER_AGENTS, agent_name};
use gasho_gpui::worktree::grouping::Group;
use gasho_gpui::worktree::{WorktreeEntry, unregister_plan, unregister_problem};

use super::super::anim::{self, GroupHoverExt, HoverColors, HoverColorsExt, Turn};
use super::super::dialogs::{Dialog, Menu, RepoUnregister};
use super::super::icons::icon;
use super::super::tab_stops::{KeyedExt, act};
use super::super::theme::{FOREGROUND, RADIUS_MD, SECONDARY, SIDEBAR_BORDER, SUBTLE_FG, SUBTLE_ON_GRAY, TwText, alpha};
use super::super::{LaunchPlacement, Live, Root, Screen, SidebarState, tooltip, touch, trial};
use super::sorting::SortList;
use super::{Look, item_row, slot};

/// gasho-web's `text-neutral-300` of a heading's count.
const COUNT_TEXT: Shade = Shade::new(0xd4d4d4, 0x404040);

/// A session a category's 「＋」 started, until its answer comes (gasho-web's `launchingIn`).
pub struct Launching {
    request_id: String,
    /// The key of the worktree it starts in.
    key: String,
    launch: Launch,
}

impl Launching {
    /// Whether the answer to `request_id` is its.
    pub(in crate::ui) fn answers(&self, request_id: &str) -> bool {
        self.request_id == request_id
    }

    pub(in crate::ui) fn request_id(&self) -> &str {
        &self.request_id
    }
}

/// The room over a heading.
pub(super) const ABOVE: f32 = 8.;

/// The heading of `group`, whose worktrees are `entries`; `first` in the list, with nothing above it.
pub(super) fn render(
    group: &Group,
    first: bool,
    entries: &[WorktreeEntry],
    live: &Live,
    look: Look,
    state: &SidebarState,
    cx: &Context<Root>,
) -> AnyElement {
    let id = group.id.clone();
    let badge = (group.folded && group.waiting > 0)
        .then(|| i18n::text_with("sidebar-group-waiting-count", [("count", i18n::plain(group.waiting))]));
    let row = SharedString::from(format!("group-{id}"));
    let stop = || state.stops.stop_in(row.clone(), &state.list_scroll, cx);
    if look.collapsed {
        if !group.folded {
            // gasho-web's `my-2` among the list's `space-y-0.5`, whose margins fall together into 8 but at the top of
            // the list: the flex's 2 between them and the line's 6.
            return div()
                .debug_selector(move || format!("heading-divider-{id}"))
                .mx(px(10.))
                .mt(px(if first { 8. } else { 6. }))
                .mb(px(6.))
                .h(px(1.))
                .flex_none()
                .bg(SIDEBAR_BORDER())
                .into_any_element();
        }
        // Named by the tooltip: its title, its description and its count.
        let tip = i18n::in_a_row(
            [
                Some(group.title.as_str()),
                Some(group.description.as_str()),
                badge.as_deref(),
            ]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty()),
        );
        let by_key = id.clone();
        return item_row(look.row, row.clone(), Some(tip.into()))
            .lit(look.lit)
            .tip_hides_on_press(true)
            .content(|color| slot(icon("folder-git-2", 18., color)).into_any_element())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_fold_group(&id, cx);
                this.toggle_sidebar(cx);
            }))
            .keyed(
                &stop(),
                act(cx, move |this, _, cx| {
                    this.toggle_fold_group(&by_key, cx);
                    this.toggle_sidebar(cx);
                }),
            )
            .into_any_element();
    }
    let (fold, press) = (id.clone(), id.clone());
    let (by_key, sorted) = (id.clone(), id.clone());
    let selector = |part: &'static str| format!("heading-{part}{id}");
    let (title, description, hint) = (group.title.clone(), group.description.clone(), group.hint.clone());
    let (open, selectors) = (
        !group.folded,
        [selector("title-"), selector("description-"), selector("badge-")],
    );
    let hinted = SharedString::from(format!("heading-hint-{id}"));
    let button = item_row(look.row, row.clone(), None)
        .lit(look.lit)
        .tip_hides_on_press(true)
        .selector(selector(""))
        .flex_1()
        .min_w_0()
        .h(px(28.))
        .min_h(px(28.))
        .px(px(6.))
        .rounded(px(RADIUS_MD))
        .tw_text_xs()
        // Its text's color in the chevron, and the hint in a tooltip of the whole line.
        .content(move |color| {
            let [title_at, description_at, badge_at] = selectors;
            div()
                .id(hinted)
                .flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .items_center()
                .gap_1()
                .child(anim::chevron(
                    "chevron",
                    Turn::Quarter,
                    open,
                    14.,
                    color,
                    Tween::TRANSITION.lasting(200),
                ))
                .child(
                    div()
                        .debug_selector(move || title_at)
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .when(!description.is_empty(), |b| {
                    b.child(
                        div()
                            .debug_selector(move || description_at)
                            .min_w_0()
                            .flex_shrink(2.)
                            .truncate()
                            .text_color(SUBTLE_ON_GRAY())
                            .child(description),
                    )
                })
                .when_some(badge, |b, badge| {
                    b.child(
                        div()
                            .debug_selector(move || badge_at)
                            .ml_auto()
                            .flex_none()
                            .px(px(6.))
                            .rounded(px(RADIUS_MD))
                            .bg(SECONDARY())
                            .text_size(px(11.))
                            .tabular_nums()
                            .text_color(rgb(COUNT_TEXT))
                            .child(badge),
                    )
                })
                .when(!hint.is_empty(), |b| b.tooltip(tooltip::text(hint)))
                .into_any_element()
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                this.press_sorted(SortList::Groups, &press, event.position);
                this.keep_from_drawer(cx);
            }),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if !this.sidebar.sort.swallows_click() {
                this.toggle_fold_group(&fold, cx)
            }
        }))
        .when_some(group.repo.clone(), |b, (machine, path)| {
            let title = group.title.clone();
            b.on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let menu = Menu::Repo {
                        machine: machine.clone(),
                        path: path.clone(),
                        title: title.clone(),
                    };
                    this.open_menu(menu, event.position, cx);
                }),
            )
        })
        .on_key_down(cx.listener(move |this, event, _, cx| this.sort_focused(event, &SortList::Groups, &sorted, cx)))
        .keyed(&stop(), act(cx, move |this, _, cx| this.toggle_fold_group(&by_key, cx)));
    let line = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .pt(px(ABOVE))
        .child(button)
        .children(launch_button(group, entries, live, look, state, cx));
    let Some((machine, path)) = group.repo.clone() else {
        return line.into_any_element();
    };
    let title = group.title.clone();
    touch::held(
        line,
        cx.listener(move |this, at: &Point<Pixels>, _, cx| {
            let menu = Menu::Repo {
                machine: machine.clone(),
                path: path.clone(),
                title: title.clone(),
            };
            this.open_menu(menu, *at, cx);
        }),
    )
    .into_any_element()
}

/// The 「＋」 of a category whose worktree to start in is on a working server that can start sessions now (gasho-web's
/// `launchAction`): its loader turns while the session it started is on its way.
fn launch_button(
    group: &Group,
    entries: &[WorktreeEntry],
    live: &Live,
    look: Look,
    state: &SidebarState,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let target = entries.iter().find(|e| Some(&e.key) == group.launch.as_ref())?;
    let machine = live
        .machines
        .list
        .iter()
        .find(|m| m.id == target.machine_id)
        .filter(|m| m.connected && m.can_launch)?;
    let default = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
    let what = i18n::text_with("sidebar-launch-in", [("group", group.title.as_str().into())]);
    let title = launch_title(machine, default, &what);
    let id = SharedString::from(format!("group-launch-{}", group.id));
    let launching = live.heading_launch.as_ref().is_some_and(|l| l.key == target.key);
    let mark = if launching {
        let spinner = anim::spinner(
            SharedString::from(format!("{id}-loader")),
            "loader-circle",
            16.,
            SUBTLE_FG(),
        );
        match look.over {
            Some(layer) => spinner.over(layer).into_any_element(),
            None => spinner.into_any_element(),
        }
    } else {
        icon("plus", 16., SUBTLE_FG())
            .group_hover_now(id.clone(), |icon| icon.text_color(FOREGROUND()))
            .into_any_element()
    };
    let (key, menu_key, by_key) = (target.key.clone(), target.key.clone(), target.key.clone());
    let stop = state.stops.stop_in(id.clone(), &state.list_scroll, cx);
    let has_menu = !launch_menu(machine).is_empty() || trial::launch_menu_action(machine, &target.key).is_some();
    Some(
        div()
            .debug_selector({
                let id = id.clone();
                move || id.to_string()
            })
            .id(id.clone())
            .hover_group(id)
            .flex_none()
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_MD))
            .cursor_pointer()
            .child(mark)
            .tooltip(tooltip::text(title))
            // Not a press of the heading, which would drag it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.launch_in(&key, None, None, cx)))
            .when(has_menu, |b| {
                let held = menu_key.clone();
                let b = b.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        this.open_menu(Menu::Launch(menu_key.clone()), event.position, cx);
                        cx.stop_propagation();
                    }),
                );
                touch::held(
                    b,
                    cx.listener(move |this, at: &Point<Pixels>, _, cx| {
                        this.open_menu(Menu::Launch(held.clone()), *at, cx);
                    }),
                )
            })
            .hover_colors(HoverColors::default().bg(alpha(SECONDARY(), 0), SECONDARY()))
            .keyed(
                &stop,
                act(cx, move |this, _, cx| this.launch_in(&by_key, None, None, cx)),
            )
            .into_any_element(),
    )
}

/// What the menu of a 「＋」 shows for `machine`, to start in the worktree `key` (gasho-web's `LaunchMenu`): its label,
/// and each agent with the accounts besides its default, then why an agent cannot start.
pub(in crate::ui) fn launch_menu_items(
    machine: &MachineInfo,
    key: &str,
) -> (Cow<'static, str>, Vec<LaunchItem>, Vec<String>) {
    let menu = launch_menu(machine);
    let with_accounts = menu.iter().any(|(_, _, accounts)| !accounts.is_empty());
    let mut items = Vec::new();
    let mut problems = Vec::new();
    for (agent, problem, accounts) in menu {
        items.push(LaunchItem {
            key: key.to_owned(),
            agent,
            account: None,
            label: agent_name(agent).into(),
            account_name: None,
            enabled: problem.is_none(),
        });
        items.extend(accounts.into_iter().map(|account| LaunchItem {
            key: key.to_owned(),
            agent,
            account: Some(account.id.clone()),
            label: agent_name(agent).into(),
            account_name: Some(super::super::accounts::account_choice_name(account).into()),
            enabled: true,
        }));
        problems.extend(problem);
    }
    let label = i18n::text(if with_accounts {
        "sidebar-launch-with-account"
    } else {
        "sidebar-launch-with-agent"
    });
    (label, items, problems)
}

/// An item of the menu of a 「＋」: the agent, and the account besides its default, it starts the session with.
pub(in crate::ui) struct LaunchItem {
    pub key: String,
    pub agent: &'static str,
    pub account: Option<String>,
    /// The agent's name.
    pub label: SharedString,
    /// The account's name, told after the agent's in the muted color.
    pub account_name: Option<SharedString>,
    pub enabled: bool,
}

impl Root {
    /// Starts a session at once in the worktree `key`, as a category's 「＋」 does (gasho-web's `launchIn`): with
    /// `agent`, or the default one where it can be used, and `account`, or the agent's default.
    pub(in crate::ui) fn launch_in(
        &mut self,
        key: &str,
        agent: Option<&'static str>,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.heading_launch.is_some() {
            return;
        }
        let entries = live.machines.list.worktrees();
        let Some(target) = entries.iter().find(|e| e.key == key) else {
            return;
        };
        let Some(machine) = live.machines.list.iter().find(|m| m.id == target.machine_id) else {
            return;
        };
        let default = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
        let agent = launch_agent(machine, agent, default);
        let launch = Launch {
            machine: machine.id.clone(),
            cwd: target.path.clone(),
            name: None,
            agent: Some(agent.to_owned()),
            account: launch_account(machine, agent, account.as_deref()),
            orchestration: None,
        };
        let key = target.key.clone();
        match live.send(&launch.message(&request_id, false, &live.machines)) {
            Ok(()) => {
                live.heading_launch = Some(Launching {
                    request_id,
                    key,
                    launch,
                })
            }
            Err(e) => self.open_failed_launch(launch, Some(e.to_string()), vec![], cx),
        }
        cx.notify();
    }

    /// The answer to the session a category's 「＋」 started, if `request_id` is its: the session opens; a folder to
    /// trust, or a failure, opens the launcher with it, as gasho-web's `openLaunch` does.
    pub(in crate::ui) fn heading_launched(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(Launching { launch, .. }) = live.heading_launch.take_if(|l| l.request_id == request_id) else {
            return;
        };
        match (&result.session_id, result.ok) {
            (Some(session_id), true) => {
                self.close_drawer(cx);
                if let Some(warning) = result.warning.clone() {
                    self.notice = Some(warning.into());
                }
                self.open_session(&launch.machine, session_id, cx);
            }
            _ if result.needs_trust => self.open_failed_launch(launch, None, result.trust_warnings.clone(), cx),
            _ => {
                let error = result
                    .error
                    .clone()
                    .unwrap_or_else(|| i18n::text("sidebar-launch-failed").into());
                self.open_failed_launch(launch, Some(error), vec![], cx)
            }
        }
    }

    /// The launcher, for `launch` that did not start: with `error`, or asking to trust its folder (`warnings`).
    pub(in crate::ui) fn open_failed_launch(
        &mut self,
        launch: Launch,
        error: Option<String>,
        warnings: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_launcher(&launch.machine, &launch.cwd, LaunchPlacement::Modal, cx);
        let Some(launcher) = self.launcher_mut() else {
            return;
        };
        launcher.agent = std::iter::once(CLAUDE)
            .chain(OTHER_AGENTS)
            .find(|&agent| launch.agent.as_deref() == Some(agent));
        launcher.account = launch.account.clone();
        match error {
            Some(error) => launcher.error = Some(error.into()),
            None => launcher.flow = LaunchFlow::NeedsTrust { launch, warnings },
        }
    }

    /// The dialog that takes the repository at `path` off `machine`, from its heading's menu (gasho-web's
    /// `UnregisterDialog`), with what the list keeps of it once it is, as the list is now.
    pub(in crate::ui) fn open_repo_unregister(
        &mut self,
        machine: &str,
        path: &str,
        title: &str,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(m) = live.machines.list.iter().find(|m| m.id == machine) else {
            return;
        };
        if unregister_problem(m, path).is_some() {
            return;
        }
        let plan = unregister_plan(&live.machines.list, live.machines.list.kept(), machine, path);
        let dialog = RepoUnregister {
            machine: machine.to_owned(),
            machine_name: m.name.clone(),
            path: path.to_owned(),
            title: title.to_owned(),
            plan,
            busy: None,
            error: None,
        };
        self.open_dialog(Dialog::RepoUnregister(dialog), cx);
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(in crate::ui) mod tests {
    use std::cell::Cell;
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use gasho_gpui::state::{CLAUDE, CODEX, CommandResult};
    use gasho_gpui::{worktree, ws};
    use serde_json::{Value, json};

    use super::super::super::dialogs::{Dialog, OpenMenu};
    use super::super::super::tests::root_for_test;
    use super::super::super::{FOLDER, Route, Screen};
    use super::*;

    /// The working server m1 that registers /app, its main worktree, with a session in it (s2) and one in /app-wt
    /// (s1, used last), and /app-old without one; Codex and a second account of Claude Code can be picked there.
    pub(in crate::ui) fn machine() -> MachineInfo {
        let session = |id: &str, path: &str, branch: &str, last: f64| {
            json!({"sessionId": id, "managed": true, "cwd": path, "status": "idle", "lastActivityAt": last,
                "worktree": {"path": path, "repo": "/app", "branch": branch}})
        };
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true, "canLaunch": true, "canPickAccount": true,
            "agents": {"codex": {"canLaunch": true, "status": "available"}},
            "accounts": {"claude": {"accounts": [
                {"id": "home", "status": "available", "default": true},
                {"id": "a1", "status": "available", "default": false, "email": "work@example.com"}
            ]}},
            "sessions": [session("s1", "/app-wt", "wt", 2.), session("s2", "/app", "main", 1.)],
            "repos": [{"path": "/app", "worktrees": [
                {"path": "/app", "branch": "main"}, {"path": "/app-wt", "branch": "wt"}, {"path": "/app-old", "branch": "old"}
            ]}]
        }))
        .unwrap()
    }

    pub(in crate::ui) fn live(root: &mut Root) -> &mut Live {
        match &mut root.screen {
            Screen::Connected(live) => live,
            _ => panic!("expected connected screen"),
        }
    }

    /// A gasho-hub `root` is connected to, which hands over the commands of `kind` it is sent.
    pub(in crate::ui) fn connect(
        root: &mut Root,
        kind: &'static str,
        cx: &mut Context<Root>,
    ) -> impl Fn() -> Option<Value> + use<> {
        connect_to(root, vec![kind], cx)
    }

    /// The text the stand-in gasho-hub of [`connect_to`] takes for a mark, not for a command.
    const MARK: &str = "test.mark";

    /// What came to the stand-in gasho-hub of [`connect_to`].
    enum Came {
        Wire(Value),
        /// The mark of this number: all the app sent before it has come.
        Mark(u64),
    }

    /// A gasho-hub `root` is connected to, which hands over the commands of the `kinds` it is sent, in the order sent;
    /// and none once all that was sent has come. It knows that by a mark sent behind the commands, on the same
    /// connection, so that it does not wait to see that nothing more comes (4rtofl/Gasho.GPUI#1079). Where no mark can
    /// be sent (no connection), it waits.
    pub(in crate::ui) fn connect_to(
        root: &mut Root,
        kinds: Vec<&'static str>,
        cx: &mut Context<Root>,
    ) -> impl Fn() -> Option<Value> + use<> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(message) = socket.read() {
                let Ok(wire) = serde_json::from_str::<Value>(message.to_text().unwrap_or_default()) else {
                    continue;
                };
                let kind = wire["type"].as_str().unwrap_or_default();
                let came = if kind == MARK {
                    Came::Mark(wire["n"].as_u64().unwrap_or_default())
                } else if kinds.contains(&kind) {
                    Came::Wire(wire)
                } else {
                    continue;
                };
                if sent_tx.send(came).is_err() {
                    break;
                }
            }
        });
        let live = live(root);
        let (connected_tx, connected_rx) = mpsc::channel();
        let client = ws::Client::start(
            &format!("http://{addr}"),
            &live.connected.device,
            ws::Options::default(),
            move |event| {
                if event == ws::Event::Connected {
                    let _ = connected_tx.send(());
                }
            },
        )
        .unwrap();
        connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let mark = client.marker();
        live.ws = Some((client, cx.spawn(async |_, _| {})));
        let marks = Cell::new(0);
        move || {
            let n = marks.get() + 1;
            marks.set(n);
            // A mark that is not sent, or is lost with its connection, does not come: none after the wait, as before.
            mark(&json!({"type": MARK, "n": n}).to_string());
            let until = Instant::now() + Duration::from_millis(1500);
            loop {
                match sent_rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                    Ok(Came::Wire(wire)) => return Some(wire),
                    Ok(Came::Mark(came)) if came == n => return None,
                    // The mark of an earlier call, which a command came before.
                    Ok(Came::Mark(_)) => {}
                    Err(_) => return None,
                }
            }
        }
    }

    fn answered(root: &mut Root, wire: &Value, result: CommandResult, cx: &mut Context<Root>) {
        root.heading_launched(wire["requestId"].as_str().unwrap(), &result, cx);
    }

    #[test]
    fn the_plus_starts_one_session_at_a_time_and_opens_the_one_it_started() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "session.launch", cx);
            let key = worktree::key("m1", "/app");
            root.launch_in(&key, None, None, cx);
            let wire = sent().expect("session.launch");
            assert_eq!(
                (&wire["machine"], &wire["cwd"], wire.get("agent"), wire.get("account")),
                (&json!("m1"), &json!("/app"), None, None),
                "the default agent, Claude Code, with its default account"
            );
            root.launch_in(&key, Some(CODEX), None, cx);
            assert_eq!(sent(), None, "one at a time, as gasho-web's");

            answered(
                root,
                &wire,
                CommandResult {
                    ok: true,
                    session_id: Some("new".into()),
                    ..CommandResult::default()
                },
                cx,
            );
            assert!(live(root).heading_launch.is_none());
            assert!(matches!(&live(root).route, Route::Session { machine, session_id } if machine == "m1" && session_id == "new"));
        });
    }

    #[test]
    fn the_tabs_plus_has_the_same_menu_and_starts_in_the_open_worktree_with_what_was_picked() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "session.launch", cx);
            let key = worktree::key("m1", "/app-wt");
            root.open_menu(Menu::TabLaunch(key.clone()), gpui::point(px(10.), px(10.)), cx);
            assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::TabLaunch(k), .. }) if *k == key));
            assert_eq!(
                launch_menu_items(&machine(), &key)
                    .1
                    .iter()
                    .map(|i| (i.agent, i.account.clone()))
                    .collect::<Vec<_>>(),
                [(CLAUDE, None), (CLAUDE, Some("a1".into())), (CODEX, None)]
            );

            root.launch_in_worktree_as(Some(CODEX), None, cx);
            let wire = sent().expect("session.launch");
            assert_eq!(
                (&wire["cwd"], &wire["agent"], wire.get("account")),
                (&json!("/app-wt"), &json!("codex"), None)
            );
            live(root).tab_launch = None;
            root.launch_in_worktree_as(Some(CLAUDE), Some("a1".into()), cx);
            let wire = sent().expect("session.launch");
            assert_eq!(
                (wire.get("agent"), &wire["account"]),
                (None, &json!("a1")),
                "Claude Code, with a1"
            );
            // A click, with no pick: the default agent, as before.
            live(root).tab_launch = None;
            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            assert_eq!((wire.get("agent"), wire.get("account")), (None, None));
        });
    }

    #[test]
    fn a_session_the_plus_could_not_start_opens_the_launcher_with_why_or_with_its_folder_to_trust() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "session.launch", cx);
            let key = worktree::key("m1", "/app");
            root.launch_in(&key, None, Some("a1".into()), cx);
            let wire = sent().expect("session.launch");
            assert_eq!(wire["account"], "a1");
            let failed = CommandResult {
                ok: false,
                error: Some("起動できない理由".into()),
                ..CommandResult::default()
            };
            answered(root, &wire, failed, cx);
            let launcher = live(root).launcher.as_ref().expect("the launcher opens");
            assert_eq!(launcher.error.as_deref(), Some("起動できない理由"));
            assert_eq!(
                (launcher.agent, launcher.account.as_deref()),
                (Some(CLAUDE), Some("a1"))
            );
            assert_eq!(root.value(FOLDER, cx), "/app");

            live(root).launcher = None;
            root.launch_in(&key, Some(CODEX), None, cx);
            let wire = sent().expect("session.launch");
            assert_eq!(wire["agent"], "codex");
            let trust = CommandResult {
                ok: false,
                needs_trust: true,
                trust_warnings: vec!["hooks".into()],
                ..CommandResult::default()
            };
            answered(root, &wire, trust, cx);
            let launcher = live(root).launcher.as_ref().expect("the launcher opens");
            assert_eq!(launcher.agent, Some(CODEX));
            assert!(matches!(&launcher.flow, LaunchFlow::NeedsTrust { launch, warnings }
                if launch.cwd == "/app" && warnings == &["hooks".to_owned()]));
        });
    }

    /// The answer gasho-hub gives to the `session.launch` sent as `wire`, as it comes over the socket.
    fn tab_answered(root: &mut Root, wire: &Value, result: Value, cx: &mut Context<Root>) {
        root.ws_event(
            super::super::super::tests::hub_event(json!({
                "type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result
            })),
            cx,
        );
    }

    // gasho-web's `useWorktreeLaunch`: the tabs' 「＋」 starts the default agent where the working server can start it,
    // and Claude Code where it cannot; asked to trust the folder, the launcher asks it, with Claude Code's warnings and
    // the agent and account it was to start; started with a warning, the session opens and the warning is told.
    #[test]
    fn the_tabs_plus_starts_the_default_agent_asks_to_trust_and_tells_the_warning() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            let mut without_codex = machine();
            without_codex.agents.clear();
            live(root).machines.list = vec![without_codex].into();
            live(root).machines.server = Some(serde_json::from_value(json!({"defaultAgent": "codex"})).unwrap());
            let sent = connect(root, "session.launch", cx);
            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            assert_eq!(wire.get("agent"), None, "Codex cannot start there: Claude Code");
            live(root).tab_launch = None;

            live(root).machines.list = vec![machine()].into();
            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            assert_eq!((&wire["cwd"], &wire["agent"]), (&json!("/app-wt"), &json!("codex")));

            tab_answered(
                root,
                &wire,
                json!({"ok": false, "needsTrust": true, "trustWarnings": ["hooks"]}),
                cx,
            );
            assert!(live(root).tab_launch.is_none());
            let launcher = live(root).launcher.as_ref().expect("the launcher asks to trust the folder");
            assert_eq!((launcher.agent, launcher.error.as_ref()), (Some(CODEX), None));
            assert!(matches!(&launcher.flow, LaunchFlow::NeedsTrust { launch, warnings }
                if launch.cwd == "/app-wt" && launch.agent.as_deref() == Some(CODEX) && warnings == &["hooks".to_owned()]));
            live(root).launcher = None;

            root.launch_in_worktree_as(Some(CLAUDE), Some("a1".into()), cx);
            let wire = sent().expect("session.launch");
            tab_answered(
                root,
                &wire,
                json!({"ok": true, "sessionId": "s2", "warning": "既定のモデルを使えません"}),
                cx,
            );
            assert!(matches!(&live(root).route, Route::Session { session_id, .. } if session_id == "s2"));
            assert_eq!(root.notice.as_deref(), Some("既定のモデルを使えません"));
        });
    }

    fn opened(root: &mut Root, id: &str) -> bool {
        matches!(&live(root).route, Route::Session { session_id, .. } if session_id == id)
    }

    // The parent's 「「＋」で起動中に別ページへ移ると勝手に遷移せず」 (gasho-web's `beginWorktreeLaunch` and
    // `endWorktreeLaunch`, 4rtofl/Gasho.Epic#885): once another page opens, the launch is dropped. The "+" no longer
    // spins, the session it starts does not open, and why it could not start is not told.
    #[test]
    fn the_tabs_plus_leaves_alone_the_page_opened_while_it_starts_a_session() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "session.launch", cx);
            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            root.go(Route::Home, cx);
            assert!(live(root).tab_launch.is_none(), "dropped: the + no longer spins");
            tab_answered(root, &wire, json!({"ok": true, "sessionId": "s3"}), cx);
            assert_eq!(live(root).route, Route::Home);

            root.open_session("m1", "s1", cx);
            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            root.open_session("m1", "s2", cx);
            tab_answered(root, &wire, json!({"ok": false, "error": "起動できない理由"}), cx);
            assert!(opened(root, "s2"));
            assert_eq!(live(root).tab_launch_error, None);
            assert!(
                !(root.notice.as_ref()).is_some_and(|n| n.contains("起動できない理由")),
                "{:?}",
                root.notice
            );
        });
    }

    // The parent's 「タブを閉じた場合は起動したセッションが開き、失敗時は上部通知が出る」 (gasho-web's
    // `leaveRemovedSession`): the page shown in place of the session removed takes the launch over, and the session it
    // starts opens there; the tabs it was begun in gone, why it could not start is told at the top of the screen.
    #[test]
    fn the_page_shown_in_place_of_the_tab_closed_takes_the_plus_s_launch_over() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "session.launch", cx);
            let worktree = Route::Worktree {
                machine: "m1".into(),
                path: "/app-wt".into(),
            };
            // s1, the only session of /app-wt, removed at once by its "×": the worktree shows in its place, as the list
            // no longer has it.
            let close = |root: &mut Root, request: &str, cx: &mut Context<Root>| {
                let mut m = machine();
                m.sessions.retain(|s| s.session_id != "s1");
                live(root).machines.list = vec![m].into();
                live(root).removing.push(crate::ui::dialogs::Removal {
                    request_id: request.into(),
                    machine: "m1".into(),
                    session_id: "s1".into(),
                    label: "s1".into(),
                    after: worktree.clone(),
                    asked: false,
                });
                root.ws_event(
                    super::super::super::tests::hub_event(json!({
                        "type": "command.result", "requestId": request, "machine": "m1", "result": {"ok": true}
                    })),
                    cx,
                );
            };

            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            close(root, "rm1", cx);
            assert_eq!(live(root).route, worktree);
            assert!(live(root).tab_launch.is_some(), "taken over: the + spins there");
            tab_answered(root, &wire, json!({"ok": true, "sessionId": "s3"}), cx);
            assert!(opened(root, "s3"));

            live(root).machines.list = vec![machine()].into();
            root.open_session("m1", "s1", cx);
            root.launch_in_worktree(cx);
            let wire = sent().expect("session.launch");
            close(root, "rm2", cx);
            tab_answered(root, &wire, json!({"ok": false, "error": "起動できない理由"}), cx);
            assert_eq!(live(root).route, worktree);
            assert_eq!(live(root).tab_launch_error, None);
            assert_eq!(
                root.notice.as_deref(),
                Some("「wt」の新しいセッション：起動できない理由")
            );
        });
    }

    #[test]
    fn the_plus_s_menu_offers_each_agent_and_the_accounts_besides_its_default() {
        let (label, items, problems) = launch_menu_items(&machine(), "k");
        assert_eq!(label, "エージェントとアカウントを選んで起動");
        let shown: Vec<_> = items
            .iter()
            .map(|i| {
                (
                    i.label.as_ref(),
                    i.account_name.as_deref(),
                    i.agent,
                    i.account.as_deref(),
                    i.enabled,
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("Claude Code", None, CLAUDE, None, true),
                ("Claude Code", Some("work@example.com"), CLAUDE, Some("a1"), true),
                ("Codex", None, CODEX, None, true),
            ]
        );
        assert!(problems.is_empty());
    }

    // 「使えるアカウントが API 接続 1 件だけのとき、…選べ」 and 「API 接続が `<名前> · <モデル名>` と出る」: gasho-web's
    // `LaunchMenu` names an API connection by `accountChoiceName`, and offers it even alone.
    #[test]
    fn the_plus_s_menu_names_an_api_connection_with_its_model_and_offers_it_alone() {
        let with = |accounts: Value| -> MachineInfo {
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "canLaunch": true, "canPickAccount": true,
                "accounts": {"claude": {"accounts": accounts}}
            }))
            .unwrap()
        };
        let api =
            json!({"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}});
        let shown = |machine: &MachineInfo| -> Vec<(Option<String>, Option<String>)> {
            launch_menu_items(machine, "k")
                .1
                .iter()
                .map(|i| (i.account.clone(), i.account_name.as_ref().map(ToString::to_string)))
                .collect()
        };
        let both = with(json!([{"id": "home", "status": "available", "default": true}, api]));
        assert_eq!(
            shown(&both),
            [(None, None), (Some("q1".into()), Some("社内 · qwen3".into()))]
        );
        let alone = with(json!([{"id": "home", "status": "loginRequired", "default": true}, api]));
        assert_eq!(launch_menu_items(&alone, "k").0, "エージェントとアカウントを選んで起動");
        assert_eq!(
            shown(&alone),
            [(None, None), (Some("q1".into()), Some("社内 · qwen3".into()))]
        );
    }

    #[test]
    fn taking_a_repository_off_tells_what_stays_and_stays_open_until_the_working_server_answers() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(&mut app, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let sent = connect(root, "repo.unregister", cx);
            root.open_repo_unregister("m1", "/app", "app", cx);
            let Some(Dialog::RepoUnregister(d)) = &live(root).dialog else {
                panic!("the dialog opens");
            };
            let plan = (d.plan.staying, d.plan.sessions, d.plan.leaving);
            assert_eq!(
                plan,
                (2, 2, 1),
                "/app and /app-wt stay with their sessions, /app-old leaves"
            );

            root.unregister_from_heading(cx);
            let wire = sent().expect("repo.unregister");
            assert_eq!((&wire["machine"], &wire["path"]), (&json!("m1"), &json!("/app")));
            let request_id = wire["requestId"].as_str().unwrap().to_owned();
            assert!(live(root).dialog.as_ref().is_some_and(Dialog::busy));
            let failed = CommandResult {
                ok: false,
                error: Some("外せない理由".into()),
                ..CommandResult::default()
            };
            root.dialog_result(&request_id, &failed, cx);
            let Some(Dialog::RepoUnregister(d)) = &live(root).dialog else {
                panic!("it stays open");
            };
            assert_eq!(d.error.as_deref(), Some("外せない理由"));

            root.unregister_from_heading(cx);
            let wire = sent().expect("repo.unregister");
            let ok = CommandResult {
                ok: true,
                ..CommandResult::default()
            };
            root.dialog_result(wire["requestId"].as_str().unwrap(), &ok, cx);
            assert!(live(root).dialog.is_none());

            // Offline, it does not open.
            live(root).machines.list = vec![MachineInfo {
                connected: false,
                ..machine()
            }]
            .into();
            root.open_repo_unregister("m1", "/app", "app", cx);
            assert!(live(root).dialog.is_none());
        });
    }
}

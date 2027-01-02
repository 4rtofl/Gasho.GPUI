// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions in the categories of a plugin, in place of the worktrees, in Gasho Canary's sidebar
//! (4rtofl/Gasho.GPUI#845), as gasho-web's `categorySection` and `sessionRow` (`App.tsx`): the title 「セッション」 with
//! what starts a session and what registers a repository, the categories' headings, which fold, and a row for each
//! session with what its tab has. Folded, a category still shows the session open. The categories and the sessions of each
//! are dragged into another order as the worktrees are; a session is dragged into another category too, where the plugin
//! takes it. What it lists is in `ui/plugin_view/list.rs`.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::SessionRef;
use gasho_gpui::session_list::{Category, Listed, Mode};
use gasho_gpui::state::{MachineInfo, SessionInfo, SessionStatus, display_name};
use gasho_gpui::worktree::{self, grouping::Group};
use gpui::{
    AnyElement, App, Context, Div, HoverListenerMode, MouseButton, MouseDownEvent, Pixels, Point, SharedString, div,
    prelude::*, px,
};

use super::super::accounts::account_name;
use super::super::anim;
use super::super::dialogs::Menu;
use super::super::focus_ring::FocusRingExt;
use super::super::icons::icon;
use super::super::plugin_view::list::{Shown, open_session_key};
use super::super::session_tabs::{Unread, agent_mark, other_account, session_status_dot};
use super::super::sortable::previewed;
use super::super::tab_stops::{BUTTON_KEYS, KeyedExt, act};
use super::super::theme::{
    FOREGROUND, MUTED_FG, RADIUS_LG, SKY_400, SUBTLE_FG, StatusDot, rgb, selected_fg, selected_subtle_fg, status_dot,
};
use super::super::{LaunchPlacement, Live, Root, Route, Screen, tooltip, touch, trial};
use super::sorting::{GroupDrop, SortList, group_drop, heading_id, items_by_group, with_rows};
use super::{
    FAILED, Look, SidebarLook, count, heading, item_row, lit_icon, row_count, section_button, slot, sortable,
    title_bar, title_frame,
};

/// The sessions of `category` that show: folded, the one open alone (where the person is).
fn rows_of<'a>(shown: &Shown, category: &'a Category, open: Option<&str>) -> Vec<&'a Listed> {
    let folded = shown.folds(category);
    (category.sessions.iter())
        .filter(|s| !folded || open == Some(s.key.as_str()))
        .collect()
}

/// The keys of the rows of each category, as they show while nothing is dragged.
fn keys_of(shown: &Shown, open: Option<&str>) -> Vec<(String, Vec<String>)> {
    (shown.categories.iter())
        .map(|c| {
            let rows = rows_of(shown, c, open);
            (c.id.clone(), rows.into_iter().map(|s| s.key.clone()).collect())
        })
        .collect()
}

/// The categories with their rows, those dragged in the order `order` gives them, and a number that changes as what is
/// laid out does.
fn dragged<'a, 'o>(
    shown: &'a Shown,
    open: Option<&str>,
    order: impl Fn(&SortList) -> Option<&'o [String]>,
) -> (Vec<(&'a Category, Vec<&'a Listed>)>, u64) {
    let mut keys = keys_of(shown, open);
    for (id, keys) in &mut keys {
        if let Some(preview) = order(&SortList::Rows(id.clone())) {
            *keys = previewed(keys, preview);
        }
    }
    if let Some(preview) = order(&SortList::Moving) {
        keys = items_by_group(&previewed(&moving_ids(&keys), preview), |key| home(&keys, key));
    }
    if let Some(preview) = order(&SortList::Groups) {
        let ids: Vec<String> = keys.iter().map(|(id, _)| id.clone()).collect();
        keys = worktree::arrange_by(keys, &previewed(&ids, preview), |(id, _)| id);
    }
    let sessions: HashMap<&str, &Listed> = (shown.categories.iter())
        .flat_map(|c| c.sessions.iter().map(|s| (s.key.as_str(), s)))
        .collect();
    let mut hasher = DefaultHasher::new();
    let groups = (keys.iter())
        .filter_map(|(id, keys)| {
            let category = shown.categories.iter().find(|c| c.id == *id)?;
            (id, shown.folds(category), keys).hash(&mut hasher);
            let rows = keys.iter().filter_map(|key| sessions.get(key.as_str()).copied());
            Some((category, rows.collect()))
        })
        .collect();
    (groups, hasher.finish())
}

/// The ids of the items of [`SortList::Moving`]: each heading, then its rows.
fn moving_ids(keys: &[(String, Vec<String>)]) -> Vec<String> {
    keys.iter()
        .flat_map(|(id, keys)| std::iter::once(heading_id(id)).chain(keys.iter().cloned()))
        .collect()
}

/// The category the row `key` is in.
fn home(keys: &[(String, Vec<String>)], key: &str) -> Option<String> {
    let of = keys.iter().find(|(_, keys)| keys.iter().any(|k| k == key));
    of.map(|(id, _)| id.clone())
}

/// The ids of the items of `list` while the plugin's list shows, or is on its way (none then).
pub(in crate::ui) fn sort_ids(root: &Root, list: &SortList, cx: &App) -> Option<Vec<String>> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    if matches!(root.session_list_mode(live, cx), Mode::Gasho { .. }) {
        return None;
    }
    let Some(shown) = root.session_list(live, cx) else {
        return Some(Vec::new());
    };
    let keys = keys_of(&shown, open_session_key(live).as_deref());
    Some(match list {
        SortList::Worktrees => Vec::new(),
        SortList::Groups => keys.into_iter().map(|(id, _)| id).collect(),
        SortList::Rows(id) => (keys.into_iter())
            .find(|(of, _)| of == id)
            .map_or_else(Vec::new, |(_, keys)| keys),
        SortList::Moving => moving_ids(&keys),
    })
}

/// Puts the items of `list`, one of the plugin's, in the order `next`.
pub(in crate::ui) fn reorder(root: &mut Root, list: &SortList, next: Vec<String>, cx: &mut Context<Root>) {
    match list {
        SortList::Worktrees => {}
        SortList::Groups => root.change_session_list(
            |prefs| prefs.categories = worktree::remember_order(next, &prefs.categories),
            cx,
        ),
        SortList::Rows(id) => keep_rows(root, id, next, cx),
        SortList::Moving => {
            let before = match &root.screen {
                Screen::Connected(live) => (root.session_list(live, cx))
                    .map(|shown| keys_of(&shown, open_session_key(live).as_deref()))
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            match group_drop(&before, &items_by_group(&next, |key| home(&before, key))) {
                Some(GroupDrop::Move { key, to, keys, .. }) => root.drop_session(&key, &to, keys, cx),
                Some(GroupDrop::Reorder { group, keys }) => keep_rows(root, &group, keys, cx),
                None => {}
            }
        }
    }
    cx.notify();
}

/// The sessions of the category `id` were dragged into the order `keys`.
fn keep_rows(root: &mut Root, id: &str, keys: Vec<String>, cx: &mut Context<Root>) {
    let current = sort_ids(root, &SortList::Groups, cx).unwrap_or_default();
    root.change_session_list(|prefs| with_rows(&mut prefs.sessions, id, keys, &current), cx);
}

/// Folds the category `id`, or unfolds it: whether the plugin's list shows.
pub(in crate::ui) fn toggle_fold(root: &mut Root, id: &str, cx: &mut Context<Root>) -> bool {
    let shows = sort_ids(root, &SortList::Groups, cx).is_some();
    if shows {
        root.change_session_list(|prefs| prefs.toggle(id), cx);
    }
    shows
}

/// The working server and the session under (`step` 1) or over (-1) the one open; the first or the last from elsewhere.
/// None past the ends. The outer: whether the plugin's list shows, or is on its way.
pub(in crate::ui) fn session_from(root: &Root, live: &Live, step: isize, cx: &App) -> Option<Option<(String, String)>> {
    if matches!(root.session_list_mode(live, cx), Mode::Gasho { .. }) {
        return None;
    }
    let Some(shown) = root.session_list(live, cx) else {
        return Some(None);
    };
    let open = open_session_key(live);
    let rows: Vec<&Listed> = (shown.categories.iter())
        .flat_map(|c| rows_of(&shown, c, open.as_deref()))
        .collect();
    let at = open.and_then(|open| rows.iter().position(|s| s.key == open));
    let next = match at {
        Some(at) => at.checked_add_signed(step).and_then(|i| rows.get(i)),
        None if step > 0 => rows.first(),
        None => rows.last(),
    };
    Some(next.map(|s| (s.session.machine.clone(), s.session.session_id.clone())))
}

/// Where the page of a session goes once it is removed, while the plugin's list shows: to the session after it in its
/// category, else to the one before it, else to its worktree (gasho-web's `rowAfterRemoval`).
pub(in crate::ui) fn route_after_removal(root: &Root, machine: &str, session_id: &str, cx: &App) -> Option<Route> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    let shown = root.session_list(live, cx)?;
    let key = worktree::key(machine, session_id);
    let next = shown.categories.iter().find_map(|c| {
        let at = c.sessions.iter().position(|s| s.key == key)?;
        c.sessions.get(at + 1).or_else(|| c.sessions.get(at.checked_sub(1)?))
    });
    if let Some(next) = next {
        return Some(Route::Session {
            machine: next.session.machine.clone(),
            session_id: next.session.session_id.clone(),
        });
    }
    let (_, session) = live.machines.session(machine, session_id)?;
    Some(Route::Worktree {
        machine: machine.to_owned(),
        path: (session.worktree.as_ref()).map_or_else(|| session.cwd.clone(), |w| w.path.clone()),
    })
}

/// The id of the row of the page open: none (the outer) of a page that is no session's nor worktree's, and while the
/// worktrees are listed.
pub(in crate::ui) fn active_id(root: &Root, live: &Live, cx: &App) -> Option<SharedString> {
    if matches!(root.session_list_mode(live, cx), Mode::Gasho { .. }) {
        return None;
    }
    match &live.route {
        Route::Session { .. } => Some(row_id(&open_session_key(live)?)),
        Route::Worktree { .. } | Route::PluginTab { .. } => Some(SharedString::default()),
        _ => None,
    }
}

fn row_id(key: &str) -> SharedString {
    format!("session-{key}").into()
}

/// The list's title, with the buttons beside it, and why the session dropped last could not be put in its category.
pub(in crate::ui) fn title(root: &Root, live: &Live, look: &SidebarLook, cx: &Context<Root>) -> Option<AnyElement> {
    if matches!(root.session_list_mode(live, cx), Mode::Gasho { .. }) {
        return None;
    }
    let state = root.sidebar_view.read(cx);
    let ordered = root.session_list(live, cx).is_some_and(|shown| shown.prefs.has_order());
    let button = |id: &'static str, name: &'static str, label: &'static str| {
        section_button(id, name, false, false)
            .debug_selector(move || id.into())
            .tooltip(tooltip::text(i18n::text(label)))
    };
    let stop = |id: &'static str| state.stops.stop(id, cx);
    let error = state.move_error.as_ref().map(|(text, _)| text.clone());
    if look.collapsed {
        // Under the line, what starts a session has a row of its own.
        let launch = item_row(look, "session-launch", Some(i18n::text("home-new-session").into()))
            .content(lit_icon("plus", false))
            .on_click(cx.listener(|this, _, _, cx| this.launch_from_list(cx)))
            .keyed(
                &stop("session-launch"),
                act(cx, |this, _, cx| this.launch_from_list(cx)),
            );
        let frame = div().flex().flex_col().child(title_frame(None, None, None));
        return Some(frame.child(launch).into_any_element());
    }
    let launch = button("session-launch", "plus", "home-new-session")
        .on_click(cx.listener(|this, _, _, cx| this.launch_from_list(cx)))
        .keyed(
            &stop("session-launch"),
            act(cx, |this, _, cx| this.launch_from_list(cx)),
        );
    let heading = title_bar(i18n::text("common-session").into())
        .child(trial::repo_button(root, live, 1 + usize::from(ordered), cx))
        .when(ordered, |b| {
            b.child(
                button("order-reset", "list-restart", "sidebar-order-reset")
                    .on_click(cx.listener(|this, _, _, cx| this.reset_session_list(cx)))
                    .keyed(&stop("order-reset"), act(cx, |this, _, cx| this.reset_session_list(cx))),
            )
        })
        .child(launch);
    Some(title_frame(Some(heading), None, error))
}

impl Root {
    /// The 「＋」 beside the title: the dialog that starts a session, over the page.
    fn launch_from_list(&mut self, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.new_session(LaunchPlacement::Modal, cx);
    }

    /// A session's row pressed.
    fn pick_session(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.open_session(machine, session_id, cx);
    }
}

/// The categories and their sessions; nothing while they are on their way.
pub(in crate::ui) fn rows(
    root: &Root,
    live: &Live,
    active: &str,
    sidebar_look: &SidebarLook,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if matches!(root.session_list_mode(live, cx), Mode::Gasho { .. }) {
        return None;
    }
    let state = root.sidebar_view.read(cx);
    let body = div().id("sidebar-rows").flex().flex_col().gap(px(2.));
    let Some(shown) = root.session_list(live, cx) else {
        return Some(body.into_any_element());
    };
    let active = active.strip_prefix("session-");
    let look = Look {
        active: false,
        collapsed: sidebar_look.collapsed,
        labels: sidebar_look.labels,
        row: sidebar_look,
        over: (!root.sidebar.narrow).then_some(&root.parts.sidebar_motion),
        lit: false,
    };
    let unread = Unread::of(&live.machines);
    let marks = live.machines.shows_agents();
    let movable = shown.movable();
    let open = open_session_key(live);
    let (groups, generation) = dragged(&shown, open.as_deref(), |list| state.sort.order(list));
    state.reveal.open_row.set(None);
    let row = |listed: &Listed, sorted: Option<SortList>, look: Look| -> Option<AnyElement> {
        let (machine, session) = (live.machines).session(&listed.session.machine, &listed.session.session_id)?;
        let look = look.raised(
            sorted.as_ref().is_some_and(|list| state.sort.raised(list, &listed.key)),
            state.sort.dragging(),
        );
        let look = Look {
            active: active == Some(listed.key.as_str()),
            ..look
        };
        let row = session_row(machine, session, listed, look, &unread, marks, cx);
        let row = if open.as_deref() == Some(listed.key.as_str()) {
            state.reveal.at_open_row(row)
        } else {
            row
        };
        let stop = state.stops.stop_in(row_id(&listed.key), &state.list_scroll, cx);
        let to = listed.session.clone();
        let held = listed.session.clone();
        let row = div()
            .flex_none()
            .flex()
            .flex_col()
            .rounded(px(RADIUS_LG))
            .child(stop.holder(
                BUTTON_KEYS,
                act(cx, move |this, _, cx| {
                    this.pick_session(&to.machine, &to.session_id, cx)
                }),
            ))
            .child(row);
        let row = touch::held(
            row.relative(),
            cx.listener(move |this, at: &Point<Pixels>, _, cx| this.open_menu(menu_of(&held), *at, cx)),
        )
        .focus_ring(Some(&stop.focus));
        Some(match sorted {
            Some(sorted) => sortable(
                state,
                sorted,
                listed.key.clone(),
                generation,
                true,
                div().child(row),
                cx,
            ),
            None => row.into_any_element(),
        })
    };
    let groups: Vec<AnyElement> = (groups.into_iter().enumerate())
        .map(|(i, (category, rows))| {
            let id = category.id.clone();
            let folded = shown.folds(category);
            let sorted = if movable {
                Some(SortList::Moving)
            } else {
                (!folded && rows.len() > 1).then(|| SortList::Rows(id.clone()))
            };
            let look = look.raised(state.sort.raised(&SortList::Groups, &id), state.sort.dragging());
            let group = heading_of(live, category, folded);
            let heading = heading::render(&group, i == 0, live.machines.list.worktrees(), live, look, state, cx);
            // Its place among the rows counts where they are dragged past it.
            let heading = if movable {
                (state.sort)
                    .item(SortList::Moving, heading_id(&id), generation, heading)
                    .into_any_element()
            } else {
                heading
            };
            let under = Look { lit: false, ..look };
            let body: Div = div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(heading)
                .children(rows.into_iter().filter_map(|listed| row(listed, sorted.clone(), under)));
            sortable(state, SortList::Groups, id, generation, false, body, cx)
        })
        .collect();
    Some(
        body.hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            // With the pointer over it, the sessions keep their order ([`Root::sorting_frame`]).
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if this.sidebar_view.read(cx).over_list != *over {
                    this.sidebar_view.as_mut(cx).over_list = *over;
                }
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.update_sidebar(cx, |sidebar| sidebar.focused = None)))
            .children(touch::across("sidebar-across"))
            .children(groups)
            .child(state.reveal.open_in_view(open.as_deref(), &state.list_scroll))
            .into_any_element(),
    )
}

/// What the heading of `category` is drawn from: folded, it tells how many of its sessions wait for an answer.
fn heading_of(live: &Live, category: &Category, folded: bool) -> Group {
    let waits = |listed: &&Listed| {
        (live.machines)
            .session(&listed.session.machine, &listed.session.session_id)
            .is_some_and(|(m, s)| m.connected && s.status == SessionStatus::Waiting)
    };
    Group {
        id: category.id.clone(),
        title: category.title.clone(),
        description: category.subtitle.clone().unwrap_or_default(),
        hint: category.tooltip.clone().unwrap_or_default(),
        launch: category.launch.clone(),
        repo: None,
        folded,
        waiting: category.sessions.iter().filter(waits).count(),
        rows: Vec::new(),
    }
}

/// What a right click, or a long press, on the row of `session` opens.
fn menu_of(session: &SessionRef) -> Menu {
    Menu::Session {
        machine: session.machine.clone(),
        session_id: session.session_id.clone(),
    }
}

/// The row of `session`: its dot, its name over the line the plugin's list has for it, its agent, its account and what it
/// runs in the background, and whether it is offline, waits for an answer or was stopped by an error.
fn session_row(
    machine: &MachineInfo,
    session: &SessionInfo,
    listed: &Listed,
    look: Look,
    unread: &Unread,
    marks: bool,
    cx: &Context<Root>,
) -> AnyElement {
    let id = &session.session_id;
    let name = display_name(session);
    let description = listed.description.clone();
    let tip = look.collapsed.then(|| match &description {
        Some(description) => i18n::in_a_row([&name, description]),
        None => name.clone(),
    });
    let background = if machine.connected { session.background.len() } else { 0 };
    let account = other_account(machine, session).map(account_name);
    let agent = marks.then(|| agent_mark("agent", session.agent())).flatten();
    let dot = session_status_dot(machine, session, unread);
    let badge = if !machine.connected {
        Some(count(i18n::text("common-offline")))
    } else if session.status == SessionStatus::Waiting {
        let selector = format!("session-waits-{id}");
        let waits = div().flex_none().debug_selector(move || selector);
        Some(
            waits
                .child(count(i18n::text("sidebar-worktree-waiting")))
                .into_any_element(),
        )
    } else if dot == StatusDot::Failed {
        let selector = format!("session-failed-{id}");
        let failed = div().flex_none().debug_selector(move || selector);
        Some(failed.child(row_count(i18n::text(FAILED))).into_any_element())
    } else {
        None
    };
    let spinner = anim::spinner(
        SharedString::from(format!("session-background-{}", listed.key)),
        "loader-circle",
        12.,
        rgb(SKY_400),
    );
    let marked = agent.is_some() || account.is_some() || background > 0;
    let mark = div()
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .children(agent)
        .children(account.map(|account| {
            div()
                .id("account")
                .flex_none()
                .child(icon("circle-user-round", 14., MUTED_FG()))
                .tooltip(tooltip::text(i18n::text_with(
                    "tabs-account",
                    [("account", account.into())],
                )))
        }))
        .when(background > 0, |b| {
            b.child(
                div()
                    .id("background")
                    .flex_none()
                    .child(match look.over {
                        Some(layer) => spinner.over(layer).into_any_element(),
                        None => spinner.into_any_element(),
                    })
                    .tooltip(tooltip::text(i18n::text_with(
                        "tabs-background",
                        [("count", i18n::plain(background))],
                    ))),
            )
        });
    let (open, menu) = (listed.session.clone(), listed.session.clone());
    item_row(look.row, row_id(&listed.key), tip.map(Into::into))
        .selector(format!("session-row-{id}"))
        .lit(look.lit)
        .when(description.is_some(), |b| b.py_1().min_h(px(44.)))
        .child(slot(status_dot(
            SharedString::from(format!("session-ping-{}", listed.key)),
            dot,
            10.,
            look.over,
        )))
        .when(look.labelled(), |b| {
            b.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .opacity(look.labels)
                    .child(
                        div()
                            .truncate()
                            .when(look.active, |b| b.text_color(selected_fg(FOREGROUND())))
                            .child(name),
                    )
                    .when_some(description, |b, description| {
                        b.child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(if look.active {
                                    selected_subtle_fg(SUBTLE_FG())
                                } else {
                                    SUBTLE_FG()
                                })
                                .child(description),
                        )
                    }),
            )
        })
        .when(!look.collapsed && marked, |b| b.child(mark))
        .when(!look.collapsed, |b| b.children(badge))
        .on_click(cx.listener(move |this, _, _, cx| {
            // Not the release of a row dragged.
            if !this.sidebar_view.read(cx).sort.swallows_click() {
                this.pick_session(&open.machine, &open.session_id, cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| this.open_menu(menu_of(&menu), event.position, cx)),
        )
        .into_any_element()
}

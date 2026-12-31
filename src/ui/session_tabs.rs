// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Above a session, as on gasho-web (`components/session-tabs.tsx`, `views/session.tsx`): the tabs of the sessions in
//! the same worktree, with the worktree's past conversations before them, "+" after them and the header's toggle at the
//! right end; then the header, which can be hidden.
//!
//! While the trial feature session-tab-pin is enabled, a tab's menu also pins it (as Chrome does): the pinned tabs come
//! first, with their status and agent only (the name shows on hover and in the menu), without their "×", and are dragged
//! among themselves only. gasho-daemon keeps which are pinned, for every screen; their order is this app's, as the
//! others'. A tab pinned goes after the tabs pinned, and one unpinned before the others.
//!
//! While the trial feature tab-question-bubble is on, a session's tab, pinned or not, shows 「✋質問」 under it for a while
//! when the session comes to wait for an answer ([`question_bubble`]).
//!
//! The sessions a Reaction started ([`SessionInfo::reaction_id`], 4rtofl/Gasho.Epic#955) come after "+", apart behind a
//! line (none when there are none), as short as the pinned tabs and also without their "×" (the menu's 削除 removes
//! them). They are dragged among themselves only, in the same order kept as the others. One pinned before (by an
//! earlier version of the screen) still goes among the pinned tabs, and its menu unpins it, back before the other
//! sessions a Reaction started.
//!
//! In Gasho Canary, a subtask open over the whole window has its tab right after its orchestrator's, whichever list that
//! is in, as short as the pinned tabs: it is in none of the lists ([`subtask_tab`]).

use crate::ui::theme::{AMBER, AMBER_200, HIGHLIGHT, alpha, overlay, rgb};
use crate::ui::touch::{ScrollsAcross as _, ScrollsDown as _};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

#[cfg(not(feature = "canary"))]
use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::launch::{account_choices, launch_menu, launch_title};
#[cfg(not(feature = "canary"))]
use gasho_gpui::local_time;
use gasho_gpui::motion::Tween;
#[cfg(not(feature = "canary"))]
use gasho_gpui::session_ui_state::{HeaderInput, HeaderMeta, HeaderRepo, HeaderUiState, account_title};
use gasho_gpui::session_ui_state::{dot_status, shows_status};
#[cfg(not(feature = "canary"))]
use gasho_gpui::state::PrLink;
use gasho_gpui::state::{
    ANTIGRAVITY, AgentAccount, CLAUDE, CODEX, ClientToHub, CommandResult, MachineInfo, Machines, OTHER_AGENTS, QWEN,
    SessionInfo, SessionRepo, SessionStatus, agent_name, agent_of, display_name,
};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui::worktree::{self, WorktreeEntry};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Context, Div, FocusHandle, FontWeight, MouseButton, MouseDownEvent,
    Pixels, Point, ScrollEvent, ScrollHandle, SharedString, Size, Stateful, Window, canvas, deferred, div, point,
    prelude::*, px, size,
};

#[cfg(not(feature = "canary"))]
use super::SidePanel;
use super::accounts::{account_choice_name, account_name};
#[cfg(not(feature = "canary"))]
use super::anim::GroupHoverExt;
use super::anim::{self, HoverColors, HoverColorsExt, Hovered, PressExt, Pressed, Slots, mix_oklab, pressed_icon};
use super::badge;
#[cfg(not(feature = "canary"))]
use super::builtin_plugins::TERMINAL_TEST;
#[cfg(not(feature = "canary"))]
use super::detail::View;
use super::dialogs::Menu;
use super::focus_ring::focus_visible;
use super::icons::icon;
use super::parts::TabsLayers;
use super::scrollbar::ScrollbarsExt;
use super::select::{OnPick, Select, SelectOption};
use super::sortable::{Mode, Sorter};
use super::tab_stops::{KeyedExt, Stop, Stops, act};
use super::theme::*;
use super::tooltip;
use super::touch;
use super::{Detail, History, Live, OutsideBanner, Popover, Root, Route, Screen};

#[cfg(feature = "canary")]
pub(super) mod subtask_tab;
pub(super) mod view;

/// The tabs put in another order by dragging them, as gasho-web's (`useSortable` with `mode: "row"`), and the order
/// each worktree's were left in.
pub(super) struct TabSort {
    sort: Sorter<TabList>,
    /// [`gasho_gpui::config::Config::tab_order`].
    order: BTreeMap<String, Vec<String>>,
    /// What the tabs scroll in, sideways.
    scroll: ScrollHandle,
    /// The session whose tab was last scrolled into view. gasho-web makes the tabs anew for each session opened, and
    /// scrolls its tab into view from the start of the row (`scrollIntoView` with `inline: "nearest"`).
    scrolled_to: RefCell<Option<(String, String)>>,
    /// The `session.pin`s not answered yet.
    pinning: Vec<Pinning>,
    /// The controls of the tabs' row, of a worktree's page and of the page of a session not shown, which Tab comes to.
    pub(super) stops: Stops,
    /// The one of them the keys brought the focus to, as the frame being drawn has it.
    keyed: Option<FocusHandle>,
    /// What had the focus as the past conversations' list opened, and the list's own, while it is open.
    pub(super) history_opener: Option<(FocusHandle, FocusHandle)>,
}

impl TabSort {
    pub(super) fn new(order: BTreeMap<String, Vec<String>>) -> Self {
        let sort = Sorter::new(Mode::Row);
        let scroll = ScrollHandle::new();
        sort.scroll_in(&scroll);
        Self {
            sort,
            order,
            scroll,
            scrolled_to: RefCell::default(),
            pinning: Vec::new(),
            stops: Stops::default(),
            keyed: None,
            history_opener: None,
        }
    }

    /// The focus of the control `id` of the row, which the row scrolls into view.
    pub(super) fn stop(&self, id: impl Into<SharedString>, cx: &App) -> Stop {
        self.stops.stop_in(id, &self.scroll, cx)
    }

    /// Scrolls the tab at `at` among what is in the row into view, once as `open` comes to be the one open.
    pub(super) fn opened(&self, open: (String, String), at: usize) {
        if self.scrolled_to.borrow().as_ref() == Some(&open) {
            return;
        }
        self.scroll.set_offset(Point::default());
        self.scroll.scroll_to_item(at);
        *self.scrolled_to.borrow_mut() = Some(open);
    }

    /// The order kept for the worktree `key`.
    fn saved(&self, key: &str) -> &[String] {
        self.order.get(key).map_or(&[], Vec::as_slice)
    }

    /// The `requestId`s of the `session.pin`s not answered yet, the oldest first.
    pub(super) fn pinning(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.pinning.iter().map(|p| p.request_id.as_str())
    }
}

/// Which of a worktree's three lists of tabs, dragged apart, a tab is in, from left to right (gasho-web's `pinnedSort`,
/// `sort` and `reactionSort`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum TabKind {
    Pinned,
    /// Those of the sessions a person started.
    Others,
    /// Those of the sessions a Reaction started, not pinned: after "+".
    Reaction,
}

impl TabKind {
    /// Whether the tab shows with its status and agent only, without its name and "×" (gasho-web's `short`).
    fn short(self) -> bool {
        self != Self::Others
    }
}

/// One of a worktree's lists of tabs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct TabList {
    /// [`worktree::key`] of the worktree.
    worktree: String,
    kind: TabKind,
}

/// A `session.pin` not answered yet: refused, its tab goes back where it was (4rtofl/Gasho.Web#370).
struct Pinning {
    request_id: String,
    machine: String,
    session_id: String,
    /// The tabs of its worktree before, in the order they showed.
    before: Vec<String>,
    /// Whether it pins the tab or unpins it.
    pinned: bool,
}

/// A worktree's tabs by session id, as three lists (gasho-web's `lists`): the pinned ones, the others, and those of the
/// sessions a Reaction started.
#[derive(Debug, Default)]
struct Tabs {
    pinned: Vec<String>,
    others: Vec<String>,
    reaction: Vec<String>,
}

impl Tabs {
    /// The tabs `sessions`, each in the list `kind_of` gives it.
    fn of(sessions: &[&SessionInfo], kind_of: impl Fn(&SessionInfo) -> TabKind) -> Self {
        let mut tabs = Self::default();
        for s in sessions {
            tabs.list_mut(kind_of(s)).push(s.session_id.clone());
        }
        tabs
    }

    fn list(&self, kind: TabKind) -> &[String] {
        match kind {
            TabKind::Pinned => &self.pinned,
            TabKind::Others => &self.others,
            TabKind::Reaction => &self.reaction,
        }
    }

    fn list_mut(&mut self, kind: TabKind) -> &mut Vec<String> {
        match kind {
            TabKind::Pinned => &mut self.pinned,
            TabKind::Others => &mut self.others,
            TabKind::Reaction => &mut self.reaction,
        }
    }

    /// The list the tab of `id` is in.
    fn kind(&self, id: &str) -> Option<TabKind> {
        [TabKind::Pinned, TabKind::Others, TabKind::Reaction]
            .into_iter()
            .find(|&kind| self.list(kind).iter().any(|t| t == id))
    }

    /// All of them, from left to right.
    fn flat(self) -> Vec<String> {
        (self.pinned.into_iter())
            .chain(self.others)
            .chain(self.reaction)
            .collect()
    }

    /// All of them, from left to right, once the list `kind` was put in the order `ids`.
    fn with(mut self, kind: TabKind, ids: Vec<String>) -> Vec<String> {
        *self.list_mut(kind) = ids;
        self.flat()
    }
}

/// The list the tabs show a session in (gasho-web's `isPinned` and `byReaction`): pinned in Gasho Canary
/// (session-tab-pin), whoever started it.
fn tab_kind() -> impl Fn(&SessionInfo) -> TabKind + use<> {
    let pins = gasho_gpui::trial::SESSION_TAB_PIN;
    move |s| match (pins && s.pinned, s.reaction_id.is_some()) {
        (true, _) => TabKind::Pinned,
        (false, false) => TabKind::Others,
        (false, true) => TabKind::Reaction,
    }
}

/// The tabs of the worktree `session` is in: its key, and the ids of its tabs in the order they started and in the order
/// they show while none is dragged.
fn tab_lists(machine: &MachineInfo, session: &SessionInfo, sort: &TabSort) -> (String, Tabs, Tabs) {
    let (folder, started) = worktree_sessions(machine, session);
    let key = worktree::key(&machine.id, folder);
    let kind_of = tab_kind();
    let shown = worktree::arrange_tabs(started.clone(), sort.saved(&key), |s| &s.session_id);
    let (started, shown) = (Tabs::of(&started, &kind_of), Tabs::of(&shown, &kind_of));
    (key, started, shown)
}

/// A session of the worktree whose tabs show, and its machine: the open one, or, on a plugin's tab, any of those there.
fn tabbed(live: &Live) -> Option<(&MachineInfo, &SessionInfo)> {
    let Route::PluginTab { machine, path, .. } = &live.route else {
        return live.open_session();
    };
    let machine = live.machines.list.iter().find(|m| m.id == *machine)?;
    let session = (machine.sessions.iter())
        .filter(|s| has_tab(machine, s))
        .find(|s| s.worktree.as_ref().map_or(&s.cwd, |w| &w.path) == path)?;
    Some((machine, session))
}

/// The open worktree: its key, its machine, and the sessions Gasho shows in it in the order they started.
fn worktree_tabs(live: &Live) -> Option<(String, &MachineInfo, Vec<&SessionInfo>)> {
    let (machine, open) = tabbed(live)?;
    let (folder, tabs) = worktree_sessions(machine, open);
    Some((worktree::key(&machine.id, folder), machine, tabs))
}

/// Whether the tabs of its worktree have `session`, whichever is open.
fn has_tab(machine: &MachineInfo, session: &SessionInfo) -> bool {
    session.managed && machine.lists(session) && gasho_gpui::trial::in_tabs(machine, session)
}

/// The session among the tabs whose tab that of `session` goes right after while `session` is open: its orchestrator.
fn tab_before<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a SessionInfo> {
    gasho_gpui::trial::orchestrator_beside(machine, session).filter(|s| has_tab(machine, s))
}

/// The folder of the worktree `session` is in, and the sessions Gasho shows in it (`session` too, unless its tab goes
/// after another's: [`tab_before`]) in the order they started.
fn worktree_sessions<'a>(machine: &'a MachineInfo, session: &'a SessionInfo) -> (&'a String, Vec<&'a SessionInfo>) {
    let folder = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
    let alone = tab_before(machine, session).is_none();
    let mut tabs: Vec<&SessionInfo> = machine
        .sessions
        .iter()
        .filter(|s| {
            (has_tab(machine, s) || alone && s.session_id == session.session_id && machine.lists(s))
                && s.worktree.as_ref().map_or(&s.cwd, |w| &w.path) == folder
        })
        .collect();
    tabs.sort_by(|a, b| {
        a.started_at
            .unwrap_or(0.)
            .total_cmp(&b.started_at.unwrap_or(0.))
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    (folder, tabs)
}

/// Where the page of `session` goes once it is removed, as gasho-web's `tabAfterRemoval`: to the tab after it in the
/// order they started, else to the one before it, else to its worktree.
pub(super) fn route_after_removal(machine: &MachineInfo, session: &SessionInfo) -> Route {
    let (folder, tabs) = worktree_sessions(machine, session);
    let next = tabs
        .iter()
        .position(|s| s.session_id == session.session_id)
        .and_then(|i| tabs.get(i + 1).or_else(|| tabs.get(i.checked_sub(1)?)));
    match next {
        Some(s) => Route::Session {
            machine: machine.id.clone(),
            session_id: s.session_id.clone(),
        },
        None => Route::Worktree {
            machine: machine.id.clone(),
            path: folder.clone(),
        },
    }
}

impl Root {
    /// The open worktree's tabs, as [`tab_lists`] gives them.
    fn tab_ids(&self, cx: &App) -> Option<(String, Tabs, Tabs)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, open) = tabbed(live)?;
        Some(tab_lists(machine, open, self.tabs(cx)))
    }

    /// Opens the tab of the open worktree that `key` goes to, in the order they show: whether there was one
    /// (tab-shortcuts, Gasho Canary's).
    #[cfg(feature = "canary")]
    pub(super) fn open_tab(&mut self, key: super::shortcuts::TabKey, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let Some((machine, session)) = tabbed(live) else {
            return false;
        };
        let shown = subtask_tab::shown(machine, session, self.tabs(cx));
        let machine = machine.id.clone();
        // None on a plugin's tab.
        let open = live
            .open_session()
            .map(|(_, s)| s.session_id.clone())
            .unwrap_or_default();
        let Some(to) = key.pick(&shown, &open).cloned() else {
            return false;
        };
        if to != open {
            self.open_session(&machine, &to, cx);
        }
        true
    }

    /// The mouse pressed the tab of `id` at `at`: it is dragged once the pointer moves, among the tabs of its list.
    fn press_tab(&mut self, id: &str, at: Point<Pixels>, cx: &mut App) {
        if let Some((worktree, _, shown)) = self.tab_ids(cx)
            && let Some(kind) = shown.kind(id)
        {
            let list = TabList { worktree, kind };
            let ids = shown.list(kind).to_vec();
            self.update_tabs(cx, |tabs| tabs.sort.press(list, id, ids, 0, at));
        }
    }

    /// The pointer moved to `at`, the button held.
    pub(super) fn drag_tab(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.update_tabs(cx, |tabs| tabs.sort.pointer(at)) {
            self.tabs_show(cx);
        }
    }

    /// The button was let go: the order the tabs were dragged into is kept for their worktree (gasho-web's
    /// `rememberSessions`), unless it is the one they started in, each list in its place.
    pub(super) fn release_tab(&mut self, cx: &mut Context<Self>) {
        if let Some(dropped) = self.update_tabs(cx, |tabs| tabs.sort.release()) {
            let next = self
                .tab_ids(cx)
                .filter(|(key, ..)| *key == dropped.list.worktree)
                .and_then(|(key, started, shown)| {
                    let list = dropped.next(shown.list(dropped.list.kind))?;
                    Some((key, started.flat(), shown.with(dropped.list.kind, list)))
                });
            if let Some((key, started, next)) = next {
                let kept = (next != started).then(|| worktree::remember_order(next, self.tabs(cx).saved(&key)));
                self.keep_tab_order(key, kept, cx);
            }
            self.tabs_show(cx);
        }
        self.update_tabs(cx, |tabs| tabs.sort.clicked());
    }

    /// Keeps `order` for the tabs of the worktree `key` in this app's settings; none: the order they started in.
    fn keep_tab_order(&mut self, key: String, order: Option<Vec<String>>, cx: &mut Context<Self>) {
        let order = self.update_tabs(cx, |tabs| {
            match order {
                Some(order) => tabs.order.insert(key, order),
                None => tabs.order.remove(&key),
            };
            tabs.order.clone()
        });
        if let Err(e) = self.save_config(|saved| saved.tab_order = order) {
            self.notice = Some(i18n::text_with("tabs-order-not-saved", [("error", e.into())]).into());
            cx.notify();
        }
    }

    /// 「タブを固定」 or 「固定を解除」 of a session's tab's menu (gasho-web's `pin`): asks gasho-daemon to pin it or unpin
    /// it, for every screen, and puts it after the pinned tabs, or before the others (one a Reaction started, before the
    /// other sessions a Reaction started). That order is kept as it is, without comparing it with the one they started
    /// in: until gasho-daemon tells the tab pinned or not, it shows as before.
    pub(super) fn pin_tab(&mut self, machine: &str, session_id: &str, pinned: bool, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some((m, s)) = live.machines.session(machine, session_id) else {
            return;
        };
        let (key, _, shown) = tab_lists(m, s, self.tabs(cx));
        let before = [&shown.pinned, &shown.others, &shown.reaction];
        let before: Vec<String> = before.into_iter().flatten().cloned().collect();
        let but = |list: Vec<String>| list.into_iter().filter(|id| id != session_id);
        let tab = [session_id.to_owned()];
        let (pinned_ids, others, reaction) = (but(shown.pinned), but(shown.others), but(shown.reaction));
        let order: Vec<String> = if !pinned && s.reaction_id.is_some() {
            pinned_ids.chain(others).chain(tab).chain(reaction).collect()
        } else {
            pinned_ids.chain(tab).chain(others).chain(reaction).collect()
        };
        let sent = self.send_command(|request_id| ClientToHub::SessionPin {
            request_id,
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
            pinned,
        });
        match sent {
            Ok(request_id) => {
                let kept = worktree::remember_order(order, self.tabs(cx).saved(&key));
                let pinning = Pinning {
                    request_id,
                    machine: machine.to_owned(),
                    session_id: session_id.to_owned(),
                    before,
                    pinned,
                };
                self.update_tabs(cx, |tabs| tabs.pinning.push(pinning));
                self.keep_tab_order(key, Some(kept), cx);
            }
            Err(e) => self.notice = Some(e),
        }
        cx.notify();
    }

    /// The answer to a `session.pin`, if `request_id` is one's (gasho-web's `pinSession`): refused, its tab alone goes
    /// back where it was among those of its list (4rtofl/Gasho.Web#370), and why shows at the top of the screen.
    pub(super) fn pin_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let answered = self.update_tabs(cx, |tabs| {
            let at = tabs.pinning.iter().position(|p| p.request_id == request_id)?;
            Some(tabs.pinning.remove(at))
        });
        let Some(pinning) = answered else {
            return;
        };
        if result.ok {
            return;
        }
        let tabs = match &self.screen {
            Screen::Connected(live) => live.machines.session(&pinning.machine, &pinning.session_id),
            _ => None,
        }
        .map(|(m, s)| tab_lists(m, s, self.tabs(cx)));
        if let Some((key, started, mut shown)) = tabs {
            for kind in [TabKind::Pinned, TabKind::Others, TabKind::Reaction] {
                let list = shown.list_mut(kind);
                if list.contains(&pinning.session_id) {
                    *list = worktree::put_back(list, &pinning.session_id, &pinning.before);
                }
            }
            let next = shown.flat();
            let kept = (next != started.flat()).then(|| worktree::remember_order(next, self.tabs(cx).saved(&key)));
            self.keep_tab_order(key, kept, cx);
        }
        let failed = if pinning.pinned {
            "tabs-not-pinned"
        } else {
            "tabs-not-unpinned"
        };
        let error = result.error.clone();
        self.notice = Some(error.map_or_else(|| i18n::text(failed).into(), Into::into));
        cx.notify();
    }

    /// Esc while a tab is dragged: the order goes back. Whether one was, as Esc then does nothing else.
    pub(super) fn cancel_tab_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let cancelled = self.update_tabs(cx, |tabs| tabs.sort.cancel());
        if cancelled {
            self.tabs_show(cx);
        }
        cancelled
    }

    /// Before the tabs are drawn: the one dragged follows the pointer again, and what the keys are at is found.
    fn tab_sorting_frame(&mut self, window: &mut Window, cx: &mut App) {
        let keyed = (self.tabs(cx).stops.focused_stop(window))
            .map(|stop| stop.focus)
            .filter(|focus| focus_visible(focus, window, cx));
        let now = cx.background_executor().now();
        let moves = self.update_tabs(cx, |tabs| {
            tabs.keyed = keyed;
            let moves = tabs.sort.frame(now);
            tabs.sort.drawing();
            moves
        });
        if moves {
            window.request_animation_frame();
        }
    }
}

/// Banner above the tabs when Claude Code sessions started outside Gasho are open in the same worktree,
/// or after ending them (`components/outside-sessions.tsx`).
/// `room`: it lies at the window's top right, where the window's buttons are ([`super::window_controls`]).
pub(super) fn render_outside_banner(banner: OutsideBanner, room: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let text: SharedString = match banner.notice.clone() {
        Some(notice) => notice,
        None => i18n::text_with("tabs-outside", [("count", i18n::plain(banner.outside_ids.len()))]).into(),
    };
    let is_notice = banner.notice.is_some();
    let usable = banner.usable;
    let machine_id = banner.machine_id;
    let worktree_path = banner.worktree_path;
    let worktree_key_dismiss = banner.worktree_key.clone();
    let worktree_key_clear = banner.worktree_key;
    let outside_ids = banner.outside_ids;
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .px_4()
        .when(room, |b| b.pr(px(super::window_controls::WIDTH + 16.)))
        .py(px(6.))
        .border_b_1()
        .border_color(border())
        .bg(SURFACE())
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(div().flex_1().min_w_0().child(text))
        .child(if is_notice {
            dismiss_button("outside-notice-close")
                .on_click(cx.listener(move |this, _, _, cx| this.clear_outside_notice(&worktree_key_clear, cx)))
                .into_any_element()
        } else {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .id("outside-move")
                        .flex_none()
                        .whitespace_nowrap()
                        .px_2()
                        .py_1()
                        .rounded(px(RADIUS_MD))
                        .border_1()
                        .border_color(border())
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .hover_now(move |b| if usable { b.bg(HIGHLIGHT()) } else { b })
                        .when(usable, |b| {
                            b.cursor_pointer().on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.ask_end_outside(&machine_id, &worktree_path, cx)
                                }),
                            )
                        })
                        .when(!usable, |b| b.opacity(0.4))
                        .child(i18n::text("tabs-outside-move")),
                )
                .child(
                    dismiss_button("outside-dismiss").on_click(cx.listener(move |this, _, _, cx| {
                        this.dismiss_outside(&worktree_key_dismiss, outside_ids.clone(), cx)
                    })),
                )
                .into_any_element()
        })
}

/// A round button of an icon, in the muted color that brightens under the mouse.
#[cfg(not(feature = "canary"))]
pub fn icon_button(
    id: impl Into<gpui::ElementId>,
    name: &'static str,
    box_px: f32,
    icon_px: f32,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    icon_box(id, box_px).child(icon(name, icon_px, MUTED_FG()))
}

/// [`icon_button`] without its icon.
#[cfg(not(feature = "canary"))]
fn icon_box(id: impl Into<gpui::ElementId>, box_px: f32) -> Hovered<gpui::Stateful<gpui::Div>> {
    icon_face(id, box_px).hover_now(lit_icon_box)
}

/// The banner's `x` (`DismissButton`, `components/outside-sessions.tsx`): its icon and what is under it brighten under
/// the pointer (`hover:bg-white/10 hover:text-foreground`), and it shrinks to 95% while pressed (`active:scale-95`),
/// over `transition`.
fn dismiss_button(id: &'static str) -> Hovered<Pressed<gpui::Stateful<gpui::Div>>> {
    icon_face(id, 24.)
        .press(0.95, Tween::TRANSITION)
        .hover_along(|b, along| {
            b.bg(mix_oklab(overlay(0).into(), overlay(0x1a).into(), along))
                .child(pressed_icon(icon(
                    "x",
                    14.,
                    mix_oklab(MUTED_FG().into(), FOREGROUND().into(), along),
                )))
        })
}

/// The box of a button of an icon, at rest.
fn icon_face(id: impl Into<gpui::ElementId>, box_px: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(box_px))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .text_color(MUTED_FG())
        .cursor_pointer()
}

/// [`icon_box`] under the pointer.
#[cfg(not(feature = "canary"))]
fn lit_icon_box(b: gpui::StyleRefinement) -> gpui::StyleRefinement {
    b.bg(HIGHLIGHT()).text_color(FOREGROUND())
}

/// A loader turning (`animate-spin`): [`spinning`]'s `loader-circle`.
fn loader(id: impl Into<gpui::ElementId>, size: f32, color: impl Tint, opacity: f32, over: &Slots) -> AnyElement {
    spinning(id, "loader-circle", size, color.tint(), opacity, over)
}

/// The color of a session's dot.
pub fn session_dot(machine: &MachineInfo, session: &SessionInfo) -> gpui::Rgba {
    match dot_status(machine, session) {
        SessionStatus::Busy | SessionStatus::Waiting => rgb(AMBER),
        SessionStatus::Idle => rgb(EMERALD),
        SessionStatus::Unknown => UNKNOWN_DOT(),
    }
}

/// Whether a session's dot pings: while it works, comes back or waits for an answer (gasho-web's `StatusDot`).
pub(super) fn pings(machine: &MachineInfo, session: &SessionInfo) -> bool {
    matches!(
        dot_status(machine, session),
        SessionStatus::Busy | SessionStatus::Waiting
    )
}

/// A session's dot, or a bell in its place while it has a notification not read yet (gasho-web's `sessionDot`). The
/// bell shows also while its working server is offline: what was not read stays so. One an error stopped has the mark
/// of an error, before either.
pub(super) fn session_status_dot(machine: &MachineInfo, session: &SessionInfo, unread: &Unread) -> StatusDot {
    if unread.machines.stopped_by_error(machine, session) {
        StatusDot::Failed
    } else if unread.has(&machine.id, &session.session_id) {
        StatusDot::Bell
    } else {
        StatusDot::Dot {
            color: session_dot(machine, session),
            ping: Ping::if_working(pings(machine, session)),
        }
    }
}

/// The working server and the session of each notification not read yet of a kind the home shows, without those for an
/// orchestrator alone ([`Machines::for_orchestrator_alone`]): with the sessions, what [`Unread`] is worked out from.
pub(super) fn unread_notified(machines: &Machines) -> impl Iterator<Item = (&str, &str)> {
    machines
        .notifications
        .iter()
        .filter(|n| !n.read && machines.home_kind(n) && !machines.for_orchestrator_alone(n))
        .map(|n| (n.machine.as_str(), n.session_id.as_str()))
}

/// The sessions with a notification not read yet of a kind the home shows, under their own id or one they had before
/// /clear (gasho-web's `unreadSessions`): their dots show a bell. With the machines, which tell of those an error
/// stopped.
#[derive(Debug)]
pub(super) struct Unread<'a> {
    sessions: HashSet<(&'a str, &'a str)>,
    machines: &'a Machines,
}

impl<'a> Unread<'a> {
    pub(super) fn of(machines: &'a Machines) -> Self {
        let notified: HashSet<(&str, &str)> = unread_notified(machines).collect();
        if notified.is_empty() {
            return Self {
                sessions: notified,
                machines,
            };
        }
        let sessions = machines.list.iter().flat_map(|m| {
            let notified = &notified;
            m.sessions
                .iter()
                .filter(move |s| {
                    std::iter::once(&s.session_id)
                        .chain(&s.previous_session_ids)
                        .any(|id| notified.contains(&(m.id.as_str(), id.as_str())))
                })
                .map(move |s| (m.id.as_str(), s.session_id.as_str()))
        });
        Self {
            sessions: sessions.collect(),
            machines,
        }
    }

    /// Whether an error stopped one of the worktree's sessions, as [`Machines::stopped_by_error`] tells it of a session.
    pub(super) fn stopped_in(&self, entry: &WorktreeEntry) -> bool {
        entry.connected
            && entry.sessions.iter().any(|s| {
                s.status == SessionStatus::Idle && self.machines.last_turn_failed(&entry.machine_id, &s.session_id)
            })
    }

    /// Whether the session `session_id` of `machine` has one.
    pub(super) fn has(&self, machine: &str, session_id: &str) -> bool {
        self.sessions.contains(&(machine, session_id))
    }
}

/// The tabs of the worktree of the session shown, `detail`; none on a plugin's tab.
#[allow(clippy::too_many_arguments)]
pub fn render_tabs(
    live: &Live,
    detail: Option<&Detail>,
    sort: &TabSort,
    // The header's toggle, with whether the header is open; none while the window is narrow, whose top bar has it.
    toggle: Option<bool>,
    popover: Option<Popover>,
    layers: TabsLayers,
    // The row lies at the window's top right, where the window's buttons are ([`super::window_controls`]).
    room: bool,
    narrow: bool,
    cx: &Context<Root>,
) -> gpui::Div {
    let open_id = detail.map_or("", |detail| detail.transcript().session_id.as_str());
    let hidden = super::trial::hides_session_tabs(live);
    let (machine, worktree, sessions, reactions) = if let Some((key, machine, tabs)) = worktree_tabs(live) {
        let unread = Unread::of(&live.machines);
        let kind_of = tab_kind();
        let arranged = worktree::arrange_tabs(tabs, sort.saved(&key), |s| &s.session_id);
        // Each list as it shows while one of its tabs is dragged.
        let tabs: Vec<(TabList, &SessionInfo)> = [TabKind::Pinned, TabKind::Others, TabKind::Reaction]
            .into_iter()
            .flat_map(|kind| {
                let list = TabList {
                    worktree: key.clone(),
                    kind,
                };
                let tabs: Vec<&SessionInfo> = arranged.iter().copied().filter(|s| kind_of(s) == kind).collect();
                let tabs = match sort.sort.order(&list) {
                    Some(preview) => worktree::arrange_by(tabs, preview, |s| &s.session_id),
                    None => tabs,
                };
                tabs.into_iter().map(move |s| (list.clone(), s))
            })
            .collect();
        // The sidebar lists the sessions of a plugin's categories instead.
        let tabs = if hidden { Vec::new() } else { tabs };
        // The open session and the one its tab goes right after, in the same item of the row.
        let beside = (live.open_session()).and_then(|(machine, s)| Some((s, tab_before(machine, s)?)));
        let mut hasher = DefaultHasher::new();
        for (_, s) in &tabs {
            s.session_id.hash(&mut hasher);
        }
        beside.map(|(s, _)| &s.session_id).hash(&mut hasher);
        let generation = hasher.finish();
        let item = beside.map_or(open_id, |(_, before)| before.session_id.as_str());
        if let Some((i, (list, _))) = tabs.iter().enumerate().find(|(_, (_, s))| s.session_id == item) {
            // After the past conversations' button, and those of a Reaction after "+" and their line too.
            let before = if list.kind == TabKind::Reaction { 3 } else { 1 };
            sort.opened((machine.id.clone(), open_id.to_owned()), i + before);
        }
        let draw = |s: &SessionInfo, short: bool| {
            render_tab(
                machine,
                s,
                s.session_id == open_id,
                short,
                live,
                &unread,
                sort,
                layers.tabs,
                cx,
            )
            .children(super::trial::tab_bubble(live, open_id, &machine.id, &s.session_id, cx))
        };
        let (sessions, reactions): (Vec<_>, Vec<_>) = tabs
            .into_iter()
            .map(|(list, s)| {
                let id = s.session_id.clone();
                let pressed = id.clone();
                // With the mouse, as gasho-web's.
                let tab = draw(s, list.kind.short()).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        this.press_tab(&pressed, event.position, cx)
                    }),
                );
                let subtask = beside.filter(|(_, before)| before.session_id == id);
                let subtask = subtask.map(|(subtask, _)| draw(subtask, true));
                let tab = super::trial::with_subtask_tab(tab, subtask, sort.sort.lifted(&list, &id));
                let kind = list.kind;
                (kind, sort.sort.item(list, id, generation, tab).into_any_element())
            })
            .partition(|(kind, _)| *kind != TabKind::Reaction);
        let elements = |tabs: Vec<(TabKind, AnyElement)>| tabs.into_iter().map(|(_, tab)| tab).collect();
        (Some(machine), Some(key), elements(sessions), elements(reactions))
    } else {
        (None, None, Vec::new(), Vec::new())
    };
    tab_bar(
        live,
        machine,
        worktree,
        detail.map_or(&live.worktree_history, |detail| &detail.history),
        popover,
        Tabbed { sessions, reactions },
        sort,
        true,
        layers,
        room,
        narrow,
        cx,
    )
    // Outside the tabs, so it stays in view however far they scroll.
    .children(toggle.map(|open| div().mr_2().child(header_toggle("tabs-header", open, &sort.stops, cx))))
}

/// `b` while it is dragged over the other tabs (`rounded-md bg-background shadow-lg ring-1 ring-border`).
pub(super) fn lifted<E: Styled + ParentElement>(b: E) -> E {
    b.rounded(px(RADIUS_MD))
        .bg(BACKGROUND())
        .shadow(TwShadow::Lg.layers())
        .child(
            div()
                .absolute()
                .top(px(-1.))
                .left(px(-1.))
                .right(px(-1.))
                .bottom(px(-1.))
                .rounded(px(RADIUS_MD + 1.))
                .border_1()
                .border_color(border()),
        )
}

/// The button that hides or shows the header (gasho-web's `SessionHeaderToggle`: `size-8 rounded-lg
/// text-muted-foreground transition-colors hover:bg-surface-raised hover:text-foreground`). Its icon turns as the header
/// goes; under the pointer, the bright one shows over the muted one as the ground comes.
pub(super) fn header_toggle(
    id: &'static str,
    header_open: bool,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let label = i18n::text(if header_open {
        "tabs-header-hide"
    } else {
        "tabs-header-show"
    });
    let icon = |id: &'static str, color: gpui::Rgba| {
        anim::morphing_icon(
            id,
            ["panel-top-close", "panel-top-open"],
            !header_open,
            16.,
            rgb(color),
            cx,
        )
    };
    let (rest, lit) = (icon("icon", MUTED_FG()), icon("icon-lit", FOREGROUND()));
    div()
        .id(id)
        .debug_selector(move || id.into())
        .relative()
        .flex_none()
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .tooltip(super::tooltip::text(label))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_header(cx)))
        .hover_along(move |b, along| {
            b.bg(mix_oklab(alpha(HIGHLIGHT(), 0).into(), HIGHLIGHT().into(), along))
                .child(rest)
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .opacity(along)
                        .child(lit),
                )
        })
        .keyed(&stops.stop(id, cx), act(cx, |this, _, cx| this.toggle_header(cx)))
        .button_outline()
}

/// The tabs over a worktree's page, or over a plugin's view of it.
pub(super) fn render_worktree_tabs(
    live: &Live,
    machine: &MachineInfo,
    sort: &TabSort,
    popover: Option<Popover>,
    layers: TabsLayers,
    narrow: bool,
    cx: &Context<Root>,
) -> gpui::Div {
    let room = super::window_controls::shown();
    let worktree = match &live.route {
        Route::PluginTab { .. } if tabbed(live).is_some() => {
            return render_tabs(live, None, sort, None, popover, layers, room, narrow, cx);
        }
        Route::Worktree { machine, path } | Route::PluginTab { machine, path, .. } => {
            Some(worktree::key(machine, path))
        }
        _ => None,
    };
    tab_bar(
        live,
        Some(machine),
        worktree,
        &live.worktree_history,
        popover,
        Tabbed::default(),
        sort,
        false,
        layers,
        room,
        narrow,
        cx,
    )
}

/// The tabs of a worktree's sessions, drawn: those before "+", and those of the sessions a Reaction started, after it.
#[derive(Default)]
struct Tabbed {
    sessions: Vec<AnyElement>,
    reactions: Vec<AnyElement>,
}

/// How high the row of the tabs is, with its line.
pub(super) const ROW: f32 = 37.;

/// The row of the tabs (gasho-web's `nav`): the worktree's past conversations, the sessions' tabs and "+", which scroll
/// together sideways in `sort`'s, where it `scrolls`. With `room`, it ends where the window's buttons begin
/// ([`super::window_controls`]), and its tabs scroll in what is left. Its sides are `px-2 md:px-4`: 8px in a `narrow`
/// window, 16px in a wider one.
#[allow(clippy::too_many_arguments)]
fn tab_bar(
    live: &Live,
    machine: Option<&MachineInfo>,
    worktree: Option<String>,
    history: &History,
    popover: Option<Popover>,
    tabbed: Tabbed,
    sort: &TabSort,
    scrolls: bool,
    layers: TabsLayers,
    room: bool,
    narrow: bool,
    cx: &Context<Root>,
) -> gpui::Div {
    let hidden = super::trial::hides_session_tabs(live);
    // The past conversations' button and "+", the tabs, and the line before a Reaction's.
    let before = 1
        + usize::from(!hidden)
        + tabbed.sessions.len()
        + tabbed.reactions.len()
        + usize::from(!tabbed.reactions.is_empty());
    let plugins = super::trial::plugin_tabs(live, sort, before, cx);
    let scroll = (scrolls || !plugins.is_empty()).then_some(&sort.scroll);
    let stop = |id: &'static str| sort.stop(id, cx);
    let launching = live.tab_launching();
    let can_launch = !launching && machine.is_some_and(|m| m.connected && m.can_launch);
    // A past conversation opens again as a session started (gasho-web's `SessionHistory`: `canResume && canLaunch`).
    let can_resume = machine.is_some_and(|m| m.connected && m.can_resume && m.can_launch);
    let marks = live.machines.shows_agents();
    let history_open = popover == Some(Popover::History);
    // The worktree's folder: its past conversations in folders inside it say where, from it.
    let folder = match &live.route {
        Route::Worktree { path, .. } | Route::PluginTab { path, .. } => Some(path.clone()),
        _ => live
            .open_session()
            .map(|(_, s)| s.worktree.as_ref().map_or(&s.cwd, |w| &w.path).clone()),
    };
    let default = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
    let launch_title = machine.map(|m| launch_title(m, default, &i18n::text("tabs-launch")));
    // The menu of agents and accounts to start with, on a right-click, where there is a choice.
    let menu = worktree.filter(|key| {
        let has = |m| !launch_menu(m).is_empty() || super::trial::launch_menu_action(m, key).is_some();
        can_launch && machine.is_some_and(has)
    });
    let launch = if launching {
        let spinner = loader("tabs-launching", 16., MUTED_FG(), 0.4, layers.tabs);
        row_button("tabs-launch", false, false, move |_| spinner)
    } else {
        row_button("tabs-launch", can_launch, false, |color| {
            icon("plus", 16., color).into_any_element()
        })
    }
    .debug_selector(|| "tabs-launch".into())
    .when(can_launch, |b| {
        b.on_click(cx.listener(|this, _, _, cx| this.launch_in_worktree(cx)))
            .when_some(launch_title, |b, title| b.tooltip(super::tooltip::text(title)))
    })
    .when_some(menu, |b, key| {
        let held = key.clone();
        let b = b.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                this.open_menu(Menu::TabLaunch(key.clone()), event.position, cx);
            }),
        );
        touch::held(
            b,
            cx.listener(move |this, at: &Point<Pixels>, _, cx| {
                this.open_menu(Menu::TabLaunch(held.clone()), *at, cx);
            }),
        )
    })
    .keyed_if(
        &stop("tabs-launch"),
        can_launch.then(|| act(cx, |this, _, cx| this.launch_in_worktree(cx))),
    )
    .button_outline();
    let tabs = div()
        .id("tabs")
        .debug_selector(|| "tabs".into())
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .gap_1()
        .px(px(if narrow { 8. } else { 16. }))
        .scroll_across()
        .child(
            div()
                .relative()
                .flex_none()
                .child(
                    row_button("tabs-history", can_resume, history_open, |color| {
                        icon("history", 16., color).into_any_element()
                    })
                    .debug_selector(|| "tabs-history".into())
                    .when(can_resume, |b| {
                        b.tooltip(super::tooltip::text(i18n::text("tabs-history-tip")))
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::History, cx)))
                    })
                    .keyed_if(
                        &stop("tabs-history"),
                        can_resume.then(|| act(cx, |this, _, cx| this.toggle_popover(Popover::History, cx))),
                    )
                    .button_outline(),
                )
                .when(history_open, |b| {
                    b.child(place_history(render_history(
                        history,
                        machine,
                        folder.as_deref(),
                        marks,
                        layers.popover,
                        cx,
                    )))
                }),
        )
        .children(tabbed.sessions)
        .children((!hidden).then_some(launch))
        // `before:my-2 before:mr-1 before:w-px before:bg-border`.
        .when(!tabbed.reactions.is_empty(), |b| {
            b.child(
                div()
                    .debug_selector(|| "tabs-reactions".into())
                    .flex_none()
                    .w(px(1.))
                    .h(px(20.))
                    .mr_1()
                    .bg(border()),
            )
        })
        .children(tabbed.reactions)
        .children(plugins)
        .when_some(live.tab_launch_error.clone(), |b, error| {
            b.child(
                div()
                    .id("tabs-launch-error")
                    .min_w_0()
                    .truncate()
                    .tw_text_xs()
                    .text_color(DESTRUCTIVE())
                    .debug_selector(|| "tabs-launch-error".into())
                    .tooltip(super::tooltip::text(error.clone()))
                    .child(error),
            )
        });
    // Its own while the tabs do not scroll, for where they lie.
    let row = (scroll.cloned()).or_else(|| super::window_controls::places().then(ScrollHandle::new));
    div()
        .debug_selector(|| "tab-bar".into())
        .flex_none()
        .h(px(ROW))
        .flex()
        .items_center()
        .when(room, |b| b.pr(px(super::window_controls::WIDTH)))
        // Beside the folded sidebar, on macOS, it begins past the window's three buttons.
        .when_some(super::traffic_lights::tabs_room(), |b, room| b.pl(px(room)))
        .border_b_1()
        .border_color(border())
        .child(
            // The tabs' place, where the wheel is heard: gasho-web's listens on their `nav`.
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .child(match &row {
                    Some(row) => tabs.track_scroll(row),
                    None => tabs,
                })
                .children(
                    row.filter(|_| super::window_controls::places())
                        .map(|row| super::window_controls::along("tabs-drag", row)),
                )
                .when_some(scroll.cloned(), |b, scroll| b.child(wheel_across(scroll, cx))),
        )
}

/// A line of a wheel's turn, in px, as browsers take it (gasho-web's `LINE` in lib/wheel-scroll).
const WHEEL_LINE: f32 = 16.;

/// Over the tabs, a mouse's wheel turned scrolls them across, as gasho-web's (`useWheelScroll`). Drawn after them, it
/// hears the wheel before their own scrolling, which takes what [`wheel_scroll_by`] leaves, as a browser does.
fn wheel_across(scroll: ScrollHandle, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .absolute()
        .inset_0()
        .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
            let offset = scroll.offset();
            let by = wheel_scroll_by(event, offset.x, scroll.max_offset().x);
            if by != Pixels::ZERO {
                // Drawn again, it comes back to the end it went past.
                scroll.set_offset(point(offset.x + by, offset.y));
                cx.stop_propagation();
                this.tabs_show(cx);
            }
        }))
}

/// gasho-web's `wheelScrollBy`: how far `event` moves the tabs' offset across, at `offset` of `max` (as gpui counts
/// them: below 0 when scrolled right, which a wheel turned down, below 0, does). 0 when it is left to the row's own
/// scrolling: a move mostly across or with Shift, a row that does not overflow, or one at the end the wheel goes to.
fn wheel_scroll_by(event: &ScrollEvent, offset: Pixels, max: Pixels) -> Pixels {
    let delta = event.delta.pixel_delta(px(WHEEL_LINE));
    if event.modifiers.shift || delta.x.abs() >= delta.y.abs() {
        return Pixels::ZERO;
    }
    // Scrolled to a pixel or less short of the end, the row is at it; one that does not overflow by a pixel (gasho-web's
    // `max < 1`) is at both, as its offset is never further than `max` from 0.
    let at_end = if delta.y < Pixels::ZERO {
        offset <= px(1.) - max
    } else {
        offset >= px(-1.)
    };
    if at_end { Pixels::ZERO } else { delta.y }
}

/// A button of the tabs' row with only an icon (`size-9 rounded-md text-muted-foreground transition-colors
/// hover:text-foreground`): the icon brightens under the pointer, on no ground, and stays bright while what it opens is
/// open (`data-[state=open]:text-foreground`). One that cannot be used is dimmed (`disabled:opacity-40`). `face` draws
/// what it holds in the color it has.
fn row_button(
    id: &'static str,
    enabled: bool,
    open: bool,
    face: impl FnOnce(gpui::Hsla) -> AnyElement + 'static,
) -> Hovered<Stateful<gpui::Div>> {
    div()
        .id(id)
        .flex_none()
        .size(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.4))
        .hover_along(move |b, along| {
            let along = if open {
                1.
            } else if enabled {
                along
            } else {
                0.
            };
            b.child(face(mix_oklab(MUTED_FG().into(), FOREGROUND().into(), along)))
        })
}

/// A session's tab: `short`, with its status and agent only, and without its "×" (gasho-web's `short`).
#[allow(clippy::too_many_arguments)]
fn render_tab(
    machine: &MachineInfo,
    session: &SessionInfo,
    active: bool,
    short: bool,
    live: &Live,
    unread: &Unread,
    sort: &TabSort,
    over: &Slots,
    cx: &Context<Root>,
) -> Hovered<Stateful<gpui::Div>> {
    let (open_m, open_s) = (machine.id.clone(), session.session_id.clone());
    let (menu_m, menu_s) = (open_m.clone(), open_s.clone());
    let (held_m, held_s) = (open_m.clone(), open_s.clone());
    let (close_m, close_s) = (machine.id.clone(), session.session_id.clone());
    let keyed = (machine.id.clone(), session.session_id.clone());
    let (open_key, close_key) = (keyed.clone(), keyed);
    let stop = |part: &str| sort.stop(format!("{part}-{}", session.session_id), cx);
    let close_stop = stop("tab-close");
    // Removed at once, it spins until it is gone, as bright as it was. Another tab's removal does not wait for it.
    let removing = live.tab_removing(&machine.id, &session.session_id);
    let unavailable = super::dialogs::session_actions_unavailable(machine);
    let can_close = session.managed && unavailable.is_none() && !removing;
    let close_opacity = if can_close && sort.keyed.as_ref() == Some(&close_stop.focus) {
        // `focus-visible:opacity-100`.
        1.
    } else if can_close || removing {
        0.6
    } else {
        0.25
    };
    let close_title = unavailable.unwrap_or_else(|| {
        i18n::text(if removing {
            "common-deleting"
        } else if worktree::removal_asks(session) {
            "tabs-delete-asks"
        } else {
            "common-delete"
        })
        .into()
    });
    let account = other_account(machine, session).map(account_name);
    let label = display_name(session);
    let title = match &account {
        Some(account) => i18n::text_with(
            "tabs-session-of-account",
            [("session", label.as_str().into()), ("account", account.as_ref().into())],
        ),
        None => label.clone(),
    };
    let background = session.background.len();
    let id = &session.session_id;
    div()
        .id(SharedString::from(format!("tab-{}", session.session_id)))
        .debug_selector(|| format!("tab-{id}"))
        .relative()
        .flex_none()
        .h(px(36.))
        .max_w(px(224.))
        .flex()
        .items_center()
        .tw_text_xs()
        .text_color(rgb(if active { FOREGROUND() } else { MUTED_FG() }))
        .hover_colors(HoverColors::default().text(rgb(if active { FOREGROUND() } else { MUTED_FG() }), FOREGROUND()))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                this.open_menu(
                    Menu::Session {
                        machine: menu_m.clone(),
                        session_id: menu_s.clone(),
                    },
                    event.position,
                    cx,
                );
            }),
        )
        .map(|tab| {
            touch::held(
                tab,
                cx.listener(move |this, at: &Point<Pixels>, _, cx| {
                    let menu = Menu::Session {
                        machine: held_m.clone(),
                        session_id: held_s.clone(),
                    };
                    this.open_menu(menu, *at, cx);
                }),
            )
        })
        .child(
            div()
                .id(SharedString::from(format!("tab-open-{}", session.session_id)))
                .h_full()
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .pl(px(10.))
                .map(|b| if short { b.pr(px(10.)) } else { b.pr_1() })
                .cursor_pointer()
                .tooltip(super::tooltip::text(title))
                .on_click(cx.listener(move |this, _, _, cx| {
                    // Not the click that ends a drag.
                    if !active && !this.tabs(cx).sort.swallows_click() {
                        this.open_session(&open_m, &open_s, cx);
                    }
                }))
                .child(status_dot(
                    SharedString::from(format!("tab-ping-{id}")),
                    session_status_dot(machine, session, unread),
                    10.,
                    Some(over),
                ))
                .children(
                    (short || live.machines.shows_agents())
                        .then(|| agent_mark("agent", session.agent()))
                        .flatten()
                        .map(|mark| mark.debug_selector(|| format!("tab-agent-{id}"))),
                )
                .children(account.filter(|_| !short).map(|account| {
                    div()
                        .id("account")
                        .debug_selector(|| format!("tab-account-{id}"))
                        .flex_none()
                        .child(icon("circle-user-round", 14., MUTED_FG()))
                        .tooltip(super::tooltip::text(i18n::text_with(
                            "tabs-account",
                            [("account", account.into())],
                        )))
                }))
                .when(!short, |b| {
                    b.child(
                        div()
                            .debug_selector(|| format!("tab-label-{id}"))
                            .min_w_0()
                            .truncate()
                            .child(label),
                    )
                })
                // Work Claude started that runs on in the background: sky-400.
                .when(!short && machine.connected && background > 0, |b| {
                    b.child(
                        div()
                            .id("background")
                            .flex_none()
                            .child(loader(
                                SharedString::from(format!("tab-background-{id}")),
                                12.,
                                SKY_400,
                                1.,
                                over,
                            ))
                            .tooltip(super::tooltip::text(i18n::text_with(
                                "tabs-background",
                                [("count", i18n::plain(background))],
                            ))),
                    )
                })
                .keyed(
                    &stop("tab-open"),
                    act(cx, move |this, _, cx| {
                        if !active {
                            this.open_session(&open_key.0, &open_key.1, cx);
                        }
                    }),
                )
                .button_outline(),
        )
        // A short tab has none (the menu's 削除 removes it).
        .when(!short, |b| {
            b.child(
                div()
                    .id(SharedString::from(format!("tab-close-{}", session.session_id)))
                    .debug_selector(|| format!("tab-close-{id}"))
                    .flex_none()
                    .mr(px(6.))
                    .size(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .tooltip(super::tooltip::text(close_title))
                    .when(can_close, |b| {
                        b.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                            if !this.tabs(cx).sort.swallows_click() {
                                this.close_tab(&close_m, &close_s, cx);
                            }
                        }))
                    })
                    .child(if removing {
                        loader(
                            SharedString::from(format!("tab-removing-{id}")),
                            12.,
                            FOREGROUND(),
                            close_opacity,
                            over,
                        )
                    } else {
                        icon("x", 12., FOREGROUND()).into_any_element()
                    })
                    // `opacity-60 transition hover:bg-white/15 hover:opacity-100`.
                    .hover_along(move |b, along| {
                        let along = if can_close { along } else { 0. };
                        b.opacity(close_opacity + (1. - close_opacity) * along)
                            .bg(gpui::Hsla::from(overlay(0xff)).opacity(0.15 * along))
                    })
                    .keyed_if(
                        &close_stop,
                        can_close.then(|| act(cx, move |this, _, cx| this.close_tab(&close_key.0, &close_key.1, cx))),
                    ),
            )
        })
        .when(active, |b| {
            b.child(
                div()
                    .debug_selector(|| format!("tab-active-{id}"))
                    .absolute()
                    .left(px(6.))
                    .right(px(6.))
                    .bottom_0()
                    .h(px(2.))
                    .rounded_full()
                    .bg(FOREGROUND()),
            )
        })
}

/// The account a session runs with, when it is not its agent's default and the agent's accounts are picked here
/// (gasho-web's `otherAccount`).
pub(super) fn other_account<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a AgentAccount> {
    machine
        .session_account(session)
        .filter(|_| machine.can_pick(session.agent()))
}

/// The mark of the agent that runs a session or kept a conversation, as gasho-web's `AgentMark`: the agent's icon in
/// its color, named on hover; none for an agent this app has no icon for (one a newer gasho-daemon runs).
pub(super) fn agent_mark(id: impl Into<gpui::ElementId>, agent: &str) -> Option<Stateful<gpui::Div>> {
    agent_mark_sized(id, agent, AGENT_MARK)
}

/// The agent's mark, `size` px wide and high (a reply card's header has it at `size-[18px]`).
pub(super) fn agent_mark_sized(id: impl Into<gpui::ElementId>, agent: &str, size: f32) -> Option<Stateful<gpui::Div>> {
    Some(
        mark_of(agent, size)?
            .id(id)
            .tooltip(super::tooltip::text(agent_name(agent))),
    )
}

/// The agent's mark alone, `size` px square: its icon in its color, with what is drawn in white over it (Antigravity's
/// stand-in's "A", Qwen's mark), or, with the trial feature unified-accounts, Antigravity's own mark in its colors.
pub(super) fn mark_of(agent: &str, size: f32) -> Option<gpui::Div> {
    let mark = div().relative().flex_none().size(px(size));
    if agent == ANTIGRAVITY && super::accounts::unified() {
        return Some(mark.child(gpui::img(super::icons::ANTIGRAVITY_COLOR).size(px(size))));
    }
    let (name, color) = agent_icon(agent)?;
    let inner = match agent {
        ANTIGRAVITY => Some("agent-antigravity-a"),
        QWEN => Some("agent-qwen-mark"),
        _ => None,
    };
    Some(mark.child(icon(name, size, rgb(color))).when_some(inner, |b, inner| {
        b.child(icon(inner, size, rgb(0xffffff)).absolute().top_0().left_0())
    }))
}

/// `size-3.5`.
const AGENT_MARK: f32 = 14.;

/// The icon of an agent's mark and its color, as the Web's (`ICON`).
pub(super) fn agent_icon(agent: &str) -> Option<(&'static str, u32)> {
    match agent {
        CLAUDE => Some(("agent-claude", 0xd97757)),
        CODEX => Some(("agent-codex", 0x7a9dff)),
        ANTIGRAVITY => Some(("agent-antigravity", 0x9b7bf7)),
        // Qwen's color: its mark alone in it is hardly seen on the dark background, so it fills the square under it.
        QWEN => Some(("agent-qwen", 0x082dff)),
        _ => None,
    }
}

/// Where a past conversation ran, as its row's second line tells it after when: nothing for the worktree's own folder,
/// the path from it for a folder inside it, else the whole path (gasho-web's `where` of `SessionHistory`).
fn history_place<'a>(cwd: &'a str, worktree: Option<&str>) -> Option<&'a str> {
    let Some(worktree) = worktree else {
        return Some(cwd);
    };
    if cwd == worktree {
        return None;
    }
    let inside = cwd
        .strip_prefix(worktree)
        .and_then(|rest| rest.strip_prefix('/'))
        .filter(|rest| !rest.is_empty());
    Some(inside.unwrap_or(cwd))
}

/// The agents of the conversations listed whose account can be picked, in the order they are first listed, each with
/// its accounts (gasho-web's `pickers`).
fn history_pickers<'a>(
    list: &[gasho_gpui::state::PastConversation],
    machine: &'a MachineInfo,
) -> Vec<(&'static str, Vec<&'a gasho_gpui::state::AgentAccount>)> {
    let mut agents: Vec<&'static str> = Vec::new();
    for c in list {
        let agent = std::iter::once(CLAUDE)
            .chain(OTHER_AGENTS)
            .find(|&a| a == agent_of(c.agent.as_deref()))
            .unwrap_or(CLAUDE);
        if !agents.contains(&agent) {
            agents.push(agent);
        }
    }
    agents
        .into_iter()
        .filter_map(|agent| {
            let choices = account_choices(machine, agent);
            (!choices.is_empty()).then_some((agent, choices))
        })
        .collect()
}

/// The options of an agent's field above the past conversations: the account each ran with, then those offered, named as
/// among those to pick from (gasho-web's `<option>`s of `SessionHistory`).
fn history_options(choices: &[&gasho_gpui::state::AgentAccount]) -> Vec<SelectOption> {
    std::iter::once(SelectOption::new(i18n::text("tabs-history-own-account")))
        .chain(choices.iter().map(|a| SelectOption::new(account_choice_name(a))))
        .collect()
}

/// How far the past conversations' list keeps from the window's edges (`collisionPadding={12}`).
const HISTORY_EDGE: f32 = 12.;
/// How far under its button the list opens (`sideOffset={4}`).
const HISTORY_GAP: f32 = 4.;

/// Where the past conversations' list goes for the history button drawn at `button` in a window `viewport` large, as
/// Radix's `Popover` places gasho-web's (`align="start"`): the bounds it may fill. 384px wide (`w-96`), no wider than
/// the window less [`HISTORY_EDGE`] on each side (`max-w-[calc(100vw-24px)]`); [`HISTORY_GAP`] under the button at its
/// left, moved in to keep [`HISTORY_EDGE`] from the window's sides (`shift`) yet beside the button (`limitShift`, as the
/// tabs scroll); as high as the room under it less [`HISTORY_EDGE`]
/// (`max-h-(--radix-popover-content-available-height)`).
fn history_frame(button: Bounds<Pixels>, viewport: Size<Pixels>) -> Bounds<Pixels> {
    let edge = px(HISTORY_EDGE);
    let width = px(384.).min(viewport.width - edge * 2.);
    let left = button
        .left()
        .min(viewport.width - edge - width)
        .max(edge)
        .min(button.right())
        .max(button.left() - width);
    let top = button.bottom() + px(HISTORY_GAP);
    Bounds::new(
        point(left, top),
        size(width, (viewport.height - edge - top).max(px(0.))),
    )
}

/// The past conversations' list, drawn over the window at the place [`history_frame`] finds for it from where the
/// history button, which this fills, is drawn.
fn place_history(list: Stateful<Div>) -> impl IntoElement {
    canvas(
        move |button, window, cx| {
            let seen = touch::visible(window);
            let button = Bounds::new(button.origin - seen.origin, button.size);
            let frame = history_frame(button, seen.size);
            let mut list = list.w(frame.size.width).max_h(frame.size.height).into_any_element();
            list.layout_as_root(size(AvailableSpace::MaxContent, AvailableSpace::MaxContent), window, cx);
            window.defer_draw(list, frame.origin + seen.origin, 1, None);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The worktree's past conversations, for [`place_history`] to put under the history button: above them, the accounts
/// to open each agent's with where they can be picked; once one opened with something to tell, that and 「開く」 in
/// their place.
fn render_history(
    history: &History,
    machine: Option<&MachineInfo>,
    folder: Option<&str>,
    marks: bool,
    over: &Slots,
    cx: &Context<Root>,
) -> Stateful<Div> {
    let resuming = history.resuming.as_ref().map(|(_, session_id)| session_id.as_str());
    let body =
        if let Some((_, notice)) = &history.notice {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .px_2()
                .pb(px(6.))
                .child(
                    div()
                        .id("history-notice")
                        .debug_selector(|| "history-notice".into())
                        .rounded(px(RADIUS_LG))
                        .bg(alpha(AMBER, 0x1a))
                        .px_3()
                        .py_2()
                        .tw_text_sm()
                        .text_color(rgb(AMBER_200))
                        .child(notice.clone()),
                )
                .child(
                    div().flex().justify_end().child(
                        button("history-notice-open", i18n::text("tabs-history-open"), true)
                            .debug_selector(|| "history-notice-open".into())
                            .on_click(cx.listener(|this, _, _, cx| this.open_history_notice(cx)))
                            .keyed(
                                &history.stops.stop("history-notice-open", cx),
                                act(cx, |this, _, cx| this.open_history_notice(cx)),
                            ),
                    ),
                )
                .into_any_element()
        } else if history.reading.is_some() && history.list.is_none() {
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .py(px(6.))
                .text_color(MUTED_FG())
                .child(loader("history-reading", 16., MUTED_FG(), 1., over))
                .child(i18n::text("tabs-history-loading"))
                .into_any_element()
        } else if let Some(list) = history.list.as_ref().filter(|l| !l.is_empty()) {
            let pickers = machine.map(|m| history_pickers(list, m)).unwrap_or_default();
            let named = pickers.len() > 1 || marks;
            let pickers = pickers.into_iter().map(|(agent, choices)| {
                let picked = history.accounts.get(agent);
                let selected = picked
                    .and_then(|id| choices.iter().position(|a| a.id == *id))
                    .map_or(0, |i| i + 1);
                let options = history_options(&choices);
                let ids: Vec<String> = choices.iter().map(|a| a.id.clone()).collect();
                let pick = resuming.is_none().then(|| {
                    let listener = cx.listener(move |this, &i: &usize, _, cx| {
                        let account = i.checked_sub(1).and_then(|i| ids.get(i).cloned());
                        this.pick_history_account(agent, account, cx);
                    });
                    Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
                });
                let id = SharedString::from(format!("history-account-{agent}"));
                let label = if named {
                    i18n::text_with("tabs-history-agent-account", [("agent", agent_name(agent).into())])
                } else {
                    i18n::text("common-account").into()
                };
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .pb(px(6.))
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(div().flex_none().child(label))
                    .child(div().flex_1().min_w_0().child(
                        Select::new(id.clone(), history.stops.get(id, cx), options, Some(selected), pick).small(),
                    ))
            });
            let rows = div()
                .id("history-list")
                .debug_selector(|| "history-list".into())
                .max_h(px(384.))
                .min_h_0()
                .track_scroll(&history.scroll)
                .scroll_down()
                .flex()
                .flex_col()
                .children(list.iter().map(|c| {
                    let (id, by_key) = (c.session_id.clone(), c.session_id.clone());
                    let now = now_ms();
                    let row = SharedString::from(format!("history-{}", c.session_id));
                    let stop = history.stops.stop_in(row.clone(), &history.scroll, cx);
                    let when = relative_time(c.last_activity_at, now);
                    let second = match history_place(&c.cwd, folder) {
                        Some(place) => i18n::in_a_row([when.as_str(), place]),
                        None => when,
                    };
                    div()
                        .id(row.clone())
                        .debug_selector(move || row.to_string())
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py(px(6.))
                        .rounded(px(RADIUS_LG))
                        // Another being opened: the rest are drawn at half (`opacity-50`).
                        .when(resuming.is_some_and(|r| r != c.session_id), |b| b.opacity(0.5))
                        .hover_now({
                            let usable = resuming.is_none();
                            move |b| if usable { b.bg(HIGHLIGHT()) } else { b }
                        })
                        .when(resuming.is_none(), |b| {
                            b.cursor_pointer()
                                .when_some(c.title.clone(), |b, title| b.tooltip(tooltip::text(title)))
                                .on_click(cx.listener(move |this, _, _, cx| this.resume_from_tabs(&id, cx)))
                        })
                        .children(
                            marks
                                .then(|| agent_mark("agent", agent_of(c.agent.as_deref())))
                                .flatten(),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().truncate().child(
                                    (c.title.clone()).unwrap_or_else(|| i18n::text("tabs-history-untitled").into()),
                                ))
                                .child(div().truncate().tw_text_xs().text_color(MUTED_ON_GRAY()).child(second)),
                        )
                        .when(resuming == Some(c.session_id.as_str()), |b| {
                            b.child(loader(
                                SharedString::from(format!("history-resuming-{}", c.session_id)),
                                16.,
                                MUTED_FG(),
                                1.,
                                over,
                            ))
                        })
                        .keyed_if(
                            &stop,
                            (resuming.is_none())
                                .then(|| act(cx, move |this, _, cx| this.resume_from_tabs(&by_key, cx))),
                        )
                        .button_outline()
                }))
                .scrollbars()
                .handle(&history.scroll);
            div()
                .flex()
                .flex_col()
                .min_h_0()
                .children(pickers)
                .child(rows)
                .into_any_element()
        } else if history.list.is_some() {
            div()
                .px_2()
                .py(px(6.))
                .text_color(MUTED_FG())
                .child(i18n::text("tabs-history-empty"))
                .into_any_element()
        } else {
            div().into_any_element()
        };
    (history.stops.stop(History::LIST, cx))
        .around(div().id(History::LIST))
        .debug_selector(|| History::LIST.into())
        .flex()
        .flex_col()
        .p(px(6.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .shadow(TwShadow::Xl.layers())
        .tw_text_sm()
        .occlude()
        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.dismiss_popover(cx)))
        .child(
            div()
                .px_2()
                .pt_1()
                .pb(px(6.))
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(i18n::text("tabs-history")),
        )
        .child(body)
        .when_some(history.error.clone(), |b, error| {
            b.child(
                div()
                    .px_2()
                    .pt(px(6.))
                    .tw_text_xs()
                    .text_color(DESTRUCTIVE())
                    .child(error),
            )
        })
}

/// The header of Gasho. Gasho Canary's is `session_header`'s.
#[cfg(not(feature = "canary"))]
pub fn render_header(live: &Live, detail: &Detail, view: &View<'_>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let over = view.layer;
    // The window is narrow: the top bar has the session's name and state.
    let narrow = view.narrow;
    let open = live.open_session();
    let now = now_ms();
    let HeaderUiState { name, place, meta } = HeaderUiState::new(&HeaderInput {
        machine_id: &detail.transcript().machine,
        session_id: &detail.transcript().session_id,
        open,
        now,
        offset: local_time::offset_seconds((now / 1000.) as i64),
    });
    let mark = open
        .filter(|_| live.machines.shows_agents())
        .and_then(|(_, s)| agent_mark("header-agent", s.agent()));
    let account =
        (open.and_then(|(m, s)| other_account(m, s))).map(|a| (account_name(a).into_owned(), account_title(a)));
    div()
        .debug_selector(|| "session-header".into())
        .flex_none()
        .flex()
        .flex_col()
        .gap_2()
        .px_6()
        .py_3()
        .border_b_1()
        .border_color(border())
        // gasho-web's `BackLink` is an `inline-flex` button on a line of the header's own text (16px,
        // `leading-normal`): the line is 18.5px high, the button 2.5px down it.
        .child(
            div().flex().h(px(18.5)).pt(px(2.5)).child(
                div()
                    .id("back-home")
                    .debug_selector(|| "back-home".into())
                    .flex()
                    .items_center()
                    .gap_1()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .cursor_pointer()
                    .hover_now(|b| b.text_color(FOREGROUND()))
                    .on_click(cx.listener(|this, _, _, cx| this.close_session(cx)))
                    .child(icon("arrow-left", 14., MUTED_FG()))
                    .child(i18n::text("tabs-home")),
            ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .when(!narrow, |b| {
                            b.child(
                                div()
                                    .truncate()
                                    .tw_text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(name),
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .children(mark)
                                .child(
                                    div()
                                        .debug_selector(|| "header-place".into())
                                        .min_w_0()
                                        .truncate()
                                        .child(place),
                                )
                                .children(account.map(|(name, title)| {
                                    div()
                                        .id("header-account")
                                        .debug_selector(|| "header-account".into())
                                        .flex_none()
                                        .min_w_0()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .tooltip(tooltip::text(title))
                                        .child(icon("circle-user-round", 12., MUTED_FG()))
                                        .child(div().max_w(px(224.)).truncate().child(name))
                                })),
                        ),
                )
                .when_some(open, |b, (machine, session)| {
                    b.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_1()
                            .when(super::terminal::added(TERMINAL_TEST, &live.machines.plugins), |b| {
                                b.child(icon_button("header-terminal-test", "terminal", 28., 14.).on_click(
                                    cx.listener(|root, _, window, cx| root.open_terminal(TERMINAL_TEST, window, cx)),
                                ))
                            })
                            .when(!narrow, |b| {
                                b.children(status_badge("header-ping", &live.machines, machine, session, over).map(
                                    |state| div().debug_selector(|| "header-state".into()).flex_none().child(state),
                                ))
                            }),
                    )
                }),
        )
        .when_some(open.zip(meta), |b, ((machine, session), meta)| {
            let plugins = super::trial::plugin_buttons(live, machine, session, view.panel, view.stops, cx);
            let repos_open = view.popover == Some(Popover::Repos);
            b.child(render_meta(
                meta,
                &session.pr_links,
                view.panel,
                repos_open,
                plugins,
                cx,
            ))
        })
}

/// The state of the session over its conversation (gasho-web's `SessionState`): its `StatusBadge`. None while it waits
/// for an answer, which the panel over the message box, its tab, the sidebar and its activity say, nor while its working
/// server is offline, which the conversation says (4rtofl/Gasho.Epic#1751).
pub(super) fn status_badge(
    id: &'static str,
    machines: &Machines,
    machine: &MachineInfo,
    session: &SessionInfo,
    over: &Slots,
) -> Option<AnyElement> {
    shows_status(machine, session)
        .then(|| badge::status_badge(id, session, machines.stopped_by_error(machine, session), over))
}

/// What the session is in, under its name (gasho-web's line of the header): its repositories, or its repository and
/// branch, its files, its pull requests, when it was last used, its cost.
#[cfg(not(feature = "canary"))]
fn render_meta(
    meta: HeaderMeta<'_>,
    pr_links: &[PrLink],
    panel: &SidePanel,
    repos_open: bool,
    plugins: Vec<(f64, AnyElement)>,
    cx: &Context<Root>,
) -> gpui::Div {
    // The plugins' items go between these by their order, as gasho-web's: the repository at 100, the
    // branch at 200, the files at 400, the pull requests at 800, the last activity at 900 and the cost at 1000.
    let mut plugins = plugins.into_iter().peekable();
    let mut plugins_before = |order: f64| -> Vec<AnyElement> {
        std::iter::from_fn(|| plugins.next_if(|(of, _)| *of < order))
            .map(|(_, item)| item)
            .collect()
    };
    // On a device used by touch, one longer than the window is cut at its edge.
    let cut = touch::on();
    let item = || {
        div()
            .flex()
            .items_center()
            .gap_1()
            .flex_none()
            .when(cut, |b| b.max_w_full())
    };
    let name = |text: SharedString| {
        if cut {
            div().min_w_0().truncate().child(text).into_any_element()
        } else {
            text.into_any_element()
        }
    };
    // `underline-offset-2 hover:text-foreground hover:underline`, in the foreground while what it opens is open.
    let link = |id: &'static str, lit: bool| {
        item()
            .id(id)
            .debug_selector(move || id.into())
            .cursor_pointer()
            .when(lit, |b| b.text_color(FOREGROUND()))
            .hover_group(id)
            .hover_now(|b| b.text_color(FOREGROUND()).underline())
    };
    let graph_open = matches!(panel, SidePanel::Graph { .. });
    let files_open = matches!(panel, SidePanel::Folder { .. } | SidePanel::File { .. });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .children(plugins_before(100.))
        // A folder of several repositories shows "複数のリポジトリ…" and "ブランチ…"; one that holds exactly one shows it
        // as if the session worked in it.
        .map(|b| match meta.repo {
            HeaderRepo::Several(repos) => b.child(repo_picker(repos, repos_open, cx)).child(
                item().child(icon("git-branch", 14., MUTED_FG())).child(
                    link("meta-branches", graph_open)
                        .tooltip(tooltip::text(i18n::text("tabs-branches-tip")))
                        .on_click(cx.listener(|this, _, _, cx| this.open_graph(None, cx)))
                        .child(i18n::text("tabs-branches")),
                ),
            ),
            HeaderRepo::One {
                name: repo,
                url: Some(url),
            } => {
                let url = url.to_owned();
                b.child(
                    item()
                        .id("meta-repo")
                        .debug_selector(|| "meta-repo".into())
                        .cursor_pointer()
                        .hover_now(|b| b.text_color(FOREGROUND()))
                        .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                        .child(name(repo.into())),
                )
            }
            HeaderRepo::One { name: repo, url: None } => {
                b.child(item().debug_selector(|| "meta-repo".into()).child(name(repo.into())))
            }
        })
        .children(plugins_before(200.))
        .when_some(meta.branch, |b, branch| {
            let tree = branch.repo_url.map(|url| hub::branch_url(url, branch.name));
            let repo = branch.repo.map(str::to_owned);
            b.child(
                item()
                    .child(icon("git-branch", 14., MUTED_FG()))
                    .child(
                        link("meta-branch-graph", graph_open)
                            .tooltip(tooltip::text(i18n::text("tabs-branch-tip")))
                            .on_click(cx.listener(move |this, _, _, cx| this.open_graph(repo.clone(), cx)))
                            // The icon before it and the button after it stay.
                            .when(cut, |b| b.flex_shrink(1.).min_w_0())
                            .child(name(branch.name.to_owned().into())),
                    )
                    .when_some(tree, |b, url| {
                        b.child(
                            div()
                                .id("meta-branch-link")
                                .debug_selector(|| "meta-branch-link".into())
                                .when(cut, |b| b.flex_none())
                                .size(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .cursor_pointer()
                                .tooltip(tooltip::text(i18n::text("tabs-branch-on-github")))
                                .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                                .hover_group("meta-branch-link")
                                .hover_now(|b| b.bg(HIGHLIGHT()))
                                .child(
                                    icon("external-link", 12., MUTED_FG())
                                        .group_hover_now("meta-branch-link", |icon| icon.text_color(FOREGROUND())),
                                ),
                        )
                    }),
            )
        })
        .children(plugins_before(400.))
        // gasho-daemon 0.11 reads and writes the files of the session's folder.
        .when(meta.files, |b| {
            b.child(
                link("meta-files", files_open)
                    .tooltip(tooltip::text(i18n::text("tabs-files-tip")))
                    .on_click(cx.listener(|this, _, _, cx| this.open_folder(String::new(), cx)))
                    .child(
                        icon("folder-open", 14., if files_open { FOREGROUND() } else { MUTED_FG() })
                            .group_hover_now("meta-files", |icon| icon.text_color(FOREGROUND())),
                    )
                    .child(i18n::text("tabs-files")),
            )
        })
        .children(plugins_before(800.))
        .children(pr_links.iter().enumerate().map(|(i, pr)| {
            let url = pr.url.clone();
            let group = SharedString::from(format!("meta-pr-{i}"));
            item()
                .id(("meta-pr", i))
                .debug_selector({
                    let group = group.clone();
                    move || group.to_string()
                })
                .when(!pr.repository.is_empty(), |b| {
                    b.tooltip(tooltip::text(pr.repository.clone()))
                })
                .when(!url.is_empty(), |b| {
                    b.cursor_pointer()
                        .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                })
                .hover_group(group.clone())
                .hover_now(|b| b.text_color(FOREGROUND()))
                .child(
                    icon("git-pull-request", 14., MUTED_FG())
                        .group_hover_now(group, |icon| icon.text_color(FOREGROUND())),
                )
                .child(format!("#{}", pr.number))
        }))
        .children(plugins_before(900.))
        .children(meta.last_activity.map(|said| item().child(said)))
        .children(plugins_before(1000.))
        .children(meta.cost.map(|said| item().child(said)))
        .children(plugins.map(|(_, item)| item))
}

/// "複数のリポジトリ…" (gasho-web's `RepoPicker`), and while it is open, the repositories in the session's folder.
#[cfg(not(feature = "canary"))]
fn repo_picker(repos: &[SessionRepo], open: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .relative()
        .flex_none()
        .child(
            div()
                .id("meta-repos")
                .debug_selector(|| "meta-repos".into())
                .cursor_pointer()
                .when(open, |b| b.text_color(FOREGROUND()))
                .tooltip(tooltip::text(i18n::text("tabs-repos-tip")))
                .hover_now(|b| b.text_color(FOREGROUND()).underline())
                .on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::Repos, cx)))
                .child(i18n::text("tabs-repos")),
        )
        .when(open, |b| b.child(repo_list(repos, 16., 1, cx)))
}

/// The repositories in the session's folder, 6px under what opened them, `under` px high: picking one opens it on
/// GitHub. It is drawn at `priority` among what is deferred.
pub(super) fn repo_list(
    repos: &[SessionRepo],
    under: f32,
    priority: usize,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let rows = repo_rows(repos, |row, _, url| {
        row.on_click(cx.listener(move |this, _, _, cx| {
            cx.open_url(&url);
            this.close_popover(cx);
        }))
        .into_any_element()
    });
    deferred(touch::fit(
        div()
            .id("repos-popover")
            .debug_selector(|| "repos-popover".into())
            .absolute()
            .top(px(under + 6.))
            .left_0()
            .w(px(320.))
            .flex()
            .flex_col()
            .p(px(6.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(SURFACE())
            .shadow(TwShadow::Xl.layers())
            .tw_text_sm()
            .text_color(FOREGROUND())
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.dismiss_popover(cx)))
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .pb(px(6.))
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text_with(
                        "tabs-repos-count",
                        [("count", i18n::plain(repos.len()))],
                    )),
            )
            .child(
                div()
                    .id("repos-list")
                    // The popover's heading, padding and border, and its margin, beside it.
                    .max_h(touch::at_most(320., 60.))
                    .scroll_down()
                    .flex()
                    .flex_col()
                    .children(rows),
            ),
        8.,
    ))
    .with_priority(priority)
}

/// A row for each of the repositories: one on GitHub, of its place in the list and its page, is what `opens` makes of
/// it; the others tell they are not there.
pub(super) fn repo_rows(
    repos: &[SessionRepo],
    opens: impl Fn(Hovered<Stateful<gpui::Div>>, usize, String) -> AnyElement,
) -> Vec<AnyElement> {
    let text = |repo: &SessionRepo, muted: bool| {
        let detail = i18n::in_a_row(
            [
                repo.github.as_ref().map(|g| format!("{}/{}", g.owner, g.name)),
                repo.branch.clone(),
            ]
            .into_iter()
            .flatten(),
        );
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if muted { MUTED_FG() } else { FOREGROUND() })
                    .child(repo.path.clone()),
            )
            .when(!detail.is_empty(), |b| {
                b.child(div().truncate().tw_text_xs().text_color(MUTED_ON_GRAY()).child(detail))
            })
    };
    let row = |(i, repo): (usize, &SessionRepo)| {
        let row = div().flex().items_center().gap_2().px_2().py(px(6.));
        match repo
            .github
            .as_ref()
            .map(|g| g.url.clone())
            .filter(|url| !url.is_empty())
        {
            Some(url) => {
                let row = row
                    .id(("repo-pick", i))
                    .debug_selector(move || format!("repo-pick-{i}"))
                    .rounded(px(RADIUS_LG))
                    .cursor_pointer()
                    .hover_now(|b| b.bg(HIGHLIGHT()))
                    .child(text(repo, false))
                    .child(icon("external-link", 14., MUTED_FG()));
                opens(row, i, url)
            }
            None => row
                .id(("repo-pick", i))
                .debug_selector(move || format!("repo-pick-{i}"))
                .tooltip(tooltip::text(i18n::text("tabs-repo-without-github-tip")))
                .child(text(repo, true))
                .child(
                    div()
                        .flex_none()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(i18n::text("tabs-repo-without-github")),
                )
                .into_any_element(),
        }
    };
    repos.iter().enumerate().map(row).collect()
}

#[cfg(all(test, target_os = "linux"))]
mod key_tests;

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// The working server m1, `connected` or not, running `sessions`, with `notifications`; the home shows those of
    /// `kinds` (all without).
    fn machines(connected: bool, sessions: Value, notifications: Value, kinds: Option<&[&str]>) -> Machines {
        let mut machines = Machines::default();
        machines.list = vec![
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": connected, "sessions": sessions}))
                .unwrap(),
        ]
        .into();
        machines.notifications = serde_json::from_value(notifications).unwrap();
        machines.server = kinds.map(|kinds| serde_json::from_value(json!({"homeNotificationKinds": kinds})).unwrap());
        machines
    }

    /// The dots of m1's sessions, in its order.
    fn dots(machines: &Machines) -> Vec<StatusDot> {
        let unread = Unread::of(machines);
        let machine = &machines.list[0];
        machine
            .sessions
            .iter()
            .map(|s| session_status_dot(machine, s, &unread))
            .collect()
    }

    // 4rtofl/Gasho.Epic#1753: not the green dot of one at rest, nor the bell of what was not read.
    #[test]
    fn a_session_an_error_stopped_has_the_mark_of_an_error_in_place_of_its_dot() {
        let idle = json!([{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]);
        let told = json!([{"id": "n1", "machine": "m1", "sessionId": "s1", "kind": "error", "title": "n1"}]);
        let mut machines = machines(true, idle, told, None);
        let mut event = |event: &str| {
            machines.apply(gasho_gpui::state::HubToClient::Event {
                event: serde_json::from_value(json!({"machine": "m1", "sessionId": "s1", "event": event})).unwrap(),
            });
            dots(&machines)
        };
        assert_eq!(event("StopFailure"), [StatusDot::Failed]);
        assert_eq!(event("UserPromptSubmit"), [StatusDot::Bell]);
    }

    #[test]
    fn a_session_s_dot_has_the_color_and_the_ping_of_gasho_web_s_session_dot() {
        let dot = |color, ping| StatusDot::Dot { color, ping };
        for (connected, session, want) in [
            (true, json!({"status": "busy"}), dot(rgb(AMBER), Ping::Pinging)),
            (true, json!({"status": "waiting"}), dot(rgb(AMBER), Ping::Pinging)),
            // Claude Code coming back is shown working, as is work going on in the background.
            (
                true,
                json!({"status": "idle", "hibernation": "resuming"}),
                dot(rgb(AMBER), Ping::Pinging),
            ),
            (
                true,
                json!({"status": "idle", "background": [{"id": "b1", "kind": "shell"}]}),
                dot(rgb(AMBER), Ping::Pinging),
            ),
            (
                true,
                json!({"status": "idle", "hibernation": "hibernated", "background": [{"id": "b1", "kind": "shell"}]}),
                dot(rgb(EMERALD), Ping::Still),
            ),
            (true, json!({"status": "idle"}), dot(rgb(EMERALD), Ping::Still)),
            (true, json!({"status": "unknown"}), dot(UNKNOWN_DOT(), Ping::Still)),
            (
                false,
                json!({"status": "busy", "hibernation": "resuming"}),
                dot(UNKNOWN_DOT(), Ping::Still),
            ),
        ] {
            let mut s = json!({"sessionId": "s1", "cwd": "/repo", "managed": true});
            s.as_object_mut().unwrap().extend(session.as_object().unwrap().clone());
            assert_eq!(
                dots(&machines(connected, json!([s]), json!([]), None)),
                [want],
                "{s} {connected}"
            );
        }
    }

    #[test]
    fn a_bell_stands_in_place_of_the_dot_of_a_session_with_a_notification_not_read_of_a_kind_the_home_shows() {
        fn notification(id: &str, machine: &str, session: &str, kind: &str, read: bool) -> Value {
            json!({"id": id, "machine": machine, "sessionId": session, "kind": kind, "title": id, "read": read})
        }
        let session = |id: &str, previous: &[&str]| {
            json!({
                "sessionId": id, "cwd": "/repo", "managed": true, "status": "busy", "previousSessionIds": previous
            })
        };
        let sessions = json!([
            session("s1", &[]),
            // Its notification came before /clear, under the id it had then.
            session("s2", &["s0"]),
            session("s3", &[]),
            session("s4", &[]),
            session("s5", &[]),
        ]);
        let notifications = json!([
            notification("n1", "m1", "s1", "done", false),
            notification("n2", "m1", "s0", "permission", false),
            notification("n3", "m1", "s3", "done", true),
            notification("n4", "m1", "s4", "idle", false),
            notification("n5", "m2", "s5", "done", false),
        ]);
        let pinging = StatusDot::Dot {
            color: rgb(AMBER),
            ping: Ping::Pinging,
        };
        let bells = [StatusDot::Bell, StatusDot::Bell, pinging, pinging, pinging];
        let kinds = Some(&["done", "permission"][..]);
        assert_eq!(
            dots(&machines(true, sessions.clone(), notifications.clone(), kinds)),
            bells
        );

        // What was not read stays so while the working server is offline.
        let offline = StatusDot::Dot {
            color: UNKNOWN_DOT(),
            ping: Ping::Still,
        };
        assert_eq!(
            dots(&machines(false, sessions.clone(), notifications.clone(), kinds)),
            [StatusDot::Bell, StatusDot::Bell, offline, offline, offline]
        );
        // The home shows every kind: the notification of s4 too.
        assert_eq!(dots(&machines(true, sessions, notifications, None))[3], StatusDot::Bell);
    }

    #[test]
    fn each_agent_has_a_mark_of_its_own_icon_and_color() {
        use gpui::AssetSource;

        let marks = [CLAUDE, CODEX, ANTIGRAVITY, QWEN].map(|agent| agent_icon(agent).unwrap());
        for (i, (name, color)) in marks.iter().enumerate() {
            assert!(!marks[..i].iter().any(|(n, c)| n == name || c == color), "{name}");
            let svg = super::super::icons::Icons.load(&format!("icons/{name}.svg")).unwrap();
            assert!(svg.is_some(), "{name} is drawn");
        }
        assert_eq!(agent_icon(QWEN), Some(("agent-qwen", 0x082dff)));
        let inner = super::super::icons::Icons
            .load("icons/agent-qwen-mark.svg")
            .unwrap()
            .unwrap();
        let svg = std::str::from_utf8(&inner).unwrap();
        assert!(svg.contains(r#"viewBox="0 0 24 24""#));
        assert!(svg.contains("translate(4.8 4.8) scale(0.6)"));
        assert!(svg.contains(r#"fill-rule="evenodd""#));
        assert_eq!(agent_icon("gemini"), None);
    }
}

/// gasho-web's `SessionHistory` where an API connection can be picked.
#[cfg(test)]
mod history_accounts {
    use gasho_gpui::state::PastConversation;
    use serde_json::{Value, json};

    use super::*;

    fn machine(accounts: Value) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true, "canPickAccount": true,
            "accounts": {"claude": {"accounts": accounts}}
        }))
        .unwrap()
    }

    fn api() -> Value {
        json!({"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}})
    }

    fn list() -> Vec<PastConversation> {
        vec![PastConversation {
            session_id: "c1".into(),
            agent: None,
            title: None,
            cwd: "/app".into(),
            last_activity_at: 0.,
        }]
    }

    fn labels(m: &MachineInfo) -> Vec<(&'static str, Vec<String>)> {
        history_pickers(&list(), m)
            .into_iter()
            .map(|(agent, choices)| {
                let options = history_options(&choices).into_iter().map(|o| o.label.to_string());
                (agent, options.collect())
            })
            .collect()
    }

    // 「使えるアカウントが API 接続 1 件だけのとき、4 箇所でそのアカウントを選べ」 and 「API 接続が
    // `<名前> · <モデル名>` と出る」: the past conversations' field offers an API connection even alone, named by
    // `accountChoiceName`.
    #[test]
    fn the_past_conversations_offer_an_api_connection_alone_named_with_its_model() {
        let alone = machine(json!([{"id": "home", "status": "loginRequired", "default": true}, api()]));
        assert_eq!(
            labels(&alone),
            [(
                CLAUDE,
                vec!["会話のときのアカウント".to_owned(), "社内 · qwen3".to_owned()]
            )]
        );
        let both = machine(json!([
            {"id": "home", "status": "available", "default": true, "email": "home@example.com"},
            api()
        ]));
        assert_eq!(
            labels(&both),
            [(
                CLAUDE,
                vec![
                    "会話のときのアカウント".to_owned(),
                    "home@example.com".to_owned(),
                    "社内 · qwen3".to_owned()
                ]
            )]
        );
    }
}

#[cfg(test)]
mod place {
    use super::history_place;

    // gasho-web's `where` of `SessionHistory`: nothing for the worktree's own folder, the path from it inside it.
    #[test]
    fn a_past_conversation_tells_where_it_ran_from_the_worktree() {
        assert_eq!(history_place("/app-wt", Some("/app-wt")), None);
        assert_eq!(history_place("/app-wt/web/src", Some("/app-wt")), Some("web/src"));
        assert_eq!(history_place("/app-wt-2", Some("/app-wt")), Some("/app-wt-2"));
        assert_eq!(history_place("/elsewhere", Some("/app-wt")), Some("/elsewhere"));
        assert_eq!(history_place("/app-wt", None), Some("/app-wt"));
    }
}

/// gasho-web's `SessionHistory`: the accounts above the list, the account a conversation opens with, and what a resume
/// warns of with 「開く」.
#[cfg(all(test, target_os = "linux"))]
mod history {
    use gasho_gpui::state::PastConversation;
    use gpui::{TestAppContext, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::sidebar::heading::tests::{connect, live, machine};
    use super::super::tests::{hub_event, root_for_test};
    use super::*;

    fn past(id: &str, agent: Option<&str>, cwd: &str) -> PastConversation {
        PastConversation {
            session_id: id.into(),
            agent: agent.map(str::to_owned),
            title: Some(format!("{id} の会話")),
            cwd: cwd.into(),
            last_activity_at: 0.,
        }
    }

    fn history(root: &mut Root) -> &mut History {
        let live = live(root);
        live.detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history)
    }

    #[test]
    fn a_conversation_opens_again_with_the_account_picked_for_its_agent_and_tells_a_warning_before_going_to_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            live(&mut root).machines.list = vec![machine()].into();
            root.popover = Some(Popover::History);
            history(&mut root).list = Some(vec![
                past("c1", None, "/app-wt"),
                past("c2", Some(CODEX), "/app-wt/web"),
            ]);
            root
        });
        cx.simulate_resize(size(px(1440.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        // Claude Code's second account can be picked on m1, Codex's cannot: one field, named for its agent where
        // the marks of the agents are shown.
        assert!(cx.debug_bounds("history-account-claude-field").is_some());
        assert!(cx.debug_bounds("history-account-codex-field").is_none());

        root.update(cx, |root, cx| {
            // A git worktree's: the folders inside it are read too (gasho-web's `worktree.subfolders`).
            let sent = connect(root, "session.history", cx);
            let list = history(root).list.take();
            root.read_tab_history(cx);
            let wire = sent().expect("session.history");
            assert_eq!((&wire["cwd"], &wire["subfolders"]), (&json!("/app-wt"), &json!(true)));
            let history = history(root);
            (history.reading, history.list) = (None, list);
        });
        root.update(cx, |root, cx| {
            let sent = connect(root, "session.resume", cx);
            root.pick_history_account(CLAUDE, Some("a1".into()), cx);
            root.resume_from_tabs("c1", cx);
            let wire = sent().expect("session.resume");
            assert_eq!((&wire["sessionId"], &wire["account"]), (&json!("c1"), &json!("a1")));
            history(root).resuming = None;
            root.resume_from_tabs("c2", cx);
            let wire = sent().expect("session.resume");
            assert_eq!(wire.get("account"), None, "Codex's: the account it ran with");

            root.ws_event(
                hub_event(json!({
                    "type": "command.result", "requestId": wire["requestId"], "machine": "m1",
                    "result": {"ok": true, "sessionId": "s2", "warning": "既定のモデルを使えません"}
                })),
                cx,
            );
            assert_eq!(
                history(root)
                    .notice
                    .as_ref()
                    .map(|(id, text)| (id.as_str(), text.as_ref())),
                Some(("s2", "既定のモデルを使えません"))
            );
            assert!(matches!(&live(root).route, Route::Session { session_id, .. } if session_id == "s1"));
        });
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let open = cx
            .debug_bounds("history-notice-open")
            .expect("「開く」 under the warning");
        assert!(cx.debug_bounds("history-list").is_none(), "in place of the list");
        cx.simulate_click(open.center(), gpui::Modifiers::none());
        cx.run_until_parked();
        root.update(cx, |root, _| {
            assert!(matches!(&live(root).route, Route::Session { session_id, .. } if session_id == "s2"));
            assert_eq!(root.popover, None);
        });
    }

    // gasho-web's `sendCommand` answers what it cannot send with the reason alone: the tabs' 「＋」 and a heading's tell
    // it with no words of their own before it.
    #[test]
    fn a_launch_that_cannot_be_sent_from_a_plus_says_only_why() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            live(root).machines.list = vec![machine()].into();
            let unsent = live(root);
            let why = unsent
                .send(&gasho_gpui::launch::Launch::at("m1", "/app-wt").message("r", false, &unsent.machines))
                .expect_err("no gasho-hub in a test")
                .to_string();
            let why = Some(why.as_str());

            root.launch_in_worktree_as(None, None, cx);
            assert_eq!(live(root).tab_launch_error.as_deref(), why);
            root.launch_in(&worktree::key("m1", "/app"), None, None, cx);
            let launcher = root.launcher(cx).expect("the launch form");
            assert_eq!(launcher.error.as_deref(), why);
        });
    }

    // gasho-web's `SessionHistory`: its button opens the list only on a working server connected that both lists the
    // past conversations and starts sessions (`canResume`, `canLaunch`), and says nothing while it cannot be pressed
    // (`disabled:pointer-events-none`); the list is no wider than the window less 24px (`max-w-[calc(100vw-24px)]`),
    // and is read again as the connection to the Gasho server comes back while it is open.
    #[test]
    fn the_past_conversations_open_where_sessions_start_fit_the_window_and_are_read_again_on_connecting() {
        use gasho_gpui::ws;
        use gpui::Modifiers;

        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let mut m = machine();
            m.can_resume = true;
            m.can_launch = false;
            live(&mut root).machines.list = vec![m].into();
            root
        });
        cx.simulate_resize(size(px(1440.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let button = cx.debug_bounds("tabs-history").expect("the button");
        cx.simulate_click(button.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            root.read_with(cx, |root, _| root.popover),
            None,
            "no session starts there"
        );

        root.update(cx, |root, cx| {
            live(root).machines.list[0].can_launch = true;
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_click(button.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(root.read_with(cx, |root, _| root.popover), Some(Popover::History));
        let popover = cx.debug_bounds("history-popover").expect("the list");
        assert_eq!(popover.size.width, px(384.));

        cx.simulate_resize(size(px(360.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let popover = cx.debug_bounds("history-popover").expect("the list");
        assert_eq!(popover.size.width, px(360. - 24.));

        root.update(cx, |root, cx| {
            let sent = connect(root, "session.history", cx);
            root.ws_event(ws::Event::Connected, cx);
            assert!(sent().is_some(), "read again");
            root.popover = None;
            root.ws_event(ws::Event::Connected, cx);
            assert_eq!(sent(), None, "closed: not read");
        });
    }

    // Radix's `Popover` as gasho-web's `SessionHistory` places it (`align="start" sideOffset={4}
    // collisionPadding={12}`, `w-96 max-w-[calc(100vw-24px)]`, `max-h-(--radix-popover-content-available-height)`):
    // 4px under its button, at its left, moved in to keep 12px from the window's sides even where it would stay in the
    // window (`shift`), yet beside its button (`limitShift`), and no taller than the room under it less 12px.
    #[test]
    fn the_past_conversations_open_under_their_button_12px_inside_the_window() {
        let window = size(px(1000.), px(600.));
        let button = |x: f32| gpui::Bounds::new(point(px(x), px(0.)), size(px(36.), px(36.)));
        let frame = |x: f32| history_frame(button(x), window);
        assert_eq!(
            frame(300.),
            gpui::Bounds::new(point(px(300.), px(40.)), size(px(384.), px(548.))),
            "room on its right"
        );
        assert_eq!(frame(610.).origin.x, px(604.), "6px short of the window's edge");
        assert_eq!(frame(4.).origin.x, px(12.));
        assert_eq!(frame(-40.).origin.x, px(-4.), "its button scrolled out at the left");
        assert_eq!(
            history_frame(button(16.), size(px(360.), px(600.))),
            gpui::Bounds::new(point(px(12.), px(40.)), size(px(336.), px(548.))),
            "a window 360 wide"
        );
        assert_eq!(
            history_frame(button(300.), size(px(1000.), px(300.))).size.height,
            px(248.)
        );
    }

    /// The history button and the past conversations' list, drawn in a window `width` by `height`.
    fn history_drawn(
        root: &gpui::Entity<Root>,
        cx: &mut gpui::VisualTestContext,
        width: f32,
        height: f32,
    ) -> (gpui::Bounds<Pixels>, gpui::Bounds<Pixels>) {
        cx.simulate_resize(size(px(width), px(height)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let button = cx.debug_bounds("tabs-history").expect("the button");
        let list = cx.debug_bounds("history-popover").expect("the list");
        (button, list)
    }

    // gasho-web's `title={c.title}`.
    #[test]
    fn a_past_conversation_s_whole_title_is_said_under_the_pointer() {
        let mut app = TestAppContext::single();
        let title = "入力欄の道具とメニューを揃える ".repeat(8);
        let mut c1 = past("c1", None, "/app-wt");
        c1.title = Some(title.clone());
        let mut c2 = past("c2", None, "/app-wt");
        c2.title = None;
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            live(&mut root).machines.list = vec![machine()].into();
            root.popover = Some(Popover::History);
            history(&mut root).list = Some(vec![c1, c2]);
            root
        });
        history_drawn(&root, cx, 1440., 900.);
        let said = tooltip::said_over(cx, "history-c1").expect("it says its title");
        assert_eq!(said.0, title);
        assert!(tooltip::said_over(cx, "history-c2").is_none(), "it has none");
    }

    // Nothing before what went wrong.
    #[test]
    fn a_past_conversation_that_cannot_be_asked_for_says_why_alone() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                live(root).machines.list = vec![machine()].into();
                let why = live(root)
                    .send(&ClientToHub::SessionInterrupt {
                        request_id: "r".into(),
                        machine: "m1".into(),
                        session_id: "s1".into(),
                    })
                    .expect_err("the tests' window has no connection")
                    .to_string();
                root.resume_from_tabs("c1", cx);
                assert_eq!(history(root).error.as_ref().map(|e| e.to_string()), Some(why.clone()));
                root.read_tab_history(cx);
                assert_eq!(history(root).error.as_ref().map(|e| e.to_string()), Some(why));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // The list placed as Radix places it, by where its button is drawn: under it at its left in a wide window; in
    // from the window's edge where it would begin short of 12px from it; and in a low window, its foot 12px above the
    // window's, its rows scrolling.
    #[test]
    fn the_past_conversations_keep_12px_inside_the_window_where_their_button_is_drawn() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            live(&mut root).machines.list = vec![machine()].into();
            root.popover = Some(Popover::History);
            history(&mut root).list = Some((0..12).map(|i| past(&format!("c{i}"), None, "/app-wt")).collect());
            root
        });
        let (button, list) = history_drawn(&root, cx, 1440., 900.);
        assert_eq!(list.origin, point(button.left(), button.bottom() + px(4.)));
        assert!(list.bottom() < px(900. - 12.), "room enough: {list:?}");

        // A narrow window's button is 8px in (`px-2`): the list goes in to 12px from the window's left.
        let (button, list) = history_drawn(&root, cx, 400., 900.);
        assert_eq!(button.left(), px(8.), "it would begin 4px short of 12");
        assert_eq!((list.left(), list.right()), (px(12.), px(388.)));

        let (button, list) = history_drawn(&root, cx, 1440., 400.);
        assert_eq!(list.top(), button.bottom() + px(4.));
        assert_eq!(list.bottom(), px(400. - 12.));
        let rows = cx.debug_bounds("history-list").expect("the rows");
        assert!(rows.bottom() < list.bottom(), "the rows scroll inside it: {rows:?}");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod dragging {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use gasho_gpui::config::{self, Config};
    #[cfg(feature = "canary")]
    use gasho_gpui::{state::result_lost, ws};
    use gpui::{Bounds, Entity, Modifiers, ScrollDelta, TestAppContext, VisualTestContext, point, size};
    use serde_json::{Value, json};

    use super::super::dialogs::{MenuAction, SessionAction, menu_actions};
    use super::super::parts::window_for_test;
    use super::super::test_hub::temp_dir;
    #[cfg(feature = "canary")]
    use super::super::test_hub::ws_hub;
    use super::super::tests::root_for_test;
    #[cfg(feature = "canary")]
    use super::super::tests::{connect_for_test, hub_event};
    use super::*;

    #[cfg(feature = "canary")]
    mod subtask_tests;

    const S: [&str; 3] = ["s1", "s2", "s3"];

    fn repo() -> String {
        worktree::key("m1", "/repo")
    }

    /// The tabs of /repo not pinned, dragged among themselves.
    fn others() -> TabList {
        TabList {
            worktree: repo(),
            kind: TabKind::Others,
        }
    }

    /// A `gpui.json` of the test's own holding `tab_order`.
    fn config_file(tab_order: BTreeMap<String, Vec<String>>) -> PathBuf {
        let path = temp_dir("tab-order").join("gpui.json");
        let config = Config {
            server: "http://127.0.0.1:7742".into(),
            device: None,
            chat_text_size: None,
            notify: None,
            sidebar: Default::default(),
            home_tile_order: Vec::new(),
            tab_order,
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            panel_flags: Default::default(),
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            sent_cards: Vec::new(),
            island_header: false,
            github_ref_context: None,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
        };
        config::save(&path, &config).unwrap();
        path
    }

    /// A window `width` wide on s1 of m1, whose worktree /repo runs `sessions` (started in that order), with the tabs'
    /// orders as `path` holds them, as the app opens with them.
    fn window<'a>(
        app: &'a mut TestAppContext,
        path: &Path,
        sessions: &[&str],
        width: f32,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let sessions: Vec<Value> = sessions.iter().map(|id| json!({"sessionId": id})).collect();
        window_of(app, path, &sessions, width)
    }

    /// m1, which can pin the tabs, running `sessions` in /repo, started in that order: each its `sessionId` and what
    /// else it tells besides being an idle session started from Gasho.
    fn machine_of(sessions: &[Value]) -> Value {
        let sessions: Vec<Value> = sessions
            .iter()
            .enumerate()
            .map(|(i, told)| {
                let session = json!({"cwd": "/repo", "managed": true, "status": "idle", "startedAt": i});
                with(session, told.clone())
            })
            .collect();
        json!({"id": "m1", "name": "box", "connected": true, "canPinSessions": true, "sessions": sessions})
    }

    /// `session` with the fields `more`.
    fn with(mut session: Value, more: Value) -> Value {
        let Value::Object(more) = more else {
            panic!("fields: {more}")
        };
        session.as_object_mut().expect("a session").extend(more);
        session
    }

    /// The session c1, which the orchestrator s1 of the same folder handed work to, with the fields `more`.
    fn subtask(more: Value) -> Value {
        let session = json!({
            "sessionId": "c1", "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": "c1"}
        });
        with(session, more)
    }

    /// [`window`] of [`machine_of`] `sessions`.
    fn window_of<'a>(
        app: &'a mut TestAppContext,
        path: &Path,
        sessions: &[Value],
        width: f32,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let machine = machine_of(sessions);
        let saved = config::load(path).unwrap().unwrap();
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.path = Ok(path.to_owned());
            root.update_tabs(cx, |tabs| *tabs = TabSort::new(saved.tab_order));
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![serde_json::from_value(machine).unwrap()].into();
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        (root, cx)
    }

    fn tab(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
        // gpui looks up only a `&'static str`.
        cx.debug_bounds(format!("tab-{id}").leak()).expect("the tab is drawn")
    }

    /// The tabs from left to right.
    fn shown(cx: &mut VisualTestContext, ids: &[&str]) -> Vec<String> {
        let mut tabs: Vec<(Pixels, String)> = ids.iter().map(|&id| (tab(cx, id).left(), id.to_owned())).collect();
        tabs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        tabs.into_iter().map(|(_, id)| id).collect()
    }

    fn saved(path: &Path) -> BTreeMap<String, Vec<String>> {
        config::load(path).unwrap().unwrap().tab_order
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|&id| id.to_owned()).collect()
    }

    // gasho-web's `dismissOutside`: the banner closed over the conversations open outside Gasho stays closed in the
    // next run, while only they are open.
    #[test]
    fn the_banner_of_the_conversations_outside_closed_is_kept_for_the_next_run() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 900.);
        root.update(cx, |root, cx| root.dismiss_outside(&repo(), ids(&["o1"]), cx));
        let kept = config::load(&path).unwrap().unwrap().outside_dismissed;
        assert!(!kept.is_visible(&repo(), &ids(&["o1"])));
        assert!(kept.is_visible(&repo(), &ids(&["o1", "o2"])));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#1310: the first tab on the right, and a tab dragged over the others there.
    #[test]
    fn the_tabs_lie_from_the_right_and_are_dragged_so_where_the_language_is_read_from_the_right() {
        gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::HEBREW);
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 1400.);
        assert_eq!(shown(cx, &S), ["s3", "s2", "s1"]);
        let (s1, s3) = (tab(cx, "s1"), tab(cx, "s3"));
        let none = Modifiers::none();
        cx.simulate_mouse_down(s3.center(), MouseButton::Left, none);
        let to = s1.center() + point(px(10.), px(0.));
        cx.simulate_mouse_move(to, Some(MouseButton::Left), none);
        cx.simulate_mouse_move(to, Some(MouseButton::Left), none);
        assert_eq!(tab(cx, "s3").origin, s1.origin, "no further than the first");
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's tab keeps its `:hover` color as keys are pressed; gpui's `hover` dropped it from a key's press until
    // the pointer moved.
    #[test]
    fn a_tab_under_the_pointer_stays_lit_as_keys_are_pressed() {
        use super::super::anim::hover_seen;

        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 1400.);
        let lit = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            hover_seen::get("tab-s2").expect("the tab is laid out").0
        };
        assert!(!lit(&root, cx));
        let s2 = tab(cx, "s2");
        cx.simulate_mouse_move(s2.center(), None, Modifiers::none());
        assert!(lit(&root, cx), "under the pointer");
        cx.simulate_keystrokes("a");
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert!(lit(&root, cx), "a key leaves it lit");
    }

    #[test]
    fn the_row_s_buttons_and_a_tab_s_x_light_under_the_pointer() {
        use super::super::anim::hover_seen;

        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 1400.);
        let seen = |root: &Entity<Root>, cx: &mut VisualTestContext, id: &str| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            hover_seen::get(id).unwrap_or_else(|| panic!("{id} lights under the pointer"))
        };
        for id in ["tabs-history", "tab-close-s2", "tabs-launch", "tabs-header"] {
            let (lit, at) = seen(&root, cx, id);
            assert!(!lit, "{id}");
            cx.simulate_mouse_move(at.center(), None, Modifiers::none());
            assert!(seen(&root, cx, id).0, "{id}");
        }
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_last_tab_dragged_to_the_front_follows_the_mouse_sideways_and_stays_there_once_opened_again() {
        let path = config_file(BTreeMap::new());
        let none = Modifiers::none();
        let held = Some(MouseButton::Left);
        {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &path, &S, 1400.);
            assert_eq!(shown(cx, &S), S);
            let (s1, s3) = (tab(cx, "s1"), tab(cx, "s3"));
            let tab_before_s2 = tab(cx, "s2").origin;
            assert_eq!(s1.size, s3.size);
            cx.simulate_mouse_down(s3.center(), MouseButton::Left, none);
            // Not yet 4 pixels away: not dragged.
            cx.simulate_mouse_move(s3.center() - point(px(3.), px(0.)), held, none);
            assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
            // Past the first tab and below the row: it follows the pointer sideways only, no further than the first
            // tab, and takes its place at once.
            let to = s1.center() + point(px(-10.), px(30.));
            cx.simulate_mouse_move(to, held, none);
            cx.simulate_mouse_move(to, held, none);
            assert_eq!(tab(cx, "s3").origin, s1.origin);
            // The others make room: s1 is laid out where s2 was.
            let laid = root.read_with(cx, |root, cx| root.tabs(cx).sort.laid(&others(), "s1"));
            assert_eq!(laid.map(|b| b.origin), Some(tab_before_s2));
            assert_eq!(
                root.read_with(cx, |root, cx| root
                    .tabs(cx)
                    .sort
                    .order(&others())
                    .map(<[String]>::to_vec)),
                Some(ids(&["s3", "s1", "s2"]))
            );
            // Let go on it, in the row.
            let on = s1.center() - point(px(10.), px(0.));
            cx.simulate_mouse_move(on, held, none);
            cx.simulate_mouse_up(on, MouseButton::Left, none);
            assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
            // The button let go on it does not open it.
            let open = root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.open_session().map(|(_, s)| s.session_id.clone()),
                _ => None,
            });
            assert_eq!(open.as_deref(), Some("s1"));
        }
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &["s1", "s2", "s3", "s4"], 1400.);
        // Opened again: in that order, and a session started since comes last.
        assert_eq!(shown(cx, &["s1", "s2", "s3", "s4"]), ["s3", "s1", "s2", "s4"]);
        // Where each shows while none slides.
        let slots = ["s3", "s1", "s2"].map(|id| tab(cx, id));

        // Esc while dragged: back where it was, and nothing written.
        let (s1, s2) = (tab(cx, "s1"), tab(cx, "s2"));
        cx.simulate_mouse_down(s2.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(s1.center() + point(px(10.), px(0.)), held, none);
        cx.simulate_mouse_move(s1.center(), held, none);
        assert!(root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        cx.simulate_keystrokes("escape");
        assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        cx.simulate_mouse_up(s1.center(), MouseButton::Left, none);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));

        // Put back in the order they started: nothing is kept.
        let [s3, _, s2] = slots;
        cx.simulate_mouse_down(s3.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(s3.center() + point(px(10.), px(0.)), held, none);
        cx.simulate_mouse_move(s2.center(), held, none);
        cx.simulate_mouse_move(s2.center(), held, none);
        cx.simulate_mouse_up(s2.center(), MouseButton::Left, none);
        assert_eq!(saved(&path), BTreeMap::new());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#1524: a session of the worktree ended on another device while a tab is held.
    #[test]
    fn a_tab_held_as_another_goes_still_follows_the_mouse_and_takes_a_place_among_the_rest() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &["s1", "s2", "s3", "s4"], 1400.);
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        let (s1, s4) = (tab(cx, "s1"), tab(cx, "s4"));
        cx.simulate_mouse_down(s4.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(s4.center() - point(px(10.), px(0.)), held, none);
        assert!(root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));

        let rest: Vec<Value> = ["s1", "s3", "s4"].iter().map(|id| json!({"sessionId": id})).collect();
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![serde_json::from_value(machine_of(&rest)).unwrap()].into();
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("tab-s2").is_none());

        let to = s1.center() - point(px(10.), px(0.));
        cx.simulate_mouse_move(to, held, none);
        cx.simulate_mouse_move(to, held, none);
        assert_eq!(tab(cx, "s4").origin, s1.origin);
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s4", "s1", "s3"]))]));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#1524: gpui calls no `on_mouse_up` after a key until the mouse moves or is pressed, so the
    // button let go after Esc is not heard.
    #[test]
    fn the_first_click_after_a_tab_s_drag_ended_by_esc_opens_the_tab_clicked() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 1400.);
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        let (s2, s3) = (tab(cx, "s2"), tab(cx, "s3"));
        cx.simulate_mouse_down(s3.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(s2.center(), held, none);
        cx.simulate_mouse_move(s2.center(), held, none);
        assert!(root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        cx.simulate_keystrokes("escape");
        assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        cx.simulate_mouse_up(s2.center(), MouseButton::Left, none);
        settle(&root, cx);

        let s2 = tab(cx, "s2");
        cx.simulate_click(point(s2.left() + px(16.), s2.center().y), none);
        let opened = root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            matches!(&live.route, Route::Session { session_id, .. } if session_id == "s2")
        });
        assert!(opened, "the tab clicked opens");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_tab_dragged_while_the_window_goes_to_the_back_is_let_go_where_it_is() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 1400.);
        let (s1, s3) = (tab(cx, "s1"), tab(cx, "s3"));
        let held = Some(MouseButton::Left);
        cx.simulate_mouse_down(s3.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(s1.center(), held, Modifiers::none());
        cx.simulate_mouse_move(s1.center(), held, Modifiers::none());
        root.update(cx, |root, cx| root.window_activation_changed(false, cx));
        assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // The parent's 5 (gasho-web's tabs' `nav`, `px-2 md:px-4`): the row's first button is 8px in from its start in a
    // window narrower than 768px, 16px from there, on a session's page and on a worktree's alike.
    #[test]
    fn the_tabs_are_8px_in_from_the_row_s_start_below_768px_and_16px_from_there() {
        for (width, inset) in [(720., 8.), (767., 8.), (768., 16.), (1280., 16.)] {
            let path = config_file(BTreeMap::new());
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &path, &S, width);
            let inset = px(inset);
            let row = cx.debug_bounds("tabs").expect("the tabs' row");
            let history = cx.debug_bounds("tabs-history").expect("the history's button");
            assert_eq!(history.left() - row.left(), inset, "{width}, a session's");
            root.update(cx, |root, cx| {
                root.go(
                    Route::Worktree {
                        machine: "m1".into(),
                        path: "/repo".into(),
                    },
                    cx,
                )
            });
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            assert!(
                cx.debug_bounds("worktree-name").is_some(),
                "{width}: the worktree's page"
            );
            let row = cx.debug_bounds("tabs").expect("the tabs' row");
            let history = cx.debug_bounds("tabs-history").expect("the history's button");
            assert_eq!(history.left() - row.left(), inset, "{width}, a worktree's");
            std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    #[test]
    fn the_tab_of_the_session_opened_is_scrolled_into_view_from_the_start_of_the_row() {
        let path = config_file(BTreeMap::new());
        let sessions: Vec<String> = (1..=12).map(|i| format!("s{i}")).collect();
        let sessions: Vec<&str> = sessions.iter().map(String::as_str).collect();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &sessions, 900.);
        let row = cx.debug_bounds("tabs").expect("the tabs' row");
        let offset = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.tabs(cx).scroll.offset().x);
        assert_eq!(offset(cx), px(0.));
        assert!(tab(cx, "s12").right() > row.right(), "out of view");
        let open = |cx: &mut VisualTestContext, id: &str| {
            root.update(cx, |root, cx| root.open_session("m1", id, cx));
            cx.run_until_parked();
        };
        // The nearest end of the row, as `scrollIntoView({ inline: "nearest" })`.
        open(cx, "s12");
        assert!(offset(cx) < px(0.));
        let last = tab(cx, "s12");
        assert!((last.right() - row.right()).abs() < px(1.), "{last:?} in {row:?}");
        // Another, in view already: scrolled from the start of the row again, as gasho-web's tabs are made anew, it
        // comes to the end of the row rather than staying where it showed.
        open(cx, "s11");
        let eleventh = tab(cx, "s11");
        assert!(
            (eleventh.right() - row.right()).abs() < px(1.),
            "{eleventh:?} in {row:?}"
        );
        open(cx, "s1");
        assert_eq!(offset(cx), px(0.));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_tab_running_with_an_account_besides_its_agent_s_default_has_its_mark() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &S, 900.);
        let marked = |cx: &mut VisualTestContext| {
            S.iter()
                .filter(|id| cx.debug_bounds(format!("tab-account-{id}").leak()).is_some())
                .copied()
                .collect::<Vec<_>>()
        };
        assert_eq!(marked(cx), [] as [&str; 0]);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "canPickAccount": true,
                    "accounts": {"claude": {"accounts": [
                        {"id": "home", "status": "available", "default": true},
                        {"id": "a1", "status": "available", "default": false, "email": "work@example.com"}
                    ]}},
                    "sessions": [
                        {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 0},
                        {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 1,
                            "account": "a1"},
                        {"sessionId": "s3", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 2,
                            "account": "home"}
                    ]
                }))
                .unwrap(),
            ]
            .into();
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(marked(cx), ["s2"]);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_tab_dragged_near_an_end_of_the_tabs_scrolls_them_sideways() {
        let path = config_file(BTreeMap::new());
        let sessions: Vec<String> = (1..=12).map(|i| format!("s{i}")).collect();
        let sessions: Vec<&str> = sessions.iter().map(String::as_str).collect();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &sessions, 900.);
        let row = cx.debug_bounds("tabs").expect("the tabs' row");
        let first = tab(cx, "s1");
        assert!(tab(cx, "s12").right() > row.right(), "more tabs than the row shows");
        // The "+" comes after the tabs, out of view with them.
        let launch = cx.debug_bounds("tabs-launch").expect("the tabs' +");
        assert!(launch.left() > tab(cx, "s12").right());
        let offset = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.tabs(cx).scroll.offset());
        assert_eq!(offset(cx), point(px(0.), px(0.)));
        let held = Some(MouseButton::Left);
        cx.simulate_mouse_down(first.center(), MouseButton::Left, Modifiers::none());
        let edge = point(row.right() - px(4.), first.center().y);
        cx.simulate_mouse_move(edge, held, Modifiers::none());
        cx.simulate_mouse_move(edge, held, Modifiers::none());
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let scrolled = offset(cx);
        assert!(scrolled.x < px(0.), "{scrolled:?}");
        assert_eq!(scrolled.y, px(0.));
        cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// The tabs' offset across, after a turn of the wheel by `delta` over their row with `modifiers`.
    fn wheel(root: &Entity<Root>, cx: &mut VisualTestContext, delta: ScrollDelta, modifiers: Modifiers) -> Pixels {
        let row = cx.debug_bounds("tabs").expect("the tabs' row");
        cx.simulate_event(ScrollEvent {
            position: row.center(),
            delta,
            modifiers,
            ..Default::default()
        });
        cx.run_until_parked();
        root.read_with(cx, |root, cx| root.tabs(cx).scroll.offset().x)
    }

    // gasho-web's `useWheelScroll` on the tabs: a mouse's wheel turned down over them scrolls them right and up left, a
    // line as 16px, and a move mostly down by the move down alone; a move mostly across and one with Shift are the
    // row's own, as a browser's; at an end, the wheel turned on to it moves them no further.
    #[test]
    fn a_wheel_turned_over_the_tabs_scrolls_them_across_as_on_gasho_web() {
        let path = config_file(BTreeMap::new());
        let sessions: Vec<String> = (1..=30).map(|i| format!("s{i}")).collect();
        let sessions: Vec<&str> = sessions.iter().map(String::as_str).collect();
        let mut app = TestAppContext::single();
        // Wide, with the button that hides the header beside the tabs.
        let (root, cx) = window(&mut app, &path, &sessions, 1400.);
        let none = Modifiers::none();
        let lines = |y: f32| ScrollDelta::Lines(point(0., y));
        let pixels = |x: f32, y: f32| ScrollDelta::Pixels(point(px(x), px(y)));
        assert_eq!(wheel(&root, cx, lines(-3.), none), px(-48.), "3 lines down: 48px right");
        assert_eq!(wheel(&root, cx, lines(1.), none), px(-32.), "a line up: 16px left");
        assert_eq!(
            wheel(&root, cx, pixels(-2., -30.), none),
            px(-62.),
            "by the move down alone"
        );
        assert_eq!(
            wheel(&root, cx, pixels(-20., -5.), none),
            px(-82.),
            "by the move across"
        );
        let shifted = wheel(&root, cx, lines(-1.), Modifiers::shift());
        assert!(
            shifted < px(-82.) && shifted != px(-98.),
            "as the row scrolls of itself: {shifted:?}"
        );
        let header = cx.debug_bounds("tabs-header").expect("the header's button");
        let row = cx.debug_bounds("tabs").expect("the tabs' row");
        assert!(header.left() >= row.right(), "{header:?} beside {row:?}");
        cx.simulate_event(ScrollEvent {
            position: header.center(),
            delta: lines(-3.),
            ..Default::default()
        });
        cx.run_until_parked();
        let offset = root.read_with(cx, |root, cx| root.tabs(cx).scroll.offset().x);
        assert_eq!(offset, shifted, "not over the header's button");

        root.update(cx, |root, cx| {
            root.tabs(cx).scroll.set_offset(Point::default());
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(wheel(&root, cx, lines(3.), none), px(0.), "at the left end");
        let max = root.read_with(cx, |root, cx| root.tabs(cx).scroll.max_offset().x);
        assert!(max > px(48.), "{max:?}");
        assert_eq!(wheel(&root, cx, lines(-1000.), none), -max, "to the right end");
        assert_eq!(wheel(&root, cx, lines(-1.), none), -max, "at it");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // What hears the wheel lies over the tabs and lets the pointer through to them: a click opens a tab, and a
    // right-click gives its menu. (Their lighting under the pointer and their dragging are tried above, under it too.)
    #[test]
    fn what_hears_the_wheel_over_the_tabs_lets_their_clicks_through() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path, &["s1", "s2", "s3"], 1400.);
        let none = Modifiers::none();
        let s2 = tab(cx, "s2");
        cx.simulate_click(point(s2.left() + px(16.), s2.center().y), none);
        let opened = root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            matches!(&live.route, Route::Session { session_id, .. } if session_id == "s2")
        });
        assert!(opened, "the tab clicked opens");
        let s3 = tab(cx, "s3");
        cx.simulate_mouse_down(s3.center(), MouseButton::Right, none);
        cx.simulate_mouse_up(s3.center(), MouseButton::Right, none);
        let menu = root.read_with(cx, |root, _| {
            matches!(&root.menu, Some(open) if matches!(&open.menu, Menu::Session { session_id, .. } if session_id == "s3"))
        });
        assert!(menu, "the tab's menu opens");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `wheelScrollBy`: what it leaves to the row, a move as much across as down, and a row that does not
    // overflow by a pixel or is a pixel or less short of the end the wheel goes to.
    #[test]
    fn a_wheel_is_left_to_the_row_as_much_across_or_a_pixel_or_less_from_where_it_goes() {
        let by = |x: f32, y: f32, offset: f32, max: f32| {
            let event = ScrollEvent {
                delta: ScrollDelta::Pixels(point(px(x), px(y))),
                ..Default::default()
            };
            wheel_scroll_by(&event, px(offset), px(max))
        };
        assert_eq!(by(0., -10., -50., 100.), px(-10.));
        assert_eq!(by(10., -10., -50., 100.), px(0.), "as much across");
        assert_eq!(by(0., -10., 0., 0.9), px(0.), "over by less than a pixel");
        assert_eq!(by(0., -10., -99., 100.), px(0.), "a pixel short of the right end");
        assert_eq!(by(0., -10., -98.5, 100.), px(-10.));
        assert_eq!(by(0., 10., -1., 100.), px(0.), "a pixel short of the left end");
        assert_eq!(by(0., 10., -1.5, 100.), px(10.));
    }

    /// Whether what `selector` names is drawn.
    fn has(cx: &mut VisualTestContext, selector: String) -> bool {
        // gpui looks up only a `&'static str`.
        cx.debug_bounds(selector.leak()).is_some()
    }

    /// s1 to s4, of which `pinned` are pinned.
    fn four(pinned: &[&str]) -> Vec<Value> {
        ["s1", "s2", "s3", "s4"]
            .iter()
            .map(|id| json!({"sessionId": id, "pinned": pinned.contains(id)}))
            .collect()
    }

    const FOUR: [&str; 4] = ["s1", "s2", "s3", "s4"];

    // gasho-web's tabs with the trial feature session-tab-pin (Gasho Canary's): the pinned ones come first, with their status and agent
    // only (the name shows on hover and in the menu) and without their "×".
    #[cfg(feature = "canary")]
    #[test]
    fn pinned_tabs_come_first_with_their_status_and_agent_only_and_without_their_x() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &four(&["s2", "s4"]), 1400.);
        assert_eq!(shown(cx, &FOUR), ["s2", "s4", "s1", "s3"]);
        for id in ["s2", "s4"] {
            assert!(
                has(cx, format!("tab-agent-{id}")),
                "{id}'s agent, though only Claude Code runs"
            );
            assert!(!has(cx, format!("tab-label-{id}")), "{id}'s name");
            assert!(!has(cx, format!("tab-close-{id}")), "{id}'s ×");
        }
        for id in ["s1", "s3"] {
            assert!(
                !has(cx, format!("tab-agent-{id}")),
                "{id}'s agent, while only Claude Code runs"
            );
            assert!(has(cx, format!("tab-label-{id}")), "{id}'s name");
            assert!(has(cx, format!("tab-close-{id}")), "{id}'s ×");
        }
        assert!(tab(cx, "s2").size.width < tab(cx, "s1").size.width);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // Gasho has no session-tab-pin.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn in_gasho_a_tab_told_pinned_shows_as_any_other() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &four(&["s2", "s4"]), 1400.);
        assert_eq!(shown(cx, &FOUR), FOUR);
        for id in FOUR {
            assert!(has(cx, format!("tab-label-{id}")), "{id}'s name");
            assert!(has(cx, format!("tab-close-{id}")), "{id}'s ×");
        }
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.GPUI#1133 の完了の条件 9: Gasho has no orchestration.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn in_gasho_a_subtask_opened_shows_and_is_dragged_as_any_other() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let sessions = [
            json!({"sessionId": "s1"}),
            json!({"sessionId": "s2"}),
            subtask(json!({})),
        ];
        let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
        let three = ["s1", "s2", "c1"];
        for open in ["s1", "c1"] {
            root.update(cx, |root, cx| root.open_session("m1", open, cx));
            settle(&root, cx);
            assert_eq!(shown(cx, &three), three, "{open} open");
            assert!(
                has(cx, "tab-label-c1".into()) && has(cx, "tab-close-c1".into()),
                "{open} open"
            );
        }
        let to = tab(cx, "s1").center();
        drag(&root, cx, "c1", to);
        assert_eq!(shown(cx, &three), ["c1", "s1", "s2"]);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["c1", "s1", "s2"]))]));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// Time for the tabs to slide to their places (gasho-web's `layout` transition), and drawn there.
    fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        // Twice: a part drawn from the cache keeps the bounds of two frames back.
        for _ in 0..2 {
            cx.executor().advance_clock(Duration::from_secs(1));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
    }

    /// Drags the tab `id` to `to` and lets it go there, the tabs settling in their places.
    fn drag(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str, to: Point<Pixels>) {
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        let from = tab(cx, id).center();
        cx.simulate_mouse_down(from, MouseButton::Left, none);
        cx.simulate_mouse_move(
            from + point(px(if to.x < from.x { -10. } else { 10. }), px(0.)),
            held,
            none,
        );
        cx.simulate_mouse_move(to, held, none);
        cx.simulate_mouse_move(to, held, none);
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        settle(root, cx);
    }

    // gasho-web's `pinnedSort` and `sort`: two lists dragged apart, a tab never going from one to the other.
    #[cfg(feature = "canary")]
    #[test]
    fn the_pinned_tabs_and_the_others_are_each_dragged_among_themselves() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &four(&["s3", "s4"]), 1400.);
        assert_eq!(shown(cx, &FOUR), ["s3", "s4", "s1", "s2"]);
        let [s3, s4, s1, _] = ["s3", "s4", "s1", "s2"].map(|id| tab(cx, id));

        // Past the pinned tabs, it goes no further than the first of the others.
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        let from = tab(cx, "s2").center();
        cx.simulate_mouse_down(from, MouseButton::Left, none);
        cx.simulate_mouse_move(from - point(px(10.), px(0.)), held, none);
        cx.simulate_mouse_move(s3.center(), held, none);
        cx.simulate_mouse_move(s3.center(), held, none);
        assert_eq!(tab(cx, "s2").origin, s1.origin);
        cx.simulate_mouse_up(s3.center(), MouseButton::Left, none);
        settle(&root, cx);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s4", "s2", "s1"]))]));
        assert_eq!(shown(cx, &FOUR), ["s3", "s4", "s2", "s1"]);

        // A pinned one goes no further than the last pinned: let go there, nothing changes.
        let from = tab(cx, "s4").center();
        cx.simulate_mouse_down(from, MouseButton::Left, none);
        cx.simulate_mouse_move(from + point(px(10.), px(0.)), held, none);
        let far = tab(cx, "s1").center() + point(px(40.), px(0.));
        cx.simulate_mouse_move(far, held, none);
        cx.simulate_mouse_move(far, held, none);
        assert_eq!(tab(cx, "s4").origin, s4.origin);
        cx.simulate_mouse_up(far, MouseButton::Left, none);
        settle(&root, cx);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s4", "s2", "s1"]))]));

        // Among themselves, they are put in another order.
        drag(&root, cx, "s4", s3.center());
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s4", "s3", "s2", "s1"]))]));
        assert_eq!(shown(cx, &FOUR), ["s4", "s3", "s2", "s1"]);
        // Put back in the order they started, the pinned first: nothing is kept.
        drag(&root, cx, "s4", s4.center());
        let s1 = tab(cx, "s1").center();
        drag(&root, cx, "s2", s1);
        assert_eq!(saved(&path), BTreeMap::new());
        assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// What the menu of the tab of `id` has between 「フォーク…」 and 「削除…」: `Some` of what it does when it can be
    /// used, none when it cannot, and none at all when it has nothing there.
    fn pin_item(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) -> Option<Option<SessionAction>> {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            let menu = Menu::Session {
                machine: "m1".into(),
                session_id: id.into(),
            };
            let actions = menu_actions(live, &menu);
            match actions.as_slice() {
                [_, _, _] => None,
                [_, _, pin, _] => Some(pin.as_ref().map(|action| match action {
                    MenuAction::Session { session_id, action, .. } if session_id == id => *action,
                    other => panic!("not the tab's: {other:?}"),
                })),
                other => panic!("the menu of {id}: {other:?}"),
            }
        })
    }

    // gasho-web's `SessionContextMenu` with `onPin`: 「タブを固定」 or 「固定を解除」 while the trial feature is enabled,
    // usable while the working server is online and pins tabs. A session a Reaction started is not pinned from it; one
    // pinned before is still unpinned.
    #[cfg(feature = "canary")]
    #[test]
    fn a_tab_s_menu_pins_it_or_unpins_it() {
        let path = config_file(BTreeMap::new());
        let sessions = [
            json!({"sessionId": "s1"}),
            json!({"sessionId": "s2", "pinned": true}),
            json!({"sessionId": "s3", "reactionId": "a1"}),
            json!({"sessionId": "s4", "reactionId": "a1", "pinned": true}),
        ];
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
        assert_eq!(pin_item(&root, cx, "s1"), Some(Some(SessionAction::Pin)));
        assert_eq!(pin_item(&root, cx, "s2"), Some(Some(SessionAction::Unpin)));
        assert_eq!(pin_item(&root, cx, "s3"), None);
        assert_eq!(pin_item(&root, cx, "s4"), Some(Some(SessionAction::Unpin)));
        let set = |root: &Entity<Root>, cx: &mut VisualTestContext, change: fn(&mut MachineInfo)| {
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!()
                };
                let mut m = live.machines.list[0].clone();
                change(&mut m);
                live.machines.list = vec![m].into();
            })
        };
        set(&root, cx, |m| m.can_pin_sessions = false);
        assert_eq!(
            pin_item(&root, cx, "s1"),
            Some(None),
            "a gasho-daemon that does not pin tabs"
        );
        set(&root, cx, |m| {
            m.can_pin_sessions = true;
            m.connected = false;
        });
        assert_eq!(pin_item(&root, cx, "s2"), Some(None), "offline");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[cfg(feature = "canary")]
    /// Picks 「タブを固定」 or 「固定を解除」 from the menu of the tab of `id`, the tabs settling in their places.
    fn pick_pin(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
        let at = tab(cx, id).center();
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let item = cx
            .debug_bounds("menu-session-pin")
            .expect("the menu's 「タブを固定」 or 「固定を解除」");
        cx.simulate_click(item.center(), Modifiers::none());
        settle(root, cx);
    }

    #[cfg(feature = "canary")]
    /// gasho-hub's answer to what was sent as `wire`, and the list m1 tells after it, if any.
    fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, wire: &Value, result: Value, listed: Option<Value>) {
        root.update(cx, |root, cx| {
            let event =
                json!({"type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result});
            root.ws_event(hub_event(event), cx);
            if let Some(machine) = listed {
                root.ws_event(hub_event(json!({"type": "machine", "machine": machine})), cx);
            }
        });
        settle(root, cx);
    }

    #[cfg(feature = "canary")]
    fn notice(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| root.notice.as_ref().map(ToString::to_string))
    }

    // As where gasho-hub refuses them (gasho-web's `endWaits`).
    #[cfg(feature = "canary")]
    #[test]
    fn tabs_go_back_where_they_were_once_the_connection_is_lost_in_their_pins() {
        let (url, next) = ws_hub(&["session.pin"]);
        let path = config_file(BTreeMap::new());
        let sessions = ["s1", "s2", "s3"].map(|id| json!({"sessionId": id, "pinned": id == "s1"}));
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            cx.notify();
        });
        cx.run_until_parked();
        let three = ["s1", "s2", "s3"];
        for id in ["s3", "s2"] {
            pick_pin(&root, cx, id);
            assert_eq!(next()["sessionId"], json!(id));
        }
        assert_ne!(saved(&path), BTreeMap::new());

        root.update(cx, |root, cx| {
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        });
        settle(&root, cx);
        assert_eq!(saved(&path), BTreeMap::new());
        assert_eq!(shown(cx, &three), three);
        assert_eq!(notice(&root, cx).as_deref(), Some(&*result_lost()));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `pin` and `pinSession` (4rtofl/Gasho.Web#370): pinned, a tab goes after the pinned ones; unpinned,
    // before the others, at once; gasho-daemon keeps which are, for every screen. Refused, the tab goes back where it
    // was, and why shows at the top of the screen.
    #[cfg(feature = "canary")]
    #[test]
    fn a_tab_pinned_from_its_menu_goes_after_the_pinned_and_back_where_it_was_when_that_is_refused() {
        let (url, next) = ws_hub(&["session.pin"]);
        let path = config_file(BTreeMap::new());
        let sessions = |pinned: &[&str]| -> Vec<Value> {
            ["s1", "s2", "s3"]
                .iter()
                .map(|id| json!({"sessionId": id, "pinned": pinned.contains(id)}))
                .collect()
        };
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &sessions(&["s1"]), 1400.);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            cx.notify();
        });
        cx.run_until_parked();
        let three = ["s1", "s2", "s3"];
        assert_eq!(shown(cx, &three), three);

        pick_pin(&root, cx, "s3");
        let sent = next();
        assert_eq!(
            (&sent["machine"], &sent["sessionId"], &sent["pinned"]),
            (&json!("m1"), &json!("s3"), &json!(true))
        );
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s1", "s3", "s2"]))]));
        assert_eq!(shown(cx, &three), ["s1", "s3", "s2"]);
        answer(&root, cx, &sent, json!({"ok": false, "error": "固定できません"}), None);
        assert_eq!(saved(&path), BTreeMap::new());
        assert_eq!(shown(cx, &three), three);
        assert_eq!(notice(&root, cx).as_deref(), Some("固定できません"));

        // Pinned: gasho-daemon tells it, and the tab shows short.
        pick_pin(&root, cx, "s3");
        let sent = next();
        answer(
            &root,
            cx,
            &sent,
            json!({"ok": true}),
            Some(machine_of(&sessions(&["s1", "s3"]))),
        );
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s1", "s3", "s2"]))]));
        assert_eq!(shown(cx, &three), ["s1", "s3", "s2"]);
        assert!(!has(cx, "tab-label-s3".into()));

        // Unpinned: before the others.
        pick_pin(&root, cx, "s1");
        let sent = next();
        assert_eq!((&sent["sessionId"], &sent["pinned"]), (&json!("s1"), &json!(false)));
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
        answer(&root, cx, &sent, json!({"ok": false}), None);
        // The order they start in, the pinned ones first: nothing is kept.
        assert_eq!(saved(&path), BTreeMap::new());
        assert_eq!(shown(cx, &three), ["s1", "s3", "s2"]);
        assert_eq!(notice(&root, cx).as_deref(), Some("タブの固定を解除できませんでした。"));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `putBack`: refused, only the tab pinned goes back, before the one it was before; the others stay in
    // the order they were dragged into while the answer was awaited.
    #[cfg(feature = "canary")]
    #[test]
    fn a_tab_refused_to_be_pinned_goes_back_alone_among_the_tabs_moved_meanwhile() {
        let (url, next) = ws_hub(&["session.pin"]);
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &four(&[]), 1400.);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            cx.notify();
        });
        cx.run_until_parked();

        pick_pin(&root, cx, "s3");
        let sent = next();
        assert_eq!(shown(cx, &FOUR), ["s3", "s1", "s2", "s4"]);
        let s2 = tab(cx, "s2").center();
        drag(&root, cx, "s1", s2);
        assert_eq!(shown(cx, &FOUR), ["s3", "s2", "s1", "s4"]);

        answer(&root, cx, &sent, json!({"ok": false}), None);
        settle(&root, cx);
        assert_eq!(shown(cx, &FOUR), ["s2", "s1", "s3", "s4"]);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s2", "s1", "s3", "s4"]))]));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// s1 to s4, of which a Reaction started s2 and s4, and `pinned` are pinned.
    fn reacted(pinned: &[&str]) -> Vec<Value> {
        FOUR.iter()
            .map(|id| {
                let mut s = json!({"sessionId": id, "pinned": pinned.contains(id)});
                if ["s2", "s4"].contains(id) {
                    s["reactionId"] = json!("r1");
                }
                s
            })
            .collect()
    }

    /// Whether the tabs' "+" lies between the tabs `before` and `after`.
    fn plus_between(cx: &mut VisualTestContext, before: &str, after: &str) -> bool {
        let plus = cx.debug_bounds("tabs-launch").expect("the tabs' +");
        plus.left() >= tab(cx, before).right() && plus.right() <= tab(cx, after).left()
    }

    // The parent's 「Reaction が起動したセッションのタブが「＋」の右に区切って短い形で並び、通常タブと混ざらない」
    // (gasho-web's `reactionIds`, 4rtofl/Gasho.Epic#955): after "+", apart behind a line, with their status and agent
    // only and without their "×" (the menu's 削除 removes them).
    #[test]
    fn the_sessions_a_reaction_started_come_after_the_plus_apart_and_short() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &reacted(&[]), 1400.);
        assert_eq!(shown(cx, &FOUR), ["s1", "s3", "s2", "s4"]);
        assert!(plus_between(cx, "s3", "s2"));
        let plus = cx.debug_bounds("tabs-launch").expect("the tabs' +");
        let line = cx.debug_bounds("tabs-reactions").expect("the line before them");
        assert!(line.left() >= plus.right() && line.right() <= tab(cx, "s2").left());
        for id in ["s2", "s4"] {
            assert!(
                has(cx, format!("tab-agent-{id}")),
                "{id}'s agent, though only Claude Code runs"
            );
            assert!(!has(cx, format!("tab-label-{id}")), "{id}'s name");
            assert!(!has(cx, format!("tab-close-{id}")), "{id}'s ×");
        }
        for id in ["s1", "s3"] {
            assert!(has(cx, format!("tab-label-{id}")), "{id}'s name");
            assert!(has(cx, format!("tab-close-{id}")), "{id}'s ×");
        }
        assert!(tab(cx, "s2").size.width < tab(cx, "s1").size.width);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_worktree_without_sessions_a_reaction_started_shows_no_line_after_the_plus() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &four(&[]), 1400.);
        assert!(cx.debug_bounds("tabs-reactions").is_none());
        assert_eq!(shown(cx, &FOUR), FOUR);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `isPinned` before `byReaction`: one pinned by an earlier screen goes among the pinned tabs in Gasho
    // Canary (session-tab-pin); in Gasho, it stays after "+".
    #[test]
    fn a_session_a_reaction_started_that_was_pinned_goes_among_the_pinned_only_in_gasho_canary() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &reacted(&["s2"]), 1400.);
        if cfg!(feature = "canary") {
            assert_eq!(shown(cx, &FOUR), ["s2", "s1", "s3", "s4"]);
            assert!(plus_between(cx, "s3", "s4"));
        } else {
            assert_eq!(shown(cx, &FOUR), ["s1", "s3", "s2", "s4"]);
            assert!(plus_between(cx, "s3", "s2"));
        }
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // Gasho has no session-tab-pin: no tab's menu pins it or unpins it.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn in_gasho_no_tab_s_menu_pins_it() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &four(&["s2"]), 1400.);
        for id in FOUR {
            assert_eq!(pin_item(&root, cx, id), None, "{id}");
        }
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `reactionSort`: a third list dragged apart from the others, in the same order kept.
    #[test]
    fn the_sessions_a_reaction_started_are_dragged_among_themselves() {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &reacted(&[]), 1400.);
        let [s1, s2, s4] = ["s1", "s2", "s4"].map(|id| tab(cx, id));

        // Past "+", it goes no further than the first of them.
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        cx.simulate_mouse_down(s4.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(s4.center() - point(px(10.), px(0.)), held, none);
        cx.simulate_mouse_move(s1.center(), held, none);
        cx.simulate_mouse_move(s1.center(), held, none);
        assert_eq!(tab(cx, "s4").origin, s2.origin);
        cx.simulate_mouse_up(s1.center(), MouseButton::Left, none);
        settle(&root, cx);
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s1", "s3", "s4", "s2"]))]));
        assert_eq!(shown(cx, &FOUR), ["s1", "s3", "s4", "s2"]);

        // Put back in the order they started, the others before them: nothing is kept.
        drag(&root, cx, "s4", s4.center());
        assert_eq!(saved(&path), BTreeMap::new());
        assert_eq!(shown(cx, &FOUR), ["s1", "s3", "s2", "s4"]);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `pin`: one pinned before, unpinned from its menu, goes back before the other sessions a Reaction
    // started, not among the sessions a person started.
    #[cfg(feature = "canary")]
    #[test]
    fn a_session_a_reaction_started_unpinned_goes_back_before_the_others_a_reaction_started() {
        let (url, next) = ws_hub(&["session.pin"]);
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &reacted(&["s2"]), 1400.);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(shown(cx, &FOUR), ["s2", "s1", "s3", "s4"]);

        pick_pin(&root, cx, "s2");
        let sent = next();
        assert_eq!((&sent["sessionId"], &sent["pinned"]), (&json!("s2"), &json!(false)));
        assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s1", "s3", "s2", "s4"]))]));
        answer(&root, cx, &sent, json!({"ok": true}), Some(machine_of(&reacted(&[]))));
        assert_eq!(shown(cx, &FOUR), ["s1", "s3", "s2", "s4"]);
        assert!(plus_between(cx, "s3", "s2"));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

/// The header's line under the session's name, and whether it shows, as gasho-web's `views/session.tsx` draws them.
#[cfg(all(test, target_os = "linux"))]
mod header_tests {
    use std::path::{Path, PathBuf};
    #[cfg(not(feature = "canary"))]
    use std::time::Duration;

    use gasho_gpui::config::{self, Config};
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, size};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::test_hub::temp_dir;
    use super::super::tests::root_for_test;
    #[cfg(not(feature = "canary"))]
    use super::super::tooltip::said_over;
    use super::*;

    /// A window `width` by `height` on s1 of the working server `machine` (m1), keeping its settings in `path`.
    fn on<'a>(
        app: &'a mut TestAppContext,
        (width, height): (f32, f32),
        machine: Value,
        path: Option<&Path>,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let path = path.map(Path::to_owned);
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            if let Some(path) = path {
                root.path = Ok(path);
            }
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![serde_json::from_value(machine).unwrap()].into();
            root
        });
        cx.simulate_resize(size(px(width), px(height)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        (root, cx)
    }

    const WIDE: (f32, f32) = (1400., 900.);

    /// m1 (its gasho-daemon `daemon`) running s1, which is `session` besides.
    fn machine(daemon: &str, session: Value) -> Value {
        let mut s1 = json!({"sessionId": "s1", "cwd": "/home/a/repo", "managed": true, "status": "idle"});
        s1.as_object_mut().unwrap().extend(session.as_object().unwrap().clone());
        json!({"id": "m1", "name": "box", "connected": true, "daemonVersion": daemon, "sessions": [s1]})
    }

    fn github(name: &str) -> Value {
        json!({"owner": "o", "name": name, "url": format!("https://github.com/o/{name}")})
    }

    fn drawn(cx: &mut VisualTestContext, selectors: &[&'static str]) -> Vec<&'static str> {
        selectors
            .iter()
            .filter(|s| cx.debug_bounds(s).is_some())
            .copied()
            .collect()
    }

    // Gasho Canary's header is `session_header`'s, with tests of its own.
    #[cfg(not(feature = "canary"))]
    const META: [&str; 6] = [
        "meta-repo",
        "meta-repos",
        "meta-branches",
        "meta-branch-graph",
        "meta-branch-link",
        "meta-files",
    ];

    // gasho-web's `repoText` and `branch`: the folder's name outside GitHub, no "HEAD" there; a folder of one repository
    // shows it, and no path for its branch; one of several, "複数のリポジトリ…" and "ブランチ…".
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_header_shows_the_repository_and_branch_as_gasho_web_does() {
        for (session, shown) in [
            (json!({}), vec!["meta-repo", "meta-files"]),
            (json!({"gitBranch": "HEAD"}), vec!["meta-repo", "meta-files"]),
            (
                json!({"gitBranch": "HEAD", "github": github("repo")}),
                vec!["meta-repo", "meta-branch-graph", "meta-branch-link", "meta-files"],
            ),
            (
                json!({"gitBranch": "main"}),
                vec!["meta-repo", "meta-branch-graph", "meta-files"],
            ),
            (
                json!({"repos": [{"path": "/home/a/repo/a"}]}),
                vec!["meta-repo", "meta-files"],
            ),
            (
                json!({"repos": [{"path": "/home/a/repo/a", "branch": "dev", "github": github("a")}]}),
                vec!["meta-repo", "meta-branch-graph", "meta-branch-link", "meta-files"],
            ),
            (
                json!({"gitBranch": "main", "repos": [{"path": "/home/a/repo/a"}, {"path": "/home/a/repo/b"}]}),
                vec!["meta-repos", "meta-branches", "meta-files"],
            ),
        ] {
            let mut app = TestAppContext::single();
            let (_, cx) = on(&mut app, WIDE, machine("0.11.0", session.clone()), None);
            assert_eq!(drawn(cx, &META), shown, "{session}");
        }
    }

    // gasho-daemon 0.11 reads and writes the session's files: an older one has no ファイル.
    #[test]
    fn files_are_offered_by_a_gasho_daemon_that_reads_them() {
        let mut app = TestAppContext::single();
        let (_, cx) = on(&mut app, WIDE, machine("0.10.9", json!({})), None);
        assert!(cx.debug_bounds("meta-files").is_none());
    }

    // gasho-web's `RepoPicker`: the repositories in the folder, one to open on GitHub, the others marked GitHub なし.
    #[test]
    fn several_repositories_are_listed_to_open_on_github() {
        let mut app = TestAppContext::single();
        let repos = json!({"repos": [
            {"path": "/home/a/repo/a", "branch": "dev", "github": github("a")},
            {"path": "/home/a/repo/b"}
        ]});
        let (root, cx) = on(&mut app, WIDE, machine("0.11.0", repos), None);
        assert!(cx.debug_bounds("repos-popover").is_none());
        let button = cx.debug_bounds("meta-repos").unwrap();
        cx.simulate_click(button.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(root.read_with(cx, |root, _| root.popover), Some(Popover::Repos));
        let popover = cx.debug_bounds("repos-popover").expect("the list");
        assert_eq!(popover.top(), button.bottom() + px(6.), "`sideOffset={{6}}`");
        assert_eq!(popover.size.width, px(320.));
        assert_eq!(drawn(cx, &["repo-pick-0", "repo-pick-1"]).len(), 2);

        cx.simulate_click(point(px(1200.), px(800.)), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            root.read_with(cx, |root, _| root.popover),
            None,
            "closed by a press outside"
        );
    }

    /// Longer than a `title` waits for the pointer to rest.
    #[cfg(not(feature = "canary"))]
    const TITLE_WAIT: Duration = Duration::from_millis(600);

    #[cfg(not(feature = "canary"))]
    fn titled(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector}"))
            .center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.executor().advance_clock(TITLE_WAIT);
        cx.run_until_parked();
        let shown = cx.debug_bounds("tooltip").is_some();
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        cx.run_until_parked();
        shown
    }

    // gasho-web's `title`s on the header's line: the branch's graph, GitHub, the files, a pull request's repository, and
    // the account; the account after the place, as gasho-web puts it.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_header_s_parts_say_what_they_are_under_the_pointer() {
        let mut app = TestAppContext::single();
        let mut m1 = machine(
            "0.11.0",
            json!({
                "gitBranch": "main", "github": github("repo"), "account": "a1",
                "prLinks": [{"number": 7, "url": "https://github.com/o/repo/pull/7", "repository": "o/repo"}]
            }),
        );
        m1.as_object_mut().unwrap().extend(
            json!({
                "canPickAccount": true,
                "accounts": {"claude": {"accounts": [
                    {"id": "home", "status": "available", "default": true},
                    {"id": "a1", "status": "available", "default": false, "email": "work@example.com"}
                ]}}
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let (_, cx) = on(&mut app, WIDE, m1, None);
        let place = cx.debug_bounds("header-place").unwrap();
        let account = cx.debug_bounds("header-account").expect("not its agent's default");
        assert_eq!(account.left(), place.right() + px(6.), "after the place, `gap-1.5`");
        for selector in [
            "meta-branch-graph",
            "meta-branch-link",
            "meta-files",
            "meta-pr-0",
            "header-account",
        ] {
            assert!(titled(cx, selector), "{selector}");
        }
        assert!(!titled(cx, "meta-repo"), "the repository has none");
    }

    // The `title` of the header's account (`views/session.tsx`): of an API connection, with its model.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_header_s_account_says_whether_it_is_an_api_connection() {
        for (account, says) in [
            ("q1", "このセッションの API 接続（qwen3）"),
            ("a1", "このセッションのアカウント（既定でないもの）"),
        ] {
            let mut app = TestAppContext::single();
            let mut m1 = machine("0.11.0", json!({"account": account}));
            m1.as_object_mut().unwrap().extend(
                json!({
                    "canPickAccount": true,
                    "accounts": {"claude": {"accounts": [
                        {"id": "home", "status": "available", "default": true},
                        {"id": "a1", "status": "available", "default": false, "email": "work@example.com"},
                        {"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}
                    ]}}
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let (_, cx) = on(&mut app, WIDE, m1, None);
            let (said, _) = said_over(cx, "header-account").expect("not its agent's default");
            assert_eq!(said, says);
        }
    }

    // gasho-web's `BackLink` is an `inline-flex` button on a line of the header's own text (16px, `leading-normal`):
    // that line is 18.5px high, the button 2.5px down it, so that what follows it in the header (`space-y-2`) comes
    // 2.5px lower than under a button of 16px alone.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_header_s_lines_are_where_gasho_web_s_are() {
        let mut app = TestAppContext::single();
        let (_, cx) = on(&mut app, WIDE, machine("0.11.0", json!({})), None);
        let header = cx.debug_bounds("session-header").expect("the header");
        let home = cx.debug_bounds("back-home").expect("ホーム");
        let place = cx.debug_bounds("header-place").expect("the place");
        assert_eq!(
            home.top() - header.top(),
            px(12. + 2.5),
            "`py-3`, then 2.5px down its line"
        );
        assert_eq!(home.size.height, px(16.));
        assert_eq!(
            place.top() - header.top(),
            px(12. + 18.5 + 8. + 28.),
            "under the line, `space-y-2` and the name"
        );
    }

    fn config_file() -> PathBuf {
        let path = temp_dir("session-header").join("gpui.json");
        let config = Config {
            server: "http://127.0.0.1:7742".into(),
            device: None,
            chat_text_size: None,
            notify: None,
            sidebar: Default::default(),
            home_tile_order: Vec::new(),
            tab_order: Default::default(),
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            panel_flags: Default::default(),
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            sent_cards: Vec::new(),
            island_header: false,
            github_ref_context: None,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
        };
        config::save(&path, &config).unwrap();
        path
    }

    fn header_shown(cx: &mut VisualTestContext) -> bool {
        cx.debug_bounds("meta-repo").is_some()
    }

    fn toggle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| root.toggle_header(cx));
        cx.run_until_parked();
    }

    // gasho-web's `lib/session-header`: in a roomy window, the header shows as last chosen there, kept for the next run.
    #[test]
    fn a_roomy_window_keeps_whether_the_header_shows() {
        let path = config_file();
        let mut app = TestAppContext::single();
        let (root, cx) = on(&mut app, WIDE, machine("0.11.0", json!({})), Some(&path));
        assert!(header_shown(cx));
        toggle(&root, cx);
        assert!(!header_shown(cx));
        assert!(config::load(&path).unwrap().unwrap().session_header_hidden);
        toggle(&root, cx);
        assert!(header_shown(cx));
        assert!(!config::load(&path).unwrap().unwrap().session_header_hidden);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // Narrow, or lower than 500px, the header starts closed whenever a session opens, so that the conversation has the
    // room, and what is chosen there is not kept.
    #[test]
    fn a_small_window_opens_a_session_with_its_header_closed() {
        for window in [(700., 900.), (1400., 499.)] {
            let path = config_file();
            let mut app = TestAppContext::single();
            let mut m1 = machine("0.11.0", json!({}));
            m1["sessions"]
                .as_array_mut()
                .unwrap()
                .push(json!({"sessionId": "s2", "cwd": "/home/a/repo", "managed": true, "status": "idle"}));
            let (root, cx) = on(&mut app, window, m1, Some(&path));
            assert!(!header_shown(cx), "{window:?}");
            toggle(&root, cx);
            assert!(header_shown(cx), "{window:?}");
            assert!(!config::load(&path).unwrap().unwrap().session_header_hidden);

            root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
            cx.run_until_parked();
            assert!(!header_shown(cx), "{window:?}: closed again for another session");

            cx.simulate_resize(size(px(1400.), px(900.)));
            cx.run_until_parked();
            assert!(header_shown(cx), "roomy, as chosen there");
            std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }
}

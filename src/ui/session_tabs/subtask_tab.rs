// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tabs of the subtasks in Gasho Canary: those at work (4rtofl/Gasho.Epic#2083) and the one open over the whole
//! window (4rtofl/Gasho.Epic#2072), right after their orchestrator's, and so dragged along with it, never by themselves,
//! nor kept in the order of the tabs. Three of them have one; the others are listed by a button after them. One pressed
//! opens in the panel beside its orchestrator's conversation. The keys that go over the tabs come to the one open over the
//! whole window alone ([`shown`]).

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::state::{MachineInfo, SessionInfo, display_name};
use gasho_gpui::trial::orchestration::subtasks::{Doing, Tabs};
use gpui::{
    AnyElement, App, Bounds, Context, Div, Pixels, ScrollHandle, SharedString, Stateful, canvas, div, point,
    prelude::*, px,
};

use super::super::anim::{HoverColors, HoverColorsExt, Hovered};
use super::super::dialogs::Menu;
use super::super::scrollbar::ScrollbarsExt as _;
use super::super::tab_stops::{KeyedExt, act};
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, RADIUS_LG, RADIUS_MD, TwText, rgb, row_hover_bg, selected_bg, selected_fg,
};
use super::super::touch::ScrollsDown as _;
use super::super::trial::{subtask_state, subtask_tabs};
use super::super::{Live, Root, Route, Screen, tooltip};
use super::{Press, TabSort, agent_mark_sized, beside, lifted, reaction_tab, tab_before, tab_lists, worktree_sessions};

/// The subtasks beside the tabs of their orchestrators, while the row is drawn.
pub(in crate::ui) struct SubtaskTabs<'a> {
    machine: &'a str,
    /// By the orchestrators' ids.
    beside: HashMap<&'a str, Tabs<'a>>,
}

impl<'a> SubtaskTabs<'a> {
    pub(in crate::ui) fn of(live: &'a Live, machine: &'a MachineInfo) -> Self {
        Self {
            machine: &machine.id,
            beside: subtask_tabs(live, machine),
        }
    }

    /// Tells `hasher` what is drawn after the tab of `orchestrator`: the row slides as that changes.
    pub(in crate::ui) fn hash_after(&self, orchestrator: &str, hasher: &mut impl Hasher) {
        if let Some(Tabs { shown, more }) = self.beside.get(orchestrator) {
            shown.iter().for_each(|subtask| subtask.session_id.hash(hasher));
            more.len().hash(hasher);
        }
    }

    /// `tab`, that of the session `orchestrator`, and right after it those of its subtasks, as `draw` draws one that does
    /// what it is given as it is pressed: one item of the row, `is_lifted` while it is dragged.
    pub(in crate::ui) fn after(
        &self,
        orchestrator: &str,
        tab: Hovered<Stateful<Div>>,
        is_lifted: bool,
        sort: &TabSort,
        draw: impl Fn(&SessionInfo, Press) -> Hovered<Stateful<Div>>,
        cx: &Context<Root>,
    ) -> AnyElement {
        let Some(Tabs { shown, more }) = self.beside.get(orchestrator) else {
            return tab.when(is_lifted, lifted).into_any_element();
        };
        let subtasks = shown.iter().map(|subtask| {
            let to = [self.machine, orchestrator, &subtask.session_id].map(str::to_owned);
            draw(
                subtask,
                Rc::new(move |this, cx| this.open_beside_orchestrator(&to[0], &to[1], &to[2], cx)),
            )
        });
        div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap_1()
            .child(tab)
            .children(subtasks)
            .children((!more.is_empty()).then(|| more_button(self.machine, orchestrator, more.len(), sort, cx)))
            .when(is_lifted, lifted)
            .into_any_element()
    }
}

/// The button after the tabs of the subtasks of `orchestrator`, which lists the `count` others.
fn more_button(
    machine: &str,
    orchestrator: &str,
    count: usize,
    sort: &TabSort,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let id = SharedString::from(format!("tab-more-{orchestrator}"));
    let selector = id.to_string();
    let to = [machine, orchestrator].map(str::to_owned);
    let place: Rc<Cell<Bounds<Pixels>>> = Rc::default();
    let laid_out = place.clone();
    let list: Press = Rc::new(move |this, cx| {
        let [machine, orchestrator] = to.clone();
        let button = place.get();
        let under = point(button.left(), button.bottom() + px(4.));
        this.open_menu(Menu::Subtasks { machine, orchestrator }, under, cx);
    });
    let by_key = list.clone();
    div()
        .id(id.clone())
        .debug_selector(move || selector)
        .relative()
        .flex_none()
        .h(px(36.))
        .px(px(8.))
        .flex()
        .items_center()
        .rounded(px(RADIUS_MD))
        .tw_text_xs()
        .text_color(rgb(MUTED_FG()))
        .hover_colors(HoverColors::default().text(rgb(MUTED_FG()), FOREGROUND()))
        .cursor_pointer()
        .tooltip(tooltip::text(i18n::text_with(
            "conversation-subtasks-more",
            [("count", i18n::plain(count))],
        )))
        .on_click(cx.listener(move |this, _, _, cx| list(this, cx)))
        .child(format!("+{count}"))
        .child(
            canvas(move |bounds, _, _| laid_out.set(bounds), |_, (), _, _| {})
                .absolute()
                .inset_0(),
        )
        .keyed(&sort.stop(id, cx), act(cx, move |this, _, cx| by_key(this, cx)))
        .button_outline()
}

/// The subtasks of `orchestrator` on `machine` that are at work without a tab, as the button after the others lists them.
pub(in crate::ui) fn more<'a>(live: &'a Live, machine: &str, orchestrator: &str) -> Vec<(&'a SessionInfo, Doing)> {
    (live.machines.list.iter())
        .find(|m| m.id == machine)
        .and_then(|machine| subtask_tabs(live, machine).remove(orchestrator))
        .map_or_else(Vec::new, |tabs| tabs.more)
}

/// The list of `subtasks` ([`more`]), which `scroll` scrolls: `item` makes one of the menu's items of the row of the one
/// at a place in it, the one at `highlight` highlighted.
pub(in crate::ui) fn more_list(
    subtasks: &[(&SessionInfo, Doing)],
    highlight: Option<usize>,
    scroll: &ScrollHandle,
    item: impl Fn(Hovered<Stateful<Div>>, usize) -> Hovered<Stateful<Div>>,
) -> AnyElement {
    let rows = subtasks.iter().enumerate().map(|(i, (subtask, doing))| {
        let id = &subtask.session_id;
        let part = |part: &str| {
            let selector = format!("more-subtask-{id}-{part}");
            move || selector
        };
        let row = div()
            .id(SharedString::from(format!("more-subtask-{id}")))
            .debug_selector(|| format!("more-subtask-{id}"))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(RADIUS_LG))
            .cursor_pointer()
            .when(highlight == Some(i), |row| {
                row.bg(selected_bg(HIGHLIGHT())).text_color(selected_fg(FOREGROUND()))
            })
            .hover_now(|row| {
                if highlight == Some(i) {
                    row
                } else {
                    row.bg(row_hover_bg(HIGHLIGHT()))
                }
            })
            .children(agent_mark_sized("agent", subtask.agent(), 16.).map(|mark| mark.debug_selector(part("agent"))))
            .child(
                div()
                    .debug_selector(part("name"))
                    .flex_auto()
                    .min_w_0()
                    .truncate()
                    .child(display_name(subtask)),
            )
            .child(
                subtask_state(*doing, |state| format!("more-subtask-{id}-{state}"))
                    .flex_none()
                    .tw_text_xs(),
            );
        item(row, i)
    });
    div()
        .id("more-subtasks")
        .debug_selector(|| "more-subtasks".into())
        .max_h(px(320.))
        .scroll_down()
        .track_scroll(scroll)
        .flex()
        .flex_col()
        .children(rows)
        .scrollbars()
        .handle(scroll)
        .into_any_element()
}

/// The tabs that show while `session` is open, by session id, from left to right: the Reaction tab by the run it shows.
pub(super) fn shown(machine: &MachineInfo, session: &SessionInfo, sort: &TabSort) -> Vec<String> {
    let (key, _, lists) = tab_lists(machine, session, sort);
    let mut tabs = lists.flat();
    let (_, sessions) = worktree_sessions(machine, session);
    let run = reaction_tab::run_of_tab(machine, &sessions, Some(session), sort, &key);
    tabs.extend(run.map(|run| run.session_id.clone()));
    if let Some(before) = tab_before(machine, session)
        && let Some(at) = tabs.iter().position(|id| *id == before.session_id)
    {
        tabs.insert(at + 1, session.session_id.clone());
    }
    tabs
}

/// Where the page of a session goes once it is removed: to its orchestrator's from a subtask whose tab is after that
/// one's, else to the tab after it as they show, else to the one before it, the Reaction tab after them all; a run of a
/// Reaction as [`super::route_after_removal`] says. None when it is alone.
pub(in crate::ui) fn route_after_removal(root: &Root, machine: &str, session_id: &str, cx: &App) -> Option<Route> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    let (machine, session) = live.machines.session(machine, session_id)?;
    let next = if let Some(orchestrator) = tab_before(machine, session) {
        orchestrator.session_id.clone()
    } else {
        if reaction_tab::is_run(session) {
            return Some(super::route_after_removal(machine, session));
        }
        let (_, _, lists) = tab_lists(machine, session, root.tabs(cx));
        let persons = lists.flat();
        let persons: Vec<&str> = persons.iter().map(String::as_str).collect();
        match beside(&persons, session_id) {
            Some(next) => next.to_owned(),
            // The Reaction tab, the only one left.
            None => match super::route_after_removal(machine, session) {
                Route::Session { session_id, .. } => session_id,
                _ => return None,
            },
        }
    };
    Some(Route::Session {
        machine: machine.id.clone(),
        session_id: next,
    })
}

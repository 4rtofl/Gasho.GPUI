// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The header as an island over the conversation (the trial feature header-island, 4rtofl/Gasho.GPUI#1071), as picked in
//! 設定 › 表示 ([`super::super::settings::island`]): egpui's Dynamic Island, folded to the agent's mark and a 「＋」, which opens
//! to where the session is, its state and the buttons of the header's row.
//!
//! The pointer opens it, and it folds again 250ms after the pointer has left. Pressed open by its 「＋」 (with the mouse,
//! a finger or the keys), it is held: it stays until its 「×」.
//!
//! A group of plugins' panels, the repositories to pick from, and, where the conversation is narrow, the plugins' buttons
//! gathered under 「…」 are lists the island turns into. They are the window's popovers ([`Root::popover`]), as the lists of
//! the row are: what is open besides closes, and Esc and a press elsewhere go back to the open island.
//!
//! [`Root`] keeps its place at the top of the conversation ([`place`]), and [`Shell`](super::super::parts::Shell) draws it there
//! ([`layer`]) as a part of its own: it takes no room from the conversation, which starts under it
//! ([`over_conversation`]).

use std::time::Duration;

use egpui::{DynamicIsland, DynamicIslandState};
use gasho_gpui::i18n;
use gasho_gpui::state::{MachineInfo, SessionInfo};
use gpui::{
    AnyElement, AnyView, App, Context, Empty, Entity, FocusHandle, FontWeight, IntoElement, Rgba, SharedString,
    StyleRefinement, Task, Window, deferred, div, prelude::*, px,
};

use super::super::anim::{HoverColorsExt, Layer, Listeners, Slots};
use super::super::focus_ring::{by_keyboard, focus_by_last_input, watch_pointer};
use super::super::icons::icon;
use super::super::parts::{Part, Spot, drawn_at};
use super::super::session_tabs::{Unread, mark_of, repo_rows, session_status_dot};
use super::super::tab_stops::{Stops, act};
use super::super::theme::*;
use super::super::touch::{self, ScrollsAcross as _, ScrollsDown as _};
use super::super::{Live, Popover, Root, Route, Screen, SidePanel, plugin_view, tooltip};
use super::buttons::{HeaderButton, ICON, Look, RING, SIZE, buttons, draw as draw_button, face, mark};
use super::group;
use super::place::{Branch, Place, Repo};

/// How far under the top of the conversation it is.
const TOP: f32 = 10.;
/// What it covers of the conversation's top, folded or open: it is a row of 44px in its border.
const COVERED: f32 = TOP + 46.;
/// How far down the conversation fades out under it: to where the first of what it holds is, scrolled to its top.
const FADE: f32 = COVERED + 16.;
/// What stays clear at each side of it.
const BESIDE: f32 = 16.;
/// What it has around what it holds while it is open: its border, its padding, and the agent's mark with the gap after it.
const FRAME: f32 = 2. + 24. + 28. + 10.;
/// How long after the pointer has left it folds.
const FOLDS_AFTER: Duration = Duration::from_millis(250);
/// How long one of its lists takes to close, which is over the conversation's own meanwhile.
const LIST_CLOSES: Duration = Duration::from_millis(600);
/// Where the conversation is narrower, the plugins' buttons are gathered…
const GATHERED_UNDER: f32 = 700.;
/// …and where it is as narrow as this, the branch has less room.
const NARROW: f32 = 560.;
/// Where it is narrower than this, a panel lying over most of it, the open island has 「…」 and its 「×」 alone: the name would
/// have less than 60px beside the files and them…
const BARE_UNDER: f32 = 270.;
/// …and this stays clear at each side of it.
const BARE_BESIDE: f32 = 4.;
/// The gap between its buttons.
const GAP: f32 = 4.;
/// How much wider than an icon's the button of a group is, for its chevron.
const CHEVRON: f32 = 11.;
/// About how wide a state told in words is.
const WORDS: f32 = 100.;
/// The line before the 「×」, and the 「×」.
const END: f32 = 5. + SIZE + GAP * 2.;
/// How wide its lists are at most.
const LIST: f32 = 264.;

const REPOS: &str = "meta-repos";
const GRAPH: &str = "meta-branch-graph";
const BRANCHES: &str = "meta-branches";
/// 「…」, which has the plugins' buttons where they are gathered.
pub(super) const MORE: &str = "island-more";
const BACK: &str = "island-back";
const CLOSE: &str = "island-close";

/// What the island turns into a list of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum List {
    /// The panels of a group ([`Popover::PanelGroup`]).
    Group,
    /// The repositories of the session's folder ([`Popover::Repos`]).
    Repos,
    /// The plugins' buttons ([`Popover::HeaderMore`]).
    More,
}

/// The header as an island: whether it is one, and how it is open.
pub(in crate::ui) struct Island {
    /// It is one, as picked in the settings.
    pub(in crate::ui) on: bool,
    /// Why that could not be kept.
    pub(in crate::ui) error: Option<SharedString>,
    open: bool,
    /// Pressed open, it stays until it is closed.
    held: bool,
    /// The mouse or a finger was pressed in it since it was last folded: what opens it then is its 「＋」.
    pressed: bool,
    /// The list it is, or was until a moment ago: it is still drawn as it closes.
    listed: Option<List>,
    /// Waits for the list to have closed.
    closing: Option<Task<()>>,
    /// The working server and the id of the session it was last over.
    over_session: Option<(String, String)>,
    /// Around all it holds.
    focus: FocusHandle,
    spot: Spot,
    part: Entity<Part>,
    /// What goes on moving in it (the dot of a session at work), drawn over it.
    moving: Slots,
    over: Entity<Layer>,
}

impl Island {
    pub(in crate::ui) fn new(on: bool, cx: &mut Context<Root>) -> Self {
        let root = cx.weak_entity();
        let moving = Slots::default();
        Self {
            on,
            error: None,
            open: false,
            held: false,
            pressed: false,
            listed: None,
            closing: None,
            over_session: None,
            focus: cx.focus_handle(),
            spot: Spot::default(),
            part: cx.new(|_| Part::new(root, draw)),
            over: cx.new(|_| Layer::new(moving.clone())),
            moving,
        }
    }

    /// Where it goes, while the header is one.
    pub(in crate::ui) fn spot(&self) -> Option<&Spot> {
        self.on.then_some(&self.spot)
    }

    pub(in crate::ui) fn fold(&mut self) {
        self.open = false;
        self.held = false;
        self.pressed = false;
    }
}

/// Whether the island lies over the conversation. Where a note is over the conversation (the models a worker's session went
/// on with), it has a row of its own over that.
fn floats(live: &Live) -> bool {
    live.open_session()
        .is_some_and(|(_, session)| session.rerouted.is_empty())
}

/// How much of the conversation's top is under the island.
pub(in crate::ui) fn over_conversation(root: &Root) -> f32 {
    match &root.screen {
        Screen::Connected(live) if root.island.on && matches!(live.route, Route::Session { .. }) && floats(live) => {
            COVERED
        }
        _ => 0.,
    }
}

/// The island's place, over the conversation: `spot`.
pub(in crate::ui) fn place(live: &Live, spot: &Spot) -> impl IntoElement + use<> {
    div()
        .relative()
        .flex_none()
        .w_full()
        .h(px(if floats(live) { 0. } else { COVERED }))
        .child(spot.hold().absolute().top_0().left_0().w_full().h(px(FADE)))
}

/// The island where [`Root`] laid it out, and what moves in it. Turned into a list, and until that has closed, it is over
/// what the conversation has over itself (the instruction being read) too, under the dialogs.
pub(in crate::ui) fn layer(root: &Root) -> Option<AnyElement> {
    let island = &root.island;
    if !island.on {
        return None;
    }
    let listed = island.listed.is_some()
        || matches!(
            root.popover,
            Some(Popover::PanelGroup | Popover::Repos | Popover::HeaderMore)
        );
    let (spot, part) = (island.spot.clone(), island.part.clone());
    let (over_spot, over) = (island.spot.clone(), island.over.clone());
    let drawn = div()
        .absolute()
        .inset_0()
        .child(drawn_at(move || {
            let place = spot.get()?;
            let part = AnyView::from(part);
            // Deferred, it is drawn anew each time.
            let part = if listed {
                part.into_any_element()
            } else {
                part.cached(StyleRefinement::default().size_full()).into_any_element()
            };
            Some((part, place.bounds, place.mask))
        }))
        .child(drawn_at(move || {
            let place = over_spot.get()?;
            Some((AnyView::from(over).into_any_element(), place.bounds, place.mask))
        }));
    Some(if listed {
        deferred(drawn).with_priority(1).into_any_element()
    } else {
        drawn.into_any_element()
    })
}

/// Run each time [`Root`] is notified: the island is folded over another session, and as a panel takes the conversation's
/// place where it is not held; and it is drawn again.
pub(in crate::ui) fn follow(root: &mut Root, cx: &mut Context<Root>) {
    let over_session = match &root.screen {
        Screen::Connected(live) if matches!(live.route, Route::Session { .. }) => {
            (live.detail.as_ref()).map(|detail| {
                (
                    detail.transcript().machine.clone(),
                    detail.transcript().session_id.clone(),
                )
            })
        }
        _ => None,
    };
    let alone = root.panel_alone();
    if root.island.over_session != over_session {
        root.island.over_session = over_session;
        root.island.fold();
        root.leave_gathered();
    } else if alone && !root.island.held {
        root.island.fold();
    }
    if root.island_list(cx).is_some() {
        root.island.closing = None;
    } else if root.island.listed.is_some() && root.island.closing.is_none() {
        root.island.closing = Some(cx.spawn(async move |root, cx| {
            cx.background_executor().timer(LIST_CLOSES).await;
            let _ = root.update(cx, |root, cx| {
                root.island.listed = None;
                root.island.closing = None;
                cx.notify();
            });
        }));
    }
    if root.island.on {
        root.island.part.update(cx, |_, cx| cx.notify());
    }
}

/// Whether the keys are on what the island holds.
pub(in crate::ui) fn focused(root: &Root, window: &Window, cx: &App) -> bool {
    root.island.on && root.island.focus.contains_focused(window, cx)
}

/// What of its own the open island has beside 「…」.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    /// All: there is no 「…」.
    All,
    /// The plugins' buttons are gathered under 「…」.
    Gathered,
    /// All but its 「×」 is.
    Bare,
}

impl Holds {
    /// What stays clear at each side of the island.
    fn beside(self) -> f32 {
        if self == Self::Bare { BARE_BESIDE } else { BESIDE }
    }
}

/// What the island holds where the conversation is `room` wide: the plugins' buttons are gathered where it is narrow, or
/// the open island would not hold them all. `added`: the plugins have something of their own in the header; `worded`: the
/// state is told in words.
fn holds(buttons: &[HeaderButton], added: bool, worded: bool, several: bool, room: f32) -> Holds {
    let state = if worded { WORDS } else { 0. };
    let branches = if several { SIZE + GAP } else { 0. };
    let more_than_files = (buttons.iter())
        .filter(|button| is_own(button) && !matches!(button, HeaderButton::Files { .. }))
        .map(button_width)
        .sum::<f32>();
    let beside_name = state + branches;
    if room < BARE_UNDER + beside_name + more_than_files {
        return Holds::Bare;
    }
    if !added && buttons.iter().all(is_own) {
        return Holds::All;
    }
    let wide = name_width(room) + beside_name + buttons.iter().map(button_width).sum::<f32>() + END;
    if room < GATHERED_UNDER || FRAME + wide > room - BESIDE * 2. {
        Holds::Gathered
    } else {
        Holds::All
    }
}

/// Whether the button is Gasho's own, and is not gathered with the plugins'.
fn is_own(button: &HeaderButton) -> bool {
    matches!(button, HeaderButton::Browser { .. } | HeaderButton::Files { .. })
}

fn button_width(button: &HeaderButton) -> f32 {
    let chevron = matches!(button, HeaderButton::Group(_));
    SIZE + GAP + if chevron { CHEVRON } else { 0. }
}

/// How wide the branch's name is at most, where the conversation is `room` wide.
fn name_width(room: f32) -> f32 {
    if room <= NARROW { 140. } else { 210. }
}

impl Root {
    /// How wide the conversation is, less what a panel covers of it.
    fn island_room(&self, cx: &App) -> f32 {
        let main = self.room();
        main - self.dock_layout(main, cx).map_or(0., |dock| dock.width)
    }

    /// What the header holds as an island, over an open session.
    fn island_holds(&self, cx: &App) -> Option<Holds> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, session) = live.open_session().filter(|_| self.island.on)?;
        let worded = super::state(live, machine, session, &self.island.moving).is_some();
        Some(holds(
            &buttons(live, machine, session, &self.panel),
            !plugin_view::header(live, cx).is_empty(),
            worded,
            session.repos.len() > 1,
            self.island_room(cx),
        ))
    }

    /// Whether the header is an island whose 「…」 has the plugins' buttons.
    pub(super) fn gathered(&self, cx: &App) -> bool {
        matches!(self.island_holds(cx), Some(Holds::Gathered | Holds::Bare))
    }

    /// The list the island is, if one: none once what it is of is gone.
    fn island_list(&self, cx: &App) -> Option<List> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (_, session) = live.open_session().filter(|_| self.island.on)?;
        match self.popover? {
            Popover::PanelGroup => self.open_group().map(|_| List::Group),
            Popover::Repos => (session.repos.len() > 1).then_some(List::Repos),
            Popover::HeaderMore => self.gathered(cx).then_some(List::More),
            _ => None,
        }
    }

    /// What the island shows.
    pub(in crate::ui) fn island_shown(&self, cx: &App) -> DynamicIslandState {
        if self.island_list(cx).is_some() {
            DynamicIslandState::List
        } else if self.island.open {
            DynamicIslandState::Expanded
        } else {
            DynamicIslandState::Collapsed
        }
    }

    /// The island is to show `to`, as the pointer came or left, or as it was pressed.
    fn island_to(&mut self, to: DynamicIslandState, window: &mut Window, cx: &mut Context<Self>) {
        match to {
            DynamicIslandState::Collapsed => {
                // One held folds by Esc only where the keys are in it: elsewhere, Esc is of what they are in.
                if !self.island.held || focused(self, window, cx) {
                    self.fold_island(window, cx);
                }
            }
            DynamicIslandState::Expanded if self.island_list(cx).is_some() => self.leave_header_list(window, cx),
            DynamicIslandState::Expanded if !self.island.open => {
                // The mouse and a finger leave the keys where they are: only Tab comes to the 「＋」.
                let by_keys = focused(self, window, cx) && by_keyboard(cx);
                self.island.open = true;
                self.island.held = by_keys || self.island.pressed || touch::on();
                if by_keys && let Some(first) = self.first_in_island(cx) {
                    focus_by_last_input(&self.tabs(cx).stops.get(first, cx), window, cx);
                }
                cx.notify();
            }
            _ => {}
        }
    }

    /// The first of what the open island holds that the keys come to.
    fn first_in_island(&self, cx: &App) -> Option<&'static str> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, session) = live.open_session()?;
        if self.island_holds(cx) == Some(Holds::Bare) {
            return Some(MORE);
        }
        let place = Place::of(live, machine, session);
        Some(match (&place.repo, &place.branch) {
            (Repo::Several, _) => REPOS,
            (_, Some(Branch::One { .. })) => GRAPH,
            (Repo::One { url: Some(url), .. }, _) if !url.is_empty() => "meta-repo",
            _ if self.gathered(cx) => MORE,
            _ => CLOSE,
        })
    }

    /// Folds the island. The keys that were in it go back to the message box.
    fn fold_island(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if focused(self, window, cx) {
            window.blur(cx);
        }
        self.island.fold();
        cx.notify();
    }

    /// Closes the island's list, back to the open island: the keys, where they were in the list, go to what opened it.
    fn leave_header_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let opened_by = match self.popover {
            Some(Popover::Repos) if self.island_holds(cx) != Some(Holds::Bare) => Some(REPOS),
            Some(Popover::Repos | Popover::HeaderMore) => Some(MORE),
            _ => None,
        };
        let by_keys = focused(self, window, cx) && by_keyboard(cx);
        self.close_popover(cx);
        if by_keys && let Some(id) = opened_by {
            focus_by_last_input(&self.tabs(cx).stops.get(id, cx), window, cx);
        }
    }

    /// Esc: closes the island's list, or folds the island the keys are in. True where it did.
    pub(in crate::ui) fn escape_island(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.island.on {
            return false;
        }
        if matches!(self.popover, Some(Popover::Repos | Popover::HeaderMore)) && self.island_list(cx).is_some() {
            self.leave_header_list(window, cx);
            return true;
        }
        if self.popover.is_none() && self.island.open && focused(self, window, cx) {
            self.fold_island(window, cx);
            return true;
        }
        false
    }

    /// What is under 「…」 gives way to what one of its buttons opens.
    pub(super) fn leave_gathered(&mut self) {
        if self.popover == Some(Popover::HeaderMore) {
            self.popover = None;
        }
    }

    /// Turns the island into the list `popover`, or back. By the keys, they come to `first` in it.
    fn toggle_header_list(
        &mut self,
        popover: Popover,
        first: Option<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let by_keys = focused(self, window, cx) && by_keyboard(cx);
        self.toggle_popover(popover, cx);
        if by_keys && self.popover == Some(popover) {
            let first = first.map_or_else(|| self.island.focus.clone(), |id| self.tabs(cx).stops.get(id, cx));
            focus_by_last_input(&first, window, cx);
        }
    }
}

fn draw(root: &mut Root, _: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    root.island.moving.clear();
    if let Some(list) = root.island_list(cx) {
        root.island.listed = Some(list);
    }
    let root = &*root;
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    // The working server no longer has it: there is nothing to say of it.
    let Some((machine, session)) = live.open_session() else {
        return Empty.into_any_element();
    };
    let room = root.island_room(cx);
    // A panel made as wide as it goes covers the whole conversation: the island would lie over the panel.
    if room <= 0. {
        return Empty.into_any_element();
    }
    let over = &root.island.moving;
    let holds = root.island_holds(cx).unwrap_or(Holds::All);
    let (kept, under_more): (Vec<_>, Vec<_>) =
        buttons(live, machine, session, &root.panel)
            .into_iter()
            .partition(|button| match holds {
                Holds::All => true,
                Holds::Gathered => is_own(button),
                Holds::Bare => false,
            });
    let island = DynamicIsland::new("header-island")
        .state(root.island_shown(cx))
        // The conversation under it would show through, sharp: nothing blurs it.
        .opaque(true)
        .on_state_change(cx.listener(|root, to: &DynamicIslandState, window, cx| root.island_to(*to, window, cx)))
        .avatar_content(avatar(live, machine, session, over))
        .expanded_content(open(root, live, (machine, session), kept, holds, room, cx));
    // A finger does not leave: its 「×」 alone folds it there.
    let island = if touch::on() {
        island
    } else {
        island.expand_on_hover(FOLDS_AFTER)
    };
    let most = room - holds.beside() * 2.;
    let island = match root.island.listed {
        Some(List::Group) => match root.open_group() {
            Some(group) => {
                let on = Listeners::of(cx);
                let active = root.lit_list_row(cx);
                let rows = (group.panels.iter().enumerate())
                    .map(|(i, panel)| group::row(panel, i, active == Some(i), 12., &on).into_any_element());
                let list = div()
                    .id("island-group")
                    .flex()
                    .flex_col()
                    .max_h(touch::at_most(360., 120.))
                    .scroll_down()
                    .track_scroll(&root.composer.read(cx).list_keys.scroll)
                    .children(rows);
                island
                    .list_title(title(group.icon, group.label.clone().into()))
                    .list_content(px(LIST.min(most)), list)
            }
            None => island,
        },
        Some(List::Repos) => {
            let count = i18n::text_with("tabs-repos-count", [("count", i18n::plain(session.repos.len()))]);
            island
                .list_title(title("folder-git-2", count.into()))
                .list_content(px(LIST.min(most)), repos(session, &root.tabs(cx).stops, cx))
        }
        Some(List::More) => {
            let added = plugin_view::header(live, cx);
            // What it has around its buttons, and 「戻る」 with the line after it.
            let around = 2. + 12. + RING * 2. + SIZE + GAP + 5. + GAP;
            let whereabouts = if holds == Holds::Bare {
                let place = Place::of(live, machine, session);
                whereabouts(root, &place, session, name_width(room), cx)
            } else {
                Vec::new()
            };
            let wide = if added.is_empty() && whereabouts.is_empty() {
                around + under_more.iter().map(button_width).sum::<f32>()
            } else {
                LIST
            };
            island.list_content(
                px(wide.min(LIST).min(most)),
                more(root, live, whereabouts, under_more, added, cx),
            )
        }
        None => island,
    };
    let island = watch_pointer(div())
        .flex_none()
        .track_focus(&root.island.focus)
        .block_mouse_except_scroll()
        // The keys stay where they are: in the message box, with what is written there.
        .capture_any_mouse_down(cx.listener(|root, _, window, _| {
            window.prevent_default();
            root.island.pressed = true;
        }))
        .child(island);
    div()
        .relative()
        .w(px(room))
        .h_full()
        .when(floats(live), |b| b.child(fade()))
        .child(
            div()
                .absolute()
                .top(px(TOP))
                .left_0()
                .w_full()
                .flex()
                .items_start()
                .justify_center()
                .child(island),
        )
        .into_any_element()
}

/// The conversation going out of sight under the island.
fn fade() -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(px(FADE))
        .bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(BACKGROUND(), 0.3),
            gpui::linear_color_stop(alpha(BACKGROUND(), 0), 1.),
        ))
}

/// The ground of egpui's island, which the dot of the state is cut out of.
fn ground() -> Rgba {
    gpui::rgb(if is_light() { 0xffffff } else { 0x141416 })
}

/// The mark of the session's agent, with the dot of its state (or what stands for it) at its bottom right.
fn avatar(live: &Live, machine: &MachineInfo, session: &SessionInfo, over: &Slots) -> impl IntoElement + use<> {
    let dot = session_status_dot(machine, session, &Unread::of(&live.machines));
    let ringed = matches!(dot, StatusDot::Dot { .. });
    let agent = match mark_of(session.agent(), 13.) {
        Some(mark) => mark.into_any_element(),
        None => icon("bot", 13., MUTED_FG()).into_any_element(),
    };
    div()
        .relative()
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .child(agent)
        .child(
            // 7px, in a ring of 2px, which is 1px out of the mark's circle.
            div()
                .debug_selector(|| "island-state".into())
                .absolute()
                .right(px(-1.))
                .bottom(px(-1.))
                .size(px(11.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .when(ringed, |b| b.bg(ground()))
                .child(status_dot("island-ping", dot, 7., Some(over))),
        )
}

/// The title of a list: what it is of.
fn title(name: &'static str, says: SharedString) -> impl IntoElement {
    div()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon(name, ICON, MUTED_FG()))
        .child(div().min_w_0().truncate().child(says))
}

fn line() -> impl IntoElement {
    div().flex_none().w(px(1.)).h(px(14.)).mx(px(2.)).bg(border())
}

/// A round button of an icon, doing `press`.
fn button(
    id: &'static str,
    (name, size): (&'static str, f32),
    says: String,
    lit: bool,
    stops: &Stops,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> AnyElement {
    let control = face(id.into(), says, lit, Look::Island)
        .w(px(SIZE))
        .hover_group(id)
        .hover_now(|b| b.bg(overlay(0x1a)))
        .child(mark(id.into(), name, size, lit));
    stops
        .stop(id, cx)
        .button(control, Some(act(cx, press)))
        .into_any_element()
}

/// What the open island holds after the agent's mark: where the session is, its state where that is told in words, the
/// buttons and what the plugins put in the header themselves (「…」 for what it does not have of them, as it `holds`), and
/// its 「×」.
fn open(
    root: &Root,
    live: &Live,
    (machine, session): (&MachineInfo, &SessionInfo),
    kept: Vec<HeaderButton>,
    holds: Holds,
    room: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let stops = &root.tabs(cx).stops;
    let header = &live.plugin_views.header;
    let place = Place::of(live, machine, session);
    let bare = holds == Holds::Bare;
    // The dot at the agent's mark tells it too.
    let state = super::state(live, machine, session, &root.island.moving).filter(|_| !bare);
    let whereabouts = if bare {
        Vec::new()
    } else {
        whereabouts(root, &place, session, name_width(room), cx)
    };
    let kept = kept.into_iter().map(|button| {
        let open = matches!(&button, HeaderButton::Group(group)
            if root.popover == Some(Popover::PanelGroup) && header.group.as_deref() == Some(group.id.as_str()));
        draw_button(button, open, Look::Island, stops, header, cx)
    });
    let more = (holds != Holds::All).then(|| {
        button(
            MORE,
            ("ellipsis", ICON),
            i18n::text("tabs-island-more").into(),
            root.popover == Some(Popover::HeaderMore),
            stops,
            cx,
            |root, window, cx| root.toggle_header_list(Popover::HeaderMore, Some(BACK.into()), window, cx),
        )
    });
    let added = if holds == Holds::All {
        plugin_view::header(live, cx)
    } else {
        Vec::new()
    };
    let close = button(
        CLOSE,
        ("x", 14.),
        i18n::text("tabs-island-close").into(),
        false,
        stops,
        cx,
        |root, window, cx| root.fold_island(window, cx),
    );
    div()
        .id("island-open")
        .min_w_0()
        .max_w(px(room - holds.beside() * 2. - FRAME))
        .flex()
        .items_center()
        .gap(px(GAP))
        .children(whereabouts)
        .children(state.map(|state| div().debug_selector(|| "header-state".into()).flex_none().child(state)))
        .child(
            div()
                .id("header-buttons")
                .debug_selector(|| "header-buttons".into())
                // Of the plugins' own, there may be more than there is room for. The app's buttons have theirs: the name
                // gives way.
                .map(|b| if added.is_empty() { b.flex_none() } else { b.min_w_0() })
                .p(px(RING))
                .flex()
                .items_center()
                .gap(px(GAP))
                .scroll_across()
                .track_scroll(&header.scroll)
                .children(kept)
                .children(more)
                .children(added),
        )
        .when(!bare, |b| b.child(line()))
        .child(close)
}

/// The branch, which opens the panel of the branches; without one, the repository or the folder. Of several repositories,
/// what turns the island into the list of them, and the button of their branches.
fn whereabouts(root: &Root, place: &Place, session: &SessionInfo, most: f32, cx: &Context<Root>) -> Vec<AnyElement> {
    let stops = &root.tabs(cx).stops;
    let does = |does: &str| format!("{}\n{}", i18n::text(does), place.about);
    let graph_open = matches!(root.panel, SidePanel::Graph { .. });
    let named = |id: &'static str, name: SharedString, tip: String| {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .min_w_0()
            .max_w(px(most))
            .truncate()
            .rounded(px(6.))
            .pr(px(4.))
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(FOREGROUND())
            .tooltip(tooltip::text(tip))
            .child(name)
    };
    match (&place.repo, &place.branch) {
        (Repo::Several, _) => {
            // The first that opens on GitHub.
            let first = (session.repos.iter())
                .position(|repo| repo.github.as_ref().is_some_and(|github| !github.url.is_empty()))
                .map(|i| SharedString::from(format!("repo-pick-{i}")));
            let control = named(REPOS, i18n::text("tabs-repos").into(), does("tabs-repos-tip"))
                .cursor_pointer()
                .hover_now(|b| b.underline());
            let list = act(cx, move |root, window, cx| {
                root.toggle_header_list(Popover::Repos, first.clone(), window, cx)
            });
            vec![
                stops.stop(REPOS, cx).button(control, Some(list)).into_any_element(),
                button(
                    BRANCHES,
                    ("git-branch", ICON),
                    does("tabs-branches-tip"),
                    graph_open,
                    stops,
                    cx,
                    |root, _, cx| {
                        root.leave_gathered();
                        root.open_graph(None, cx);
                    },
                ),
            ]
        }
        (_, Some(Branch::One { name, repo })) => {
            let control = named(GRAPH, name.clone().into(), does("tabs-branch-tip"))
                .cursor_pointer()
                .when(graph_open, |b| b.underline())
                .hover_now(|b| b.underline());
            let repo = repo.clone();
            let graph = act(cx, move |root, _, cx| {
                root.leave_gathered();
                root.open_graph(repo.clone(), cx);
            });
            vec![stops.stop(GRAPH, cx).button(control, Some(graph)).into_any_element()]
        }
        (Repo::One { name, url }, _) => {
            let name = SharedString::from(name.clone());
            match url.clone().filter(|url| !url.is_empty()) {
                Some(url) => {
                    let control = named("meta-repo", name, does("tabs-repo-on-github"))
                        .cursor_pointer()
                        .hover_now(|b| b.underline());
                    let opens = act(cx, move |root, _, cx| {
                        root.leave_gathered();
                        cx.open_url(&url);
                        cx.notify();
                    });
                    vec![
                        stops
                            .stop("meta-repo", cx)
                            .button(control, Some(opens))
                            .into_any_element(),
                    ]
                }
                None => vec![named("meta-repo", name, place.about.clone()).into_any_element()],
            }
        }
    }
}

/// The repositories of the session's folder: one picked opens on GitHub.
fn repos(session: &SessionInfo, stops: &Stops, cx: &Context<Root>) -> impl IntoElement + use<> {
    let rows = repo_rows(&session.repos, |row, i, url| {
        let opens = act(cx, move |root, window, cx| {
            cx.open_url(&url);
            root.leave_header_list(window, cx);
        });
        stops
            .stop(format!("repo-pick-{i}"), cx)
            .button(row, Some(opens))
            .into_any_element()
    });
    div()
        .id("island-repos")
        .flex()
        .flex_col()
        .max_h(touch::at_most(320., 120.))
        .scroll_down()
        .tw_text_sm()
        .text_color(FOREGROUND())
        .children(rows)
}

/// 「戻る」, where the session is (`whereabouts`) and the buttons the island does not have beside 「…」, on as many lines as
/// they take, and what the plugins put in the header.
fn more(
    root: &Root,
    live: &Live,
    whereabouts: Vec<AnyElement>,
    gathered: Vec<HeaderButton>,
    added: Vec<AnyElement>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let stops = &root.tabs(cx).stops;
    let back = button(
        BACK,
        ("chevron-left", ICON),
        i18n::text("common-back").into(),
        false,
        stops,
        cx,
        |root, window, cx| root.leave_header_list(window, cx),
    );
    let buttons = (gathered.into_iter())
        .map(|button| draw_button(button, false, Look::Island, stops, &live.plugin_views.header, cx));
    div()
        .id("island-more-list")
        .debug_selector(|| "island-more-list".into())
        .max_h(touch::at_most(320., 120.))
        .scroll_down()
        .p(px(RING))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(GAP))
        .child(back)
        .child(line())
        .children(whereabouts)
        .children(buttons)
        .children(added)
}

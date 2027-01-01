// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A plugin's view drawn from its tree (plugin API 2's parts: gasho_gpui::plugin_tree) with the app's own
//! pieces, in its looks: the same tree from whichever part made it (the app part, the daemon part, the hub part). What
//! the app keeps of it by itself (the tab shown, a disclosure open, the text typed, a box checked, the option picked)
//! is the view's [`ViewState`], and what it keeps to draw it (how far a part is scrolled, its images) its [`Kept`]; what
//! the person does goes to `act` ([`Act`]), which the view does or sends its part. Tab comes to each of its controls,
//! which Enter and Space press.
//!
//! A [`Drawing`] is shared, not copied, by what is drawn later than the view itself: the rows of a long column, made as
//! they come into view ([`long`]), and what a press does. The parts are drawn by their kind: [`texts`], [`inputs`],
//! [`lists`], [`diff`], what lays them out ([`layout`]), and the lists that open ([`choices`]); and those that hold what
//! is the app's own: a conversation and its message box ([`talk`]), the rows of sessions and worktrees ([`entries`]), the
//! cards of a board ([`board`]), and terminals, each a view of its own.

mod board;
mod choices;
mod diff;
mod entries;
mod inputs;
mod kept;
mod layout;
mod lists;
mod long;
mod talk;
mod texts;
mod unsent;
mod windows;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gasho_gpui::markdown::Block;
use gasho_gpui::plugin_drafts::Columns;
pub(super) use gasho_gpui::plugin_tree::ButtonStyle;
use gasho_gpui::plugin_tree::{
    Align, Dropped, Gap, Icon, NodeId, Part, Pointed, Press, SessionRef, Target, Tone, Tree, ViewState, WorktreeRef,
    unknown_part,
};
use gpui::{AnyElement, App, Div, Entity, Pixels, Rgba, SharedString, Window, div, prelude::*, px};

use super::anim::{HoverColorsExt, Hovered, Motion};
use super::composer::bubble::Source;
use super::detail::place;
use super::icons::{self, icon};
use super::pickers;
use super::tab_stops::{BUTTON_KEYS, Stop, pressable_itself};
use super::theme::*;
use super::{Live, Root, Screen, session_tabs};
pub(super) use board::{By, Carried, Pull, Pulled, Way, carried_on, wide};
pub(super) use kept::{Kept, Open, Shell};
pub(super) use layout::Placed;
use long::{LONG, Long};
pub(super) use talk::{Talk, may_not_send, not_sent, page_of, talkable};
pub(super) use texts::data_image;
pub(super) use windows::{Pick, WINDOW_PRIORITY, opener_of, window_stop};

/// How high a terminal is (gasho-web's `h-72`).
const TERMINAL_HEIGHT: f32 = 288.;
/// How wide the title of a section or of a disclosure is at least where something is at its right, unless its words are
/// less.
const TITLE_LEAST: f32 = 256.;

/// What the person did in a view, to the nodes of the tree it was drawn from.
pub(super) enum Act {
    /// The button, the link or the row pressed, or the item of the menu.
    Press(NodeId, Option<usize>),
    /// The tab `tab` of the tabs `id` picked.
    PickTab(NodeId, String),
    /// The disclosure (or group) `id` opened or closed, or all of the code `id` shown.
    Toggle(NodeId),
    /// The checkbox `id` checked or unchecked.
    Check(NodeId),
    /// The option `value` of the select `id` picked.
    Pick(NodeId, String),
    /// The form `id` sent by this one of its buttons.
    Submit(NodeId, usize),
    /// A list of the node `id` (a select's, a menu's, one of a message box's) opened, at this one of its choices.
    OpenList(NodeId, &'static str, Option<usize>),
    /// The list open is at this one of its choices now, brought into view when a key moved there.
    MoveTo(usize, bool),
    CloseList,
    /// The popover `id` opened, or closed if it is open; and one closed.
    TogglePopover(NodeId),
    ClosePopover(NodeId),
    /// The list of the picker `id` opened, or closed if it is open, which has what was picked.
    TogglePicker(NodeId),
    /// The list of the picker open closed: with what was checked in it, or with all as it was.
    ClosePicker(bool),
    /// The keys in that list are at this one now; go on by one (or back); pick this one.
    PointAt(Pointed),
    StepPick(bool),
    PickOption(Pointed),
    /// The dialog closed, by its `×`, Esc or a press beside it: its part is told.
    CloseDialog,
    /// The code (the second) of the block kept by a key (the first) copied.
    CopyCode(String, String),
    /// The image at this `src` is drawn, and was not read yet.
    ReadImage(String),
    /// The call of the conversation kept by this key shown whole, or not.
    OpenFold(String),
    /// More of the conversation is to be read: the page before what was, or the latest one again.
    ReadOn,
    /// What is written in the message box sent, or its session stopped.
    Send,
    Interrupt,
    /// The oldest message that may not have been sent put back in the box.
    PutBack,
    /// The bubble over the box closed, which tells of this.
    CloseSaid(Source),
    /// What its session is switched to with the next message picked.
    Switch(pickers::Pick),
    OpenSession(SessionRef),
    /// The worktree of this key opened.
    OpenWorktree(String),
    /// The view the `worktree-tab` `id` names opened, in the worktree this view is of.
    OpenTab(NodeId),
    /// Something let go of in the group `id`.
    Drop(NodeId, Dropped),
    /// The card dragged is over the place `index` of the column `column` of the board, or no longer over that column.
    CardOver {
        board: NodeId,
        card: String,
        column: usize,
        index: Option<usize>,
    },
    /// The card with the focus lifted by the keys, and carried by an arrow.
    LiftCard(NodeId, String),
    CarryCard(NodeId, Way),
    /// The card carried on the board put down where it is.
    PutCard(NodeId),
    /// The card moved by one place at once.
    ShiftCard(NodeId, String, Way),
    /// Something done to the edge of this one of the columns of the board.
    Pull(NodeId, usize, Pull),
    /// The `×` of the badge `id` pressed.
    Remove(NodeId),
    /// The link of the Markdown `id` that does what this one of its `links` says.
    Follow(NodeId, usize),
    /// The task of the Markdown `id` whose box is there in its text checked, or not.
    CheckTask(NodeId, usize, bool),
    /// How it was laid out changes how it is drawn: once more.
    Redraw,
    /// The Markdown of this key was read.
    MarkdownRead(kept::MarkdownKey, Vec<Block>),
}

pub(super) type OnAct = Rc<dyn Fn(Act, &mut App)>;

/// Whether what a target names is on the screen now, as the place of a view knows it.
pub(super) type OnScreen = Rc<dyn Fn(&Target, &App) -> bool>;

/// What draws a view's tree: its state, what is kept of its nodes, and where what is done goes.
pub(super) struct Drawing {
    pub(super) tree: Rc<Tree>,
    pub(super) state: Rc<ViewState>,
    pub(super) kept: Rc<Kept>,
    /// The view's own key, for the ids of its controls.
    pub(super) key: SharedString,
    /// How many times its standard size the text that is read has, as that of the conversation (`chat_scale`). What is
    /// pressed or typed in keeps its own.
    pub(super) scale: f32,
    /// The plugin it is of, and the app, for what is the app's own.
    pub(super) plugin: String,
    /// It is drawn in the detail of that plugin.
    pub(super) in_detail: bool,
    pub(super) root: Option<Entity<Root>>,
    pub(super) act: OnAct,
    /// ms since the epoch, and the seconds east of UTC, for its times.
    pub(super) now: f64,
    pub(super) offset: i64,
    /// What was pressed and not answered yet, by its name: not pressed again until it is ([`Drawing::waits`]).
    pub(super) pressed: HashSet<String>,
    /// The working server of its part is away: nothing in it is pressed until it is back.
    pub(super) away: bool,
    /// Those of them that have been waiting for a while.
    pub(super) slow: HashSet<String>,
    /// The button whose key is held down for it, and for how long that has to be, ms.
    pub(super) holding: Option<(String, u32)>,
    /// The node whose control has the focus.
    pub(super) focused: Option<NodeId>,
    pub(super) window_height: Pixels,
    /// The widths the person gave the columns of its boards.
    pub(super) columns: HashMap<NodeId, Columns>,
    /// The worktree the view is of.
    pub(super) worktree: Option<WorktreeRef>,
    pub(super) on_screen: Option<OnScreen>,
}

fn tone_color(tone: Tone) -> Rgba {
    match tone {
        Tone::Neutral => FOREGROUND(),
        Tone::Accent => rgb(SKY_400),
        Tone::Success => rgb(EMERALD_400),
        Tone::Warning => rgb(AMBER_400),
        Tone::Danger => rgb(RED_400),
        Tone::Merged => rgb(VIOLET_400),
    }
}

/// The color of an icon of a tone: a neutral one is muted.
pub(super) fn icon_color(tone: Tone) -> Rgba {
    match tone {
        Tone::Neutral => MUTED_FG(),
        tone => tone_color(tone),
    }
}

fn gap_px(gap: Gap) -> f32 {
    match gap {
        Gap::None => 0.,
        Gap::Small => 4.,
        Gap::Medium => 8.,
        Gap::Large => 16.,
    }
}

/// The name of [`Drawing::icon_name`]'s for a dot: none a plugin may give.
const FILLED_DOT: &str = "dot, filled";

/// The icon of `name` in `color`, or the mark of the agent of that name in its own.
fn plugin_icon(name: &str, size: f32, color: Rgba) -> Option<AnyElement> {
    if name == FILLED_DOT {
        let dot = div()
            .debug_selector(|| "filled-dot".into())
            .size(px(size / 2.))
            .rounded_full()
            .bg(color);
        return Some(
            div()
                .flex_none()
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .child(dot)
                .into_any_element(),
        );
    }
    if let Some(mark) = session_tabs::mark_of(name, size) {
        return Some(mark.into_any_element());
    }
    named(name).map(|n| icon(n, size, color).into_any_element())
}

/// The icon of a view's header, unless this app does not know it.
pub(super) fn header_icon(icon: &Icon) -> Option<AnyElement> {
    plugin_icon(&icon.name, 16., icon_color(icon.tone))
}

/// A box around something: `rounded-lg border`.
fn framed() -> Div {
    div()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .px(px(10.))
        .py(px(8.))
}

/// The children of `column` where `align` has them.
fn aligned(column: Div, align: Align) -> Div {
    match align {
        Align::Start => column.items_start(),
        Align::Center => column.items_center(),
        Align::End => column.items_end(),
        Align::Stretch => column,
    }
}

/// Why what was done last failed, under what it was done to.
fn failure(why: String) -> Div {
    div()
        .flex_none()
        .px(px(4.))
        .pt(px(2.))
        .tw_text_xs()
        .text_color(rgb(RED_400))
        .child(why)
}

/// `control`, as wide and as high as what is in it, wherever it stands: gasho-web's `inline-flex flex-col items-start`.
fn hugged(control: impl IntoElement) -> Div {
    div().min_w_0().flex().flex_col().items_start().child(control)
}

/// A button of a tree: its icon (a name of [`named`]) left of its label, as gasho-web's.
pub(super) fn small_button(
    id: SharedString,
    label: String,
    icon: Option<&str>,
    style: ButtonStyle,
    enabled: bool,
) -> Hovered<gpui::Stateful<Div>> {
    let mark = icon.and_then(|i| plugin_icon(i, 14., mark_color(style)));
    marked_button(id, label, mark, style, enabled)
}

fn words_color(style: ButtonStyle) -> Rgba {
    match style {
        ButtonStyle::Primary => PRIMARY_FG(),
        ButtonStyle::Secondary | ButtonStyle::Ghost => FOREGROUND(),
        ButtonStyle::Danger => rgb(RED_400),
    }
}

/// The color of the icon of a button.
fn mark_color(style: ButtonStyle) -> Rgba {
    if style == ButtonStyle::Ghost {
        MUTED_FG()
    } else {
        words_color(style)
    }
}

/// [`small_button`] with `mark` in the place of its icon.
fn marked_button(
    id: SharedString,
    label: String,
    mark: Option<AnyElement>,
    style: ButtonStyle,
    enabled: bool,
) -> Hovered<gpui::Stateful<Div>> {
    let words = words_color(style);
    div()
        .id(id.clone())
        .min_w_0()
        .max_w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(if style == ButtonStyle::Ghost { 8. } else { 10. }))
        .py(px(4.))
        .min_h(px(28.))
        .rounded(px(RADIUS_MD))
        .tw_text_sm()
        .text_color(words)
        .when(style == ButtonStyle::Primary, |b| b.bg(PRIMARY()))
        .when(style == ButtonStyle::Secondary, |b| b.border_1().border_color(border()))
        .hover_now(move |s| match style {
            ButtonStyle::Primary => s.opacity(0.9),
            ButtonStyle::Secondary => s.bg(SURFACE_RAISED()).border_color(border_hover()),
            ButtonStyle::Ghost => s.bg(SECONDARY()),
            ButtonStyle::Danger => s.bg(soft(rgb(RED_400))),
        })
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.opacity(0.5))
        .children(mark.map(|mark| {
            let id = id.clone();
            div()
                .flex()
                .flex_none()
                .debug_selector(move || format!("{id}-icon"))
                .child(mark)
        }))
        .when(!label.is_empty(), |b| {
            b.child(
                div()
                    .min_w_0()
                    .debug_selector(move || format!("{id}-label"))
                    .child(label),
            )
        })
}

impl Drawing {
    /// What the app knows of its working servers and sessions.
    fn live<'a>(&self, cx: &'a App) -> Option<&'a Live> {
        match &self.root.as_ref()?.read(cx).screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        }
    }

    fn id(&self, what: &str, node: NodeId) -> SharedString {
        format!("{}-{what}-{}", self.key, self.tree.state_key(node)).into()
    }

    /// The focus of `what` (which has no `-` in it) of the node `id`.
    fn stop(&self, what: &str, id: NodeId, cx: &App) -> Stop {
        (self.kept.stops).stop(format!("{what}-{}", self.tree.state_key(id)), cx)
    }

    /// `control` (the `what` of the node `id`), which the keys come to, doing `act` as it is pressed or as one of `keys`
    /// is.
    fn keyed<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        (what, id): (&str, NodeId),
        keys: &'static [&'static str],
        act: Option<impl Fn() -> Act + 'static>,
        cx: &App,
    ) -> AnyElement {
        let stop = self.stop(what, id, cx);
        let act = act.map(|act| {
            let on = self.act.clone();
            move |_: &mut Window, cx: &mut App| on(act(), cx)
        });
        let control = pressable_itself(stop.drawn(control), &stop.focus, keys, act);
        self.apart(id, control)
    }

    /// Whether the node `id` was pressed, and its part has not answered: it is not pressed again until it does. All of
    /// them wait while their part is away.
    fn waits(&self, id: NodeId) -> bool {
        self.away || !self.pressed.is_empty() && self.pressed.contains(self.tree.state_key(id))
    }

    /// Whether a select or a box that sends `on_change` as it changes is not changed now: its part is away, and what is
    /// picked meanwhile would be done long after.
    fn holds(&self, on_change: Option<&String>) -> bool {
        self.away && on_change.is_some()
    }

    /// Whether `press` leads to what is on the screen now.
    fn leads_here(&self, press: &Press, cx: &App) -> bool {
        matches!(press, Press::Open(target) if self.is_on_screen(target, cx))
    }

    fn is_on_screen(&self, target: &Target, cx: &App) -> bool {
        self.on_screen.as_ref().is_some_and(|on_screen| on_screen(target, cx))
    }

    /// The name of the icon `name` as it is drawn here: revision 2 has a dot be a filled one, half as large as the icon.
    fn icon_name<'a>(&self, name: &'a str) -> &'a str {
        if name == "dot" && self.tree.revision >= 2 {
            FILLED_DOT
        } else {
            name
        }
    }

    /// `control`, which changes what the view keeps: done at once.
    fn changes<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        at: (&str, NodeId),
        act: impl Fn() -> Act + 'static,
        cx: &App,
    ) -> AnyElement {
        self.keyed(control, at, BUTTON_KEYS, Some(act), cx)
    }

    /// `control`, which sends its part an event: not pressed while the one before of its node is not answered, and the
    /// focus stays on it meanwhile.
    fn sends<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        at: (&str, NodeId),
        act: impl Fn() -> Act + 'static,
        cx: &App,
    ) -> AnyElement {
        let ready = !self.waits(at.1);
        self.keyed(control, at, BUTTON_KEYS, ready.then_some(act), cx)
    }

    /// `control` of the node of `at`, which does `press`; one that leads nowhere is only drawn.
    fn pressing<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        at: (&str, NodeId),
        press: &Press,
        cx: &App,
    ) -> AnyElement {
        let id = at.1;
        let act = move || Act::Press(id, None);
        match press {
            Press::Action(_) => self.sends(control, at, act, cx),
            Press::Open(target) if !target.leads() => control.into_any_element(),
            Press::Open(_) | Press::Copy(_) => self.changes(control, at, act, cx),
        }
    }

    /// The tree, from its root; an empty one draws nothing.
    pub(super) fn root(self: &Rc<Self>, cx: &App) -> Option<AnyElement> {
        self.tree.root().map(|root| self.node(root, cx))
    }

    fn children(self: &Rc<Self>, ids: &[NodeId], cx: &App) -> Vec<AnyElement> {
        ids.iter()
            .filter(|&&id| !self.is_over_all(id))
            .map(|&id| self.node(id, cx))
            .collect()
    }

    /// Whether the node `id` is a dialog, which is over the app and not where it is in the tree.
    fn is_over_all(&self, id: NodeId) -> bool {
        matches!(self.tree.nodes[id].part, Part::Dialog { .. })
    }

    /// `motion`, a part of the node `id` that goes on moving: drawn over the view, but in a window over that.
    fn moves(&self, id: NodeId, motion: Motion) -> AnyElement {
        let over = self.tree.window_of(id).is_some();
        place(motion, (!over).then_some(&self.kept.moving))
    }

    /// `ids`, the children of `holder`, one under another: made as they come into view where there are many.
    fn column(self: &Rc<Self>, holder: NodeId, ids: &[NodeId], gap: f32, align: Align, cx: &App) -> AnyElement {
        if ids.len() <= LONG {
            return aligned(div().min_w_0().w_full().flex().flex_col().gap(px(gap)), align)
                .children(self.children(ids, cx))
                .into_any_element();
        }
        let rows: Rc<[NodeId]> = ids.iter().copied().filter(|&id| !self.is_over_all(id)).collect();
        let of = rows.clone();
        Long::new(self, holder, rows, gap, move |drawing, i, cx| {
            aligned(div().w_full().flex().flex_col(), align)
                .child(drawing.node(of[i], cx))
                .into_any_element()
        })
        .into_any_element()
    }

    /// Whether the node `id`, in a row with others, takes the room they leave: what is as wide as it is given.
    fn fills(&self, id: NodeId) -> bool {
        match &self.tree.nodes[id].part {
            Part::Rows(_)
            | Part::Table { .. }
            | Part::Diff(_)
            | Part::Code { .. }
            | Part::Markdown { .. }
            | Part::Split { .. }
            | Part::Scroll { .. }
            | Part::Section { .. }
            | Part::Tabs { .. }
            | Part::Form { .. }
            | Part::Field { .. }
            | Part::Select { .. }
            | Part::Callout { .. }
            | Part::Progress { value: Some(_), .. }
            | Part::Group { .. }
            | Part::Board { .. }
            | Part::Terminal { .. }
            | Part::Transcript(_)
            | Part::MessageInput { .. }
            | Part::SessionItem(_)
            | Part::WorktreeItem(_) => true,
            Part::Stack {
                row: false, children, ..
            } => children.len() > LONG || children.iter().any(|&child| self.fills(child)),
            // In revision 2 it is as wide as what is in it, if that has a width of its own.
            Part::Card { children, .. } => {
                self.tree.revision < 2 || children.len() > LONG || children.iter().any(|&child| self.is_typed_in(child))
            }
            _ => false,
        }
    }

    /// Whether the node `id` is a field, or holds one: that is as wide as it is given.
    fn is_typed_in(&self, id: NodeId) -> bool {
        match &self.tree.nodes[id].part {
            Part::Field { .. } | Part::MessageInput { .. } | Part::Terminal { .. } => true,
            part => part.children().iter().any(|&child| self.is_typed_in(child)),
        }
    }

    /// The node `id`, over why what was done to it last failed.
    pub(in crate::ui) fn node(self: &Rc<Self>, id: NodeId, cx: &App) -> AnyElement {
        let drawn = self.drawn(id, cx);
        let failures = self.kept.failures.borrow();
        let Some(why) = failures.get(self.tree.state_key(id)) else {
            return drawn;
        };
        let hugs = matches!(
            self.tree.nodes[id].part,
            Part::Button { .. }
                | Part::Link { .. }
                | Part::Menu { .. }
                | Part::Picker(_)
                | Part::Popover { .. }
                | Part::Badge { .. }
                | Part::Image { .. }
                | Part::Checkbox { .. }
        );
        let beside = matches!(self.tree.nodes[id].part, Part::Card { .. }) && self.hugs(id);
        layout::filling(div().min_w_0().flex().flex_col(), self.tall(id))
            .when(hugs, |b| b.items_start())
            .when(beside, |b| b.max_w_full())
            .when(!hugs && !beside, |b| b.w_full())
            .child(drawn)
            .child(failure(why.clone()))
            .into_any_element()
    }

    fn drawn(self: &Rc<Self>, id: NodeId, cx: &App) -> AnyElement {
        let Some(node) = self.tree.nodes.get(id) else {
            return div().into_any_element();
        };
        match &node.part {
            part @ Part::Stack { .. } => self.stack(id, part, cx),
            part @ Part::Split { .. } => self.split(id, part, cx),
            part @ Part::Scroll { .. } => self.scroll(id, part, cx),
            part @ Part::Section { .. } => self.section(id, part, cx),
            part @ Part::Card { .. } => self.card(id, part, cx),
            Part::Popover { .. } => self.popover(id, cx),
            Part::Picker(picker) => self.picker(id, picker, cx),
            // The views' layer draws it, over the app.
            Part::Dialog { .. } => div().into_any_element(),
            Part::WorktreeTab { .. } => self.worktree_tab(id, cx),
            Part::Divider => div().w_full().h(px(1.)).my(px(4.)).bg(border()).into_any_element(),
            part @ (Part::Text { .. }
            | Part::Markdown { .. }
            | Part::Code { .. }
            | Part::Image { .. }
            | Part::Badge { .. }
            | Part::Icon(_)
            | Part::Time { .. }
            | Part::Progress { .. }
            | Part::Empty { .. }
            | Part::Callout { .. }) => self.text_part(id, part, cx),
            Part::Diff(text) => self.diff(id, text),
            part @ (Part::Button { .. }
            | Part::Link { .. }
            | Part::Menu { .. }
            | Part::Tabs { .. }
            | Part::Disclosure { .. }
            | Part::Form { .. }
            | Part::Field { .. }
            | Part::Select { .. }
            | Part::Checkbox { .. }) => self.input_part(id, part, cx),
            part
            @ (Part::Rows(_) | Part::Row { .. } | Part::Table { .. } | Part::Board { .. } | Part::Group { .. }) => {
                self.list_part(id, part, cx)
            }
            Part::Terminal { .. } => {
                let shells = self.kept.shells.borrow();
                let panel = shells.get(self.tree.state_key(id)).map(|shell| shell.panel.clone());
                let tall = self.tall(id);
                layout::filling(div(), tall)
                    .min_w_0()
                    .w_full()
                    .when(!tall, |b| b.h(px(TERMINAL_HEIGHT)))
                    .flex()
                    .flex_col()
                    .children(panel)
                    .into_any_element()
            }
            Part::Transcript(session) => self.transcript(id, session, cx),
            Part::MessageInput { session, pickers, .. } => self.message_input(id, session, *pickers, cx),
            Part::SessionItem(session) => self.session_item(id, session, cx),
            Part::WorktreeItem(worktree) => self.worktree_item(id, worktree, cx),
            Part::Unknown(_) => framed()
                .tw_text_xs_by(self.scale)
                .text_color(MUTED_FG())
                .child(unknown_part())
                .into_any_element(),
        }
    }

    /// `ids` at the end of a heading or a row.
    fn at_the_end(self: &Rc<Self>, ids: &[NodeId], cx: &App) -> Div {
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.))
            .children(self.children(ids, cx))
    }

    /// `heading` with `ids` at its right. In a tree of revision 2 they go to a line of their own, from the left, where
    /// they leave less than its own width to its title, up to [`TITLE_LEAST`], and to the `before` px before that.
    fn titled(self: &Rc<Self>, heading: impl IntoElement, before: f32, ids: &[NodeId], cx: &App) -> Div {
        let line = div().flex().items_center().gap(px(8.));
        if self.tree.revision < 2 {
            return (line.justify_between().child(heading))
                .when(!ids.is_empty(), |line| line.child(self.at_the_end(ids, cx)));
        }
        if ids.is_empty() {
            return line.child(heading);
        }
        // How wide it is at least counts for nothing as the lines are made: a part of what is not known yet.
        let least = (div().max_w(px(TITLE_LEAST + before)).min_w_full())
            .flex()
            .child(heading);
        line.flex_wrap()
            .gap_y(px(4.))
            .child(div().flex_auto().min_w_0().child(least))
            .child(self.at_the_end(ids, cx).max_w_full().flex_wrap())
    }
}

/// What a text copied by a press of the node kept by `key` is kept by, while that says it was.
pub(super) fn press_key(key: &str) -> String {
    format!("press:{key}")
}

/// What the box around the field `key` ([`Tree::state_key`]) is kept by among the view's stops, for its place.
pub(super) fn field_stop(key: &str) -> SharedString {
    format!("field-{key}").into()
}

/// What the pieces of the Markdown (or the code) kept by `key` are named after.
fn markdown_key(key: &str) -> String {
    format!("markdown:{key}")
}

/// The icon of `name` (a plugin's, given as text), when this app has one of that name: those of
/// [`ICONS`](gasho_gpui::plugin_tree::ICONS), some of which are kept under Lucide's name of today.
pub(super) fn named(name: &str) -> Option<&'static str> {
    let kept = match name {
        "alert-triangle" | "warning" => "triangle-alert",
        "refresh" => "refresh-cw",
        "trash" => "trash-2",
        "filter" => "funnel",
        "git-commit" => "git-commit-horizontal",
        name => name,
    };
    icons::ICONS.iter().find(|(n, _)| *n == kept).map(|(n, _)| *n)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;

    /// A button of a plugin's view, with the icon 「home」 and a label.
    struct Shown;

    impl Render for Shown {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().p_10().flex().child(small_button(
                "b".into(),
                "消す".into(),
                Some("home"),
                ButtonStyle::Danger,
                true,
            ))
        }
    }

    // 4rtofl/Gasho.GPUI#809 (3), as gasho-web's: a button's icon is drawn left of its label.
    #[gpui::test]
    fn a_button_s_icon_is_left_of_its_label(app: &mut TestAppContext) {
        let (_, cx) = app.add_window_view(|_, _| Shown);
        cx.run_until_parked();
        let icon = cx.debug_bounds("b-icon").expect("its icon is drawn");
        let label = cx.debug_bounds("b-label").expect("its label is drawn");
        assert!(icon.right() <= label.left(), "the icon {icon:?}, the label {label:?}");
    }

    /// 4rtofl/Gasho.GPUI#840 (6): each name a plugin may give an icon by is one of this app's.
    #[test]
    fn every_icon_a_plugin_may_name_is_drawn() {
        let missing: Vec<_> = (gasho_gpui::plugin_tree::ICONS.iter())
            .filter(|name| plugin_icon(name, 16., MUTED_FG()).is_none())
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
        assert!(plugin_icon("no-such-icon", 16., MUTED_FG()).is_none());
    }
}

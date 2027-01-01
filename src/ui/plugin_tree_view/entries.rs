// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The rows of a session and of a worktree, for the parts of a view (`session-item`, `worktree-item`) and for the lists
//! of plugins in the sidebar: they are pressed to open what they show, and dragged into a group ([`Dropped`]). And the
//! tabs that open a view of a worktree (`worktree-tab`).

use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::{Dropped, Part, SessionRef, WorktreeRef};
use gasho_gpui::state::{MachineInfo, SessionInfo, agent_name, display_name};
use gasho_gpui::worktree::WorktreeEntry;
use gpui::{AnyElement, App, Context, Div, Render, SharedString, Stateful, Window, div, prelude::*, px};

use super::super::Live;
use super::super::anim::{HoverColorsExt, Hovered, Slots};
use super::super::badge::status_badge;
use super::super::session_tabs::{Unread, mark_of};
use super::super::sidebar::{slot, worktree_mark};
use super::super::theme::*;
use super::super::tooltip;
use super::inputs::turned_on;
use super::{Act, ButtonStyle, Drawing, NodeId, hugged, icon_color, marked_button, plugin_icon};

/// The session `of`, or why there is none to show.
pub(super) fn found<'a>(live: &'a Live, of: &SessionRef) -> Result<(&'a MachineInfo, &'a SessionInfo), String> {
    let SessionRef { machine, session_id } = of;
    if !live.machines.list.iter().any(|m| m.id == *machine) {
        return Err(i18n::text_with(
            "plugins-view-unknown-server",
            [("server", machine.as_str().into())],
        ));
    }
    live.machines
        .session(machine, session_id)
        .ok_or_else(|| i18n::text_with("plugins-view-no-session", [("id", session_id.as_str().into())]))
}

/// A row of `title` over `under`, `scale` times their standard size ([`Drawing::scale`]), with `mark` on its left and
/// `state` on its right.
fn row(
    id: SharedString,
    mark: impl IntoElement,
    title: String,
    under: String,
    scale: f32,
    state: Option<AnyElement>,
) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .min_w_0()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .child(slot(mark))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .tw_text_sm_by(scale)
                        .text_color(FOREGROUND())
                        .truncate()
                        .child(title),
                )
                .child(
                    div()
                        .tw_text_xs_by(scale)
                        .text_color(MUTED_FG())
                        .truncate()
                        .child(under),
                ),
        )
        .children(state.map(|state| div().flex_none().child(state)))
        .hover_now(|row| row.bg(SURFACE_RAISED()))
}

/// The row `id` of `session`: its name, its agent and its state (`failed`: an error stopped it), which moves `over` the
/// layer of the view it is in.
pub(in crate::ui) fn session_row(
    id: SharedString,
    session: &SessionInfo,
    failed: bool,
    scale: f32,
    over: &Slots,
) -> Hovered<Stateful<Div>> {
    let agent = session.agent();
    let state = status_badge(SharedString::from(format!("{id}-state")), session, failed, over);
    let mark = div().children(mark_of(agent, 16.));
    row(
        id,
        mark,
        display_name(session),
        agent_name(agent).into(),
        scale,
        Some(state),
    )
}

/// The row `id` of the worktree `entry`: its branch (or its name, over the branch), its repository, and what its
/// sessions are at, `over` the layer of the view it is in.
pub(in crate::ui) fn worktree_row(
    id: SharedString,
    entry: &WorktreeEntry,
    unread: &Unread,
    scale: f32,
    over: &Slots,
) -> Hovered<Stateful<Div>> {
    let mark = status_dot(
        SharedString::from(format!("{id}-state")),
        worktree_mark(entry, unread, unread.stopped_in(entry)),
        8.,
        Some(over),
    );
    let branch = entry.name.as_ref().map(|_| entry.label.clone());
    let under: Vec<String> = branch.into_iter().chain(entry.repo.clone()).collect();
    let under = if under.is_empty() {
        entry.path.clone()
    } else {
        i18n::in_a_row(under)
    };
    row(id, mark, entry.title().to_owned(), under, scale, None)
}

/// What is dragged, under the pointer: its name.
pub(in crate::ui) struct Dragged(pub(in crate::ui) SharedString);

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(240.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .bg(SURFACE_RAISED())
            .shadow(TwShadow::Lg.layers())
            .tw_text_sm()
            .text_color(FOREGROUND())
            .truncate()
            .child(self.0.clone())
    }
}

/// `row`, dragged as `dropped`, by the name `name`.
fn dragged(row: Hovered<Stateful<Div>>, dropped: Dropped, name: String) -> Hovered<Stateful<Div>> {
    let name = SharedString::from(name);
    row.on_drag(dropped, move |_, _, _, cx| {
        let name = name.clone();
        cx.new(|_| Dragged(name))
    })
}

impl Drawing {
    pub(super) fn session_item(self: &Rc<Self>, id: NodeId, of: &SessionRef, cx: &App) -> AnyElement {
        let Some(live) = self.live(cx) else {
            return div().into_any_element();
        };
        match found(live, of) {
            Ok((machine, session)) => {
                let failed = live.machines.stopped_by_error(machine, session);
                let row = session_row(self.id("session", id), session, failed, self.scale, &self.kept.moving);
                let row = dragged(row, Dropped::Session(of.clone()), display_name(session));
                let of = of.clone();
                self.changes(row, ("session", id), move || Act::OpenSession(of.clone()), cx)
            }
            Err(why) => self.not_shown(why),
        }
    }

    pub(super) fn worktree_item(self: &Rc<Self>, id: NodeId, of: &WorktreeRef, cx: &App) -> AnyElement {
        let Some(live) = self.live(cx) else {
            return div().into_any_element();
        };
        let entries = live.machines.list.worktrees();
        let entry = (entries.iter()).find(|entry| entry.machine_id == of.machine && entry.path == of.path);
        let Some(entry) = entry else {
            return self.not_shown(i18n::text_with(
                "plugins-view-no-worktree",
                [("path", of.path.as_str().into())],
            ));
        };
        let unread = Unread::of(&live.machines);
        let row = worktree_row(self.id("worktree", id), entry, &unread, self.scale, &self.kept.moving);
        let row = dragged(row, Dropped::Worktree(of.clone()), entry.title().to_owned());
        let key = entry.key.clone();
        self.changes(row, ("worktree", id), move || Act::OpenWorktree(key.clone()), cx)
    }

    /// The tab `id` beside the sessions of the worktree the view is of; words alone in a view of none.
    pub(super) fn worktree_tab(&self, id: NodeId, cx: &App) -> AnyElement {
        let Part::WorktreeTab {
            label,
            icon,
            badge,
            tooltip: says,
            ..
        } = &self.tree.nodes[id].part
        else {
            return div().into_any_element();
        };
        let target = (self.worktree.as_ref()).and_then(|worktree| self.tree.tab_target(id, worktree));
        let mark = (icon.as_ref()).and_then(|icon| plugin_icon(self.icon_name(&icon.name), 14., icon_color(icon.tone)));
        let tab = marked_button(
            self.id("worktreetab", id),
            String::new(),
            mark,
            ButtonStyle::Ghost,
            true,
        )
        .min_h(self.button_height(id))
        .child(div().min_w_0().truncate().child(label.clone()))
        .children(badge.clone().map(|badge| {
            div()
                .flex_none()
                .px(px(4.))
                .rounded(px(RADIUS_SM))
                .bg(SURFACE_RAISED())
                .text_size(px(10.))
                .child(badge)
        }))
        .when_some(says.clone(), |tab, says| tab.tooltip(tooltip::text(says)));
        let Some(target) = target else {
            return hugged(tab.cursor_default()).into_any_element();
        };
        let tab = tab.when(self.is_on_screen(&target, cx), |tab| turned_on(tab, ButtonStyle::Ghost));
        let tab = self.changes(tab, ("worktreetab", id), move || Act::OpenTab(id), cx);
        hugged(self.apart(id, tab)).into_any_element()
    }
}

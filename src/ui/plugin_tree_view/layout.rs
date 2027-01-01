// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a plugin's view that lay out others: stacks, splits, scrollers, sections and cards; and, in a view as
//! high as its place, which of them takes the height that the others leave.

use std::rc::Rc;

use gasho_gpui::plugin_tree::{Align, Icon, Part, SplitNarrow, Tone, Tree};
use gpui::{
    AnyElement, App, Div, FontWeight, MouseButton, Pixels, ScrollHandle, Stateful, canvas, div, prelude::*, px,
};

use super::super::anim::HoverColorsExt;
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::theme::*;
use super::super::tooltip;
use super::super::touch::ScrollsDown as _;
use super::{Act, Drawing, Kept, LONG, NodeId, aligned, gap_px, icon_color, plugin_icon, tone_color};

/// How wide the side of a split is, and the least its main part has beside it, where the plugin says neither.
const SIDE: u32 = 288;
const MAIN_LEAST: u32 = 352;
/// The room between the parts of a split, and around them where they go to the edges of their place.
const APART: f32 = 16.;
/// A scroller that follows its end does while it is scrolled no farther from it than this.
const NEAR_END: f32 = 24.;

/// What scrolls the node itself, and the parts of a split that scroll on their own.
pub(super) const WHOLE: usize = 0;
const MAIN: usize = 1;
const ASIDE: usize = 2;

/// How the place a view is in holds it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(in crate::ui) struct Placed {
    /// The place has a height of its own: a view that says so ([`Tree::fill`]) fills it, and scrolls in itself.
    pub(in crate::ui) high: bool,
    /// The view goes to the edges of its place: a split at its root has the room around its parts, and a line between
    /// them; or, with no room for them side by side, this much around it.
    pub(in crate::ui) edged: Option<f32>,
}

impl Kept {
    /// Whether the view of `tree` is as high as its place.
    pub(in crate::ui) fn fills(&self, tree: &Tree) -> bool {
        tree.fill && self.placed.get().high
    }

    /// Whether the split `id` has no room for its parts side by side, as measured last ([`Kept::measured`]); before that
    /// as wide as the view.
    fn narrow(&self, tree: &Tree, id: NodeId) -> bool {
        if let Some(&narrow) = self.splits.borrow().get(tree.state_key(id)) {
            return narrow;
        }
        self.width.get().is_some_and(|width| width < least(tree, id))
    }

    /// Whether the split `id` shows its part `child`, as it is drawn now: one with no room for both may leave one out.
    pub(super) fn has_side(&self, tree: &Tree, id: NodeId, child: NodeId) -> bool {
        match &tree.nodes[id].part {
            Part::Split { main, narrow, .. } if self.narrow(tree, id) => match narrow {
                SplitNarrow::MainOnly => child == *main,
                SplitNarrow::SideOnly => child != *main,
                SplitNarrow::SideAbove | SplitNarrow::SideBelow => true,
            },
            _ => true,
        }
    }

    /// Whether the parts of the split `id` are one over the other, which scroll together.
    fn stacked(&self, tree: &Tree, id: NodeId) -> bool {
        matches!(
            tree.nodes[id].part,
            Part::Split {
                narrow: SplitNarrow::SideAbove | SplitNarrow::SideBelow,
                ..
            }
        ) && self.narrow(tree, id)
    }

    /// The split `id` is `width` wide: whether it is drawn in another way than it was. One that was narrow stays so until
    /// it has the room of a scrollbar more, which may come and go with it.
    fn measured(&self, tree: &Tree, id: NodeId, width: Pixels) -> bool {
        let before = self.narrow(tree, id);
        let least = least(tree, id) + if before { px(THICKNESS) } else { px(0.) };
        let narrow = width > px(0.) && width < least;
        (self.splits.borrow_mut()).insert(tree.state_key(id).to_owned(), narrow);
        narrow != before
    }

    /// Whether the node `id` takes the height that is left where it is.
    pub(super) fn is_tall(&self, tree: &Tree, id: NodeId) -> bool {
        self.fills(tree) && tree.is_tall(id) && !tree.holding(id).any(|at| self.stacked(tree, at))
    }

    /// Which of its scrollers the node `at` scrolls its child `child` with, if it does.
    pub(super) fn scrolls(&self, tree: &Tree, at: NodeId, child: NodeId) -> Option<usize> {
        match &tree.nodes[at].part {
            Part::Scroll {
                max_height: Some(_), ..
            } => Some(WHOLE),
            // One of no `max-height` is else as high as what it holds.
            Part::Scroll { .. } => self.is_tall(tree, at).then_some(WHOLE),
            Part::Tabs { .. } => (self.is_tall(tree, at) && !tree.is_tall(child)).then_some(WHOLE),
            Part::Split { main, .. } if self.is_tall(tree, at) => Some(if self.stacked(tree, at) {
                WHOLE
            } else if *main == child {
                MAIN
            } else {
                ASIDE
            }),
            _ => None,
        }
    }

    /// The scroller kept by `key`, which follows its end, was laid out: whether it grew under its end, and is to be drawn
    /// again at the new one. One on its way back to where it was left does not.
    fn keeps_end(&self, key: &str, scroll: &ScrollHandle) -> bool {
        let max = scroll.max_offset().y;
        let was = self.ends.borrow_mut().insert(key.to_owned(), max);
        let grew = was.is_some_and(|was| max > was && near_end(was, scroll)) && !self.is_returning(key);
        if grew {
            scroll.scroll_to_bottom();
        }
        grew
    }

    /// Those that follow their end and are at it are at that of `tree`, the next to be drawn, too.
    pub(super) fn follow_ends(&self, tree: &Tree) {
        for (key, &max) in self.ends.borrow().iter() {
            let follows = (tree.node_of(key))
                .is_some_and(|id| matches!(tree.nodes[id].part, Part::Scroll { follow_end: true, .. }));
            let scroll = self.scroll_of(key, WHOLE);
            if follows && near_end(max, &scroll) {
                scroll.scroll_to_bottom();
            }
        }
    }
}

/// The least a split is wide with its parts side by side.
fn least(tree: &Tree, id: NodeId) -> Pixels {
    match &tree.nodes[id].part {
        Part::Split {
            side_width, main_width, ..
        } => px(side_width.unwrap_or(SIDE) as f32 + main_width.unwrap_or(MAIN_LEAST) as f32),
        _ => px(0.),
    }
}

/// Whether `scroll`, which went to `max`, is near that.
pub(super) fn near_end(max: Pixels, scroll: &ScrollHandle) -> bool {
    max + scroll.offset().y <= px(NEAR_END)
}

/// `element` takes the height that is left where it is, if it is `tall`.
pub(super) fn filling<E: Styled>(element: E, tall: bool) -> E {
    if tall { element.flex_1().min_h_0() } else { element }
}

impl Drawing {
    /// Whether the node `id` takes the height that is left where it is.
    pub(super) fn tall(&self, id: NodeId) -> bool {
        self.kept.is_tall(&self.tree, id)
    }

    /// `child`, in a column that takes the height that is left: as high as it is, unless it takes the rest of that.
    pub(super) fn in_tall(self: &Rc<Self>, child: NodeId, wide: bool, cx: &App) -> AnyElement {
        let drawn = self.node(child, cx);
        if self.tall(child) {
            return drawn;
        }
        div()
            .flex_none()
            .min_w_0()
            .when(wide, |b| b.w_full())
            .child(drawn)
            .into_any_element()
    }

    /// Whether the node `id` is as wide as a column that has its children elsewhere than along it: what is a place for
    /// others, or for a text.
    fn is_place(&self, id: NodeId) -> bool {
        matches!(
            self.tree.nodes[id].part,
            Part::Section { .. }
                | Part::Split { .. }
                | Part::Scroll { .. }
                | Part::Card { .. }
                | Part::Divider
                | Part::Markdown { .. }
                | Part::Code { .. }
                | Part::Diff(_)
                | Part::Progress { .. }
                | Part::Empty { .. }
                | Part::Callout { .. }
                | Part::Tabs { .. }
                | Part::Disclosure { .. }
                | Part::Form { .. }
                | Part::Field { .. }
                | Part::Rows(_)
                | Part::Table { .. }
                | Part::Board { .. }
                | Part::Terminal { .. }
                | Part::Transcript(_)
                | Part::MessageInput { .. }
        )
    }

    /// Whether the stack or the card `id` is only as wide as what is in it: one beside others, for them to be there, and a
    /// stack in the middle or at the end of a column.
    pub(super) fn hugs(&self, id: NodeId) -> bool {
        if self.tree.is_beside(id) {
            return !self.fills(id);
        }
        if !matches!(self.tree.nodes[id].part, Part::Stack { .. }) {
            return false;
        }
        match self.tree.holding(id).next().map(|at| &self.tree.nodes[at].part) {
            Some(Part::Stack { align, .. }) => self.tree.revision >= 2 && matches!(align, Align::Center | Align::End),
            _ => false,
        }
    }

    pub(super) fn stack(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Stack {
            row,
            gap,
            align,
            spread,
            children,
        } = part
        else {
            return div().into_any_element();
        };
        let (gap, tall) = (gap_px(*gap), self.tall(id));
        let stack = if self.hugs(id) {
            div().min_w_0().max_w_full()
        } else {
            div().min_w_0().w_full()
        };
        if *row {
            let row = aligned(stack.flex().flex_wrap().gap(px(gap)), *align).when(*spread, |row| row.justify_between());
            return row
                .children(self.in_place(children).map(|child| self.in_row(child, cx)))
                .into_any_element();
        }
        if !tall && (children.len() > LONG || !*spread && !self.hugs(id)) {
            return self.column(id, children, gap, *align, cx);
        }
        filling(aligned(stack.flex().flex_col(), *align), tall)
            .gap(px(gap))
            .when(*spread, |column| {
                column.when(!tall, |column| column.h_full()).justify_between()
            })
            .children(self.in_place(children).map(|child| {
                if tall {
                    self.in_tall(child, *align == Align::Stretch || self.is_place(child), cx)
                } else {
                    self.node(child, cx)
                }
            }))
            .into_any_element()
    }

    /// Those of `ids` that are drawn where they are.
    fn in_place<'a>(&'a self, ids: &'a [NodeId]) -> impl Iterator<Item = NodeId> + 'a {
        ids.iter().copied().filter(|&id| !self.is_over_all(id))
    }

    /// `child`, in a row with others.
    fn in_row(self: &Rc<Self>, child: NodeId, cx: &App) -> AnyElement {
        let drawn = self.node(child, cx);
        if !self.fills(child) {
            return drawn;
        }
        let field = matches!(self.tree.nodes[child].part, Part::Field { .. });
        let least = if field && self.tree.revision >= 2 { 160. } else { 120. };
        div().flex_1().min_w(px(least)).child(drawn).into_any_element()
    }

    pub(super) fn split(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Split {
            main,
            side,
            side_first,
            side_width,
            narrow: shows,
            ..
        } = part
        else {
            return div().into_any_element();
        };
        let key = self.tree.state_key(id);
        let (tall, narrow) = (self.tall(id), self.kept.narrow(&self.tree, id));
        let stacked = self.kept.stacked(&self.tree, id);
        let around = (self.kept.placed.get().edged).filter(|_| self.tree.root() == Some(id));
        let edged = around.is_some();
        let side_first = if narrow {
            *shows == SplitNarrow::SideAbove
        } else {
            *side_first
        };
        let width = side_width.unwrap_or(SIDE) as f32;
        let pane = |child: NodeId, which: usize, second: bool| {
            let pane = div()
                .id(self.id(if which == MAIN { "main" } else { "side" }, id))
                .min_w_0()
                .flex()
                .flex_col()
                .map(|pane| match which {
                    _ if stacked => pane.flex_none().w_full(),
                    ASIDE if !narrow => pane.flex_none().w(px(width)),
                    _ => pane.flex_1(),
                })
                .when(edged && !narrow, |pane| {
                    pane.p(px(APART))
                        .when(second, |pane| pane.border_l_1().border_color(border()))
                });
            if !tall || stacked {
                return pane.child(self.node(child, cx)).into_any_element();
            }
            let scroll = self.kept.scroll_of(key, which);
            pane.min_h_0()
                .scroll_down()
                .track_scroll(&scroll)
                .child(self.in_tall(child, true, cx))
                .scrollbars()
                .handle(&scroll)
                .into_any_element()
        };
        let parts = match (narrow, shows) {
            (true, SplitNarrow::MainOnly) => vec![pane(*main, MAIN, false)],
            (true, SplitNarrow::SideOnly) => vec![pane(*side, ASIDE, false)],
            _ if side_first => vec![pane(*side, ASIDE, false), pane(*main, MAIN, true)],
            _ => vec![pane(*main, MAIN, false), pane(*side, ASIDE, true)],
        };
        let parts = div()
            .id(self.id("split", id))
            .min_w_0()
            .w_full()
            .flex()
            .when(stacked, |b| b.flex_col())
            .when_some(around.filter(|_| narrow), |b, around| b.p(px(around)))
            // The line between them is as high as the place.
            .when(edged && !narrow && !tall, |b| b.min_h(self.kept.least.get()))
            .when(stacked || !edged, |b| b.gap(px(APART)))
            .children(parts);
        let parts = if tall && stacked {
            let scroll = self.kept.scroll_of(key, WHOLE);
            filling(parts, true)
                .scroll_down()
                .track_scroll(&scroll)
                .scrollbars()
                .handle(&scroll)
                .into_any_element()
        } else {
            filling(parts, tall).into_any_element()
        };
        let (kept, tree, act) = (self.kept.clone(), self.tree.clone(), self.act.clone());
        let measured = canvas(
            move |bounds, window, cx| {
                if kept.measured(&tree, id, bounds.size.width) {
                    window.defer(cx, move |_, cx| act(Act::Redraw, cx));
                }
            },
            |_, (), _, _| {},
        );
        filling(div().relative().min_w_0().w_full().flex().flex_col(), tall)
            .child(parts)
            .child(measured.absolute().inset_0())
            .into_any_element()
    }

    pub(super) fn scroll(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Scroll {
            max_height,
            follow_end,
            child,
        } = part
        else {
            return div().into_any_element();
        };
        let (key, tall) = (self.tree.state_key(id), self.tall(id));
        let scroll = self.kept.scroll_of(key, WHOLE);
        let shown = filling(div().id(self.id("scroll", id)), tall)
            .min_w_0()
            .w_full()
            .scroll_down()
            .track_scroll(&scroll)
            .when_some(*max_height, |b, h| b.max_h(px(h as f32)))
            .child(self.node(*child, cx))
            .scrollbars()
            .handle(&scroll);
        if !*follow_end {
            return shown.into_any_element();
        }
        if !self.kept.ends.borrow().contains_key(key) {
            scroll.scroll_to_bottom();
        }
        let (kept, act, key) = (self.kept.clone(), self.act.clone(), key.to_owned());
        // Laid out after the scroller, which knows by then how far it goes.
        let laid = canvas(
            move |_, window, cx| {
                if kept.keeps_end(&key, &scroll) {
                    window.defer(cx, move |_, cx| act(Act::Redraw, cx));
                }
            },
            |_, (), _, _| {},
        );
        filling(div().relative().min_w_0().w_full().flex().flex_col(), tall)
            .child(shown)
            .child(laid.absolute().size_0())
            .into_any_element()
    }

    pub(super) fn section(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Section {
            title,
            icon,
            trailing,
            children,
        } = part
        else {
            return div().into_any_element();
        };
        let heading = div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .tw_text_sm_by(self.scale)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(FOREGROUND())
            .children((icon.as_ref()).and_then(|icon| self.tone_icon(id, icon, 16.)))
            .child(div().min_w_0().child(title.clone()));
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(self.titled(heading, if icon.is_some() { 22. } else { 0. }, trailing, cx))
            .child(self.column(id, children, 8., Align::Stretch, cx))
            .into_any_element()
    }

    pub(super) fn card(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Card {
            tone,
            press,
            menu,
            selected,
            tooltip,
            children,
        } = part
        else {
            return div().into_any_element();
        };
        let color = tone_color(*tone);
        let (edge, ground) = match tone {
            Tone::Neutral => (border(), SURFACE()),
            _ => (alpha(color, 0x4d), alpha(color, 0x0d)),
        };
        let on = *selected || press.as_ref().is_some_and(|press| self.leads_here(press, cx));
        let look = div()
            .id(self.id("tile", id))
            .relative()
            .min_w_0()
            .when_else(self.hugs(id), |look| look.max_w_full(), |look| look.w_full())
            .p(px(12.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(if on { border_hover() } else { edge })
            .bg(ground)
            // `ring-1`: a line around it that takes no room.
            .when(on, |look| {
                look.child(
                    div()
                        .absolute()
                        .top(px(-2.))
                        .left(px(-2.))
                        .right(px(-2.))
                        .bottom(px(-2.))
                        .rounded(px(RADIUS_XL + 1.))
                        .border_1()
                        .border_color(border_hover()),
                )
            })
            .child(self.column(id, children, 8., Align::Stretch, cx))
            .when_some(tooltip.clone(), |look, says| look.tooltip(tooltip::text(says)));
        let lit = |look: Stateful<Div>| {
            look.cursor_pointer()
                .hover_now(|look| look.border_color(border_hover()))
        };
        match (menu, press) {
            (Some(menu), _) if self.is_usable(*menu) => self.opened_by(lit(look), ("tile", id), *menu, cx),
            (None, Some(press)) => self.pressing(lit(look), ("tile", id), press, cx),
            _ => look.into_any_element(),
        }
    }

    /// Whether the menu or the popover `id` can be opened.
    pub(super) fn is_usable(&self, id: NodeId) -> bool {
        match self.tree.nodes[id].part {
            Part::Menu { disabled, .. } => !disabled && !self.waits(id),
            Part::Popover { disabled, .. } => !disabled,
            _ => false,
        }
    }

    /// `look`, a card or a row, which opens the menu or the popover `opened` as it is pressed: that has no button of its
    /// own there.
    pub(super) fn opened_by<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        self: &Rc<Self>,
        look: E,
        at: (&'static str, NodeId),
        opened: NodeId,
        cx: &App,
    ) -> AnyElement {
        let hugs = matches!(self.tree.nodes[at.1].part, Part::Card { .. }) && self.hugs(at.1);
        let control = if matches!(self.tree.nodes[opened].part, Part::Popover { .. }) {
            let control = self.changes(look, at, move || Act::TogglePopover(opened), cx);
            self.with_popover(control, opened, (false, !hugs), cx)
        } else {
            self.apart(at.1, self.menu_of(opened, look, at, cx))
        };
        let failed = self.kept.failures.borrow().get(self.tree.state_key(opened)).cloned();
        div()
            .min_w_0()
            .when_else(hugs, |b| b.max_w_full(), |b| b.w_full())
            .child(control)
            .children(failed.map(super::failure))
            .into_any_element()
    }

    /// `icon` as large as `size`, of the node `id`; none for one this app has not.
    pub(super) fn tone_icon(&self, id: NodeId, icon: &Icon, size: f32) -> Option<AnyElement> {
        let drawn = plugin_icon(self.icon_name(&icon.name), size, icon_color(icon.tone))?;
        Some(
            div()
                .id(self.id("icon", id))
                .flex()
                .flex_none()
                .child(drawn)
                .when_some(icon.label.clone(), |b, label| b.tooltip(tooltip::text(label)))
                .into_any_element(),
        )
    }

    /// Whether a press on what holds the node `id` does something: a card's, a row's.
    fn in_pressed(&self, id: NodeId) -> bool {
        self.tree.holding(id).any(|at| {
            matches!(
                &self.tree.nodes[at].part,
                Part::Card { press: Some(_), .. }
                    | Part::Card { menu: Some(_), .. }
                    | Part::Row { press: Some(_), .. }
                    | Part::Row { menu: Some(_), .. }
            )
        })
    }

    /// `control`, one of the node `id`, pressed alone: not what holds it with it.
    pub(super) fn apart(&self, id: NodeId, control: AnyElement) -> AnyElement {
        if !self.in_pressed(id) {
            return control;
        }
        let hugs = matches!(self.tree.nodes[id].part, Part::Card { .. }) && self.hugs(id);
        let wide = matches!(
            self.tree.nodes[id].part,
            Part::Card { .. } | Part::Row { .. } | Part::Field { .. } | Part::Select { .. }
        );
        div()
            .min_w_0()
            .when(wide && !hugs, |b| b.w_full())
            .when(hugs, |b| b.max_w_full())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(control)
            .into_any_element()
    }
}

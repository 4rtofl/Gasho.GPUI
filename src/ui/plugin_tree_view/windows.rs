// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The small windows of a plugin's view over the rest of it: what a `popover` holds, and the list of a `picker` with its
//! search box, both beside what opens them; and the panel of a `dialog`, which the views' layer draws over the app. The
//! view keeps which are open ([`Kept::popovers`], [`Kept::pick`]) as its tree is drawn again.

use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::{Align, Part, Picker, PickerOption, Picking, Pointed, ViewState};
use gpui::{
    Anchor, AnyElement, App, Div, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, ScrollHandle, Stateful, Subscription, Task, Window, anchored, deferred, div, prelude::*,
    px,
};

use super::super::anim::{self, HoverColorsExt, Hovered};
use super::super::detail::chat_px;
use super::super::focus_ring::watch_pointer;
use super::super::icons::icon;
use super::super::input::TextInput;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::BUTTON_KEYS;
use super::super::theme::*;
use super::super::tooltip;
use super::super::touch::{self, ScrollsDown as _};
use super::inputs::turned_on;
use super::layout::WHOLE;
use super::texts::on_color;
use super::{Act, ButtonStyle, Drawing, Kept, NodeId, Tree, marked_button, plugin_icon, small_button, words_color};

/// Where the small windows and the dialog are drawn among what is deferred: with the popovers of the app, under the
/// question a press asks, which can be asked from them. Of one priority, gpui draws them in the order they were deferred:
/// a window opened in another, or in the dialog, over that.
pub(in crate::ui) const WINDOW_PRIORITY: usize = 1;
/// How far a window is from what opens it, and from the edges of the app's (Radix's `sideOffset`, `collisionPadding`).
pub(super) const OFF: f32 = 6.;
pub(super) const EDGE: f32 = 12.;
/// How wide a popover is, and how wide and high the list of a picker.
const POPOVER_WIDTH: f32 = 320.;
const PICKER_WIDTH: f32 = 288.;
const PICKER_HEIGHT: f32 = 384.;

/// What the control that opens the small window `id` is called among the view's stops: its own button, or the card or the
/// row that opens it.
pub(in crate::ui) fn opener_of(tree: &Tree, id: NodeId) -> String {
    let (what, of) = match tree.holding(id).next().map(|at| (at, &tree.nodes[at].part)) {
        Some((at, Part::Card { menu: Some(menu), .. })) if *menu == id => ("tile", at),
        Some((at, Part::Row { menu: Some(menu), .. })) if *menu == id => ("row", at),
        _ if matches!(tree.nodes[id].part, Part::Picker(_)) => ("picker", id),
        _ => ("popover", id),
    };
    format!("{what}-{}", tree.state_key(of))
}

/// What is around all that a small window, or the dialog, of the node kept by `key` holds, among the view's stops.
pub(in crate::ui) fn window_stop(key: &str) -> String {
    format!("window-{key}")
}

/// The list of a picker, open.
pub(in crate::ui) struct Pick {
    /// The node it is of.
    pub(in crate::ui) key: String,
    pub(in crate::ui) picking: Picking,
    /// What its searches are called among the events of the view.
    pub(in crate::ui) of: String,
    /// Its search box.
    pub(in crate::ui) input: Entity<TextInput>,
    pub(in crate::ui) scroll: ScrollHandle,
    /// The wait for the typing to stop.
    pub(in crate::ui) typing: Option<Task<()>>,
    /// The text its part was asked to look for last; and that text while it is not answered.
    pub(in crate::ui) told: Option<String>,
    pub(in crate::ui) asked: Option<String>,
    /// Why the search failed.
    pub(in crate::ui) failed: Option<String>,
    pub(in crate::ui) _said: Subscription,
}

/// A line of the list of a picker.
enum Line<'a> {
    Heading(&'a str),
    Option(&'a PickerOption),
    New(&'a str),
}

/// What the list of `picker` shows, in order.
fn lines<'a>(picker: &'a Picker, picking: &'a Picking) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    let mut group = None;
    for option in picking.found(picker) {
        let of = option.group.as_deref();
        if of != group {
            group = of;
            lines.extend(of.map(Line::Heading));
        }
        lines.push(Line::Option(option));
    }
    lines.extend(picking.creates(picker).map(Line::New));
    lines
}

impl Pick {
    /// Brings what the keys are at into view.
    pub(in crate::ui) fn reveal(&self, picker: &Picker) {
        let Some(at) = self.picking.pointed(picker) else { return };
        let line = lines(picker, &self.picking).iter().position(|line| match (line, &at) {
            (Line::Option(option), Pointed::Option(value)) => option.value == *value,
            (Line::New(_), Pointed::New(_)) => true,
            _ => false,
        });
        if let Some(line) = line {
            self.scroll.scroll_to_item(line);
        }
    }
}

impl Kept {
    /// Whether the small window or the dialog `id` of `tree` is open.
    pub(in crate::ui) fn is_window_open(&self, tree: &Tree, id: NodeId) -> bool {
        let key = tree.state_key(id);
        match tree.nodes[id].part {
            Part::Dialog { .. } => self.dialog.borrow().as_deref() == Some(key),
            _ => self.popovers.borrow().iter().any(|open| open == key),
        }
    }

    /// Whether the node `id` of `tree` is drawn, with what `state` has open; `opens`: as the window that is about to open
    /// does.
    pub(in crate::ui) fn shows(&self, tree: &Tree, state: &ViewState, id: NodeId, opens: Option<NodeId>) -> bool {
        tree.shows(id, state, &|at, child| match tree.nodes[at].part {
            Part::Split { .. } => self.has_side(tree, at, child),
            _ => opens == Some(at) || self.is_window_open(tree, at),
        })
    }

    /// Whether the small window `id` of `tree` is drawn while it is open: not under the dialog it is not in.
    pub(in crate::ui) fn is_window_drawn(&self, tree: &Tree, id: NodeId) -> bool {
        let dialog = self.dialog.borrow();
        (dialog.as_ref()).is_none_or(|key| tree.holding(id).any(|at| tree.state_key(at) == key))
    }

    /// Whether a press at `at` is in a window opened over that of the node kept by `key`: a list, or another window.
    fn is_in_inner(&self, key: &str, at: gpui::Point<Pixels>) -> bool {
        self.is_in_list(at)
            || (self.pick.borrow().as_ref()).is_some_and(|pick| pick.key != key && self.is_in(&pick.key, at))
            || (self.popovers.borrow().iter())
                .skip_while(|open| *open != key)
                .skip(1)
                .any(|open| self.is_in(open, at))
    }

    /// Whether a press at `at` is in what is open in it, a list or a small window, which may go out of its place.
    pub(in crate::ui) fn is_in_opened(&self, at: gpui::Point<Pixels>) -> bool {
        self.is_in_list(at)
            || (self.pick.borrow().as_ref()).is_some_and(|pick| self.is_in(&pick.key, at))
            || self.popovers.borrow().iter().any(|open| self.is_in(open, at))
    }

    fn is_in_list(&self, at: gpui::Point<Pixels>) -> bool {
        (self.open.borrow().as_ref()).is_some_and(|open| open.scroll.bounds().contains(&at))
    }

    /// Whether `at` is where the window of the node kept by `key` was drawn last.
    fn is_in(&self, key: &str, at: gpui::Point<Pixels>) -> bool {
        self.scroll_of(key, WHOLE).bounds().contains(&at)
    }
}

/// The looks of a window beside what opens it (gasho-web's `WINDOW`).
pub(super) fn window_look(window: Stateful<Div>) -> Stateful<Div> {
    window
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .shadow(TwShadow::Xl.layers())
        .tw_text_sm()
        .font_weight(FontWeight::NORMAL)
        .text_color(FOREGROUND())
}

/// The button of a menu, a popover or a picker.
pub(super) struct Opener<'a> {
    pub(super) what: &'static str,
    pub(super) label: &'a str,
    pub(super) icon: Option<&'a str>,
    pub(super) style: ButtonStyle,
    pub(super) tooltip: Option<&'a str>,
    /// What it is called with neither a label nor a tooltip, by its id.
    pub(super) fallback: &'static str,
    pub(super) usable: bool,
    /// What it did is still waited for.
    pub(super) slow: bool,
    pub(super) open: bool,
}

impl Drawing {
    pub(super) fn opener(&self, id: NodeId, of: Opener) -> Hovered<Stateful<Div>> {
        let alone = of.label.is_empty();
        let fallback = i18n::text(of.fallback);
        let named = of.icon.or(alone.then_some("ellipsis"));
        if self.tree.revision < 2 {
            let says = of.tooltip.or(alone.then_some(&*fallback)).map(str::to_owned);
            let button = small_button(
                self.id(of.what, id),
                of.label.to_owned(),
                named.map(|name| self.icon_name(name)),
                of.style,
                of.usable,
            );
            return button
                .min_h(self.button_height(id))
                .when_some(says, |b, says| b.tooltip(tooltip::text(says)));
        }
        let mark = self.mark(of.what, id, named, of.style, of.slow);
        // An icon this app does not have: the words in its place.
        let words = if alone && mark.is_none() {
            of.tooltip.or(of.icon).unwrap_or(&fallback)
        } else {
            of.label
        };
        let says = (of.tooltip).or(alone.then_some(of.icon.unwrap_or(&fallback)));
        marked_button(self.id(of.what, id), words.to_owned(), mark, of.style, of.usable)
            .min_h(self.button_height(id))
            .when(words.is_empty() && of.style == ButtonStyle::Ghost, |b| b.px(px(4.)))
            .when(of.open, |b| turned_on(b, of.style))
            // With words alone it would look like a button that does something at once.
            .when(!alone, |b| {
                let name = format!("{}-opens", self.id(of.what, id));
                b.child(div().flex().flex_none().debug_selector(move || name).child(icon(
                    "chevron-down",
                    14.,
                    alpha(words_color(of.style), 0x99),
                )))
            })
            .when_some(says.map(str::to_owned), |b, says| b.tooltip(tooltip::text(says)))
    }

    /// `control` with `window` beside it: under it, from its left edge, or to its right one (`at_end`). `wide`: it is as
    /// wide as where it is.
    pub(super) fn beside(
        &self,
        control: AnyElement,
        window: Option<AnyElement>,
        at_end: bool,
        wide: bool,
    ) -> AnyElement {
        let window = window.map(|window| {
            let placed = anchored()
                .anchor(if at_end { Anchor::TopRight } else { Anchor::TopLeft })
                .snap_to_window_with_margin(px(EDGE))
                .child(touch::fit(window, EDGE));
            div()
                .absolute()
                .top_full()
                .mt(px(OFF))
                .map(|under| if at_end { under.right_0() } else { under.left_0() })
                .child(deferred(placed).with_priority(WINDOW_PRIORITY))
        });
        div()
            .relative()
            .min_w_0()
            .when(wide, |b| b.w_full())
            .child(control)
            .children(window)
            .into_any_element()
    }

    /// `window`, that of the node `id`, which `control` opens: a press outside it does `close`, but one on what opens it,
    /// or in another opened over it.
    fn window(&self, id: NodeId, window: Stateful<Div>, close: impl Fn() -> Act + 'static, cx: &App) -> Stateful<Div> {
        let key = self.tree.state_key(id).to_owned();
        let around = self.window_focus(id, cx);
        let opener = self.kept.stops.stop(opener_of(&self.tree, id), cx);
        let (act, kept, named) = (self.act.clone(), self.kept.clone(), window_stop(&key));
        let (root, detail) = (self.root.clone(), self.in_detail.then(|| self.plugin.clone()));
        window_look(watch_pointer(window))
            .debug_selector(move || named)
            .track_focus(&around)
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(move |event: &MouseDownEvent, _, cx| {
                // A question that a press in it asks is over it.
                let over = (root.as_ref()).is_some_and(|root| root.read(cx).is_over_plugin_view(detail.as_deref(), cx));
                if !over && !opener.bounds().contains(&event.position) && !kept.is_in_inner(&key, event.position) {
                    act(close(), cx);
                }
            })
    }

    /// The focus around what the window of the node `id` holds, which Tab does not come to.
    pub(in crate::ui) fn window_focus(&self, id: NodeId, cx: &App) -> FocusHandle {
        self.stop("window", id, cx).focus.tab_stop(false)
    }

    /// `control`, which opens the popover `id`, with its window while it is open.
    pub(super) fn with_popover(
        self: &Rc<Self>,
        control: AnyElement,
        id: NodeId,
        (at_end, wide): (bool, bool),
        cx: &App,
    ) -> AnyElement {
        let open = self.kept.is_window_open(&self.tree, id) && self.kept.is_window_drawn(&self.tree, id);
        let window = match &self.tree.nodes[id].part {
            Part::Popover {
                children,
                disabled: false,
                ..
            } if open => {
                let scroll = self.kept.scroll_of(self.tree.state_key(id), WHOLE);
                let window = div()
                    .id(self.id("window", id))
                    .w(px(POPOVER_WIDTH))
                    .max_h((self.window_height - px(2. * EDGE)).max(px(120.)))
                    .scroll_down()
                    .track_scroll(&scroll)
                    .p(px(12.))
                    .child(self.column(id, children, 8., Align::Stretch, cx));
                Some(
                    self.window(id, window, move || Act::ClosePopover(id), cx)
                        .into_any_element(),
                )
            }
            _ => None,
        };
        self.beside(control, window, at_end, wide)
    }

    pub(super) fn popover(self: &Rc<Self>, id: NodeId, cx: &App) -> AnyElement {
        let Part::Popover {
            label,
            icon,
            style,
            tooltip,
            disabled,
            ..
        } = &self.tree.nodes[id].part
        else {
            return div().into_any_element();
        };
        let opener = Opener {
            what: "popover",
            label,
            icon: icon.as_deref(),
            style: *style,
            tooltip: tooltip.as_deref(),
            fallback: "plugins-view-details",
            usable: !*disabled,
            slow: false,
            open: !*disabled && self.kept.is_window_open(&self.tree, id),
        };
        let button = self.opener(id, opener);
        let act = (!*disabled).then_some(move || Act::TogglePopover(id));
        let control = self.opens_window(button, ("popover", id), tooltip.is_some(), act, cx);
        super::hugged(self.with_popover(control, id, (true, false), cx)).into_any_element()
    }

    /// The button of a window: one that cannot be pressed is only drawn, but where it says why (`says`), which the keys
    /// come to as well.
    fn opens_window(
        &self,
        button: Hovered<Stateful<Div>>,
        at: (&str, NodeId),
        says: bool,
        act: Option<impl Fn() -> Act + 'static>,
        cx: &App,
    ) -> AnyElement {
        if act.is_none() && !says && !self.waits(at.1) {
            return button.into_any_element();
        }
        self.keyed(button, at, BUTTON_KEYS, act, cx)
    }

    pub(super) fn picker(self: &Rc<Self>, id: NodeId, picker: &Picker, cx: &App) -> AnyElement {
        let key = self.tree.state_key(id);
        let usable = !picker.disabled && !self.waits(id);
        let open = usable && (self.kept.pick.borrow().as_ref()).is_some_and(|pick| pick.key == key);
        let opener = Opener {
            what: "picker",
            label: &picker.label,
            icon: picker.icon.as_deref(),
            style: picker.style,
            tooltip: picker.tooltip.as_deref(),
            fallback: "plugins-view-pick",
            usable,
            slow: self.slow.contains(key),
            open,
        };
        let button = self.opener(id, opener);
        let act = usable.then_some(move || Act::TogglePicker(id));
        let control = self.opens_window(button, ("picker", id), picker.tooltip.is_some(), act, cx);
        let window = (open && self.kept.is_window_drawn(&self.tree, id)).then(|| {
            let pick = self.kept.pick.borrow();
            pick.as_ref().map(|pick| self.picker_window(id, picker, pick, cx))
        });
        super::hugged(self.beside(control, window.flatten(), false, false)).into_any_element()
    }

    fn picker_window(&self, id: NodeId, picker: &Picker, pick: &Pick, cx: &App) -> AnyElement {
        let picking = &pick.picking;
        let small = |text: &str| {
            div()
                .flex_none()
                .px(px(12.))
                .pb(px(8.))
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(text.to_owned())
        };
        let spin = |what: &str| anim::spinner(self.id(what, id), "loader-circle", 14., MUTED_FG());
        let searches = pick.asked.is_some() && !picker.busy;
        let search = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(36.))
            .px(px(12.))
            .border_b_1()
            .border_color(border())
            .child(icon("search", 14., MUTED_FG()))
            .child(div().flex_1().min_w_0().child(pick.input.clone()))
            .when(searches, |b| b.child(spin("picker-search")));
        let pointed = picking.pointed(picker);
        let lines = lines(picker, picking);
        let none = lines.is_empty();
        let list = div()
            .id(self.id("options", id))
            .min_h_0()
            .p(px(6.))
            .scroll_down()
            .track_scroll(&pick.scroll)
            .children(lines.iter().enumerate().map(|(i, line)| {
                match line {
                    Line::Heading(name) => div()
                        .px(px(8.))
                        .pt(px(6.))
                        .pb(px(4.))
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(MUTED_FG())
                        .child((*name).to_owned())
                        .into_any_element(),
                    Line::Option(option) => {
                        let lit = pointed == Some(Pointed::Option(option.value.clone()));
                        self.option(id, i, option, (picking.is_checked(&option.value), lit))
                    }
                    Line::New(name) => {
                        let lit = matches!(pointed, Some(Pointed::New(_)));
                        let row = self.line(id, i, Pointed::New((*name).to_owned()), lit, true);
                        row.child(icon("plus", 16., MUTED_FG()))
                            .child(
                                div()
                                    .min_w_0()
                                    .child(i18n::text_with("plugins-view-create", [("name", (*name).into())])),
                            )
                            .into_any_element()
                    }
                }
            }))
            .scrollbars()
            .handle(&pick.scroll);
        let says = if picker.busy {
            Some(
                small(&i18n::text("plugins-view-picker-loading"))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(spin("picker-busy")),
            )
        } else if none && picker.error.is_none() && picking.settled(picker) {
            Some(small(&i18n::text("plugins-view-picker-none")).pb(px(12.)).text_center())
        } else {
            None
        };
        let more = picker.more && !picker.busy;
        let wrong = [picker.error.as_ref(), pick.failed.as_ref()].into_iter().flatten();
        let keys = {
            let (act, input, picker, picking) =
                (self.act.clone(), pick.input.clone(), picker.clone(), self.kept.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                // The buttons under the list have their own keys.
                let typing = input.read(cx);
                if !typing.focus_handle(cx).is_focused(window) || typing.is_composing() {
                    return;
                }
                let modifiers = event.keystroke.modifiers;
                let does = match event.keystroke.key.as_str() {
                    "up" => Some(Act::StepPick(true)),
                    "down" => Some(Act::StepPick(false)),
                    "enter" if modifiers.control || modifiers.platform => Some(Act::ClosePicker(true)),
                    "enter" => (picking.pick.borrow().as_ref())
                        .filter(|pick| pick.picking.settled(&picker))
                        .and_then(|pick| pick.picking.pointed(&picker))
                        .map(Act::PickOption),
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(does) = does {
                    act(does, cx);
                }
            }
        };
        let changed = picker.multiple && picking.is_changed();
        let answer = |what: &'static str, label: &str, style: ButtonStyle, apply: bool| {
            let button = small_button(self.id(what, id), label.to_owned(), None, style, true).min_h(px(30.));
            self.keyed(
                button,
                (what, id),
                BUTTON_KEYS,
                Some(move || Act::ClosePicker(apply)),
                cx,
            )
        };
        let window = div()
            .id(self.id("window", id))
            .w(px(PICKER_WIDTH))
            .max_h(px(PICKER_HEIGHT).min(self.window_height - px(2. * EDGE)))
            .flex()
            .flex_col()
            .overflow_hidden()
            .track_scroll(&self.kept.scroll_of(self.tree.state_key(id), WHOLE))
            .capture_key_down(keys)
            .child(search)
            .child(list)
            .children(says)
            .when(more, |b| b.child(small(&i18n::text("plugins-view-picker-more"))))
            .children(wrong.map(|why| small(why).text_color(rgb(RED_400))))
            .when(changed, |b| {
                b.child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_end()
                        .gap(px(6.))
                        .p(px(8.))
                        .border_t_1()
                        .border_color(border())
                        .child(answer(
                            "leave",
                            &i18n::text("common-stop-doing"),
                            ButtonStyle::Secondary,
                            false,
                        ))
                        .child(answer(
                            "apply",
                            &i18n::text("plugins-view-picker-apply"),
                            ButtonStyle::Primary,
                            true,
                        )),
                )
            });
        self.window(id, window, || Act::ClosePicker(true), cx)
            .into_any_element()
    }

    /// The line `i` of the list of the picker `id`, which picks `target`.
    fn line(&self, id: NodeId, i: usize, target: Pointed, lit: bool, enabled: bool) -> Stateful<Div> {
        let line = div()
            .id(self.id(&format!("option{i}"), id))
            .debug_selector(move || format!("option-{i}"))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(RADIUS_LG))
            .when(lit, |line| line.bg(SURFACE_RAISED()));
        if !enabled {
            return line.opacity(0.4);
        }
        let (over, act, at) = (self.act.clone(), self.act.clone(), target.clone());
        line.cursor_pointer()
            .on_mouse_move(move |_, _, cx| {
                if !lit {
                    over(Act::PointAt(at.clone()), cx);
                }
            })
            .on_click(move |_, _, cx| act(Act::PickOption(target.clone()), cx))
    }

    fn option(&self, id: NodeId, i: usize, option: &PickerOption, (checked, lit): (bool, bool)) -> AnyElement {
        let dot = option.color.as_deref().and_then(on_color);
        self.line(id, i, Pointed::Option(option.value.clone()), lit, !option.disabled)
            .child(
                div()
                    .flex_none()
                    .size(px(16.))
                    .when(checked, |b| b.child(icon("check", 16., FOREGROUND()))),
            )
            .children(dot.map(|(color, _)| div().flex_none().size(px(10.)).rounded_full().bg(color)))
            .children(self.small_picture(option.image.as_deref(), 16.))
            .children((option.icon.as_deref()).and_then(|name| plugin_icon(self.icon_name(name), 14., MUTED_FG())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(option.label.clone()))
                    .children(
                        (option.hint.clone())
                            .map(|hint| div().truncate().tw_text_xs().text_color(MUTED_FG()).child(hint)),
                    ),
            )
            .into_any_element()
    }

    /// What the dialog `id` shows in its panel; `closing`: it was asked to close, and is not answered.
    pub(in crate::ui) fn dialog(self: &Rc<Self>, id: NodeId, closing: bool, cx: &App) -> AnyElement {
        let Part::Dialog {
            title,
            children,
            actions,
            on_close,
            ..
        } = &self.tree.nodes[id].part
        else {
            return div().into_any_element();
        };
        let key = self.tree.state_key(id);
        let close = on_close.is_some().then(|| {
            let button = div()
                .id(self.id("close", id))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(28.))
                .mt(px(-4.))
                .mr(px(-6.))
                .rounded(px(RADIUS_MD))
                .hover_now(|s| s.bg(SURFACE_RAISED()))
                .tooltip(tooltip::text(i18n::text("common-close-esc")))
                .when_else(closing, |b| b.opacity(0.5), |b| b.cursor_pointer())
                .child(icon("x", 16., MUTED_FG()));
            self.keyed(
                button,
                ("close", id),
                BUTTON_KEYS,
                (!closing).then_some(|| Act::CloseDialog),
                cx,
            )
        });
        let failed = self.kept.failures.borrow().get(key).cloned();
        let scroll = self.kept.scroll_of(key, WHOLE);
        div()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_start()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .min_w_0()
                            .text_size(chat_px(16., self.scale))
                            .leading_normal()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title.clone()),
                    )
                    .children(close),
            )
            .when(!children.is_empty(), |b| {
                b.child(
                    div()
                        .id(self.id("inside", id))
                        .min_h_0()
                        .scroll_down()
                        .track_scroll(&scroll)
                        .child(self.column(id, children, 8., Align::Stretch, cx))
                        .scrollbars()
                        .handle(&scroll),
                )
            })
            .children(failed.map(|why| div().flex_none().tw_text_xs().text_color(rgb(RED_400)).child(why)))
            .when(!actions.is_empty(), |b| {
                b.child(
                    div()
                        .flex()
                        .flex_none()
                        .flex_wrap()
                        .justify_end()
                        .gap(px(8.))
                        .children(self.children(actions, cx)),
                )
            })
            .into_any_element()
    }
}

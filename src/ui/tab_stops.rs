// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The controls of a screen the keys come to, as a browser's buttons and links are: Tab and Shift+Tab go from one to
//! the next in the order they are drawn, round from the last to the first, and Enter (and Space, for a button) presses
//! the one they are at, which is ringed while the keys brought them there.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, FocusHandle, InteractiveElement, KeyDownEvent, Keystroke, Pixels, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use super::dialogs::Dialog;
use super::focus_ring::{FocusRingExt, Ringed};
use super::{History, Popover, Root, Route, Screen, trial};

/// Enter and Space, as a `button` takes them.
pub(super) const BUTTON_KEYS: &[&str] = &["enter", "space"];
/// Enter, as a link takes it.
pub(super) const LINK_KEYS: &[&str] = &["enter"];
/// The id of the stop around the buttons at the right of a chat's name, on the Chat page.
pub(super) const CHAT_ACTIONS: &str = "chat-actions";
/// The id of the stop around the switch and the buttons at the right of a Reaction's name.
pub(super) const REACTION_ACTIONS: &str = "reaction-actions";

/// The id of the mark where the message box is, with what is asked at its top, among the stops over it.
pub(super) const BOX_PLACE: &str = "box-place";

/// A control the keys come to: its focus, and where it was drawn last ([`Stop::drawn`]), to bring it into view as they
/// do.
#[derive(Clone)]
pub(super) struct Stop {
    pub(super) focus: FocusHandle,
    layout: ScrollHandle,
    /// What scrolls it into view, the innermost first, of a control that is in none of the conversation's
    /// ([`Stops::stop_in`]).
    pub(super) within: Vec<ScrollHandle>,
}

impl Stop {
    fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            layout: ScrollHandle::new(),
            within: Vec::new(),
        }
    }

    /// `control`, drawn where the stop keeps it: what [`Root::tab_session`] brings into view.
    pub(super) fn drawn<E: StatefulInteractiveElement>(&self, control: E) -> E {
        control.track_scroll(&self.layout)
    }

    /// The scroll handle `drawn` follows the control with, for an egpui control that follows it itself.
    pub(super) fn scroll(&self) -> &ScrollHandle {
        &self.layout
    }

    /// Where the control was drawn last.
    pub(super) fn bounds(&self) -> Bounds<Pixels> {
        self.layout.bounds()
    }

    /// A mark inside a control of egpui's, which has a focus of its own, that tells it is the one with the focus
    /// ([`Stops::marked_inside`]) where it is drawn (with [`Stop::drawn`]). It takes no room, so no click comes to it.
    pub(super) fn mark(&self, id: SharedString) -> impl IntoElement + use<> {
        div()
            .id(id)
            .absolute()
            .size_0()
            .track_focus(&self.focus.clone().tab_stop(false))
    }

    /// `part`, drawn where the stop keeps it, around controls of egpui's, which have a focus of their own: the one with
    /// the focus is inside it ([`Stops::holding`]). Tab does not come to it.
    pub(super) fn around<E: StatefulInteractiveElement>(&self, part: E) -> E {
        self.drawn(part).track_focus(&self.focus.clone().tab_stop(false))
    }

    /// What gives the keys to the control it is a child of, which takes the mouse itself: Tab comes to it, and one of
    /// `keys` going down does `act`. A press of the mouse on the control leaves the focus where it was, as the control
    /// takes none of its own. The control is ringed by its caller, with the stop's focus.
    pub(super) fn holder<F: Fn(&mut Window, &mut App) + 'static>(
        &self,
        keys: &'static [&'static str],
        act: F,
    ) -> impl IntoElement + use<F> {
        self.drawn(div().id(&self.focus))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            // It takes no room, so no click comes to it.
            .child(on_keys(div().absolute().size_0().track_focus(&self.focus), keys, act))
    }

    /// `control`, drawn where the stop keeps it, as [`presses`] makes it.
    pub(super) fn presses<E: StatefulInteractiveElement>(
        &self,
        control: E,
        keys: &'static [&'static str],
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> E {
        presses(self.drawn(control), &self.focus, keys, act)
    }

    /// `control`, a `button` doing `act`, ringed while the keys brought the focus to it. While it is `disabled`
    /// (`None`) the keys do not come to it, and it gives up the focus it had ([`Root::focus_lost`]).
    pub(super) fn button<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Ringed<E> {
        match act {
            Some(act) => self.presses(control, BUTTON_KEYS, act).focus_ring(Some(&self.focus)),
            None => control.focus_ring(None),
        }
    }
}

/// A `button` that takes the mouse itself, which the keys come to as well.
pub(super) trait KeyedExt: ParentElement + Styled + IntoElement + 'static {
    /// The button doing `act` by the keys at `stop` too ([`Stop::holder`]), ringed while they brought the focus to it.
    fn keyed(self, stop: &Stop, act: impl Fn(&mut Window, &mut App) + 'static) -> Ringed<Self> {
        self.child(stop.holder(BUTTON_KEYS, act)).focus_ring(Some(&stop.focus))
    }

    /// As [`KeyedExt::keyed`], and, while it is disabled (`None`), the keys do not come to it, and it gives up the focus
    /// it had ([`Root::focus_lost`]).
    fn keyed_if(self, stop: &Stop, act: Option<impl Fn(&mut Window, &mut App) + 'static>) -> Ringed<Self> {
        match act {
            Some(act) => self.keyed(stop, act),
            None => self.focus_ring(None),
        }
    }
}

impl<E: ParentElement + Styled + IntoElement + 'static> KeyedExt for E {}

/// The focus of each control of a screen the keys come to, by its id, made as it is first drawn. A clone has the same
/// ones, for a part of the screen that draws itself.
#[derive(Clone, Default)]
pub(super) struct Stops(Rc<RefCell<HashMap<SharedString, Stop>>>);

impl Stops {
    /// The focus of the control `id`.
    pub(super) fn get(&self, id: impl Into<SharedString>, cx: &App) -> FocusHandle {
        self.stop(id, cx).focus
    }

    /// The control `id`.
    pub(super) fn stop(&self, id: impl Into<SharedString>, cx: &App) -> Stop {
        self.0
            .borrow_mut()
            .entry(id.into())
            .or_insert_with(|| Stop::new(cx))
            .clone()
    }

    /// The control `id`, which `within` scrolls into view.
    pub(super) fn stop_in(&self, id: impl Into<SharedString>, within: &ScrollHandle, cx: &App) -> Stop {
        self.stop_in_each(id, [within], cx)
    }

    /// The control `id`, which each of `within` scrolls into view, the innermost first.
    pub(super) fn stop_in_each<const N: usize>(
        &self,
        id: impl Into<SharedString>,
        within: [&ScrollHandle; N],
        cx: &App,
    ) -> Stop {
        let mut stops = self.0.borrow_mut();
        let stop = stops.entry(id.into()).or_insert_with(|| Stop::new(cx));
        stop.within = within.map(ScrollHandle::clone).into();
        stop.clone()
    }

    /// Whether one of the controls has the focus.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.focused_stop(window).is_some()
    }

    /// The control whose [`Stop::mark`] is inside `focused`, an element of a control (not one around them all).
    pub(super) fn marked_inside(&self, focused: &FocusHandle, window: &Window) -> Option<Stop> {
        self.0
            .borrow()
            .values()
            .find(|stop| stop.focus != *focused && focused.contains(&stop.focus, window))
            .cloned()
    }

    /// The part whose [`Stop::around`] holds `focused`, an element of a control inside it (not the part itself).
    pub(super) fn holding(&self, focused: &FocusHandle, window: &Window) -> Option<Stop> {
        self.0
            .borrow()
            .values()
            .find(|stop| stop.focus != *focused && stop.focus.contains(focused, window))
            .cloned()
    }

    /// The control that has the focus.
    pub(super) fn focused_stop(&self, window: &Window) -> Option<Stop> {
        self.0
            .borrow()
            .values()
            .find(|stop| stop.focus.is_focused(window))
            .cloned()
    }

    /// The id of the control that has the focus.
    pub(super) fn focused_id(&self, window: &Window) -> Option<SharedString> {
        let stops = self.0.borrow();
        stops
            .iter()
            .find(|(_, stop)| stop.focus.is_focused(window))
            .map(|(id, _)| id.clone())
    }
}

/// Scrolls each of `scrolls` in turn, the innermost first, as little as brings `bounds` into its view, as a browser
/// brings the control the focus comes to into view (`block: "nearest"`): to its top when it is above the view or taller
/// than it, to its bottom when it is under it.
pub(super) fn reveal<'a>(mut bounds: Bounds<Pixels>, scrolls: impl IntoIterator<Item = &'a ScrollHandle>) {
    for scroll in scrolls {
        bounds.origin.y += reveal_above(bounds, scroll, px(0.));
    }
}

/// As [`reveal`], in `scroll` alone, whose last `covered` pixels something is drawn over: `bounds` is brought above
/// them (`scroll-padding-bottom`). How far it moved.
pub(super) fn reveal_above(bounds: Bounds<Pixels>, scroll: &ScrollHandle, covered: Pixels) -> Pixels {
    let mut viewport = scroll.bounds();
    viewport.size.height = (viewport.size.height - covered).max(px(0.));
    let mut offset = scroll.offset();
    let delta = if bounds.top() < viewport.top() || bounds.size.height > viewport.size.height {
        viewport.top() - bounds.top()
    } else {
        (viewport.bottom() - bounds.bottom()).min(px(0.))
    };
    let y = (offset.y + delta).clamp(-scroll.max_offset().y, px(0.));
    let moved = y - offset.y;
    offset.y = y;
    scroll.set_offset(offset);
    moved
}

/// As [`reveal`], of what scrolls sideways (`inline: "nearest"`).
pub(super) fn reveal_across(bounds: Bounds<Pixels>, scroll: &ScrollHandle) {
    let viewport = scroll.bounds();
    let mut offset = scroll.offset();
    let delta = if bounds.left() < viewport.left() || bounds.size.width > viewport.size.width {
        viewport.left() - bounds.left()
    } else {
        (viewport.right() - bounds.right()).min(px(0.))
    };
    offset.x = (offset.x + delta).clamp(-scroll.max_offset().x, px(0.));
    scroll.set_offset(offset);
}

/// `f` on the screen, as what a press or a key does in the conversation it is made for ([`trial::heard`]).
pub(super) fn act(
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let listener = trial::heard(cx, move |root, _: &(), window, cx| f(root, window, cx));
    move |window, cx| listener(&(), window, cx)
}

/// `control`, which the keys come to by `focus`, ringed while they brought it there, doing `act` (none while it is
/// disabled) when pressed or when one of `keys` is.
pub(super) fn pressable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    let control = match act {
        Some(act) => presses(control, focus, keys, act),
        None => control.track_focus(focus),
    };
    control.focus_ring(Some(focus)).into_any_element()
}

/// [`pressable`], of a control that may hold others (a row with a button at its end): a key does its act with the focus
/// on it itself, and one that comes up from what it holds goes on.
#[cfg(feature = "canary")]
pub(super) fn pressable_itself<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    let Some(act) = act else {
        return pressable(control, focus, keys, None::<fn(&mut Window, &mut App)>);
    };
    let act = Rc::new(act);
    let (by_key, own) = (act.clone(), focus.clone());
    let control = control.on_key_down(move |event: &KeyDownEvent, window, cx| {
        if own.is_focused(window) && presses_with(event, keys) {
            by_key(window, cx);
            cx.stop_propagation();
        }
    });
    let by_mouse = move |window: &mut Window, cx: &mut App| act(window, cx);
    pressable(control, focus, &[], Some(by_mouse))
}

/// `control`, which the keys come to by `focus`, ringed while they brought it there, that acts by its own click: Enter
/// and Space give it the click GPUI gives the element with the focus as they are let go.
pub(super) fn focusable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
) -> AnyElement {
    control.track_focus(focus).focus_ring(Some(focus)).into_any_element()
}

/// `control`, which the keys come to by `focus`, doing `act` when pressed or when one of `keys` goes down, as a `button`
/// (or a link) does: ringed by its caller, which knows how. The click GPUI sends as Enter or Space is let go is left
/// alone, the key having acted as it went down.
pub(super) fn presses<E: StatefulInteractiveElement>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    let act = Rc::new(act);
    let by_key = act.clone();
    let control = control.track_focus(focus).on_click(move |event, window, cx| {
        if !event.is_keyboard() {
            act(window, cx);
        }
    });
    on_keys(control, keys, move |window, cx| by_key(window, cx))
}

/// `control`, doing `act` as one of `keys` goes down with the focus in it.
pub(super) fn on_keys<E: InteractiveElement>(
    control: E,
    keys: &'static [&'static str],
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    control.on_key_down(move |event: &KeyDownEvent, window, cx| {
        if presses_with(event, keys) {
            act(window, cx);
            cx.stop_propagation();
        }
    })
}

/// Whether `event` is one of `keys` going down, by itself.
fn presses_with(event: &KeyDownEvent, keys: &[&str]) -> bool {
    !event.is_held && !event.keystroke.modifiers.modified() && keys.contains(&event.keystroke.key.as_str())
}

/// `holder` of a button of egpui's which `focus` has the keys of, doing `act` as Enter or Space goes down, as
/// [`pressable`] does: egpui's button would act as the key is let go, by the click GPUI sends then.
pub(super) fn act_on_key_down<E: InteractiveElement>(
    holder: E,
    focus: &FocusHandle,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    let focus = focus.clone();
    holder.capture_key_down(move |event: &KeyDownEvent, window, cx| {
        let key = &event.keystroke;
        if !focus.is_focused(window) || key.modifiers.modified() || !BUTTON_KEYS.contains(&key.key.as_str()) {
            return;
        }
        if !event.is_held {
            act(window, cx);
        }
        // Kept from the button, which would click for it.
        cx.stop_propagation();
    })
}

impl Root {
    /// Takes Tab (Shift+Tab back) among the controls of the screens [`tabs_controls`] names, as a browser's: true
    /// where it did.
    pub(super) fn tab_controls(&self, key: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let m = key.modifiers;
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        if m.control
            || m.alt
            || m.platform
            || m.function
            // From the sidebar, which every screen has, to the screen beside it. The Reactions' goes as a session's.
            || !((tabs_controls(&live.route) && !self.reactions_open()) || self.sidebar_view.read(cx).stops.focused(window))
            || self.modal_open(cx)
            || self.palette_open(cx)
            || self.menu.is_some()
            || self.sidebar_menu_open(cx)
            || self.sidebar.drawer
        {
            return false;
        }
        step(m.shift, window, cx);
        super::focus_ring::moved_by_key(window, cx);
        self.reveal_focused(window, cx);
        true
    }

    /// Whether a menu of the sidebar's is open, which holds Tab as Radix's do.
    fn sidebar_menu_open(&self, cx: &App) -> bool {
        self.sidebar_view.read(cx).menu_open() || self.reactions.more_open
    }

    /// Takes Tab (Shift+Tab back) from a button of the screens before the connection, among their buttons and fields
    /// as a browser's: their fields say Tab as [`super::input::InputEvent::Tab`].
    pub(super) fn tab_auth(&self, key: &Keystroke, window: &mut Window, cx: &mut App) {
        let m = key.modifiers;
        if key.key == "tab"
            && !(m.control || m.alt || m.platform || m.function)
            && matches!(self.screen, Screen::Pair | Screen::Retry)
        {
            step(m.shift, window, cx);
            super::focus_ring::moved_by_key(window, cx);
        }
    }

    /// Takes Tab (Shift+Tab `back`) round the controls of an image or a file open over the window, of a plugin's detail,
    /// of the accounts' list or of the past conversations' alone, while it is open over any screen, as gasho-web's
    /// dialogs and popovers hold the focus: true where it did.
    pub(super) fn tab_held(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let detail = matches!(live.dialog(cx), Some(Dialog::PluginDetail(_)))
            .then(|| self.plugins_page(cx).grid.detail_focus.clone())
            .flatten();
        let accounts = self.accounts_page(cx).open && !self.modal_open(cx);
        let viewed = (live.detail.as_ref()).filter(|detail| detail.viewing() && !self.modal_open(cx));
        let history = self.open_history().filter(|_| !self.modal_open(cx));
        if !(accounts || detail.is_some() || viewed.is_some() || history.is_some())
            || self.palette_open(cx)
            || self.menu.is_some()
            || self.sidebar.drawer
        {
            return false;
        }
        // What is open in the settings of the detail holds them first.
        if detail.is_some() && trial::tab_plugin_window(self, back, window, cx) {
            return true;
        }
        let history = history.filter(|_| !accounts && detail.is_none() && viewed.is_none());
        let held = round_until(back, window, cx, |window, cx| match (viewed, &detail, history) {
            (Some(viewed), ..) => viewed.viewer_stops.focused(window),
            (None, Some(detail), _) => detail.contains_focused(window, cx),
            (None, None, Some(history)) => history.control_focused(window, cx),
            (None, None, None) => self.accounts_page(cx).has_focus(window, cx),
        });
        if let Some(history) = history {
            if !held {
                window.focus(&history.stops.get(History::LIST, cx), cx);
            } else if let Some(stop) = history.stops.focused_stop(window) {
                reveal(stop.bounds(), &stop.within);
            }
        } else if let Some(stop) = viewed.and_then(|viewed| viewed.viewer_stops.focused_stop(window)) {
            reveal(stop.bounds(), &stop.within);
        }
        super::focus_ring::moved_by_key(window, cx);
        true
    }

    /// Whether the focus is on a control of the sidebar, the accounts' list, the past conversations', a plugin's detail,
    /// an image open over the window or the screen shown, which the render leaves where it is: a control that is no
    /// longer drawn keeps the focus, so those of a screen left count for none.
    pub(super) fn screen_control_focused(&self, window: &Window, cx: &App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return matches!(self.screen, Screen::Pair | Screen::Retry) && self.auth_stops.focused(window);
        };
        let grid = &self.plugins_page(cx).grid;
        let plugin_detail = matches!(live.dialog(cx), Some(Dialog::PluginDetail(_)));
        // The conversation's controls, those around it, egpui's steps in it, and the cards of questions'.
        let conversation = || {
            self.details().any(|detail| {
                detail.stops.focused(window)
                    || detail.over.focused(window)
                    || self.marked_focused(detail, window, cx).is_some()
                    || detail.focused_question(window).is_some()
            })
        };
        (self.accounts_page(cx).open && self.accounts_page(cx).has_focus(window, cx))
            || (!self.sidebar.narrow && self.sidebar_view.read(cx).stops.focused(window))
            // The button that opens the drawer, which gives the keys back as it does.
            || (self.sidebar.narrow
                && !self.sidebar.drawer
                && (window.focused(cx)).is_some_and(|focused| self.sidebar_view.read(cx).stops.holding(&focused, window).is_some()))
            || (matches!(live.route, Route::Session { .. } | Route::Worktree { .. } | Route::PluginTab { .. })
                && self.tabs(cx).stops.focused(window))
            || self.open_history().is_some_and(|history| history.stops.focused(window))
            || (plugin_detail
                && (grid
                    .detail_focus
                    .as_ref()
                    .is_some_and(|f| f.contains_focused(window, cx))
                    // The menu of its split button, before it is drawn.
                    || super::split_button::menu_open()))
            || (live.detail.as_ref()).is_some_and(|detail| detail.viewing() && detail.viewer_stops.focused(window))
            || match live.route {
                Route::Devices => self.devices.read(cx).page.stops.focused(window),
                Route::Accounts => self.accounts_page(cx).has_focus(window, cx),
                // A Reaction's conversation is beside their list.
                Route::Automations => {
                    let page = &self.automations.read(cx).page;
                    page.stops.focused(window)
                        || page.sort_focus.is_focused(window)
                        || conversation()
                }
                Route::Plugins => {
                    // The detail's are among them, and gone with it.
                    let in_closed_detail =
                        !plugin_detail && (grid.detail_focus.as_ref()).is_some_and(|f| f.contains_focused(window, cx));
                    let of_a_card = grid.stops.focused(window)
                        // egpui's 「操作 N」 of a card, which has a focus of its own.
                        || (window.focused(cx)).is_some_and(|focused| grid.stops.holding(&focused, window).is_some());
                    (of_a_card && !in_closed_detail) || grid.tab_focus.as_ref().is_some_and(|f| f.is_focused(window))
                }
                Route::Session { .. } => conversation(),
                _ => (self.chat_stops(cx)).is_some_and(|chat| chat.focused(window) || conversation()),
            }
    }

    /// Moves the focus to the accounts' first control as the list opens, and back to what had it as the list closes
    /// with the focus in it, as gasho-web's popover does (Radix's `onOpenAutoFocus` and `onCloseAutoFocus`).
    pub(super) fn sync_accounts_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let accounts = self.accounts_page(cx);
        let open = accounts.open;
        if open && accounts.opener.is_none() {
            let opener = window.focused(cx).unwrap_or_else(|| self.focus.clone());
            self.change_accounts(cx, |accounts| accounts.opener = Some(opener));
            // Among the controls as the frame being drawn has them.
            let root = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                root.update(cx, |root, cx| root.focus_into_accounts(window, cx)).ok();
            });
        } else if !open
            && let Some(opener) = self.change_accounts(cx, |accounts| accounts.opener.take())
            && self.accounts_page(cx).has_focus(window, cx)
        {
            window.focus(&opener, cx);
        }
    }

    fn focus_into_accounts(&self, window: &mut Window, cx: &mut App) {
        if self.accounts_page(cx).open {
            focus_into(window, cx, |window, cx| self.accounts_page(cx).has_focus(window, cx));
        }
    }

    /// The controls of the Chat page, while it is open.
    pub(super) fn chat_stops<'a>(&self, cx: &'a App) -> Option<&'a Stops> {
        if let Screen::Connected(live) = &self.screen
            && live.route == Route::JustChat
        {
            return Some(&self.chat_page_kept(cx).stops);
        }
        None
    }

    /// What is around the buttons at the right of a chat's or a Reaction's name, while one that comes and goes has the
    /// focus: as they ask whether to remove it, or as they wait for what a Reaction's asked.
    pub(super) fn around_actions(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        if let Some(chat) = self.chat_stops(cx) {
            let removes = chat.focused_id(window)?.starts_with("chat-remove");
            return removes.then(|| chat.get(CHAT_ACTIONS, cx));
        }
        let stops = self.reactions_open().then(|| &self.automations.read(cx).page.stops)?;
        let id = stops.focused_id(window)?;
        let of_the_name =
            matches!(&*id, "reaction-switch" | "reaction-run" | "reaction-edit") || id.starts_with("reaction-remove");
        of_the_name.then(|| stops.get(REACTION_ACTIONS, cx))
    }

    /// The past conversations, while their list is open.
    pub(super) fn open_history(&self) -> Option<&History> {
        match &self.screen {
            Screen::Connected(live) if self.popover == Some(Popover::History) => {
                Some((live.detail.as_ref()).map_or(&live.worktree_history, |detail| &detail.history))
            }
            _ => None,
        }
    }

    /// Moves the focus to the first control of the past conversations as their list opens (to the list, while none is in
    /// it), and back to what had it as the list closes with the focus in it, as gasho-web's popover does.
    pub(super) fn sync_history_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.open_history().map(|history| history.stops.get(History::LIST, cx));
        match (list, self.update_tabs(cx, |tabs| tabs.history_opener.take())) {
            (Some(list), None) => {
                let opener = window.focused(cx).unwrap_or_else(|| self.focus.clone());
                window.focus(&list, cx);
                self.update_tabs(cx, |tabs| tabs.history_opener = Some((opener, list)));
                // Among the controls as the frame being drawn has them.
                let root = cx.weak_entity();
                window.defer(cx, move |window, cx| {
                    root.update(cx, |root, cx| root.focus_into_history(window, cx)).ok();
                });
            }
            (None, Some((opener, list))) if list.contains_focused(window, cx) => self.focus_back(&opener, window, cx),
            (Some(_), opener) => self.update_tabs(cx, |tabs| tabs.history_opener = opener),
            (None, _) => {}
        }
    }

    fn focus_into_history(&self, window: &mut Window, cx: &mut App) {
        if let Some(history) = self.open_history() {
            focus_into(window, cx, |window, cx| history.control_focused(window, cx));
        }
    }

    /// Moves the focus into an image or a file as it opens over the window ([`Self::focus_into_viewer`]), and back to what
    /// had it as it closes, as gasho-web's dialog does; as one opened from another file comes or closes, to a control
    /// there.
    pub(super) fn sync_viewer_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focused = window.focused(cx).unwrap_or_else(|| self.focus.clone());
        // What is over the Viewer keeps the keys until it closes.
        let covered = self.palette_open(cx) || self.modal_open(cx) || trial::plugin_dialog_open(self);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if detail.viewing() {
            if detail.viewer_opener.is_some() {
                if !covered && let Some(control) = trial::file_viewer_focus(detail) {
                    let control = detail.viewer_stops.get(control, cx);
                    // As in `focus_into_viewer`: Space, to go on in the mail, would open again what the mouse closed.
                    let unringed = trial::viewing_mail(detail) && !super::focus_ring::key_pressed_last(cx);
                    window.focus(if unringed { &self.focus } else { &control }, cx);
                }
                return;
            }
            detail.viewer_opener = Some(focused);
            // Among the controls as the frame being drawn has them.
            let root = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                root.update(cx, |root, cx| root.focus_into_viewer(window, cx)).ok();
            });
        } else if let Some(opener) = detail.viewer_opener.take() {
            // The dialog of a plugin's that was over it, or the dialog, or the panel of the sidebar, that opened in its
            // place keeps the focus, and gives it back there.
            if trial::plugin_dialog_opened_from(self, &opener) {
                return;
            }
            if self.focus_dialog_open(cx) {
                self.dialog_opener = Some(opener);
            } else if !self.update_sidebar(cx, |sidebar| trial::sidebar_panel_opened_from(sidebar, &opener)) {
                self.focus_back(&opener, window, cx);
            }
        }
    }

    /// The focus goes to the first control of what is open over the window: the button that closes it. Not of a file the
    /// mouse opened, where that button is not ringed: Space, which goes on in a text, would close it instead. The window
    /// has the keys then, and Tab comes to that button first.
    fn focus_into_viewer(&self, window: &mut Window, cx: &mut App) {
        let Some(detail) = self.detail_ref().filter(|detail| detail.viewing()) else {
            return;
        };
        if trial::viewing_file(detail) && !super::focus_ring::key_pressed_last(cx) {
            window.focus(&self.focus, cx);
        } else {
            focus_into(window, cx, |window, _| detail.viewer_stops.focused(window));
        }
    }
}

/// What has the focus, for a test to say where Tab went.
#[cfg(all(test, target_os = "linux"))]
impl Root {
    pub(super) fn focus_described(&self, window: &Window, cx: &App) -> String {
        use gpui::Focusable;

        let Some(focused) = window.focused(cx) else {
            return "none".into();
        };
        let Screen::Connected(live) = &self.screen else {
            return "not connected".into();
        };
        let screens = [
            ("accounts", &self.accounts_page(cx).stops),
            ("devices", &self.devices.read(cx).page.stops),
            ("automations", &self.automations.read(cx).page.stops),
            ("plugins", &self.plugins_page(cx).grid.stops),
            ("settings", &self.settings_page(cx).stops),
            ("sidebar", &self.sidebar_view.read(cx).stops),
            ("tabs", &self.tabs(cx).stops),
            ("files", &self.dock.read(cx).files.stops),
        ];
        for (name, stops) in screens {
            if let Some(id) = stops.focused_id(window) {
                return format!("{name}:{id}");
            }
        }
        // egpui's buttons, which keep their focus to themselves.
        for (name, stops) in [
            ("plugins", &self.plugins_page(cx).grid.stops),
            ("sidebar", &self.sidebar_view.read(cx).stops),
        ] {
            let held = (stops.0.borrow().iter())
                .find(|(_, stop)| stop.focus != focused && stop.focus.contains(&focused, window))
                .map(|(id, _)| id.clone());
            if let Some(id) = held {
                return format!("{name}:{id}");
            }
        }
        if let Some(id) = self.chat_stops(cx).and_then(|chat| chat.focused_id(window)) {
            return format!("chat:{id}");
        }
        let history = self.open_history().and_then(|history| history.stops.focused_id(window));
        if let Some(id) = history {
            return format!("history:{id}");
        }
        if let Some(Dialog::ClonePalette(palette)) = live.dialog(cx)
            && let Some(id) = palette.stops.focused_id(window)
        {
            return format!("clone:{id}");
        }
        if let Some(detail) = &live.detail {
            let stops = [
                ("session", &detail.stops),
                ("over", &detail.over),
                ("viewer", &detail.viewer_stops),
            ];
            for (name, stops) in stops {
                if let Some(id) = stops.focused_id(window) {
                    return format!("{name}:{id}");
                }
            }
            // What to change in a plan, or why a screen is refused, being written.
            let written = (detail.forms.iter().filter(|form| form.question.is_none()))
                .find(|form| form.fields.iter().any(|f| f.read(cx).focus_handle(cx) == focused));
            if let Some(form) = written {
                return format!("form:{}", form.permission_id);
            }
            let marks = detail.marks.0.borrow();
            let marked = marks.iter().find(|(_, mark)| {
                focused != self.focus && mark.focus != focused && focused.contains(&mark.focus, window)
            });
            if let Some((id, _)) = marked {
                return format!("step:{id}");
            }
            let figures = detail.figures.0.borrow();
            let held =
                (figures.iter()).find(|(_, part)| part.focus != focused && part.focus.contains(&focused, window));
            if let Some((id, _)) = held {
                return format!("figure:{id}");
            }
            for controls in detail.forms.iter().filter_map(|form| form.question.as_ref()) {
                let options = controls.options.iter().enumerate().flat_map(|(q, options)| {
                    let named = options.iter().enumerate();
                    named.map(move |(at, focus)| (format!("option {q} {at}"), focus))
                });
                let others = controls.others.iter().enumerate();
                let texts = controls.text.iter().enumerate();
                let named = options
                    .chain(others.map(|(q, focus)| (format!("other {q}"), focus)))
                    .chain(texts.map(|(q, focus)| (format!("text {q}"), focus)))
                    .chain([
                        ("stop".to_owned(), &controls.stop),
                        ("answer".to_owned(), &controls.answer),
                    ]);
                for (name, focus) in named {
                    if focus.handle == focused {
                        return format!("question:{name}");
                    }
                }
            }
        }
        let toolbar = &self.composer.read(cx).toolbar_focus;
        let buttons = [
            ("attach", &toolbar.attach),
            ("model", &toolbar.model),
            ("effort", &toolbar.effort),
            ("tools", &toolbar.tools),
            ("background", &toolbar.background),
            ("send", &toolbar.send),
        ];
        if let Some((name, _)) = buttons.into_iter().find(|(_, handle)| **handle == focused) {
            return format!("toolbar:{name}");
        }
        if let Some(i) = (0..self.inputs.len())
            .chain([super::PAGE_QUERY, super::INPUT])
            .chain(super::OVERLAY_FIELDS)
            .find(|&i| self.focus(i, cx) == focused)
        {
            return format!("input {i}");
        }
        if (self.automations.read(cx).page.inputs())
            .chain(self.plugins_page(cx).inputs())
            .any(|field| field.read(cx).focus_handle(cx) == focused)
        {
            return "a screen's search".into();
        }
        if self.just_chat.read(cx).name.read(cx).focus_handle(cx) == focused {
            return "a chat's name".into();
        }
        if focused == self.focus {
            return "the window's".into();
        }
        if focused == self.dock.read(cx).focus {
            return "the panel's".into();
        }
        format!(
            "other (tab stop {}, route {:?}, drawer {}, modal {})",
            focused.tab_stop,
            live.route,
            self.sidebar.drawer,
            self.modal_open(cx)
        )
    }
}

/// Moves the focus to the first control drawn that `held` says is one of those it holds, unless it is on one: where none
/// is, it stays where it was.
pub(super) fn focus_into(window: &mut Window, cx: &mut App, held: impl Fn(&Window, &App) -> bool) {
    if held(window, cx) {
        return;
    }
    let before = window.focused(cx);
    window.blur(cx);
    if !round_until(false, window, cx, held)
        && let Some(before) = before
    {
        window.focus(&before, cx);
    }
}

/// Steps the focus round the controls drawn (back, with `back`) until `held` says it is on one of those it holds, or it
/// is back at the first it went to, where none is: whether it is.
pub(super) fn round_until(back: bool, window: &mut Window, cx: &mut App, held: impl Fn(&Window, &App) -> bool) -> bool {
    let mut first = None;
    loop {
        step(back, window, cx);
        if held(window, cx) {
            return true;
        }
        let at = window.focused(cx);
        if at.is_none() || at == first {
            return false;
        }
        first = first.or(at);
    }
}

pub(super) fn step(back: bool, window: &mut Window, cx: &mut App) {
    if back {
        window.focus_prev(cx);
    } else {
        window.focus_next(cx);
    }
}

impl Root {
    /// Takes Tab (Shift+Tab back) on the open session's screen, as a browser's goes through its page: through the
    /// sidebar, the tabs, the controls of the conversation, the cards of what it asks, the message box and the buttons
    /// under it, and the panel beside them, in the order they are drawn, bringing the one it comes to into view. On the
    /// Chat page and the Reactions' too, with a conversation or without one. True where it did.
    ///
    /// [`super::parts::Shell`] draws the conversation before the sidebar and the tabs, under them: each part after them
    /// in the page is a tab group one deeper than the one before it, which gpui goes to after what is in no group.
    pub(super) fn tab_session(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let there = match live.route {
            Route::Session { .. } => live.detail.is_some(),
            Route::Automations => self.reactions_open(),
            _ => self.chat_stops(cx).is_some(),
        };
        if !there
            || live.detail.as_ref().is_some_and(|detail| detail.viewing())
            || self.palette_open(cx)
            || self.menu.is_some()
            // A list open over it has the keys, as Radix's menu keeps Tab.
            || self.popover.is_some_and(|popover| {
                // The rows of the repositories are buttons Tab goes through in the header that is always there.
                popover.holds_tab() && !(popover == Popover::Repos && trial::header_stays(self))
            })
            || self.modal_open(cx)
            || self.sidebar_menu_open(cx)
            || self.sidebar.drawer
            || self.panel_alone()
        {
            return false;
        }
        // The card of what is asked over the message box left the keys to the window: from where the card and the box
        // are, not from the top of the page.
        if let Some(detail) = live.detail.as_ref().filter(|_| self.focus.is_focused(window)) {
            window.focus(&detail.over.get(BOX_PLACE, cx), cx);
        }
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        super::focus_ring::moved_by_key(window, cx);
        self.reveal_focused(window, cx);
        true
    }
}

/// Whether Tab goes among the controls of the screen at `route`, its fields among them, as a browser's.
pub(super) fn tabs_controls(route: &Route) -> bool {
    #[cfg(feature = "canary")]
    if matches!(route, Route::Plugin(_)) {
        return true;
    }
    matches!(
        route,
        Route::Settings
            | Route::Devices
            | Route::Plugins
            | Route::Automations
            | Route::Accounts
            | Route::Worktree { .. }
            | Route::PluginTab { .. }
    )
}

#[cfg(all(test, target_os = "linux"))]
mod conversation_tests;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{
        App, Entity, FocusHandle, KeyUpEvent, Keystroke, Modifiers, MouseButton, TestAppContext, VisualTestContext, px,
        size,
    };
    use serde_json::json;

    use super::super::dialogs::Dialog;
    use super::super::focus_ring::drawn;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    // The message box: in the test of the accounts by agent, Gasho's.
    #[cfg(not(feature = "canary"))]
    use super::super::INPUT;
    use super::super::{Root, Route, Screen};
    use super::Stops;

    /// A window on the session s1 or on `route`, its working server m1 with Codex's accounts home (the default) and
    /// work, the automation ci-fix, and the plugin a, 1.1.0 of which is in the catalog.
    fn window(app: &mut TestAppContext, route: Option<Route>) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "canManageAccounts": true, "canAutomations": true,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}],
                "accounts": {"codex": {"accounts": [
                    {"id": "home", "status": "available", "default": true},
                    {"id": "work", "status": "available", "default": false}
                ]}},
                "automations": [{"id": "a1", "name": "ci-fix", "enabled": true, "prompt": "/fix",
                    "trigger": {"type": "schedule", "at": "09:00"}, "folder": {"type": "path", "path": "/repo"}}]
            }]))
            .unwrap();
            live.machines.received = true;
            live.machines.plugins = serde_json::from_value(
                json!([{"id": "a", "enabled": true, "manifest": {"name": "a", "version": "1.0.0"}}]),
            )
            .unwrap();
            live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "a", "version": "1.1.0", "api": "1.0"}]}))
            .unwrap();
            let list = live.machines.list.clone();
            root.change_accounts(cx, |accounts| accounts.sync(&list, false));
            if let Some(route) = route {
                root.go(route, cx);
            }
            root
        });
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// Where Tab goes among `stops` (None: elsewhere, as a field), until one of them comes again.
    fn round(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        stops: impl for<'a> Fn(&'a Root, &'a App) -> &'a Stops,
    ) -> Vec<Option<String>> {
        let mut gone = Vec::new();
        let mut described = vec![cx.update(|window, cx| root.read(cx).focus_described(window, cx))];
        for _ in 0..80 {
            cx.simulate_keystrokes("tab");
            redraw(root, cx);
            let at = cx.update(|window, cx| stops(root.read(cx), cx).focused_id(window).map(|id| id.to_string()));
            if at.is_some() && gone.contains(&at) {
                return gone;
            }
            gone.push(at);
            described.push(cx.update(|window, cx| root.read(cx).focus_described(window, cx)));
        }
        panic!("Tab came to none of them again: {described:?}");
    }

    fn has(gone: &[Option<String>], id: &str) -> bool {
        gone.iter().flatten().any(|at| at == id)
    }

    fn focus(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        stops: impl for<'a> Fn(&'a Root, &'a App) -> &'a Stops,
        id: &'static str,
    ) {
        let handle: FocusHandle = cx.update(|_, cx| stops(root.read(cx), cx).get(id, cx));
        cx.update(|window, cx| window.focus(&handle, cx));
        redraw(root, cx);
    }

    /// Enter pressed and let go, as gpui clicks a focused control with it.
    fn enter(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        redraw(root, cx);
    }

    // gasho-web's popover takes the focus as it opens and holds it while it is open: Tab goes round the accounts'
    // controls alone, even over a session; closed, it gives the focus back, and Tab on the session is left as it was.
    // The accounts by agent, Gasho's (Gasho Canary lists them by working server: the trial feature unified-accounts).
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn tab_goes_round_the_open_accounts_alone_and_is_the_session_s_again_once_they_close(app: &mut TestAppContext) {
        let (root, cx) = window(app, None);
        assert!(root.read_with(cx, |root, _| {
            matches!(&root.screen, Screen::Connected(live) if matches!(live.route, Route::Session { .. }))
        }));
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        root.update(cx, |root, cx| root.toggle_accounts(cx));
        redraw(&root, cx);
        assert!(
            cx.update(|window, cx| root.read(cx).accounts_page(cx).has_focus(window, cx)),
            "on the list's first control"
        );
        let gone = round(&root, cx, |root, cx| &root.accounts_page(cx).stops);
        assert!(gone.iter().all(Option::is_some), "{gone:?}");
        for control in ["m1/codex/home/logout", "m1/codex/work/default", "m1/codex/work/logout"] {
            assert!(has(&gone, control), "{control} in {gone:?}");
        }
        // Back from the first, round to the last.
        focus(
            &root,
            cx,
            |root, cx| &root.accounts_page(cx).stops,
            "m1/codex/home/logout",
        );
        let first = gone
            .iter()
            .position(|at| at.as_deref() == Some("m1/codex/home/logout"))
            .unwrap();
        cx.simulate_keystrokes("shift-tab");
        let back = cx.update(|window, cx| {
            root.read(cx)
                .accounts_page(cx)
                .stops
                .focused_id(window)
                .map(|id| id.to_string())
        });
        assert_eq!(back, gone[(first + gone.len() - 1) % gone.len()]);

        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!root.read_with(cx, |root, cx| root.accounts_page(cx).open));
        assert!(
            cx.update(|window, _| message.is_focused(window)),
            "back on the message box"
        );
        let tab = Keystroke::parse("tab").unwrap();
        let taken = cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.tab_held(false, window, cx) || root.tab_controls(&tab, window, cx)
            })
        });
        assert!(!taken, "the session's Tab, as it was");
    }

    // 4rtofl/Gasho.Epic#1847: the open accounts occlude the window under them, whose own element hears nothing of what
    // is pressed in them.
    #[gpui::test]
    fn a_button_of_the_open_accounts_pressed_with_the_pointer_has_no_ring(app: &mut TestAppContext) {
        let (root, cx) = window(app, None);
        let rings = |cx: &mut VisualTestContext| {
            let before = drawn::times();
            redraw(&root, cx);
            drawn::times() - before
        };
        root.update(cx, |root, cx| root.toggle_accounts(cx));
        redraw(&root, cx);
        cx.simulate_keystrokes("tab");
        assert!(rings(cx) > 0, "Tab goes among its controls");

        #[cfg(feature = "canary")]
        {
            root.update(cx, |root, cx| root.account_logout("m1", "codex", "work", cx));
            redraw(&root, cx);
        }
        let button = if cfg!(feature = "canary") {
            "account-dismiss"
        } else {
            "account-add"
        };
        // Not let go: that would log in, or dismiss what is asked.
        let pressed = cx.debug_bounds(button).expect("a button of the accounts");
        cx.simulate_mouse_down(pressed.center(), MouseButton::Left, Modifiers::none());
        assert!(
            cx.update(|window, cx| root.read(cx).accounts_page(cx).has_focus(window, cx)),
            "the press gave it the focus"
        );
        assert_eq!(rings(cx), 0, "pressed with the pointer");

        cx.simulate_keystrokes("tab");
        assert!(rings(cx) > 0, "Tab again");
    }

    // Radix's menu on gasho-web, left as it was by 4rtofl/Gasho.Epic#1847.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn the_menu_that_adds_an_account_leaves_its_button_ringed_after_a_key(app: &mut TestAppContext) {
        let (root, cx) = window(app, None);
        root.update(cx, |root, cx| root.toggle_accounts(cx));
        redraw(&root, cx);
        cx.simulate_keystrokes("tab");
        redraw(&root, cx);
        let add = cx.debug_bounds("account-add").expect("＋ is drawn").center();
        cx.simulate_click(add, Modifiers::none());
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.menu.is_some()), "＋ opens its menu");

        // Low in the list, where nothing is.
        cx.simulate_click(gpui::point(add.x, px(860.)), Modifiers::none());
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, cx| root.menu.is_none() && root.accounts_page(cx).open));
        let before = drawn::times();
        redraw(&root, cx);
        assert!(drawn::times() > before, "＋ has the focus back with its ring");
    }

    // gasho-web's switches and buttons: Tab comes to each automation's switch, as a browser's.
    #[gpui::test]
    fn tab_goes_through_the_automations_controls(app: &mut TestAppContext) {
        let (root, cx) = window(app, Some(Route::Automations));
        let gone = round(&root, cx, |root, cx| &root.automations.read(cx).page.stops);
        assert!(has(&gone, "switch-m1-a1"), "{gone:?}");
    }

    // gasho-web's cards and buttons: Tab goes through the screen's controls, Enter opens the card it is on, and Tab
    // goes round the detail's controls alone, as gasho-web's dialog holds the focus.
    #[gpui::test]
    fn tab_goes_through_the_plugins_and_round_the_detail_alone(app: &mut TestAppContext) {
        let (root, cx) = window(app, Some(Route::Plugins));
        let gone = round(&root, cx, |root, cx| &root.plugins_page(cx).grid.stops);
        for control in ["update-all", "reload", "card-a", "card-button-a"] {
            assert!(has(&gone, control), "{control} in {gone:?}");
        }
        focus(&root, cx, |root, cx| &root.plugins_page(cx).grid.stops, "card-a");
        enter(&root, cx);
        assert!(root.read_with(cx, |root, cx| {
            matches!(&root.screen, Screen::Connected(live) if matches!(live.dialog(cx), Some(Dialog::PluginDetail(id)) if id == "a"))
        }));
        let detail = root.read_with(cx, |root, cx| root.plugins_page(cx).grid.detail_focus.clone().unwrap());
        for keys in ["tab", "tab", "tab", "shift-tab", "shift-tab", "shift-tab", "shift-tab"] {
            cx.simulate_keystrokes(keys);
            redraw(&root, cx);
            assert!(
                cx.update(|window, cx| detail.contains_focused(window, cx)),
                "{keys} stays in the detail"
            );
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(super) mod session_tests {
    use gpui::{
        Bounds, Entity, Focusable, Hsla, KeyUpEvent, Keystroke, Modifiers, Pixels, TestAppContext, VisualTestContext,
        px, size,
    };
    use serde_json::{Value, json};

    use super::super::focus_ring::{drawn, focus_visible};
    use super::super::input::InputEvent;
    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::theme::{RING, alpha};
    use super::super::{INPUT, PAGE_QUERY, Root, Screen, SidePanel};

    /// A window on the session s1, its conversation `entries` loaded, and what it asks (`requests`). Not `listed`, the
    /// working server does not list it: the conversation is drawn without cards, and with no message box.
    pub(in crate::ui) fn session(
        app: &mut TestAppContext,
        listed: bool,
        entries: Value,
        requests: Value,
    ) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            if listed {
                let status = if requests.as_array().is_some_and(|r| !r.is_empty()) {
                    "waiting"
                } else {
                    "idle"
                };
                live.machines.list = serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true,
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": status, "managed": true,
                        "permissionRequests": requests}]}]))
                .unwrap();
                live.machines.received = true;
            }
            let transcript = &mut live.detail.as_mut().unwrap().transcript;
            transcript.loaded = true;
            transcript.entries = serde_json::from_value(entries).unwrap();
            transcript.revision += 1;
            root
        });
        root.update(cx, |root, cx| root.sync_forms(cx));
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    /// The window drawn again, the conversation with it: gpui keeps where a part it does not draw again was drawn.
    pub(in crate::ui) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    pub(in crate::ui) fn at(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        cx.update(|window, cx| root.read(cx).focus_described(window, cx))
    }

    /// Tab (Shift+Tab, `back`) pressed: in the message box and in the fields of the list of the turns and of a chat's
    /// name, their own, which the tests' window does not hear from them.
    pub(in crate::ui) fn tab(root: &Entity<Root>, cx: &mut VisualTestContext, back: bool) {
        let field = cx.update(|window, cx| {
            let root = root.read(cx);
            [INPUT, PAGE_QUERY]
                .into_iter()
                .find(|&i| root.focus(i, cx).is_focused(window))
        });
        let chat_name = cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                let name = root.just_chat.read(cx).name.read(cx).focus_handle(cx);
                let focused = name.is_focused(window);
                if focused {
                    root.chat_name_event(&InputEvent::Tab { back }, window, cx);
                }
                focused
            })
        });
        if let Some(field) = field {
            cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.input_event(field, &InputEvent::Tab { back }, window, cx);
                });
            });
        } else if !chat_name {
            cx.simulate_keystrokes(if back { "shift-tab" } else { "tab" });
        }
        redraw(root, cx);
    }

    /// A key pressed and let go, as gpui clicks a focused control with it.
    pub(in crate::ui) fn press_and_let_go(root: &Entity<Root>, cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        redraw(root, cx);
    }

    /// A gasho-hub, which answers nothing: what waits for the next message of the types `kinds` sent to it.
    pub(in crate::ui) fn hub(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        kinds: &'static [&'static str],
    ) -> impl Fn() -> Value + use<> {
        let (url, next) = ws_hub(kinds);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            // What was asked as it connected is not waited for: the conversation is as the test has it.
            if let Some(detail) = root.detail_mut() {
                detail.loading = None;
            }
        });
        next
    }

    /// The window drawn until what a control that went leaves to do is done: it gives up its focus, and the message box
    /// takes the keys.
    pub(in crate::ui) fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            redraw(root, cx);
        }
    }

    /// Tab pressed until the focus comes to where `there` says: where it is.
    pub(in crate::ui) fn tab_until(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        there: impl Fn(&str) -> bool,
    ) -> String {
        let mut gone = Vec::new();
        for _ in 0..100 {
            tab(root, cx, false);
            let now = at(root, cx);
            if there(&now) {
                return now;
            }
            gone.push(now);
        }
        panic!("Tab did not come there: {gone:?}");
    }

    pub(in crate::ui) fn tab_to(root: &Entity<Root>, cx: &mut VisualTestContext, to: &str) {
        tab_until(root, cx, |at| at == to);
    }

    /// Where Tab (Shift+Tab, `back`) goes from the message box, round to it.
    pub(in crate::ui) fn round_from_the_box(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        back: bool,
    ) -> Vec<String> {
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        redraw(root, cx);
        let start = at(root, cx);
        assert_eq!(start, format!("input {INPUT}"));
        let mut gone = Vec::new();
        for _ in 0..100 {
            tab(root, cx, back);
            let now = at(root, cx);
            if now == start {
                return gone;
            }
            gone.push(now);
        }
        panic!("Tab did not come back to the message box: {gone:?}");
    }

    fn place(gone: &[String], found: impl Fn(&str) -> bool) -> usize {
        gone.iter()
            .position(|at| found(at))
            .unwrap_or_else(|| panic!("not in {gone:?}"))
    }

    // gasho-web's page: Tab goes from the message box to the buttons under it, then round to the sidebar, the tabs and
    // the conversation's buttons in the order they are drawn (a code block's コピー, its code, the card's コピー), and back
    // to the box. Shift+Tab goes the other way.
    #[gpui::test]
    fn tab_goes_from_the_message_box_round_the_conversation_s_controls_in_order(app: &mut TestAppContext) {
        let entries = json!([
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "直しました。\n\n```rust\nfn main() {}\n```"}
            ]}
        ]);
        let (root, cx) = session(app, true, entries, json!([]));
        let gone = round_from_the_box(&root, cx, false);
        let mut parts: Vec<&str> = (gone.iter()).filter_map(|at| Some(at.split_once(':')?.0)).collect();
        parts.dedup();
        assert_eq!(parts, ["toolbar", "sidebar", "tabs", "session"], "{gone:?}");
        let copy = place(&gone, |at| at.starts_with("session:copy-"));
        let code = place(&gone, |at| at.starts_with("session:") && at.ends_with("-code"));
        let card = place(&gone, |at| at.starts_with("session:reply-copy-"));
        assert!(copy < code && code < card, "{gone:?}");

        let mut back = round_from_the_box(&root, cx, true);
        back.reverse();
        assert_eq!(back, gone);
    }

    // gasho-web's card of questions, between the conversation and the message box: one stop for a question's radio
    // buttons (at the one chosen), one for each checkbox, its field, 答えずに止める and 回答する, then the box.
    #[gpui::test]
    fn tab_goes_through_a_card_of_questions_before_the_message_box(app: &mut TestAppContext) {
        let requests = json!([{"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
            {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]},
            {"question": "どれ？", "multiSelect": true, "options": [{"label": "C"}, {"label": "D"}]}
        ]}]);
        let (root, cx) = session(app, true, json!([]), requests);
        root.update(cx, |root, cx| {
            root.toggle_option("p1", 0, 1, cx);
            root.toggle_option("p1", 1, 0, cx);
        });
        redraw(&root, cx);
        let gone = round_from_the_box(&root, cx, false);
        let questions: Vec<&str> = (gone.iter())
            .filter(|at| at.starts_with("question:"))
            .map(String::as_str)
            .collect();
        assert_eq!(
            questions,
            [
                "question:option 0 1",
                "question:text 0",
                "question:option 1 0",
                "question:option 1 1",
                "question:other 1",
                "question:text 1",
                "question:stop",
                "question:answer"
            ]
        );
        assert_eq!(gone.last().map(String::as_str), Some("question:answer"), "{gone:?}");

        let mut back = round_from_the_box(&root, cx, true);
        back.reverse();
        assert_eq!(back, gone);
    }

    /// The session s1 at `status`, working on a task in the background, with `text` in its message box.
    fn with_background(root: &Entity<Root>, cx: &mut VisualTestContext, status: &str, text: &str) {
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": status, "managed": true, "background": [
                {"id": "b1", "kind": "shell", "title": "試験を見張る", "command": "npm test"}
            ]}]}]))
            .unwrap();
            root.message_box(cx).update(cx, |input, cx| input.set_text(text, cx));
        });
        redraw(root, cx);
    }

    /// The buttons under the message box among where Tab went.
    fn buttons(gone: &[String]) -> Vec<&str> {
        gone.iter()
            .filter(|at| at.starts_with("toolbar:"))
            .map(String::as_str)
            .collect()
    }

    fn box_lit(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| root.read(cx).focus_within_box(window, cx))
    }

    // gasho-web's `BackgroundToggle` and send button are `button`s after the box's other buttons: Tab comes to the
    // send button only while it can be pressed (`disabled={!sendReady}`), to send or to stop. Either lights the box's
    // ring (`focus-within`), and is ringed in white at 40% (`focus-visible:ring-white/40`) as the keys bring the focus.
    #[gpui::test]
    fn tab_comes_to_the_background_tasks_and_the_send_buttons_while_they_can_be_pressed(app: &mut TestAppContext) {
        let (root, cx) = session(app, true, json!([]), json!([]));
        with_background(&root, cx, "idle", "");
        let gone = round_from_the_box(&root, cx, false);
        assert_eq!(
            buttons(&gone).last(),
            Some(&"toolbar:background"),
            "nothing to send: {gone:?}"
        );

        with_background(&root, cx, "idle", "直して");
        let gone = round_from_the_box(&root, cx, false);
        assert!(
            buttons(&gone).ends_with(&["toolbar:background", "toolbar:send"]),
            "{gone:?}"
        );
        let mut back = round_from_the_box(&root, cx, true);
        back.reverse();
        assert_eq!(back, gone);

        with_background(&root, cx, "busy", "");
        let gone = round_from_the_box(&root, cx, false);
        assert_eq!(buttons(&gone).last(), Some(&"toolbar:send"), "to stop: {gone:?}");

        // Both are egpui's buttons, which draw their own ring (white at 40%, by their colors) while the keys moved the
        // focus to them: it is not one of [`focus_ring`]'s to be counted, so that what is asked is whether it shows.
        for button in ["toolbar:send", "toolbar:background"] {
            tab_to(&root, cx, "toolbar:send");
            if button == "toolbar:background" {
                tab(&root, cx, true);
            }
            assert_eq!(at(&root, cx), button);
            assert!(box_lit(&root, cx), "the box's ring lights on {button}");
            redraw(&root, cx);
            let ringed = cx.update(|window, cx| {
                let toolbar = &root.read(cx).composer.read(cx).toolbar_focus;
                let focus = if button == "toolbar:send" {
                    &toolbar.send
                } else {
                    &toolbar.background
                };
                focus_visible(focus, window, cx)
            });
            assert!(ringed, "{button} is ringed");
        }
    }

    // A browser's `button` acts as Enter goes down, and gives up the focus as it can no longer be pressed or goes (its
    // focus fixup rule), the box's field taking the keys as with nothing focused: the send button sends, and as the box
    // empties, Enter does not come to the stop button it turns into. The background tasks' button opens and closes its
    // list, and gives up the focus as the tasks end.
    #[gpui::test]
    fn the_box_s_buttons_act_by_the_keys_and_give_up_the_focus_as_they_go(app: &mut TestAppContext) {
        let (url, next) = ws_hub(&["session.input"]);
        let (root, cx) = session(app, true, json!([]), json!([]));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        with_background(&root, cx, "idle", "直して");
        let message_box = format!("input {INPUT}");

        tab_to(&root, cx, "toolbar:send");
        press_and_let_go(&root, cx, "enter");
        assert_eq!(next()["text"], "直して");
        // The frame the button's giving up asks for.
        redraw(&root, cx);
        assert_eq!(at(&root, cx), message_box, "given up as the box emptied");
        with_background(&root, cx, "busy", "");
        assert_eq!(at(&root, cx), message_box, "not back on the stop button");

        with_background(&root, cx, "idle", "");
        let open = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.background_open);
        let was = open(cx);
        tab_to(&root, cx, "toolbar:background");
        press_and_let_go(&root, cx, "enter");
        assert_eq!(open(cx), !was, "Enter");
        press_and_let_go(&root, cx, "space");
        assert_eq!(open(cx), was, "Space");
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list[0].sessions[0].background.clear();
        });
        redraw(&root, cx);
        redraw(&root, cx);
        assert_eq!(at(&root, cx), message_box, "given up as the tasks ended");
    }

    /// A conversation without cards of a tool's call and its result, `times` times, each after a message: each call in a
    /// fold of its own.
    fn tool_runs(times: usize) -> Value {
        let runs = (0..times).flat_map(|i| {
            [
                json!({"uuid": format!("u{i}"), "role": "user", "blocks": [{"type": "text", "text": format!("{i} 番")}]}),
                json!({"uuid": format!("a{i}"), "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": format!("t{i}"), "name": "Read", "input": "{}"}
                ]}),
                json!({"uuid": format!("r{i}"), "role": "user", "blocks": [
                    {"type": "tool_result", "toolUseId": format!("t{i}"), "content": "out"}
                ]}),
            ]
        });
        Value::Array(runs.collect())
    }

    fn toggled(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) -> bool {
        root.read_with(cx, |root, _| root.detail_ref().unwrap().toggled.contains(key))
    }

    fn ringed(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) -> bool {
        cx.update(|window, cx| {
            let focus = root.read(cx).detail_ref().unwrap().stops.get(id.to_owned(), cx);
            focus_visible(&focus, window, cx)
        })
    }

    // A `<summary>`, as a browser's `button`: Enter and Space each press it once as they go down (gpui's click as they
    // are let go does not press it again), it is ringed as the keys bring the focus to it, and not as a click does.
    #[gpui::test]
    fn enter_and_space_press_a_fold_once_and_it_is_ringed_by_the_keys_alone(app: &mut TestAppContext) {
        let (root, cx) = session(app, false, tool_runs(1), json!([]));
        // The call's fold, and what it is known by as it opens.
        let (fold, key) = ("fold-1-0", "1-0");
        tab_to(&root, cx, &format!("session:{fold}"));
        assert!(ringed(&root, cx, fold), "ringed as Tab brought the focus");

        press_and_let_go(&root, cx, "enter");
        assert!(toggled(&root, cx, key), "Enter opened it once");
        press_and_let_go(&root, cx, "space");
        assert!(!toggled(&root, cx, key), "Space closed it once");

        let window_keys = root.read_with(cx, |root, _| root.focus.clone());
        cx.update(|window, cx| window.focus(&window_keys, cx));
        redraw(&root, cx);
        let (line, _) = bounds_of(&root, cx, fold);
        cx.simulate_click(line.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(toggled(&root, cx, key), "the click opened it");
        assert_eq!(at(&root, cx), format!("session:{fold}"), "the click gave it the focus");
        assert!(!ringed(&root, cx, fold), "with no ring");
    }

    fn bounds_of(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) -> (Bounds<Pixels>, Bounds<Pixels>) {
        root.read_with(cx, |root, cx| {
            let detail = root.detail_ref().unwrap();
            (detail.stops.stop(id.to_owned(), cx).bounds(), detail.scroll.bounds())
        })
    }

    /// The conversation's control Tab (Shift+Tab, `back`) comes to, on over what is around the conversation: its id.
    fn next_stop(root: &Entity<Root>, cx: &mut VisualTestContext, back: bool) -> String {
        for _ in 0..60 {
            tab(root, cx, back);
            if at(root, cx).starts_with("session:") {
                return stop_at(root, cx);
            }
        }
        panic!("Tab did not come to the conversation");
    }

    // As a browser brings the control the focus comes to into view: the first fold, at the top of a conversation
    // taller than the window, and the last, at its bottom.
    #[gpui::test]
    fn tab_brings_the_control_it_comes_to_into_view(app: &mut TestAppContext) {
        let (root, cx) = session(app, false, tool_runs(40), json!([]));
        let (first, last) = ("fold-1-0", "fold-118-0");
        let (_, view) = bounds_of(&root, cx, first);
        let (from, to) = (bounds_of(&root, cx, first).0, bounds_of(&root, cx, last).0);
        assert!(
            to.bottom() - from.top() > view.size.height * 2.,
            "taller than the window"
        );

        for (back, id) in [(false, first), (true, last), (false, first)] {
            assert_eq!(next_stop(&root, cx, back), id);
            let (stop, view) = bounds_of(&root, cx, id);
            assert!(
                stop.top() >= view.top() && stop.bottom() <= view.bottom(),
                "{id}: {stop:?} in {view:?}"
            );
        }
    }

    // The message box lies over the end of a conversation shown whole, and over the last pixels of a page, and what says
    // that the working server is offline over the box: a control hidden under them is not in view.
    #[test]
    fn tab_brings_the_control_it_comes_to_out_from_under_the_message_box() {
        for (paged, online) in [(false, true), (true, true), (false, false)] {
            let mut app = TestAppContext::single();
            let links: String = (0..60)
                .map(|i| format!("[頁 {i}](https://a.example/{i})\n\n"))
                .collect();
            let said = |uuid: &str, role: &str, text: &str| json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]});
            let entries = json!([
                said("u0", "user", "調べて"),
                said("a0", "assistant", &links),
                said("u1", "user", "続けて"),
                said("a1", "assistant", "終わりました。"),
            ]);
            let (root, cx) = session(&mut app, true, entries, json!([]));
            if paged {
                root.update(cx, |root, cx| {
                    let transcript = &mut root.detail_mut().expect("the session is open").transcript;
                    transcript.turns = serde_json::from_value(json!([
                        {"index": 0, "uuid": "u0", "prompt": "調べて", "endTs": "2026-12-13T03:10:00Z"},
                        {"index": 2, "uuid": "u1", "prompt": "続けて", "endTs": "2026-12-13T03:40:00Z"}
                    ]))
                    .expect("turns");
                    root.go_page(0, cx);
                });
                redraw(&root, cx);
            }
            assert_eq!(cx.debug_bounds("session-page").is_some(), paged);
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list[0].connected = online;
            });
            redraw(&root, cx);
            redraw(&root, cx);
            assert_eq!(cx.debug_bounds("offline-note").is_some(), !online);
            for _ in 0..50 {
                tab_until(&root, cx, |at| at.starts_with("session:") && at.contains("-link-"));
                redraw(&root, cx);
                let id = stop_at(&root, cx);
                let (link, _) = bounds_of(&root, cx, &id);
                let top = cx.debug_bounds("conversation").expect("the conversation").top();
                let over = (cx.debug_bounds("offline-note"))
                    .or_else(|| cx.debug_bounds("composer-column"))
                    .expect("the message box")
                    .top();
                assert!(
                    link.top() >= top && link.bottom() <= over,
                    "in pages: {paged}, online: {online}, {id}: {link:?} between {top:?} and {over:?}"
                );
            }
        }
    }

    // The conversation hidden behind a panel in its place, as gasho-web's on a phone: Tab does not go through it.
    #[gpui::test]
    fn tab_does_not_go_through_the_conversation_hidden_behind_a_panel_in_its_place(app: &mut TestAppContext) {
        let (root, cx) = session(app, true, tool_runs(1), json!([]));
        let tab = |root: &Entity<Root>, cx: &mut VisualTestContext, narrow: bool| {
            cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.sidebar.narrow = narrow;
                    root.tab_session(false, window, cx)
                })
            })
        };
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
        });
        assert!(tab(&root, cx, false), "beside the conversation");
        assert!(!tab(&root, cx, true), "in its place");
        assert!(root.read_with(cx, |root, _| root.panel_alone()));
        root.update(cx, |root, cx| root.close_panel(cx));
        assert!(tab(&root, cx, true), "closed");
    }

    /// The conversation's control the focus is at, by its id.
    fn stop_at(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        let at = at(root, cx);
        (at.strip_prefix("session:"))
            .unwrap_or_else(|| panic!("not in the conversation: {at}"))
            .to_owned()
    }

    /// Tab pressed until the focus comes to a link of the conversation: its id.
    fn tab_to_a_link(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        tab_until(root, cx, |at| at.contains("-link-"));
        stop_at(root, cx)
    }

    /// The rings drawn as the window is drawn again: how many, the color of the last, and whether it was Chromium's.
    pub(in crate::ui) fn rings(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, Option<Hsla>, bool) {
        let before = drawn::times();
        redraw(root, cx);
        (drawn::times() - before, drawn::last(), drawn::last_outline())
    }

    /// A message, and Claude's reply to it: `text`.
    fn reply(text: &str) -> Value {
        json!([
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "調べて"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": text}]}
        ])
    }

    // gasho-web's `Link`s are `<a>`s: Tab comes to each in the order of the text, before the code block after them,
    // and not to a link that must not open (a `<span>` underlined in dots). Shift+Tab goes the other way.
    #[gpui::test]
    fn tab_goes_through_a_reply_s_links_in_the_order_of_its_text(app: &mut TestAppContext) {
        let text = "[前](https://a.example/one)、[危](javascript:alert)、[後](https://b.example/two)\n\n```rust\nfn main() {}\n```";
        let (root, cx) = session(app, true, reply(text), json!([]));
        let gone = round_from_the_box(&root, cx, false);
        assert_eq!(gone.iter().filter(|at| at.contains("-link-")).count(), 2, "{gone:?}");
        let first = place(&gone, |at| at.ends_with("-link-0"));
        let second = place(&gone, |at| at.ends_with("-link-1"));
        let copy = place(&gone, |at| at.starts_with("session:copy-"));
        assert!(first < second && second < copy, "{gone:?}");

        let mut back = round_from_the_box(&root, cx, true);
        back.reverse();
        assert_eq!(back, gone);
    }

    // gasho-web's figures: Tab comes to the controls of each in the order they are drawn (its number tiles with a line,
    // the rows of a donut's legend), which egpui's take the focus themselves, keeps the focus on them, and goes on to
    // the buttons under it. Shift+Tab goes the other way.
    #[gpui::test]
    fn tab_goes_through_the_controls_of_a_reply_s_figures_before_the_buttons_under_each(app: &mut TestAppContext) {
        let tiles = r#"{"component":"stat-card","stats":[
            {"label":"件数","value":9,"trend":[4,9]},{"label":"時間","value":3,"trend":[1,3]}]}"#;
        let donut = r#"{"component":"donut-chart","data":[{"label":"東","value":2},{"label":"西","value":1}]}"#;
        let text = format!("まとめです。\n\n```gasho-ui\n{tiles}\n```\n\n```gasho-ui\n{donut}\n```");
        let (root, cx) = session(app, true, reply(&text), json!([]));
        // All of it in sight over the message box: scrolled, it has the button to the message over it too.
        cx.simulate_resize(size(px(1400.), px(1600.)));
        redraw(&root, cx);
        let gone = round_from_the_box(&root, cx, false);
        let keys: Vec<&str> = (gone.iter())
            .filter_map(|at| at.strip_prefix("session:")?.strip_suffix("-show-table"))
            .collect();
        assert_eq!(keys.len(), 2, "{gone:?}");
        let figures: Vec<String> = (keys.iter())
            .flat_map(|key| {
                let held = format!("figure:{key}-figure");
                [
                    held.clone(),
                    held,
                    format!("session:{key}-show-table"),
                    format!("session:{key}-copy-json"),
                ]
            })
            .collect();
        let first = place(&gone, |at| at.starts_with("figure:"));
        assert_eq!(gone.get(first..first + figures.len()), Some(&figures[..]), "{gone:?}");
        assert!(!gone[..first].iter().any(|at| at.starts_with("session:")), "{gone:?}");

        let mut back = round_from_the_box(&root, cx, true);
        back.reverse();
        assert_eq!(back, gone);
    }

    // gasho-web's StatCard: `TILE`'s ring, which `focus-visible:ring-2` takes the place of only where a key gave the
    // tile the focus.
    #[gpui::test]
    fn a_number_tile_of_a_reply_rings_only_where_a_key_gave_it_the_focus(app: &mut TestAppContext) {
        let figure = r#"{"component":"stat-card","stats":[{"label":"件数","value":9,"trend":[4,9]}]}"#;
        let (root, cx) = session(app, true, reply(&format!("```gasho-ui\n{figure}\n```")), json!([]));
        assert!(cx.debug_bounds("figure-stat-rest").is_some());
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        let mut gone = Vec::new();
        for _ in 0..60 {
            tab(&root, cx, false);
            gone.push(at(&root, cx));
            if cx.debug_bounds("figure-stat-keyed").is_some() {
                break;
            }
        }
        let tile = cx
            .debug_bounds("figure-stat-keyed")
            .unwrap_or_else(|| panic!("Tab comes to the tile, and rings it: {gone:?}"));
        cx.simulate_click(tile.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(
            cx.debug_bounds("figure-stat-keyed").is_none(),
            "a click gave it the focus"
        );
        assert!(cx.debug_bounds("figure-stat-rest").is_some());
    }

    // A link the keys came to, as gasho-web's `<a>`: ringed (`ring-2 ring-ring`), opened by Enter and not by Space,
    // keeping the focus.
    #[gpui::test]
    fn enter_opens_a_link_the_keys_came_to_and_space_does_not(app: &mut TestAppContext) {
        let (root, cx) = session(app, true, reply("[資料](https://a.example/one) を見て。"), json!([]));
        let link = tab_to_a_link(&root, cx);
        assert!(ringed(&root, cx, &link), "ringed as Tab brought the focus");
        let (times, color, outline) = rings(&root, cx);
        let ring: Hsla = RING().into();
        assert!(times > 0);
        assert_eq!((color, outline), (Some(ring), false));

        press_and_let_go(&root, cx, "space");
        assert_eq!(cx.opened_url(), None, "Space does not open it");
        press_and_let_go(&root, cx, "enter");
        assert_eq!(cx.opened_url().as_deref(), Some("https://a.example/one"));
        assert_eq!(at(&root, cx), format!("session:{link}"), "it keeps the focus");
    }

    // As Chromium gives a link the focus as it is pressed: a click opens it and gives it the focus, with no ring.
    #[gpui::test]
    fn a_click_opens_a_link_and_gives_it_the_focus_with_no_ring(app: &mut TestAppContext) {
        let (root, cx) = session(app, true, reply("[資料](https://a.example/one) を見て。"), json!([]));
        let link = tab_to_a_link(&root, cx);
        let window_keys = root.read_with(cx, |root, _| root.focus.clone());
        cx.update(|window, cx| window.focus(&window_keys, cx));
        redraw(&root, cx);

        let (area, _) = bounds_of(&root, cx, &link);
        cx.simulate_click(area.center(), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(cx.opened_url().as_deref(), Some("https://a.example/one"));
        assert_eq!(at(&root, cx), format!("session:{link}"), "the click gave it the focus");
        assert!(!ringed(&root, cx, &link), "with no ring");
        assert_eq!(rings(&root, cx).0, 0);
    }

    // A link broken over lines is one control over them all, as an `<a>` is one element.
    #[gpui::test]
    fn a_link_broken_over_lines_is_one_stop(app: &mut TestAppContext) {
        let label = "長い資料の名前".repeat(40);
        let (root, cx) = session(
            app,
            true,
            reply(&format!("[{label}](https://a.example/one)")),
            json!([]),
        );
        let link = tab_to_a_link(&root, cx);
        assert!(link.ends_with("-link-0"), "{link}");
        let (area, _) = bounds_of(&root, cx, &link);
        assert!(area.size.height > px(30.), "over two lines or more: {area:?}");
        assert!(rings(&root, cx).0 > 0, "ringed");
        tab(&root, cx, false);
        assert!(!at(&root, cx).contains("-link-"), "{}", at(&root, cx));
    }

    // Without cards, gasho-web's `MarkdownText` leaves its `<a>` to Chromium's ring. Tab brings a link at the bottom of
    // a conversation taller than the window into view, as it does a button.
    #[gpui::test]
    fn tab_brings_a_link_out_of_view_into_it_ringed_as_chromium_rings_an_a(app: &mut TestAppContext) {
        let mut entries = tool_runs(40);
        entries
            .as_array_mut()
            .unwrap()
            .push(json!({"uuid": "a-last", "role": "assistant", "blocks": [
                {"type": "text", "text": "[資料](https://a.example/one) を見て。"}
            ]}));
        let (root, cx) = session(app, false, entries, json!([]));
        assert_eq!(next_stop(&root, cx, false), "fold-1-0", "at the top");

        let link = next_stop(&root, cx, true);
        assert!(link.ends_with("-link-0"), "round to the last: {link}");
        let (area, view) = bounds_of(&root, cx, &link);
        assert!(
            area.top() >= view.top() && area.bottom() <= view.bottom(),
            "{area:?} in {view:?}"
        );
        let (times, color, outline) = rings(&root, cx);
        let ring: Hsla = alpha(RING(), 0x80).into();
        assert!(times > 0);
        assert_eq!((color, outline), (Some(ring), true));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod presses_tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        Context, FocusHandle, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, Window, div,
        prelude::*, px,
    };

    use super::{BUTTON_KEYS, LINK_KEYS, presses};

    /// A control made by [`presses`], counting how many times it acts.
    struct Pressed {
        focus: FocusHandle,
        keys: &'static [&'static str],
        times: Rc<Cell<usize>>,
    }

    impl Render for Pressed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let times = self.times.clone();
            let control = div().id("control").debug_selector(|| "control".into()).size(px(40.));
            div()
                .p_10()
                .child(presses(control, &self.focus, self.keys, move |_, _| {
                    times.set(times.get() + 1)
                }))
        }
    }

    fn press_and_let_go(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        cx.run_until_parked();
    }

    // A `button` acts once as Enter or Space goes down, and not again as gpui clicks it as the key is let go; a link
    // takes Enter alone. A click acts once. The controls of the settings and the conversation
    // (`pressable` and `Stop::presses`) are made so.
    #[gpui::test]
    fn a_control_acts_once_by_each_key_it_takes_and_once_by_a_click(app: &mut TestAppContext) {
        for (keys, by_space) in [(BUTTON_KEYS, 1), (LINK_KEYS, 0)] {
            let times = Rc::new(Cell::new(0));
            let (view, cx) = app.add_window_view(|_, cx| Pressed {
                focus: cx.focus_handle(),
                keys,
                times: times.clone(),
            });
            cx.run_until_parked();
            cx.update(|window, cx| {
                window.activate_window();
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
            });
            cx.run_until_parked();

            press_and_let_go(cx, "enter");
            assert_eq!(times.get(), 1, "Enter, {keys:?}");
            press_and_let_go(cx, "space");
            assert_eq!(times.get(), 1 + by_space, "Space, {keys:?}");
            let at = cx.debug_bounds("control").expect("drawn").center();
            cx.simulate_click(at, Modifiers::none());
            assert_eq!(times.get(), 2 + by_space, "a click, {keys:?}");
        }
    }
}

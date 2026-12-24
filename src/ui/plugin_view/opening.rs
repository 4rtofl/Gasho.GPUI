// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What opens in a view and closes again, one in another: a `popover`, the list of a `picker` with its search, and its
//! `dialog`, which the views' layer shows over the app ([`super::layer`]). Opening one gives it the keys, which go back
//! to what opened it as it closes. gasho-web's are in `opened.tsx`, `choosing.tsx` and `pressed.tsx`.

use std::collections::HashMap;
use std::time::Duration;

use gasho_gpui::plugin_tree::{NodeId, Part, Picker, Picking, Pointed, Tree, event};
use gpui::{App, Context, Entity, FocusHandle, Focusable, ScrollHandle, Window, point, prelude::*, px};
use serde_json::{Value, json};

use super::super::input::{InputEvent, TextInput};
use super::super::plugin_tree_view::{Act, Pick, opener_of, window_stop};
use super::super::tab_stops::focus_into;
use super::embeds::let_go;
use super::view::{PluginView, Said};

/// How long the typing in the search box of a picker stops before its part is told of it (gasho-web's `SEARCH_MS`).
const SEARCH: Duration = Duration::from_millis(250);

/// Between the node an event is of and what of it sends it, where that is not its press.
const MARK: char = '\0';
const OPEN: &str = "open";
const CLOSE: &str = "close";
const LOOK: &str = "search";

/// What the event is called among the view's that `what` of the node kept by `key` sends.
fn named(key: &str, what: &str) -> String {
    format!("{key}{MARK}{what}")
}

/// Whether the event called `of` looks for something in a picker.
fn looks(of: &str) -> bool {
    of.rsplit_once(MARK).is_some_and(|(_, what)| what.starts_with(LOOK))
}

/// The node the event called `of` among the view's is of.
pub(super) fn node_of(of: &str) -> &str {
    match of.rsplit_once(MARK) {
        Some((key, what)) if what == OPEN || what == CLOSE || what.starts_with(LOOK) => key,
        _ => of,
    }
}

fn none() -> Value {
    json!({"tag": "none"})
}

/// A window that closed, which may have the keys.
struct Left {
    key: String,
    /// What opened it, among the view's stops.
    opener: String,
    /// Its search box, which keeps the keys until they are given back.
    _input: Option<Entity<TextInput>>,
}

#[derive(Default)]
pub(super) struct Opened {
    /// The popover that a press on its way closes once it is answered, by the node pressed.
    closes: HashMap<String, String>,
    /// The name to be made with a picker once its part has what was picked in it before that.
    creates: HashMap<String, String>,
    /// The window that opened, which is to have the keys once it is drawn.
    enters: Option<String>,
    left: Option<Left>,
    /// How many lists of pickers were opened, for the names of their searches.
    lists: u64,
}

impl Opened {
    /// No answer comes to what was pressed.
    pub(super) fn lost(&mut self) {
        self.closes.clear();
        self.creates.clear();
    }
}

impl PluginView {
    /// Does what the person did to what opens in it.
    pub(super) fn opening(&mut self, tree: &Tree, act: Act, cx: &mut Context<Self>) {
        match act {
            Act::TogglePopover(id) => self.toggle_popover(tree, id, cx),
            Act::ClosePopover(id) => {
                self.close_popover(tree.state_key(id), cx);
            }
            Act::TogglePicker(id) => self.toggle_picker(tree, id, cx),
            Act::ClosePicker(apply) => {
                self.close_pick(apply, cx);
            }
            Act::PointAt(target) => {
                if let Some(pick) = self.kept.pick.borrow_mut().as_mut() {
                    pick.picking.point(target);
                }
                cx.notify();
            }
            Act::StepPick(back) => {
                if let Some(pick) = self.kept.pick.borrow_mut().as_mut()
                    && let Some(picker) = picker_of(tree, &pick.key)
                {
                    pick.picking.step(picker, back);
                    pick.reveal(picker);
                }
                cx.notify();
            }
            Act::PickOption(target) => self.pick_option(tree, target, cx),
            Act::CloseDialog => {
                self.close_dialog(cx);
            }
            _ => {}
        }
    }

    // ---- closing ----

    /// Closes the list open in it (a select's, a menu's), or has back the card carried: whether there was one.
    pub(super) fn close_list(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.kept.open.take().is_some() || let_go(&self.kept, self.tree.as_deref());
        if open {
            cx.notify();
        }
        open
    }

    /// Closes the innermost of what is open in it, which Esc does before it closes the view: whether there was one.
    pub(super) fn close_inner(&mut self, cx: &mut Context<Self>) -> bool {
        if self.close_list(cx) {
            return true;
        }
        let Some(key) = self.innermost() else { return false };
        if self.kept.pick.borrow().as_ref().is_some_and(|pick| pick.key == key) {
            self.close_pick(true, cx);
            true
        } else {
            self.close_popover(&key, cx)
        }
    }

    /// The window opened last of those that are drawn, by its node.
    fn innermost(&self) -> Option<String> {
        let tree = self.tree.as_ref()?;
        let pick = self.kept.pick.borrow();
        let popovers = self.kept.popovers.borrow();
        (popovers.iter().chain(pick.as_ref().map(|pick| &pick.key)))
            .filter(|key| tree.node_of(key).is_some_and(|id| self.kept.is_window_drawn(tree, id)))
            .next_back()
            .cloned()
    }

    /// Whether something is open in it that Esc closes first.
    pub(super) fn has_inner(&self) -> bool {
        self.kept.open.borrow().is_some() || self.innermost().is_some()
    }

    /// The window of it that has the keys, which Tab goes round in.
    pub(super) fn window_in_focus(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let key = self.innermost()?;
        let around = self.stops.get(window_stop(&key), cx);
        around.contains_focused(window, cx).then_some(around)
    }

    /// The window of the node kept by `key` closed: what opened it has its keys back.
    fn left(&mut self, key: String, input: Option<Entity<TextInput>>) {
        let opener = (self.tree.as_ref()).and_then(|tree| Some(opener_of(tree, tree.node_of(&key)?)));
        self.opened.enters.take_if(|enters| *enters == key);
        if let Some(opener) = opener {
            self.opened.left = Some(Left {
                key,
                opener,
                _input: input,
            });
        }
    }

    /// The window opened has the keys, or what opened the one that closed, if that had them.
    pub(super) fn follow_windows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let enters = self.opened.enters.take();
        if let Some(left) = self.opened.left.take()
            && enters.is_none()
            && self.stops.get(window_stop(&left.key), cx).contains_focused(window, cx)
        {
            window.focus(&self.stops.get(left.opener, cx), cx);
        }
        let Some(key) = enters else { return };
        let input = (self.kept.pick.borrow().as_ref())
            .filter(|pick| pick.key == key)
            .map(|pick| pick.input.read(cx).focus_handle(cx));
        let first = input.or_else(|| {
            let tree = self.tree.as_ref()?;
            self.first_field(tree, tree.node_of(&key)?, true, cx)
        });
        let around = self.stops.get(window_stop(&key), cx);
        window.defer(cx, move |window, cx| enter(&around, first, window, cx));
    }

    /// The field that takes the keys as the window or the dialog `id` opens: the one that says so, or else, unless it has
    /// to (`says`), the first.
    pub(super) fn first_field(&self, tree: &Tree, id: NodeId, says: bool, cx: &App) -> Option<FocusHandle> {
        let open = |at: NodeId| at == id || self.kept.is_window_open(tree, at);
        let mut fields = tree.under(id);
        fields.retain(|&at| {
            matches!(
                tree.nodes[at].part,
                Part::Field { disabled: false, .. } | Part::MessageInput { .. }
            ) && tree.window_of(at) == Some(id)
                && tree.shows(at, &self.state, &open)
        });
        let first = (fields.iter())
            .find(|&&at| {
                matches!(
                    tree.nodes[at].part,
                    Part::Field { autofocus: true, .. } | Part::MessageInput { autofocus: true, .. }
                )
            })
            .or(fields.first().filter(|_| !says))?;
        let inputs = self.kept.inputs.borrow();
        Some(inputs.get(tree.state_key(*first))?.read(cx).focus_handle(cx))
    }

    // ---- a popover ----

    fn toggle_popover(&mut self, tree: &Tree, id: NodeId, cx: &mut Context<Self>) {
        let Part::Popover {
            on_open,
            disabled: false,
            ..
        } = &tree.nodes[id].part
        else {
            return;
        };
        let key = tree.state_key(id).to_owned();
        if self.close_popover(&key, cx) {
            return;
        }
        self.close_others(tree, id, cx);
        self.kept.popovers.borrow_mut().push(key.clone());
        self.opened.enters = Some(key.clone());
        self.tell_open(tree, id, on_open.as_deref(), cx);
        cx.notify();
    }

    /// Closes the popover of the node kept by `key`, and what is open in it: whether it was open.
    fn close_popover(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let at = self.kept.popovers.borrow().iter().position(|open| open == key);
        let Some(at) = at else { return false };
        self.close_list(cx);
        let within = (self.kept.pick.borrow().as_ref()).is_some_and(|pick| {
            (self.tree.as_ref()).is_some_and(|tree| {
                (tree.node_of(&pick.key)).is_some_and(|id| tree.holding(id).any(|at| tree.state_key(at) == key))
            })
        });
        if within {
            self.close_pick(true, cx);
        }
        self.kept.popovers.borrow_mut().truncate(at);
        self.left(key.to_owned(), None);
        cx.notify();
        true
    }

    /// The window of the node `id` opens: what is open and does not hold it closes.
    fn close_others(&mut self, tree: &Tree, id: NodeId, cx: &mut Context<Self>) {
        self.close_list(cx);
        self.close_pick(true, cx);
        let holds = |key: &String| tree.holding(id).any(|at| tree.state_key(at) == key);
        self.kept.popovers.borrow_mut().retain(holds);
        self.opened.left = None;
    }

    /// The part of the node `id` is told that its window opened, if it asks (`on_open`).
    fn tell_open(&mut self, tree: &Tree, id: NodeId, on_open: Option<&str>, cx: &mut Context<Self>) {
        let key = tree.state_key(id);
        self.kept.failures.borrow_mut().remove(key);
        if let Some(action) = on_open {
            let event = event(action, tree.nodes[id].key.as_deref(), none());
            self.events.change(&named(key, OPEN), event);
            cx.emit(Said::Events);
        }
    }

    /// The popover that closes once something in it was done by the node `id`: the innermost, unless it stays open.
    fn closes_with(&self, tree: &Tree, id: NodeId) -> Option<String> {
        let at = tree.window_of(id)?;
        matches!(tree.nodes[at].part, Part::Popover { stay_open: false, .. }).then(|| tree.state_key(at).to_owned())
    }

    /// The press of the node `id` was sent: the popover it is in closes once that is answered.
    pub(super) fn closes_later(&mut self, tree: &Tree, id: NodeId) {
        if let Some(key) = self.closes_with(tree, id) {
            self.opened.closes.insert(tree.state_key(id).to_owned(), key);
        }
    }

    /// The press of the node `id` did what it does: the popover it is in closes.
    pub(super) fn closes_now(&mut self, tree: &Tree, id: NodeId, cx: &mut Context<Self>) {
        if let Some(key) = self.closes_with(tree, id) {
            self.close_popover(&key, cx);
        }
    }

    /// The press called `of` was answered, or failed: what waited for that is done.
    pub(super) fn opening_said(&mut self, of: &str, failed: bool, cx: &mut Context<Self>) {
        let closes = self.opened.closes.remove(of);
        let name = self.opened.creates.remove(of);
        if failed {
            return;
        }
        if let Some(key) = closes {
            self.close_popover(&key, cx);
        }
        if let (Some(name), Some(tree)) = (name, self.tree.clone())
            && let Some(id) = tree.node_of(of)
        {
            self.create(&tree, id, &name, cx);
        }
    }

    // ---- a picker ----

    fn toggle_picker(&mut self, tree: &Tree, id: NodeId, cx: &mut Context<Self>) {
        let Part::Picker(picker) = &tree.nodes[id].part else {
            return;
        };
        let key = tree.state_key(id).to_owned();
        if (self.kept.pick.borrow().as_ref()).is_some_and(|pick| pick.key == key) {
            self.close_pick(true, cx);
            return;
        }
        self.close_others(tree, id, cx);
        if self.away || picker.disabled || self.events.waits(&key) {
            return;
        }
        let placeholder = picker.placeholder.clone().unwrap_or_else(|| "絞り込む".to_owned());
        let input = cx.new(|cx| TextInput::new(false, "", placeholder, cx).search().pass_tab());
        let said = cx.subscribe(&input, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Edited) {
                view.looked_for(cx);
            }
        });
        self.opened.lists += 1;
        self.kept.pick.replace(Some(Pick {
            of: named(&key, &format!("{LOOK}{}", self.opened.lists)),
            key: key.clone(),
            picking: Picking::new(picker, self.state.picked(tree, id)),
            input,
            scroll: ScrollHandle::new(),
            typing: None,
            told: Some(String::new()),
            asked: None,
            failed: None,
            _said: said,
        }));
        self.opened.enters = Some(key);
        self.tell_open(tree, id, picker.on_open.as_deref(), cx);
        cx.emit(Said::Fields);
        cx.notify();
    }

    /// Closes the list of the picker open. `apply`: its part is told of what was checked in it, if that is not what it
    /// was. Whether it is.
    fn close_pick(&mut self, apply: bool, cx: &mut Context<Self>) -> bool {
        let Some(pick) = self.kept.pick.take() else {
            return false;
        };
        // What is looked for no longer matters.
        self.events.forget(&pick.of);
        self.left(pick.key.clone(), Some(pick.input));
        cx.emit(Said::Fields);
        cx.notify();
        let Some(tree) = self.tree.clone() else { return false };
        let multiple = picker_of(&tree, &pick.key).is_some_and(|picker| picker.multiple);
        match tree.node_of(&pick.key) {
            Some(id) if apply && multiple && pick.picking.is_changed() => {
                self.send_pick(&tree, id, pick.picking.checked(), cx)
            }
            _ => false,
        }
    }

    /// `values` are picked in the picker `id`: whether its part is told.
    fn send_pick(&mut self, tree: &Tree, id: NodeId, values: Vec<String>, cx: &mut Context<Self>) -> bool {
        let of = tree.state_key(id);
        if self.away || self.events.waits(of) {
            return false;
        }
        let event = std::rc::Rc::make_mut(&mut self.state).pick_values(tree, id, values);
        event.is_some_and(|event| self.press(of, event, cx))
    }

    fn pick_option(&mut self, tree: &Tree, target: Pointed, cx: &mut Context<Self>) {
        let Some(key) = self.kept.pick.borrow().as_ref().map(|pick| pick.key.clone()) else {
            return;
        };
        let (Some(id), Some(picker)) = (tree.node_of(&key), picker_of(tree, &key)) else {
            return;
        };
        match target {
            Pointed::Option(value) if picker.multiple => {
                if let Some(pick) = self.kept.pick.borrow_mut().as_mut() {
                    pick.picking.toggle(&value);
                    pick.picking.point(Pointed::Option(value));
                }
                cx.notify();
            }
            Pointed::Option(value) => {
                self.close_pick(false, cx);
                self.send_pick(tree, id, vec![value], cx);
            }
            Pointed::New(name) => {
                if self.close_pick(true, cx) {
                    self.opened.creates.insert(key, name);
                } else {
                    self.create(tree, id, &name, cx);
                }
            }
        }
    }

    /// The part of the picker `id` is to make `name`.
    fn create(&mut self, tree: &Tree, id: NodeId, name: &str, cx: &mut Context<Self>) {
        let Part::Picker(picker) = &tree.nodes[id].part else {
            return;
        };
        if let Some(action) = &picker.on_create {
            let value = json!({"tag": "text", "val": name});
            let event = event(action, tree.nodes[id].key.as_deref(), value);
            self.press(tree.state_key(id), event, cx);
        }
    }

    /// Something was typed in the search box: its part looks for it once the typing stops.
    fn looked_for(&mut self, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let mut open = self.kept.pick.borrow_mut();
        let Some(pick) = open.as_mut() else { return };
        let text = pick.input.read(cx).text().to_owned();
        if !pick.picking.look_for(&text) {
            return;
        }
        pick.scroll.set_offset(point(px(0.), px(0.)));
        if picker_of(&tree, &pick.key).is_some_and(|picker| picker.on_search.is_some()) {
            pick.typing = Some(cx.spawn(async move |view, cx| {
                loop {
                    cx.background_executor().timer(SEARCH).await;
                    let again = view.update(cx, |view, cx| view.looking_stopped(cx));
                    if !again.unwrap_or(false) {
                        return;
                    }
                }
            }));
        }
        cx.notify();
    }

    /// The typing in the search box stopped: whether to look again, as the IME is still converting it.
    fn looking_stopped(&mut self, cx: &mut Context<Self>) -> bool {
        {
            let mut open = self.kept.pick.borrow_mut();
            let Some(pick) = open.as_mut() else { return false };
            if pick.input.read(cx).is_composing() {
                return true;
            }
            pick.typing = None;
        }
        self.look(cx);
        false
    }

    /// Has the part of the picker look for what is typed in its search box, unless it did last, or still does for
    /// something else: then once that is answered.
    pub(super) fn look(&mut self, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let (of, event) = {
            let mut open = self.kept.pick.borrow_mut();
            let Some(pick) = open.as_mut() else { return };
            let text = pick.picking.query().to_owned();
            if pick.typing.is_some() || pick.asked.is_some() || pick.told.as_ref() == Some(&text) {
                return;
            }
            let Some(id) = tree.node_of(&pick.key) else { return };
            let Part::Picker(picker) = &tree.nodes[id].part else {
                return;
            };
            let Some(action) = &picker.on_search else { return };
            pick.told = Some(text.clone());
            pick.asked = Some(text.clone());
            pick.failed = None;
            let value = json!({"tag": "text", "val": text});
            (pick.of.clone(), event(action, tree.nodes[id].key.as_deref(), value))
        };
        self.events.change(&of, event);
        cx.emit(Said::Events);
        cx.notify();
    }

    /// The event called `of` was answered, or failed with `why`: whether it looked for something in a picker, which may
    /// be closed by now.
    pub(super) fn look_said(&mut self, of: &str, why: Option<&str>, cx: &mut Context<Self>) -> bool {
        if !looks(of) {
            return false;
        }
        {
            let mut open = self.kept.pick.borrow_mut();
            let Some(pick) = open.as_mut().filter(|pick| pick.of == of) else {
                return true;
            };
            let Some(text) = pick.asked.take() else { return true };
            match why {
                Some(why) => {
                    pick.failed = Some(why.to_owned());
                    if pick.picking.query() == text {
                        // Typed again, it is looked for again.
                        pick.told = None;
                        return true;
                    }
                }
                None => pick.picking.took(text),
            }
        }
        self.look(cx);
        true
    }

    /// Its new tree has other options, perhaps. `last`: it was asked for after all that its part took.
    pub(super) fn follow_pick(&self, last: bool) {
        let mut open = self.kept.pick.borrow_mut();
        if let (Some(tree), Some(pick)) = (&self.tree, open.as_mut())
            && let Some(picker) = picker_of(tree, &pick.key)
        {
            pick.picking.follow(picker, last);
        }
    }

    /// No answer comes to what was looked for.
    pub(super) fn looks_lost(&mut self) {
        self.opened.lost();
        if let Some(pick) = self.kept.pick.borrow_mut().as_mut()
            && pick.asked.take().is_some()
        {
            self.events.forget(&pick.of);
            pick.told = None;
        }
    }

    // ---- its dialog ----

    /// The dialog its tree has: what that is kept by. None while its part is away, which could not be told to close it.
    pub(super) fn wants_dialog(&self) -> Option<String> {
        let tree = self.tree.as_ref().filter(|_| !self.away)?;
        tree.dialog().map(|id| tree.state_key(id).to_owned())
    }

    /// Whether its dialog kept by `key` was asked to close, and is not answered.
    pub(super) fn is_closing(&self, key: &str) -> bool {
        self.events.waits(&named(key, CLOSE))
    }

    /// Its part is told that the person closes the dialog that shows, which it then leaves out of its tree.
    pub(super) fn close_dialog(&mut self, cx: &mut Context<Self>) {
        let (Some(key), Some(tree)) = (self.kept.dialog.borrow().clone(), self.tree.clone()) else {
            return;
        };
        let Some(id) = tree.node_of(&key) else { return };
        if let Part::Dialog {
            on_close: Some(action), ..
        } = &tree.nodes[id].part
        {
            let event = event(action, tree.nodes[id].key.as_deref(), none());
            self.press(&named(&key, CLOSE), event, cx);
        }
    }
}

/// Gives the keys to `first`, or else to the first control in `around`, or to that itself.
pub(super) fn enter(around: &FocusHandle, first: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
    if let Some(first) = first {
        window.focus(&first, cx);
        return;
    }
    let held = |window: &Window, cx: &App| around.contains_focused(window, cx) && !around.is_focused(window);
    focus_into(window, cx, held);
    if !held(window, cx) {
        window.focus(around, cx);
    }
}

fn picker_of<'a>(tree: &'a Tree, key: &str) -> Option<&'a Picker> {
    match &tree.nodes[tree.node_of(key)?].part {
        Part::Picker(picker) => Some(picker),
        _ => None,
    }
}

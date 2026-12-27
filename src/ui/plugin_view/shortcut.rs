// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys that press buttons of the views (WIT `parts-2.shortcut`), taken before what has the focus. A key does nothing
//! while the person types or converts a word, or is in a terminal; with ⌘, Ctrl or Alt; while a dialog the button is not
//! in, or a list, is open; and where two buttons on the screen have it. In a plugin's detail, those of its settings count
//! alone. gasho-web's are in `shortcut.ts`.

use std::cell::RefCell;
use std::time::Duration;

use gasho_gpui::plugin_tree::{NodeId, Part, Press, Tree, key_name, same_key};
use gpui::{App, Context, Entity, Focusable, KeyDownEvent, KeyUpEvent, Modifiers, Task, Window};

use super::super::plugin_tree_view::Act;
use super::super::{INPUT, Root, Screen};
use super::detail_shown;
use super::view::PluginView;

/// Whether a key held down comes again without being said to be (`is_held`), as under X11.
const REPEATS_UNSAID: bool = cfg!(any(target_os = "linux", target_os = "freebsd"));
/// X11 says of a key held down that it was let go, and that it went down again, at the same time. gpui drops the first
/// where it reads both together; else the second comes well within this, sooner than a person presses a key twice.
const GONE_AFTER: Duration = Duration::from_millis(30);

/// The key that went down last, and with which modifiers, until it is let go.
#[derive(Default)]
pub(super) struct Down {
    last: RefCell<Option<(String, Modifiers)>>,
    /// It was said to be let go, and is unless it goes down again at once.
    going: RefCell<Option<(KeyUpEvent, Task<()>)>>,
    /// It pressed a button, or is held down for one: held on, it does nothing more, and is not typed in the message box
    /// that was left.
    spent: RefCell<Option<String>>,
}

impl Down {
    /// The key `key` went down: whether it was held down since before. The other systems say so themselves, and macOS does
    /// not always say that a key is let go.
    fn goes_down(&self, key: &str, event: &KeyDownEvent) -> bool {
        let now = Some((key.to_owned(), event.keystroke.modifiers));
        self.going.take();
        let last = self.last.replace(now);
        let again = last.is_some_and(|(last, _)| same_key(&last, key));
        let held = event.is_held || again && REPEATS_UNSAID;
        (self.spent.borrow_mut()).take_if(|spent| !held || !same_key(spent, key));
        held
    }

    /// The key `key` was let go; with other modifiers than it went down with, it may have another name.
    fn goes_up(&self, key: &str, modifiers: Modifiers) {
        (self.last.borrow_mut()).take_if(|(last, with)| same_key(last, key) || *with != modifiers);
    }

    fn forget(&self) {
        self.going.take();
        self.last.take();
    }
}

/// A button whose key is held down for it.
pub(super) struct Holding {
    /// The button's node.
    pub(super) of: String,
    pub(super) key: String,
    pub(super) ms: u32,
    /// What the button was as its key went down: another is not pressed by that.
    label: String,
    press: Press,
    _until: Task<()>,
}

impl PluginView {
    /// Its buttons that show and have the key `key`.
    fn buttons_of(&self, key: &str) -> Vec<NodeId> {
        let Some(tree) = &self.tree else { return Vec::new() };
        let has = |id: &NodeId| {
            matches!(&tree.nodes[*id].part, Part::Button { shortcut: Some(shortcut), .. }
                if same_key(&shortcut.key, key))
                && self.kept.shows(tree, &self.state, *id, None)
        };
        (tree.tops().into_iter().flat_map(|top| tree.under(top)))
            .filter(has)
            .collect()
    }

    /// Whether the button `id` can be pressed now.
    fn takes_press(&self, tree: &Tree, id: NodeId) -> bool {
        let leads = |press: &Press| !matches!(press, Press::Open(target) if !target.leads());
        tree.press_of(id, None).is_some_and(leads) && !self.waits(tree.state_key(id))
    }

    /// The key `key` of the button `id` went down: whether it does something.
    fn press_by_key(&mut self, id: NodeId, key: &str, cx: &mut Context<Self>) -> bool {
        let Some(tree) = self.tree.clone() else { return false };
        let Part::Button {
            label,
            press,
            shortcut: Some(shortcut),
            ..
        } = &tree.nodes[id].part
        else {
            return false;
        };
        if !self.takes_press(&tree, id) {
            return false;
        }
        if shortcut.hold_ms == 0 {
            self.act(&tree, Act::Press(id, None), cx);
            return true;
        }
        let wait = Duration::from_millis(u64::from(shortcut.hold_ms));
        self.holding = Some(Holding {
            of: tree.state_key(id).to_owned(),
            key: key.to_owned(),
            ms: shortcut.hold_ms,
            label: label.clone(),
            press: press.clone(),
            _until: cx.spawn(async move |view, cx| {
                cx.background_executor().timer(wait).await;
                while view.read_with(cx, |view, cx| view.key_is_going(cx)).unwrap_or(false) {
                    cx.background_executor().timer(GONE_AFTER / 3).await;
                }
                view.update(cx, |view, cx| view.held_long(cx)).ok();
            }),
        });
        cx.notify();
        true
    }

    /// Whether the key held down may have been let go just now.
    fn key_is_going(&self, cx: &App) -> bool {
        let root = self.root.upgrade();
        (root.as_ref().and_then(|root| root.read(cx).plugin_views()))
            .is_some_and(|views| views.down.going.borrow().is_some())
    }

    /// The key was held down for as long as its button says.
    fn held_long(&mut self, cx: &mut Context<Self>) {
        self.follow_holding();
        cx.notify();
        let (Some(holding), Some(tree)) = (self.holding.take(), self.tree.clone()) else {
            return;
        };
        let covered = (self.root.upgrade()).is_some_and(|root| root.read(cx).is_over_plugin_view(self.detail()));
        if let Some(id) = tree.node_of(&holding.of).filter(|_| !covered) {
            self.act(&tree, Act::Press(id, None), cx);
        }
    }

    /// The key held down counts for nothing where its button is gone, is another, or cannot be pressed.
    pub(super) fn follow_holding(&mut self) {
        let Some(holding) = &self.holding else { return };
        let stays = self.tree.as_ref().is_some_and(|tree| {
            tree.node_of(&holding.of).is_some_and(|id| {
                matches!(&tree.nodes[id].part, Part::Button { label, press, shortcut: Some(shortcut), .. }
                    if *label == holding.label
                        && *press == holding.press
                        && same_key(&shortcut.key, &holding.key)
                        && shortcut.hold_ms == holding.ms)
                    && self.takes_press(tree, id)
                    && self.kept.shows(tree, &self.state, id, None)
            })
        });
        if !stays {
            self.holding = None;
        }
    }

    pub(super) fn let_key_go(&mut self, cx: &mut Context<Self>) {
        if self.holding.take().is_some() {
            cx.notify();
        }
    }
}

impl Root {
    fn plugin_key_held(&self, cx: &Context<Self>) -> Option<Entity<PluginView>> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        (live.plugin_views.all())
            .find(|view| view.read(cx).holding.is_some())
            .cloned()
    }

    /// The window is left: the keys held down are let go elsewhere.
    pub(in crate::ui) fn plugin_keys_let_go(&self, cx: &mut Context<Self>) {
        if let Some(views) = self.plugin_views() {
            views.down.forget();
        }
        if let Some(view) = self.plugin_key_held(cx) {
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
    }

    /// The key of `event` goes down for something else than a view, and is not to come to [`Root::plugin_key_down`]: a
    /// button another key is held down for is let go. Whether it was held down since before; Wayland says so itself, and
    /// an input method there types with keys that are not said to be let go.
    pub(in crate::ui) fn key_held_on(&self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let Some(views) = self.plugin_views() else {
            return event.is_held;
        };
        let key = key_name(&event.keystroke.key, event.keystroke.key_char.as_deref());
        let held = views.down.goes_down(&key, event);
        if let Some(view) = self.plugin_key_held(cx) {
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
        event.is_held || held && cx.compositor_name() != "Wayland"
    }

    pub(in crate::ui) fn plugin_key_up(&mut self, event: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(views) = self.plugin_views() else { return };
        if !REPEATS_UNSAID {
            return self.plugin_key_gone(event, cx);
        }
        let going = views.down.going.take();
        if let Some((before, _)) = going.filter(|(before, _)| before.keystroke.key != event.keystroke.key) {
            self.plugin_key_gone(&before, cx);
        }
        let up = event.clone();
        let gone = cx.spawn(async move |root, cx| {
            cx.background_executor().timer(GONE_AFTER).await;
            root.update(cx, |root, cx| {
                if let Some(views) = root.plugin_views() {
                    views.down.going.take();
                }
                root.plugin_key_gone(&up, cx);
            })
            .ok();
        });
        views.down.going.replace(Some((event.clone(), gone)));
    }

    fn plugin_key_gone(&self, event: &KeyUpEvent, cx: &mut Context<Self>) {
        let Some(views) = self.plugin_views() else { return };
        let key = key_name(&event.keystroke.key, event.keystroke.key_char.as_deref());
        views.down.goes_up(&key, event.keystroke.modifiers);
        let Some(view) = self.plugin_key_held(cx) else { return };
        if (view.read(cx).holding.as_ref()).is_some_and(|holding| same_key(&holding.key, &key)) {
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
    }

    pub(in crate::ui) fn plugin_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(views) = self.plugin_views() else { return };
        let key = key_name(&event.keystroke.key, event.keystroke.key_char.as_deref());
        let held = views.down.goes_down(&key, event);
        if views.all().next().is_none() {
            return;
        }
        if let Some(view) = self.plugin_key_held(cx) {
            let same = (view.read(cx).holding.as_ref()).is_some_and(|holding| same_key(&holding.key, &key));
            if same && held {
                cx.stop_propagation();
                return;
            }
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
        let spent = views.down.spent.borrow().is_some() && !self.types_in_field(window, cx);
        if held && (spent || self.plugin_key_is_spent(&key, window, cx)) {
            cx.stop_propagation();
            return;
        }
        let m = event.keystroke.modifiers;
        if held || m.control || m.alt || m.platform || m.function || !self.plugin_keys_free(&key, window, cx) {
            return;
        }
        let Some((view, id)) = self.plugin_button_of(&key, cx) else {
            return;
        };
        if view.update(cx, |view, cx| view.press_by_key(id, &key, cx)) {
            if let Some(views) = self.plugin_views() {
                views.down.spent.replace(Some(key));
            }
            cx.stop_propagation();
        }
    }

    /// Whether the key `key`, held down since before, does nothing more: Enter and Space answer nothing in the dialog of a
    /// view, Esc closes nothing more there, and Enter picks nothing more in the list of a picker.
    fn plugin_key_is_spent(&self, key: &str, window: &Window, cx: &Context<Self>) -> bool {
        let Some(views) = self.plugin_views() else { return false };
        let in_picker = || {
            views.all().any(|view| {
                let pick = view.read(cx).kept.pick.borrow();
                (pick.as_ref()).is_some_and(|pick| pick.input.read(cx).focus_handle(cx).is_focused(window))
            })
        };
        let in_dialog =
            || (views.with_dialog()).is_some_and(|(view, _)| !self.is_over_plugin_view(view.read(cx).detail()));
        match key {
            "Enter" | " " | "Escape" if in_dialog() => true,
            "Enter" => in_picker(),
            _ => false,
        }
    }

    /// Whether the person types in a field. The message box left for the conversation has the focus still, as gasho-web's
    /// has not: it is typed in by the keys that press no button.
    pub(super) fn types_in_field(&self, window: &Window, cx: &App) -> bool {
        let left = || {
            let input = self.inputs[INPUT].read(cx);
            self.detail_ref().is_some_and(|detail| detail.left_box)
                && input.focus_handle(cx).is_focused(window)
                && !input.is_composing()
        };
        (window.context_stack().iter()).any(|context| context.contains("TextInput")) && !left()
    }

    /// Whether the key `key` may press a button: nothing that has the focus, or that is open, takes it.
    fn plugin_keys_free(&self, key: &str, window: &Window, cx: &Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let views = &live.plugin_views;
        if self.types_in_field(window, cx)
            || self.is_over_plugin_view(detail_shown(live))
            || self.detail_ref().is_some_and(|detail| detail.viewing())
            || self.terminal_focused(window)
            || (views.all()).any(|view| view.read(cx).kept.open.borrow().is_some())
        {
            return false;
        }
        // Enter and Space press what has the focus.
        let presses = matches!(key, "Enter" | " ");
        let around = window.focused(cx).is_none_or(|focused| {
            focused == self.focus
                || self.plugins.grid.detail_focus.as_ref() == Some(&focused)
                || views.bubble.around() == Some(&focused)
                || (views.all().map(|view| view.read(cx))).any(|view| view.is_around(&focused, window))
        });
        !presses || around
    }

    /// The button the key `key` presses: the only one on the screen that has it, unless a dialog is over it.
    fn plugin_button_of(&self, key: &str, cx: &Context<Self>) -> Option<(Entity<PluginView>, NodeId)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let views = &live.plugin_views;
        let mut found = Vec::new();
        for view in views.placed(detail_shown(live), cx) {
            found.extend(view.read(cx).buttons_of(key).into_iter().map(|id| (view.clone(), id)));
        }
        let [(view, id)] = found.as_slice() else { return None };
        let of = view.read(cx);
        if let Some(dialog) = views.dialogs.showing() {
            let within = || {
                let tree = of.tree.as_ref()?;
                let holds = tree.holding(*id).any(|at| tree.state_key(at) == dialog.key);
                Some(dialog.instance == of.instance && holds)
            };
            if dialog.is_shut(cx) || within() != Some(true) {
                return None;
            }
        }
        Some((view.clone(), *id))
    }
}

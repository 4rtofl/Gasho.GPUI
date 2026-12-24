// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys that press buttons of the views (WIT `parts-2.shortcut`), taken before what has the focus. A key does nothing
//! while the person types or converts a word, or is in a terminal; with ⌘, Ctrl or Alt; while a dialog the button is not
//! in, or a list, is open; and where two buttons on the screen have it. gasho-web's are in `shortcut.ts`.

use std::time::Duration;

use gasho_gpui::plugin_tree::{NodeId, Part, Press, Tree, key_name, same_key};
use gpui::{Context, Entity, KeyDownEvent, KeyUpEvent, Task, Window};

use super::super::plugin_tree_view::Act;
use super::super::{Root, Screen};
use super::view::PluginView;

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
                && tree.shows(*id, &self.state, &|at| self.kept.is_window_open(tree, at))
        };
        (tree.tops().into_iter().flat_map(|top| tree.under(top)))
            .filter(has)
            .collect()
    }

    /// Whether the button `id` can be pressed now.
    fn takes_press(&self, tree: &Tree, id: NodeId) -> bool {
        let leads = |press: &Press| !matches!(press, Press::Open(target) if !target.leads());
        !self.away && tree.press_of(id, None).is_some_and(leads) && !self.events.waits(tree.state_key(id))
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
                view.update(cx, |view, cx| view.held_long(cx)).ok();
            }),
        });
        cx.notify();
        true
    }

    /// The key was held down for as long as its button says.
    fn held_long(&mut self, cx: &mut Context<Self>) {
        self.follow_holding();
        cx.notify();
        let (Some(holding), Some(tree)) = (self.holding.take(), self.tree.clone()) else {
            return;
        };
        let covered = (self.root.upgrade()).is_some_and(|root| root.read(cx).own_keys());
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
                    && tree.shows(id, &self.state, &|at| self.kept.is_window_open(tree, at))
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

    /// The key held down for a button is let go: another went down, a field has the keys, the window is left.
    pub(in crate::ui) fn plugin_keys_let_go(&self, cx: &mut Context<Self>) {
        if let Some(view) = self.plugin_key_held(cx) {
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
    }

    pub(in crate::ui) fn plugin_key_up(&mut self, event: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.plugin_key_held(cx) else { return };
        let key = key_name(&event.keystroke.key, event.keystroke.key_char.as_deref());
        if (view.read(cx).holding.as_ref()).is_some_and(|holding| same_key(&holding.key, &key)) {
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
    }

    pub(in crate::ui) fn plugin_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else { return };
        if live.plugin_views.all().next().is_none() {
            return;
        }
        let key = key_name(&event.keystroke.key, event.keystroke.key_char.as_deref());
        if let Some(view) = self.plugin_key_held(cx) {
            let same = (view.read(cx).holding.as_ref()).is_some_and(|holding| same_key(&holding.key, &key));
            if same && event.is_held {
                cx.stop_propagation();
                return;
            }
            view.update(cx, |view, cx| view.let_key_go(cx));
        }
        let m = event.keystroke.modifiers;
        if event.is_held || m.control || m.alt || m.platform || m.function || !self.plugin_keys_free(&key, window, cx) {
            return;
        }
        let Some((view, id)) = self.plugin_button_of(&key, cx) else {
            return;
        };
        if view.update(cx, |view, cx| view.press_by_key(id, &key, cx)) {
            cx.stop_propagation();
        }
    }

    /// Whether the key `key` may press a button: nothing that has the focus, or that is open, takes it.
    fn plugin_keys_free(&self, key: &str, window: &Window, cx: &Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let views = &live.plugin_views;
        let typing = (window.context_stack().iter()).any(|context| context.contains("TextInput"));
        if typing
            || self.own_keys()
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
        for view in views.placed(cx) {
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

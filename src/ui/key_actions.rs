// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of the window as gpui's actions (4rtofl/Gasho.Epic#1890): a key that nothing with the focus took becomes one
//! of the actions here, whose handler gives it to the first of what is open or focused that takes it.
//!
//! The shortcuts are bound in a keymap of our own ([`KeyBindings`]), not in gpui's, which acts on a bound key before any
//! element hears of it: a list, a field or the terminal with the focus takes its keys before the window, and the focus
//! rings and the plugins' views hear every key. [`take_keys`] and [`take_copy`] look the keys up and dispatch the actions
//! where the window has always taken its keys instead.

use gasho_gpui::selectable_list::Key;
use gpui::{Action, App, ClipboardItem, Context, Entity, InteractiveElement, KeyDownEvent, Keystroke, Window, actions};

use super::key_bindings::{KeyBindings, Stage};
use super::trail::Way;
use super::{APPLE, INPUT, Popover, Root, Screen, SidePanel, info_tip, input, reading, rich_text, trial};

actions!(
    gasho,
    [
        /// Copies what is picked of the conversation, a card or a file's Markdown.
        CopyPicked,
        /// Folds the sidebar, or unfolds it.
        ToggleSidebar,
        /// Opens the command palette, or closes it.
        TogglePalette,
        /// Asks whether to remove the open session.
        RemoveSession,
        /// Saves the file open beside the conversation.
        SaveFile,
        /// Attaches the images of the clipboard to the message.
        PasteImages,
    ]
);

/// Goes back or forward over the places the screen went through.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
pub(super) struct Travel(pub(super) Way);

/// Opens the worktree over (-1) or under (1) the open one.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
pub(super) struct StepWorktree(pub(super) isize);

/// Moves the row or heading of the sidebar pressed last up (-1) or down (1).
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
pub(super) struct StepSorted(pub(super) isize);

/// Esc: closes the topmost of what is open, or stops the work.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
struct Dismiss(Keystroke);

/// Tab: moves the focus among the controls that can be come to.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
struct MoveFocus(Keystroke);

/// The arrows, Home, End and the page keys: moves in the list open, or among images and pages.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
struct Navigate(Keystroke);

/// Any other key: picks in the list open, finds a row of it by its letters, or answers the card.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = gasho, no_json)]
struct Choose(Keystroke);

/// The action of `keystroke` by what is open or has the focus.
fn control(keystroke: &Keystroke) -> Box<dyn Action> {
    let keystroke = keystroke.clone();
    match keystroke.key.as_str() {
        "escape" => Box::new(Dismiss(keystroke)),
        "tab" => Box::new(MoveFocus(keystroke)),
        "up" | "down" | "left" | "right" | "home" | "end" | "pageup" | "pagedown" => Box::new(Navigate(keystroke)),
        _ => Box::new(Choose(keystroke)),
    }
}

/// Dispatches `action` on the window's own element, whose handlers are [`Root`]'s: at once, so that the key goes on to
/// what types it if they leave it.
pub(super) fn dispatch(root: &Entity<Root>, action: &dyn Action, window: &mut Window, cx: &mut App) {
    let focus = root.read(cx).focus.clone();
    focus.dispatch_action(action, window, cx);
}

/// `shell`, around the whole window, copies what is picked before what has the focus takes the key.
pub(super) fn take_copy<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    let to = root.clone();
    shell
        .on_action(window.listener_for(root, Root::copy_picked))
        .capture_key_down(move |event, window, cx| {
            let apple = cx.platform_info().is_mac();
            if let Some(action) = KeyBindings::of(cx).action(Stage::Copy, &event.keystroke, apple, false) {
                dispatch(&to, &*action, window, cx);
            }
        })
}

/// `shell`, around the whole window, takes the keys that nothing in it took.
pub(super) fn take_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    let to = root.clone();
    shell
        .on_action(window.listener_for(root, Root::toggle_sidebar_by_key))
        .on_action(window.listener_for(root, Root::toggle_palette_by_key))
        .on_action(window.listener_for(root, Root::remove_session_by_key))
        .on_action(window.listener_for(root, Root::save_file_by_key))
        .on_action(window.listener_for(root, Root::paste_images_by_key))
        .on_action(window.listener_for(root, Root::travel_by_key))
        .on_action(window.listener_for(root, Root::step_worktree_by_key))
        .on_action(window.listener_for(root, Root::step_sorted_by_key))
        .on_action(window.listener_for(root, Root::dismiss))
        .on_action(window.listener_for(root, Root::move_focus))
        .on_action(window.listener_for(root, Root::navigate))
        .on_action(window.listener_for(root, Root::choose))
        .on_key_down(move |event, window, cx| {
            let action = to.update(cx, |root, cx| root.key_action(event, window, cx));
            if let Some(action) = action {
                dispatch(&to, &*action, window, cx);
            }
        })
}

// A handler that has nothing to do with the key leaves it to what comes after the window (`cx.propagate`): an action is
// taken otherwise.
impl Root {
    /// What `event` asks of the window: nothing while the terminal, the browser's page or the IME has the keys, nor
    /// before the connection but Tab.
    fn key_action(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Box<dyn Action>> {
        let keystroke = &event.keystroke;
        if self.keys_go_out(window, cx) && !keystroke.modifiers.platform {
            return None;
        }
        if self.composing_in_focus(window, cx) {
            return None;
        }
        // The setup takes its keys itself.
        if trial::server_setup_shown(self) || trial::setup_over_asks(self, cx) || trial::gassho_open(self) {
            return None;
        }
        if !matches!(self.screen, Screen::Connected(_)) {
            return (keystroke.key == "tab").then(|| control(keystroke));
        }
        if trial::plugin_dialog_key(self, event, window, cx) {
            return None;
        }
        let typing = APPLE && self.field_in_focus(window, cx).is_some();
        let Some(action) = KeyBindings::of(cx).action(Stage::Window, keystroke, APPLE, typing) else {
            return Some(control(keystroke));
        };
        // The file open over the window takes its keys before the window's, but not before the way back.
        if !action.as_any().is::<Travel>() && self.viewed_file_took(keystroke, window, cx) {
            cx.stop_propagation();
            return None;
        }
        Some(action)
    }

    /// Ctrl+C (⌘C) copies what is picked of the conversation, a card or a file's Markdown, before what has the keys
    /// takes them: the page's selection is the one copied, once its text was pressed. Over them lies the file open in the
    /// Viewer, and what is picked of it alone is copied. The terminal keeps its Ctrl+C, an interrupt, and the
    /// browser's page its own.
    fn copy_picked(&mut self, _: &CopyPicked, window: &mut Window, cx: &mut Context<Self>) {
        let picked = if self.keys_owned(cx) || self.keys_go_out(window, cx) {
            None
        } else if self.viewing_file() {
            trial::picked_of_viewed_file(self, cx)
        } else if trial::file_text_focused(self, window, cx) {
            // The table in the file panel copies the cell picked in it.
            None
        } else {
            let files = &self.dock.read(cx).files;
            // Shown as its text, a notebook has nothing picked that is seen.
            let drawn = || files.view.picked_text(cx).filter(|_| !files.source);
            self.picked_text(cx).or_else(drawn)
        };
        match picked {
            Some(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            None => cx.propagate(),
        }
    }

    fn toggle_sidebar_by_key(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        if self.viewing_file() {
            cx.propagate();
        } else {
            self.toggle_sidebar(cx);
        }
    }

    fn toggle_palette_by_key(&mut self, _: &TogglePalette, window: &mut Window, cx: &mut Context<Self>) {
        // The palette closes with it as it opened: it is the palette's own key.
        if self.palette_open(cx) || !self.keys_owned(cx) {
            self.toggle_palette(window, cx);
        } else {
            cx.propagate();
        }
    }

    fn remove_session_by_key(&mut self, _: &RemoveSession, _: &mut Window, cx: &mut Context<Self>) {
        if !self.keys_owned(cx) && !self.viewing() {
            self.ask_remove_open(cx);
        } else {
            cx.propagate();
        }
    }

    fn save_file_by_key(&mut self, _: &SaveFile, _: &mut Window, cx: &mut Context<Self>) {
        if self.uncovered(cx) && matches!(self.panel, SidePanel::File { .. }) {
            self.save_panel_file(cx);
        } else {
            cx.propagate();
        }
    }

    fn paste_images_by_key(&mut self, _: &PasteImages, _: &mut Window, cx: &mut Context<Self>) {
        let item = (self.uncovered(cx) && self.can_attach_open())
            .then(|| cx.read_from_clipboard())
            .flatten();
        let images = item.map(input::clipboard_images).unwrap_or_default();
        if images.is_empty() {
            cx.propagate();
        } else {
            self.paste_images(images, cx);
        }
    }

    fn travel_by_key(&mut self, Travel(way): &Travel, _: &mut Window, cx: &mut Context<Self>) {
        self.travel_shortcut(*way, cx);
        cx.propagate();
    }

    fn step_worktree_by_key(&mut self, StepWorktree(step): &StepWorktree, _: &mut Window, cx: &mut Context<Self>) {
        if self.viewing_file() || self.keys_owned(cx) {
            cx.propagate();
        } else {
            self.move_worktree(*step, cx);
        }
    }

    /// The keys of the row or heading pressed, as gasho-web's, in the drawer too. The keys of the window go back to the
    /// message box once a row is pressed, and the row stays pressed until the mouse is pressed elsewhere.
    fn step_sorted_by_key(&mut self, StepSorted(step): &StepSorted, _: &mut Window, cx: &mut Context<Self>) {
        let free = !self.viewing_file()
            && !self.palette_open(cx)
            && !self.modal_open(cx)
            && self.menu.is_none()
            && self.popover.is_none()
            && !self.sidebar_view.read(cx).menu_open()
            && !self.accounts_page(cx).open;
        if !(free && self.step_sorted(*step, cx)) {
            cx.propagate();
        }
    }

    fn dismiss(&mut self, Dismiss(keystroke): &Dismiss, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dismissed(keystroke, window, cx) {
            cx.propagate();
        }
    }

    fn move_focus(&mut self, MoveFocus(keystroke): &MoveFocus, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.screen, Screen::Connected(_)) {
            self.tab_auth(keystroke, window, cx);
            cx.propagate();
        } else if !self.focus_moved(keystroke, window, cx) {
            cx.propagate();
        }
    }

    fn navigate(&mut self, Navigate(keystroke): &Navigate, window: &mut Window, cx: &mut Context<Self>) {
        if !self.navigated(keystroke, window, cx) {
            cx.propagate();
        }
    }

    fn choose(&mut self, Choose(keystroke): &Choose, window: &mut Window, cx: &mut Context<Self>) {
        if !self.chosen(keystroke, window, cx) {
            cx.propagate();
        }
    }

    /// Whether the keys go out of the app, but those with ⌘: to the terminal, or to the browser's page.
    pub(super) fn keys_go_out(&self, window: &Window, cx: &App) -> bool {
        self.terminal_focused(window, cx) || trial::page_focused(self, window, cx)
    }

    /// Whether an image or a file is open over the whole window.
    pub(super) fn viewing(&self) -> bool {
        self.detail_ref().is_some_and(|detail| detail.viewing())
    }

    /// Whether a file is open over the whole window.
    fn viewing_file(&self) -> bool {
        self.detail_ref().is_some_and(trial::viewing_file)
    }

    /// The keys of the file open over the whole window, while no field in it has them: whether it took `keystroke`.
    fn viewed_file_took(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.viewing()
            && !self.palette_open(cx)
            && !self.modal_open(cx)
            && self.field_in_focus(window, cx).is_none()
            && trial::viewed_file_key(self, keystroke, window, cx)
    }

    /// Whether neither the palette, a dialog, an image nor a file is over the screen.
    fn uncovered(&self, cx: &App) -> bool {
        !self.viewing() && !self.palette_open(cx) && !self.modal_open(cx)
    }

    /// Closes the topmost of what Esc closes, or does what it does in what has the focus: whether there was any.
    fn dismissed(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // Esc puts the order dragged back, and does nothing else meanwhile, as gasho-web's.
        if self.cancel_sorted(cx)
            || self.cancel_tab_drag(cx)
            || self.cancel_home_tile_drag(cx)
            || self.cancel_sidebar_item_drag(cx)
            || trial::cancel_candidate_drag(self, cx)
            // The card of a number open in a reply closes first, as a popover does.
            || rich_text::close_card(cx)
        {
            return true;
        }
        if self.palette_open(cx) {
            self.close_palette(cx);
            return true;
        }
        if self.menu.is_some() {
            self.close_menu(cx);
            return true;
        }
        // The bubble of a 「i」, over a dialog too, closes before the dialog.
        if info_tip::close(cx) {
            return true;
        }
        if self.dialog_open(cx) {
            // What is open in the settings of a plugin's detail closes before that.
            if !trial::escape_plugin_settings(self, cx) {
                self.close_modal(cx);
            }
            return true;
        }
        if trial::escape_settings_modal(self, window, cx) {
            return true;
        }
        let viewing = !self.modal_open(cx) && self.viewing();
        if viewing {
            if !trial::leave_full_screen(self, cx) {
                self.close_viewed(cx);
            }
            return true;
        }
        if self.accounts_page(cx).open {
            self.close_accounts(cx);
            return true;
        }
        if self.toolbar_key(keystroke, window, cx) {
            return true;
        }
        if trial::escape_header(self, window, cx) {
            return true;
        }
        if self.popover.is_some() {
            self.close_popover(cx);
            return true;
        }
        // The bubble over the conversation closes, and the agent goes on.
        if trial::escape_plugin_views(self, window, cx) {
            return true;
        }
        if self.chat_cancel_rename(cx) {
            return true;
        }
        if self.escape_settings_field(window, cx) || self.leave_notifications(window, cx) {
            return true;
        }
        if self.sidebar_view.read(cx).filter_open {
            self.toggle_filter(cx);
            return true;
        }
        if self.sidebar_view.read(cx).more_open {
            self.close_more(cx);
            return true;
        }
        if self.reactions.more_open {
            self.close_reactions_more(cx);
            return true;
        }
        if !self.sidebar_view.read(cx).selection.is_empty() && self.focus.is_focused(window) {
            self.clear_worktree_selection(cx);
            return true;
        }
        // As on gasho-web's pages: Esc closes the list of the turns, then goes to the latest page.
        if self.paging_escape(window, cx) {
            return true;
        }
        if trial::panel_escape(self, window, cx) {
            return true;
        }
        // gasho-web's `SidePanel` takes the Esc pressed in it, before the card's keys and the window's (`docked`).
        if self.in_docked_panel(window, cx) {
            if !self.cancel_panel_creation(cx) {
                self.close_panel(cx);
            }
            return true;
        }
        let in_prompt = self.in_prompt(self.focus(INPUT, cx).is_focused(window));
        // The button back, pressed to leave, refuses nothing: the card stays, to be answered by its buttons.
        !self.esc_is_back && self.card_answered(keystroke, window, cx) || self.escape_last(in_prompt, cx)
    }

    /// Moves the focus among the controls of the topmost of what is open, or of the screen: whether it did.
    fn focus_moved(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let m = keystroke.modifiers;
        let back = m.shift;
        let alone = !m.control && !m.alt && !m.platform && !m.function;
        if alone
            && (self.tab_held(back, window, cx)
                || trial::tab_plugin_views(self, back, window, cx)
                || (self.sidebar.drawer && trial::tab_item_tiles(self, back, window, cx)))
            || self.tab_dialog(back, window, cx)
            || alone && trial::tab_settings_modal(self, back, window, cx)
            || self.viewed_file_took(keystroke, window, cx)
            // The buttons under the message box and their lists (gasho-web's `ModelPicker`, Radix's menu).
            || self.toolbar_key(keystroke, window, cx)
            || alone && self.tab_session(back, window, cx)
        {
            return true;
        }
        if self.tab_home_tiles(keystroke, window, cx) || self.tab_controls(keystroke, window, cx) {
            self.write_heading_tabbed(window, cx);
            return true;
        }
        alone && trial::tab_item_tiles(self, back, window, cx)
    }

    /// The keys of the menu or the list open over the screen: whether it took `key`.
    fn list_took(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        matches!(key, "up" | "down" | "home" | "end" | "enter" | "space")
            && (self.menu.is_some() && self.menu_key(key, window, cx)
                || self.sidebar_view.read(cx).filter_open && self.filter_key(key, window, cx)
                || self.sidebar_view.read(cx).more_open && self.more_key(key, window, cx)
                || self.reactions.more_open && self.reactions_more_key(key, cx)
                || trial::model_picker_key(self, key, window, cx))
    }

    /// Moves in the topmost of what is open, or over the pages: whether it did.
    fn navigated(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let key = keystroke.key.as_str();
        let m = keystroke.modifiers;
        let alone = !m.modified();
        if alone && self.list_took(key, window, cx) {
            return true;
        }
        // Before the images: a table takes ← and → too.
        if self.viewed_file_took(keystroke, window, cx) {
            return true;
        }
        let aside = matches!(key, "left" | "right").then(|| reading::step(key));
        let uncovered = !self.palette_open(cx) && !self.modal_open(cx);
        if let Some(step) = aside.filter(|_| uncovered) {
            if self.viewing() {
                self.step_viewer(step, cx);
                return true;
            }
            // As on gasho-web, the preview of an image of the file panel goes on to the other images of its folder.
            if alone && self.panel_image_focused(window, cx) && self.panel_image_has_others(cx) {
                self.step_panel_image(step, cx);
                return true;
            }
        }
        if self.toolbar_key(keystroke, window, cx) {
            return true;
        }
        let in_popover = match self.popover {
            Some(Popover::SentPrompts) => alone && aside.is_none() && self.sent_prompts_key(key, cx),
            Some(Popover::EffortSlider) => {
                !m.control && !m.alt && !m.platform && self.effort_slider_key(key, m.shift, cx)
            }
            _ => false,
        };
        if in_popover {
            return true;
        }
        match (key, aside) {
            ("up" | "down", _) if alone && self.palette_open(cx) => {
                self.step_palette(if key == "up" { Key::Up } else { Key::Down }, cx);
                true
            }
            // Not in a dialog or a menu over the screen (gasho-web's `overScreen`).
            (_, Some(step)) => alone && !self.keys_owned(cx) && self.flip_page(step, window, cx),
            _ => false,
        }
    }

    /// Picks in the topmost of what is open, or answers the card: whether it did.
    fn chosen(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let key = keystroke.key.as_str();
        let alone = !keystroke.modifiers.modified();
        alone && self.list_took(key, window, cx)
            || self.viewed_file_took(keystroke, window, cx)
            || self.toolbar_key(keystroke, window, cx)
            || alone
                && self.popover == Some(Popover::SentPrompts)
                && matches!(key, "enter" | "space")
                && self.sent_prompts_key(key, cx)
            || matches!(key, "1" | "2" | "3") && self.card_answered(keystroke, window, cx)
    }

    /// The card over the pages' message box answers with keys, while no field has them: whether `keystroke` was one.
    fn card_answered(&mut self, keystroke: &Keystroke, window: &Window, cx: &mut Context<Self>) -> bool {
        !keystroke.modifiers.modified()
            && self.uncovered(cx)
            && !self.panel_alone()
            && self.card_key(&keystroke.key, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(key: &'static str, apple: bool, typing: bool) -> Option<&'static str> {
        KeyBindings::default()
            .action(Stage::Window, &Keystroke::parse(key).unwrap(), apple, typing)
            .map(|action| action.name())
    }

    // By the platform's modifier, but Ctrl with a letter in a Mac's field, which moves the cursor there.
    #[test]
    fn a_shortcut_is_its_action_and_no_other_key_is() {
        for (key, action) in [
            ("b", "gasho::ToggleSidebar"),
            ("k", "gasho::TogglePalette"),
            ("s", "gasho::SaveFile"),
            ("v", "gasho::PasteImages"),
            ("alt-w", "gasho::RemoveSession"),
            ("alt-up", "gasho::StepWorktree"),
        ] {
            let with = |held: &str| -> &'static str { format!("{held}-{key}").leak() };
            assert_eq!(named(with("ctrl"), false, true), Some(action), "{key}");
            assert_eq!(named(with("cmd"), true, true), Some(action), "{key} on a Mac");
            assert_eq!(
                named(with("ctrl"), true, false),
                Some(action),
                "{key} on a Mac, out of a field"
            );
            assert_eq!(named(with("ctrl"), true, true), None, "{key} in a Mac's field");
            assert_eq!(named(with("ctrl-shift"), false, false), None, "{key}");
        }
        assert_eq!(named("alt-down", false, true), Some("gasho::StepSorted"));
        for key in ["b", "escape", "tab", "up", "ctrl-c", "ctrl-left", "shift-alt-up"] {
            assert_eq!(named(key, false, false), None, "{key}");
        }
    }

    #[test]
    fn a_key_of_what_is_open_or_focused_is_the_action_it_asks_for() {
        for (key, action) in [
            ("escape", "gasho::Dismiss"),
            ("ctrl-escape", "gasho::Dismiss"),
            ("shift-tab", "gasho::MoveFocus"),
            ("pagedown", "gasho::Navigate"),
            ("shift-left", "gasho::Navigate"),
            ("enter", "gasho::Choose"),
            ("1", "gasho::Choose"),
            ("q", "gasho::Choose"),
        ] {
            assert_eq!(control(&Keystroke::parse(key).unwrap()).name(), action, "{key}");
        }
    }
}

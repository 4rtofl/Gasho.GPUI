// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of the message box's toolbar, as gasho-web's take them: the buttons of the files, the model and the effort
//! level are reached with Tab from the box (`focusRing`, Radix's trigger), and each list is worked with the keys.
//!
//! - The model button opens its list with ↑↓ as well as Enter and Space. In the list (`ModelPicker`'s `onListKey`),
//!   ↑↓ go round, Home and End go to the ends, Enter and Space pick, Esc closes it back to the button, Tab closes it and
//!   goes on, and letters typed within 600ms find a model by the start of its name.
//! - The effort button opens its menu with Enter, Space and ↓, on its first item (Radix's `DropdownMenu`). In the menu,
//!   ↑↓ stop at the ends, Home and End go to them, Enter and Space pick a level (closing it) or turn ultracode on or off
//!   (keeping it open), Esc closes it back to the button, Tab does nothing, and letters typed within a second find an
//!   item by the start of its name.
//! - The button of the tools (gasho-web's `ToolsPicker`) opens its menu as the effort button does. In the menu, the
//!   keys are the effort menu's, but Enter and Space turn the tool lit on or off, keeping the menu open.
//! - The "＋" button in the attach button's place (gasho-web's `PlusMenu`, [`super::plus_menu`]) opens its menu as the
//!   model button does, on its first item; in the menu, the keys are the model list's without the letters.
//!
//! Opened with the pointer, the model list lights the model picked, and the effort menu nothing; the pointer lights the
//! row it comes onto, the model list's staying lit once it leaves.

use std::time::Duration;

use gasho_gpui::session_ui_state::{MessageBoxInput, MessageBoxUiState};
use gpui::{App, FocusHandle, Keystroke, ScrollHandle, Window};
use web_time::Instant;

use super::dialogs::Dialog;
use super::focus_ring::focus_by_last_input;
use super::pickers::{BACK, MORE, Pick, Pickers, Tool};
use super::reading;
use super::{History, INPUT, Popover, Root, Screen, trial};

/// The buttons of the toolbar that take the focus.
pub(super) struct ToolbarFocus {
    pub(super) attach: FocusHandle,
    pub(super) model: FocusHandle,
    pub(super) effort: FocusHandle,
    pub(super) tools: FocusHandle,
    /// The background tasks' button (gasho-web's `BackgroundToggle`).
    pub(super) background: FocusHandle,
    /// The send button, and the stop button it turns into.
    pub(super) send: FocusHandle,
}

impl ToolbarFocus {
    /// Tab comes to each of them while it can be pressed, as to a browser's `button`.
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            attach: cx.focus_handle().tab_stop(true),
            model: cx.focus_handle().tab_stop(true),
            effort: cx.focus_handle().tab_stop(true),
            tools: cx.focus_handle().tab_stop(true),
            background: cx.focus_handle().tab_stop(true),
            send: cx.focus_handle().tab_stop(true),
        }
    }

    /// One of the buttons has the focus.
    pub(super) fn has(&self, window: &Window) -> bool {
        [
            &self.attach,
            &self.model,
            &self.effort,
            &self.tools,
            &self.background,
            &self.send,
        ]
        .into_iter()
        .any(|focus| focus.is_focused(window))
    }
}

impl Root {
    /// Nothing in the window has the focus, as what had it is no longer drawn: a button under the message box or around
    /// the conversation, or one of the page shown, that can no longer be pressed, or is gone, gives it up as a browser's
    /// `button` does (its focus fixup rule), and the screen's first field takes the keys, as with nothing focused. Else
    /// the keys would come to the button once it is back: Enter to the stop button that the send button turns into as it
    /// sends.
    pub(super) fn focus_lost(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        // What is around it takes the keys as a control in it goes, as Radix's popover does: a conversation of the list
        // while one opens again. The panel does as a folder opens from its list, whose rows go. So does what is around the
        // buttons that ask whether to remove a chat or a Reaction, as they come and go, and where a logout is asked: Tab
        // goes on from there, as a browser's does from where a button was.
        let history = self.open_history().filter(|history| history.stops.focused(window));
        let around = match history {
            Some(history) => Some(history.stops.get(History::LIST, cx)),
            None => (self.panel_image_of_button(window, cx))
                .or_else(|| (self.dock.read(cx).files.stops.focused(window)).then(|| self.dock.read(cx).focus.clone()))
                .or_else(|| self.around_actions(window, cx))
                .or_else(|| self.accounts_page(cx).around_asked(window, cx))
                // 「入れる」 of a plugin's detail, which its other buttons take the place of once it is added.
                .or_else(|| {
                    let open = matches!(&self.screen, Screen::Connected(live)
                        if matches!(live.dialog(cx), Some(Dialog::PluginDetail(_))));
                    let grid = &self.plugins_page(cx).grid;
                    (open && grid.stops.focused(window))
                        .then(|| grid.detail_focus.clone())
                        .flatten()
                }),
        };
        if let Some(around) = around.filter(|around| self.focus.contains(around, window)) {
            window.focus(&around, cx);
            window.on_next_frame(|window, _| window.refresh());
            return;
        }
        if trial::plugin_view_focus_lost(self, window, cx) {
            return;
        }
        let of_session = matches!(&self.screen, Screen::Connected(live) if live.detail.as_ref().is_some_and(|detail| {
            detail.over.focused(window)
                || detail.viewer_stops.focused(window)
                || (live.shown_turns().is_some() && detail.stops.focused(window))
        }));
        if of_session
            || self.details().any(|detail| trial::diagram_had_keys(detail, window))
            || history.is_some()
            || self.composer.read(cx).toolbar_focus.has(window)
            || self.sidebar_view.read(cx).stops.focused(window)
            || self.tabs(cx).stops.focused(window)
            || self.dock.read(cx).files.stops.focused(window)
            || self.chat_stops(cx).is_some_and(|chat| chat.focused(window))
            || (self.reactions_open() && self.automations.read(cx).page.stops.focused(window))
            || (trial::settings_modal_open(self) && self.settings_page(cx).focused(window))
        {
            window.blur(cx);
            // gpui draws nothing anew for what its focus-lost listeners do: the field takes the keys on the next frame.
            window.on_next_frame(|window, _| window.refresh());
        }
    }
}

/// A button of the toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Attach,
    Model,
    Effort,
    Tools,
    Background,
    Send,
}

/// The row of the open model list or effort menu that the keys or the pointer light, and the letters typed in it.
#[derive(Default)]
pub(super) struct ListKeys {
    pub(super) active: Option<usize>,
    /// How far the open list is scrolled.
    pub(super) scroll: ScrollHandle,
    typed: String,
    typed_at: Option<Instant>,
}

impl ListKeys {
    /// Opened with the row `active` lit.
    fn open(&mut self, active: Option<usize>) {
        *self = Self {
            active,
            ..Self::default()
        };
    }

    /// The first of `names` that starts with what was typed, `key` after it while within `wait` of the last letter.
    fn typeahead<'a>(&mut self, key: &str, names: impl Iterator<Item = &'a str>, wait: Duration) -> Option<usize> {
        let now = Instant::now();
        if self.typed_at.is_none_or(|at| now.duration_since(at) > wait) {
            self.typed.clear();
        }
        self.typed.push_str(&key.to_lowercase());
        self.typed_at = Some(now);
        let typed = self.typed.clone();
        names
            .into_iter()
            .position(|name| name.to_lowercase().starts_with(&typed))
    }
}

/// How long the model list waits for the next letter (`setTimeout(…, 600)`).
const MODEL_TYPEAHEAD: Duration = Duration::from_millis(600);
/// How long Radix's menu waits for it.
const MENU_TYPEAHEAD: Duration = Duration::from_millis(1000);

/// One letter or other character typed, not a key with a name.
fn typed(keystroke: &Keystroke) -> Option<&str> {
    let key = keystroke.key.as_str();
    (key.chars().count() == 1).then_some(key)
}

impl Root {
    /// The model and effort buttons of the open session's message box, as drawn.
    pub(super) fn box_pickers(&self) -> Option<Pickers> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, session) = live.open_session()?;
        let detail = live.detail.as_ref()?;
        let tools = gasho_gpui::trial::PROMPT_TOOLS;
        let catalog = super::pickers::catalog_of(machine, session);
        let cvp = gasho_gpui::trial::CVP_MODEL_LABEL;
        super::composer::Buttons::of(machine, session, detail, tools, cvp, catalog).pickers()
    }

    /// The buttons of the toolbar that the focus can come to, in their order: those drawn and not disabled.
    pub(super) fn toolbar_stops(&self, cx: &App) -> Vec<Stop> {
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), live.detail.as_ref()) else {
            return Vec::new();
        };
        // The screens that draw the conversation in pages give their box the pages' query: all but Just Chat's.
        let offers = super::composer::offers_background(live, live.shown_turns().is_some());
        let shown = MessageBoxUiState::new(&MessageBoxInput {
            machine,
            session,
            text: self.message_box(cx).read(cx).text(),
            attachments: detail.attachments.len(),
            narrow: self.sidebar.narrow,
            scheduled: super::trial::sends_later(detail),
            offers_background: offers,
            subtasks: super::trial::subtasks_at_work(live),
        });
        let mut stops = Vec::new();
        // The "＋" button in the attach button's place can be pressed while the attach item in it cannot.
        let plus = !self.plus_items().is_empty();
        if shown.enabled && (plus || shown.can_attach) {
            stops.push(Stop::Attach);
        }
        if let Some(pickers) = self.box_pickers().filter(|_| shown.enabled) {
            if !pickers.models.is_empty() {
                stops.push(Stop::Model);
            }
            if pickers.efforts.is_some() {
                stops.push(Stop::Effort);
            }
            if pickers.tools.is_some() {
                stops.push(Stop::Tools);
            }
        }
        if shown.background.is_some() {
            stops.push(Stop::Background);
        }
        if shown.send.stop || shown.send.ready {
            stops.push(Stop::Send);
        }
        stops
    }

    pub(super) fn stop_focus(&self, stop: Stop, cx: &App) -> FocusHandle {
        let toolbar = &self.composer.read(cx).toolbar_focus;
        match stop {
            Stop::Attach => &toolbar.attach,
            Stop::Model => &toolbar.model,
            Stop::Effort => &toolbar.effort,
            Stop::Tools => &toolbar.tools,
            Stop::Background => &toolbar.background,
            Stop::Send => &toolbar.send,
        }
        .clone()
    }

    /// Lights the row `row` of the open list, or none.
    pub(super) fn light_list_row(&self, row: Option<usize>, cx: &mut gpui::Context<Self>) {
        self.update_composer(cx, |composer| composer.list_keys.active = row);
        #[cfg(feature = "canary")]
        if self.popover == Some(Popover::PanelGroup) {
            // The header has this list, and not the message box.
            cx.notify();
            return;
        }
        self.composer_shows(cx);
    }

    /// The button of the toolbar that has the focus.
    fn focused_stop(&self, window: &Window, cx: &App) -> Option<Stop> {
        [
            Stop::Attach,
            Stop::Model,
            Stop::Effort,
            Stop::Tools,
            Stop::Background,
            Stop::Send,
        ]
        .into_iter()
        .find(|&stop| self.stop_focus(stop, cx).is_focused(window))
    }

    /// Tab from the message box: to the first button of the toolbar. Whether there was one.
    pub(super) fn tab_into_toolbar(&self, window: &mut Window, cx: &mut App) -> bool {
        let Some(&first) = self.toolbar_stops(cx).first() else {
            return false;
        };
        focus_by_last_input(&self.stop_focus(first, cx), window, cx);
        true
    }

    /// Tab from the button `from`: to the next one, or back to the box before the first; after the last, to where Tab
    /// from the box went before the toolbar took it.
    pub(super) fn tab_from_stop(&mut self, from: Stop, back: bool, window: &mut Window, cx: &mut gpui::Context<Self>) {
        // On the session's screen, on from the button as through the rest of it (an open list has the keys meanwhile).
        focus_by_last_input(&self.stop_focus(from, cx), window, cx);
        if self.tab_session(back, window, cx) {
            return;
        }
        let stops = self.toolbar_stops(cx);
        let at = stops.iter().position(|&s| s == from);
        let next = match (at, back) {
            (Some(0) | None, true) => None,
            (Some(at), true) => stops.get(at - 1).copied(),
            (Some(at), false) => stops.get(at + 1).copied(),
            (None, false) => None,
        };
        match next {
            Some(stop) => focus_by_last_input(&self.stop_focus(stop, cx), window, cx),
            None if back => window.focus(&self.focus(INPUT, cx), cx),
            None => self.tab_past_toolbar(window, cx),
        }
    }

    /// Opens the model list or the effort menu (`by_keys`: on the keys' row), or closes it, giving the list the keys.
    pub(super) fn toggle_list(
        &mut self,
        popover: Popover,
        by_keys: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        self.toggle_popover(popover, cx);
        if self.popover != Some(popover) {
            return;
        }
        if popover == Popover::Model
            && let Some(detail) = self.detail_mut()
        {
            // Opened on the upper rows.
            detail.models_more = false;
        }
        let active = match popover {
            Popover::Model => self
                .box_pickers()
                .map(|p| p.models.iter().position(|m| m.id == p.model).unwrap_or(0)),
            // gasho-web's `PlusMenu` lights its first item however it opens.
            Popover::Plus => Some(0),
            _ => by_keys.then_some(0),
        };
        self.update_composer(cx, |composer| composer.list_keys.open(active));
        window.focus(&self.focus, cx);
    }

    /// The row of the open list that is lit.
    pub(super) fn lit_list_row(&self, cx: &App) -> Option<usize> {
        self.composer.read(cx).list_keys.active
    }

    /// The pointer came onto the row `row` of the open list, or left it.
    pub(super) fn hover_list_row(&mut self, row: usize, on: bool, cx: &mut gpui::Context<Self>) {
        let before = self.lit_list_row(cx);
        let lit = if on {
            Some(row)
        } else if matches!(self.popover, Some(Popover::Effort | Popover::Tools)) && before == Some(row) {
            // Radix's menu lights nothing once the pointer leaves its item; the model list keeps it lit.
            None
        } else {
            before
        };
        if lit != before {
            self.light_list_row(lit, cx);
        }
    }

    /// Picks `pick` in the open list, which closes, the focus going back to its button (`hide()`, Radix's).
    pub(super) fn pick_in_list(
        &mut self,
        pick: super::pickers::Pick,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if matches!(pick, super::pickers::Pick::More(_)) {
            // 「その他のモデル」 and 戻る keep the list open.
            self.pick(pick, false, cx);
            return;
        }
        let button = match self.popover {
            Some(Popover::Effort) => Stop::Effort,
            _ => Stop::Model,
        };
        self.pick(pick, true, cx);
        focus_by_last_input(&self.stop_focus(button, cx), window, cx);
    }

    /// The keys of the toolbar's buttons and of their open lists: whether `keystroke` was one.
    pub(super) fn toolbar_key(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> bool {
        let m = keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function {
            return false;
        }
        let key = keystroke.key.as_str();
        let lit = self.lit_list_row(cx);
        let by_list = match self.popover {
            Some(Popover::Model) => Some(self.model_list_key(key, keystroke, m.shift, window, cx)),
            Some(Popover::Effort) => Some(self.effort_menu_key(key, keystroke, window, cx)),
            Some(Popover::Tools) => Some(self.tools_menu_key(key, keystroke, window, cx)),
            Some(Popover::Plus) => Some(self.plus_menu_key(key, m.shift, window, cx)),
            #[cfg(feature = "canary")]
            Some(Popover::PanelGroup) => Some(self.panel_group_key(key, m.shift, window, cx)),
            _ => None,
        };
        if let Some(taken) = by_list {
            if self.lit_list_row(cx) != lit {
                self.show_lit_row(cx);
            }
            return taken;
        }
        let Some(stop) = self.focused_stop(window, cx) else {
            return false;
        };
        let slider = || self.box_pickers().is_some_and(|p| !p.menu);
        match (stop, key) {
            (_, "tab") => self.tab_from_stop(stop, m.shift, window, cx),
            (Stop::Attach, "enter" | "space" | "up" | "down") if !m.shift && !self.plus_items().is_empty() => {
                self.toggle_list(Popover::Plus, true, window, cx)
            }
            (Stop::Attach, "enter" | "space") if !m.shift => self.pick_attachments(cx),
            (Stop::Model, "enter" | "space" | "up" | "down") if !m.shift => {
                self.toggle_list(Popover::Model, true, window, cx)
            }
            (Stop::Effort, "enter" | "space") if !m.shift && slider() => self.toggle_effort_slider(window, cx),
            (Stop::Effort, "enter" | "space" | "down") if !m.shift && !slider() => {
                self.toggle_list(Popover::Effort, true, window, cx)
            }
            (Stop::Tools, "enter" | "space" | "down") if !m.shift => self.toggle_list(Popover::Tools, true, window, cx),
            _ => return false,
        }
        true
    }

    /// Scrolls the open list to the row that the keys came to.
    fn show_lit_row(&self, cx: &App) {
        let list = &self.composer.read(cx).list_keys;
        let Some(row) = list.active else {
            return;
        };
        // Radix's menus have their title over their rows, which the first row brings with it.
        let titled = matches!(self.popover, Some(Popover::Effort | Popover::Tools));
        let child = if titled && row > 0 { row + 1 } else { row };
        list.scroll.scroll_to_item(child);
    }

    fn model_list_key(
        &mut self,
        key: &str,
        keystroke: &Keystroke,
        shift: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> bool {
        let Some(pickers) = self.box_pickers() else {
            return false;
        };
        let n = pickers.models.len();
        if n == 0 {
            return false;
        }
        let at = self.lit_list_row(cx).unwrap_or(0).min(n - 1);
        let within = pickers.models[0].id == BACK;
        let to = match reading::along(key) {
            dir @ ("down" | "up" | "home" | "end") => {
                match gasho_gpui::selectable_list::step_row(Some(at), n, dir, gasho_gpui::selectable_list::Ends::Wrap) {
                    Some(to) => to,
                    None => return false,
                }
            }
            "right" if pickers.models[at].id == MORE => {
                self.pick_in_list(Pick::More(true), window, cx);
                return true;
            }
            "left" | "escape" if within => {
                self.pick_in_list(Pick::More(false), window, cx);
                return true;
            }
            "enter" | "space" => {
                let pick = pickers.pick_model(&pickers.models[at].id);
                self.pick_in_list(pick, window, cx);
                return true;
            }
            "escape" => {
                self.close_popover(cx);
                focus_by_last_input(&self.stop_focus(Stop::Model, cx), window, cx);
                return true;
            }
            "tab" => {
                self.close_popover(cx);
                self.tab_from_stop(Stop::Model, shift, window, cx);
                return true;
            }
            _ => {
                let Some(letter) = typed(keystroke) else {
                    return false;
                };
                let names = pickers.models.iter().map(|m| m.name.as_str());
                match self.update_composer(cx, |composer| {
                    composer.list_keys.typeahead(letter, names, MODEL_TYPEAHEAD)
                }) {
                    Some(hit) => hit,
                    None => return true,
                }
            }
        };
        self.light_list_row(Some(to), cx);
        true
    }

    fn effort_menu_key(
        &mut self,
        key: &str,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> bool {
        let Some(pickers) = self.box_pickers() else {
            return false;
        };
        let Some(slider) = &pickers.efforts else {
            return false;
        };
        let levels = slider.levels.len();
        let n = levels + usize::from(pickers.ultracode.is_some());
        if n == 0 {
            return false;
        }
        let active = self.lit_list_row(cx).filter(|&a| a < n);
        let to = match key {
            "down" | "up" | "home" | "end" => {
                match gasho_gpui::selectable_list::step_row(active, n, key, gasho_gpui::selectable_list::Ends::Stop) {
                    Some(to) => to,
                    None => return false,
                }
            }
            "enter" | "space" => {
                match active {
                    Some(a) if a < levels => {
                        let pick = pickers.pick_effort(slider.levels[a].id.clone());
                        self.pick_in_list(pick, window, cx);
                    }
                    Some(_) => {
                        let now = pickers.ultracode.is_some_and(|u| u.current);
                        self.toggle_prompt_tool(Tool::Ultracode, now, cx);
                    }
                    None => {}
                }
                return true;
            }
            "escape" => {
                self.close_popover(cx);
                focus_by_last_input(&self.stop_focus(Stop::Effort, cx), window, cx);
                return true;
            }
            // Radix's menu keeps the focus in it.
            "tab" => return true,
            _ => {
                let Some(letter) = typed(keystroke) else {
                    return false;
                };
                let names = slider
                    .levels
                    .iter()
                    .map(|l| l.name.as_str())
                    .chain(pickers.ultracode.map(|_| "Ultracode"));
                match self.update_composer(cx, |composer| {
                    composer.list_keys.typeahead(letter, names, MENU_TYPEAHEAD)
                }) {
                    Some(hit) => hit,
                    None => return true,
                }
            }
        };
        self.light_list_row(Some(to), cx);
        true
    }

    /// The keys of the open menu of the tools: the effort menu's, Enter and Space turning the tool lit on or off.
    fn tools_menu_key(
        &mut self,
        key: &str,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> bool {
        let Some(tools) = self.box_pickers().and_then(|p| p.tools) else {
            return false;
        };
        let rows: Vec<_> = tools.rows().collect();
        let n = rows.len();
        if n == 0 {
            return false;
        }
        let active = self.lit_list_row(cx).filter(|&a| a < n);
        let to = match key {
            "down" | "up" | "home" | "end" => {
                match gasho_gpui::selectable_list::step_row(active, n, key, gasho_gpui::selectable_list::Ends::Stop) {
                    Some(to) => to,
                    None => return false,
                }
            }
            "enter" | "space" => {
                if let Some(&(tool, switch)) = active.and_then(|a| rows.get(a)) {
                    self.toggle_prompt_tool(tool, switch.current, cx);
                }
                return true;
            }
            "escape" => {
                self.close_popover(cx);
                focus_by_last_input(&self.stop_focus(Stop::Tools, cx), window, cx);
                return true;
            }
            "tab" => return true,
            _ => {
                let Some(letter) = typed(keystroke) else {
                    return false;
                };
                let names: Vec<_> = rows.iter().map(|(tool, _)| tool.name()).collect();
                let names = names.iter().map(|name| &**name);
                match self.update_composer(cx, |composer| {
                    composer.list_keys.typeahead(letter, names, MENU_TYPEAHEAD)
                }) {
                    Some(hit) => hit,
                    None => return true,
                }
            }
        };
        self.light_list_row(Some(to), cx);
        true
    }
}

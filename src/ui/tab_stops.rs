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
    AnyElement, App, Context, FocusHandle, InteractiveElement, KeyDownEvent, Keystroke, SharedString,
    StatefulInteractiveElement, Styled, Window, prelude::*,
};

use super::dialogs::Dialog;
use super::focus_ring::FocusRingExt;
use super::{Root, Route, Screen};

/// Enter and Space, as a `button` takes them.
pub(super) const BUTTON_KEYS: &[&str] = &["enter", "space"];
/// Enter, as a link takes it.
pub(super) const LINK_KEYS: &[&str] = &["enter"];

/// The focus of each control of a screen the keys come to, by its id, made as it is first drawn.
#[derive(Default)]
pub(super) struct Stops(RefCell<HashMap<SharedString, FocusHandle>>);

impl Stops {
    /// The focus of the control `id`.
    pub(super) fn get(&self, id: impl Into<SharedString>, cx: &App) -> FocusHandle {
        self.0
            .borrow_mut()
            .entry(id.into())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    /// Whether one of the controls has the focus.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.0.borrow().values().any(|focus| focus.is_focused(window))
    }

    /// The control that has the focus.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn focused_id(&self, window: &Window) -> Option<SharedString> {
        let stops = self.0.borrow();
        stops
            .iter()
            .find(|(_, focus)| focus.is_focused(window))
            .map(|(id, _)| id.clone())
    }
}

/// `f` on the screen, as what a press or a key does.
pub(super) fn act(
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let listener = cx.listener(move |root, _: &(), window, cx| f(root, window, cx));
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
    let control = control.track_focus(focus);
    let control = match act {
        Some(act) => {
            let act = Rc::new(act);
            let by_key = act.clone();
            control.on_click(move |_, window, cx| act(window, cx)).on_key_down(
                move |event: &KeyDownEvent, window, cx| {
                    if !event.is_held
                        && !event.keystroke.modifiers.modified()
                        && keys.contains(&event.keystroke.key.as_str())
                    {
                        by_key(window, cx);
                        cx.stop_propagation();
                    }
                },
            )
        }
        None => control,
    };
    control.focus_ring(Some(focus)).into_any_element()
}

/// `control`, which the keys come to by `focus`, ringed while they brought it there, that acts by its own click: Enter
/// and Space give it the click GPUI gives the element with the focus as they are let go.
pub(super) fn focusable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
) -> AnyElement {
    control.track_focus(focus).focus_ring(Some(focus)).into_any_element()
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
            || !tabs_controls(&live.route)
            || self.modal_open()
            || self.palette.is_some()
            || self.menu.is_some()
            || self.sidebar.drawer
        {
            return false;
        }
        step(m.shift, window, cx);
        super::focus_ring::moved_by_key(window, cx);
        true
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

    /// Takes Tab (Shift+Tab `back`) round the controls of a plugin's detail or of the accounts' list alone, while it
    /// is open over any screen, as gasho-web's dialog and popover hold the focus: true where it did.
    pub(super) fn tab_held(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let detail = matches!(live.dialog, Some(Dialog::PluginDetail(_)))
            .then(|| self.plugins.grid.detail_focus.as_ref())
            .flatten();
        let accounts = self.accounts.open && !self.modal_open();
        if !(accounts || detail.is_some()) || self.palette.is_some() || self.menu.is_some() || self.sidebar.drawer {
            return false;
        }
        round_until(back, window, cx, |window, cx| match detail {
            Some(detail) => detail.contains_focused(window, cx),
            None => self.accounts.has_focus(window, cx),
        });
        super::focus_ring::moved_by_key(window, cx);
        true
    }

    /// Whether the focus is on a control of the accounts' list, a plugin's detail or the screen shown, which the render
    /// leaves where it is: a control that is no longer drawn keeps the focus, so those of a screen left count for none.
    pub(super) fn screen_control_focused(&self, window: &Window, cx: &App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return matches!(self.screen, Screen::Pair | Screen::Retry) && self.auth_stops.focused(window);
        };
        let grid = &self.plugins.grid;
        let plugin_detail = matches!(live.dialog, Some(Dialog::PluginDetail(_)));
        (self.accounts.open && self.accounts.has_focus(window, cx))
            || (plugin_detail
                && grid
                    .detail_focus
                    .as_ref()
                    .is_some_and(|f| f.contains_focused(window, cx)))
            || match live.route {
                Route::Devices => self.devices.stops.focused(window),
                Route::Automations => {
                    self.automations.stops.focused(window) || self.automations.sort_focus.is_focused(window)
                }
                Route::Plugins => {
                    grid.stops.focused(window) || grid.tab_focus.as_ref().is_some_and(|f| f.is_focused(window))
                }
                _ => false,
            }
    }

    /// Moves the focus to the accounts' first control as the list opens, and back to what had it as the list closes
    /// with the focus in it, as gasho-web's popover does (Radix's `onOpenAutoFocus` and `onCloseAutoFocus`).
    pub(super) fn sync_accounts_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.accounts.open && self.accounts.opener.is_none() {
            self.accounts.opener = Some(window.focused(cx).unwrap_or_else(|| self.focus.clone()));
            // Among the controls as the frame being drawn has them.
            let root = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                root.update(cx, |root, cx| root.focus_into_accounts(window, cx)).ok();
            });
        } else if !self.accounts.open
            && let Some(opener) = self.accounts.opener.take()
            && self.accounts.has_focus(window, cx)
        {
            window.focus(&opener, cx);
        }
    }

    fn focus_into_accounts(&self, window: &mut Window, cx: &mut App) {
        if !self.accounts.open || self.accounts.has_focus(window, cx) {
            return;
        }
        let before = window.focused(cx);
        window.blur(cx);
        if !round_until(false, window, cx, |window, cx| self.accounts.has_focus(window, cx))
            && let Some(before) = before
        {
            window.focus(&before, cx);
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
            ("accounts", &self.accounts.stops),
            ("devices", &self.devices.stops),
            ("automations", &self.automations.stops),
            ("plugins", &self.plugins.grid.stops),
            ("settings", &self.settings.stops),
        ];
        for (name, stops) in screens {
            if let Some(id) = stops.focused_id(window) {
                return format!("{name}:{id}");
            }
        }
        if let Some(i) = (0..self.inputs.len()).find(|&i| self.focus(i, cx) == focused) {
            return format!("input {i}");
        }
        if (self.devices.inputs())
            .chain(self.automations.inputs())
            .chain(self.plugins.inputs())
            .any(|field| field.read(cx).focus_handle(cx) == focused)
        {
            return "a screen's search".into();
        }
        if focused == self.focus {
            return "the window's".into();
        }
        format!(
            "other (tab stop {}, route {:?}, drawer {}, modal {})",
            focused.tab_stop,
            live.route,
            self.sidebar.drawer,
            self.modal_open()
        )
    }
}

/// Steps the focus round the controls drawn (back, with `back`) until `held` says it is on one of those it holds, or it
/// is back at the first it went to, where none is: whether it is.
fn round_until(back: bool, window: &mut Window, cx: &mut App, held: impl Fn(&Window, &App) -> bool) -> bool {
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

fn step(back: bool, window: &mut Window, cx: &mut App) {
    if back {
        window.focus_prev(cx);
    } else {
        window.focus_next(cx);
    }
}

/// Whether Tab goes among the controls of the screen at `route`, its fields among them, as a browser's.
pub(super) fn tabs_controls(route: &Route) -> bool {
    matches!(
        route,
        Route::Beta | Route::Settings | Route::Devices | Route::Plugins | Route::Automations
    )
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{Entity, FocusHandle, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, px, size};
    use serde_json::json;

    use super::super::dialogs::Dialog;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{INPUT, Root, Route, Screen};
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
            root.accounts.sync(&live.machines.list, false);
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
    fn round(root: &Entity<Root>, cx: &mut VisualTestContext, stops: impl Fn(&Root) -> &Stops) -> Vec<Option<String>> {
        let mut gone = Vec::new();
        let mut described = vec![cx.update(|window, cx| root.read(cx).focus_described(window, cx))];
        for _ in 0..40 {
            cx.simulate_keystrokes("tab");
            redraw(root, cx);
            let at = cx.update(|window, cx| stops(root.read(cx)).focused_id(window).map(|id| id.to_string()));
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

    fn focus(root: &Entity<Root>, cx: &mut VisualTestContext, stops: impl Fn(&Root) -> &Stops, id: &'static str) {
        let handle: FocusHandle = cx.update(|_, cx| stops(root.read(cx)).get(id, cx));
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
            cx.update(|window, cx| root.read(cx).accounts.has_focus(window, cx)),
            "on the list's first control"
        );
        let gone = round(&root, cx, |root| &root.accounts.stops);
        assert!(gone.iter().all(Option::is_some), "{gone:?}");
        for control in ["m1/codex/home/logout", "m1/codex/work/default", "m1/codex/work/logout"] {
            assert!(has(&gone, control), "{control} in {gone:?}");
        }
        // Back from the first, round to the last.
        focus(&root, cx, |root| &root.accounts.stops, "m1/codex/home/logout");
        let first = gone
            .iter()
            .position(|at| at.as_deref() == Some("m1/codex/home/logout"))
            .unwrap();
        cx.simulate_keystrokes("shift-tab");
        let back = cx.update(|window, cx| root.read(cx).accounts.stops.focused_id(window).map(|id| id.to_string()));
        assert_eq!(back, gone[(first + gone.len() - 1) % gone.len()]);

        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!root.read_with(cx, |root, _| root.accounts.open));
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

    // gasho-web's switches and buttons: Tab comes to each automation's switch, as a browser's.
    #[gpui::test]
    fn tab_goes_through_the_automations_controls(app: &mut TestAppContext) {
        let (root, cx) = window(app, Some(Route::Automations));
        let gone = round(&root, cx, |root| &root.automations.stops);
        assert!(has(&gone, "switch-m1-a1"), "{gone:?}");
    }

    // gasho-web's cards and buttons: Tab goes through the screen's controls, Enter opens the card it is on, and Tab
    // goes round the detail's controls alone, as gasho-web's dialog holds the focus.
    #[gpui::test]
    fn tab_goes_through_the_plugins_and_round_the_detail_alone(app: &mut TestAppContext) {
        let (root, cx) = window(app, Some(Route::Plugins));
        let gone = round(&root, cx, |root| &root.plugins.grid.stops);
        for control in ["update-all", "reload", "card-a", "card-button-a"] {
            assert!(has(&gone, control), "{control} in {gone:?}");
        }
        focus(&root, cx, |root| &root.plugins.grid.stops, "card-a");
        enter(&root, cx);
        assert!(root.read_with(cx, |root, _| {
            matches!(&root.screen, Screen::Connected(live) if matches!(&live.dialog, Some(Dialog::PluginDetail(id)) if id == "a"))
        }));
        let detail = root.read_with(cx, |root, _| root.plugins.grid.detail_focus.clone().unwrap());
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

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The terminal component of built-in plugins, as the `Terminal` of gasho-web's plugin SDK (`plugins/terminal.tsx`):
//! the shell of the session's folder in the side panel, drawn from [`Terminal`]'s screen. Keys go to the shell as they
//! are typed (IME commits through the platform's input handler); those with ⌘ (the platform key) stay the window's.

use crate::ui::theme::{is_light, rgb};
use std::{cell::Cell, cmp::Ordering, ops::Range, rc::Rc, time::Duration};

use gasho_gpui::{
    i18n,
    plugin::{PluginInfo, installed_builtin, usable},
    state::{ClientToHub, not_connected},
    terminal::{Size, Status, Terminal, relays_terminals},
    terminal_controller::{OPEN_TIMEOUT, RequestId, TerminalController},
};
use gpui::{
    AnyElement, App, BorderStyle, Bounds, ClipboardItem, Context, CursorStyle, DispatchPhase, ElementInputHandler,
    Entity, EntityInputHandler, EventEmitter, FocusHandle, FontStyle, FontWeight, Hitbox, HitboxBehavior, KeyDownEvent,
    KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Subscription, Task, TextRun, UTF16Selection, UnderlineStyle, WeakEntity, Window, canvas, div, fill, font, point,
    prelude::*, px, quad, size, transparent_black,
};
use web_time::Instant;

use super::anim::HoverColorsExt;
use super::reading;
use super::terminal_scrollbar::{self as scrollbar, Lines, Scrollbar};
use super::theme::TwText;
use super::{
    Link, Live, Root, Screen, SidePanel,
    builtin_plugins::Plugin,
    dialogs::Menu,
    dock_panel::{DockView, Heading},
    fonts::cjk_in_sans,
    terminals::Own,
    theme::{MONO, NEUTRAL_100, NEUTRAL_400, RADIUS_LG, RADIUS_MD, alpha, border, quiet_button},
    touch, trial,
};

// gasho-web's terminal's colors (`plugins/terminal-view.ts`'s `THEME`): dark, as terminals are, in the light theme too.
const BG: u32 = 0x16171b;
const FG: u32 = 0xe6e6e6;
/// The 16 colors, the bright ones from `brightBlack` on.
const ANSI: [u32; 16] = [
    0x1f2229, 0xf0716b, 0x86d18b, 0xe8c46a, 0x6aa8f0, 0xc792ea, 0x5fd1d8, 0xd4d4d8, 0x6b7280, 0xff8d87, 0xa3e4a7,
    0xf5d78c, 0x8cbcf7, 0xdab2f2, 0x86e1e6, 0xffffff,
];
/// The selected cells: `selectionBackground` at xterm's 0.3 opacity on the background.
const SELECTION: u32 = 0x262a31;
/// The cursor, and the text under it while it shows (`cursor`, `cursorAccent`).
const CURSOR: u32 = 0xe6e6e6;
const CURSOR_ACCENT: u32 = 0x16171b;
/// The size of the text, as on a desktop (`fontSize: desktop ? 13 : 12`).
const FONT_SIZE: Pixels = px(13.);
/// The room around the terminal in its frame (`p-1`), which FitAddon counts in the height and width it fits it to.
const ROOM: f32 = 4.;
/// The frame's least height (`min-h-48`).
const FRAME_MIN_HEIGHT: f32 = 192.;
/// How long the cursor shows, then does not, as it blinks (xterm's `1s step-end` animation).
const BLINK: Duration = Duration::from_millis(500);
/// How often a drag past the screen scrolls it (xterm's `DRAG_SCROLL_INTERVAL`).
const DRAG_SCROLL: Duration = Duration::from_millis(50);
/// The text of the terminal while the connection to gasho-hub comes back.
const RECONNECTING: &str = "files-terminal-reconnecting";
/// On the direct way there is no Gasho server to name.
const RECONNECTING_DIRECTLY: &str = "usage-reconnecting";

/// A terminal on the screen, as a view of its own: the one of a built-in plugin beside the conversation, or one in a
/// plugin's view.
pub(super) struct Panel {
    root: WeakEntity<Root>,
    /// The plugin that opened it.
    plugin: String,
    /// The plugin API of a built-in plugin, as this app draws it; none for one whose view says itself what it shows.
    api: Option<&'static str>,
    /// The working server and the session whose folder it is of; none: the session it is beside.
    session: Option<(String, String)>,
    focus: FocusHandle,
    pub(super) own: Own,
    /// Drawn once: it opens at the size it is drawn at.
    measured: bool,
    /// Reconnected, and the machines and plugins not known again yet.
    awaiting_snapshot: bool,
    /// What the IME is converting, drawn at the cursor.
    composing: String,
    /// Ctrl+C copied what was selected, and is held still: its repeats do not interrupt.
    ctrl_c_copied: bool,
    /// The cursor shows, as it blinks while the terminal has the focus: from when what is drawn changes, half of each
    /// second.
    cursor_on: bool,
    /// Turns [`Panel::cursor_on`] while the terminal has the focus.
    blinking: Option<Task<()>>,
    /// Hear the focus come to the terminal and leave it.
    focus_heard: Vec<Subscription>,
    /// Touched or pressed since it has the focus: a device used by touch has its keyboard up only then.
    touched: bool,
    /// Where the cells were drawn last, for the pointer to tell which it is on.
    geometry: Rc<Cell<Geometry>>,
    /// While text is selected by a drag: where the pointer is, and what scrolls the screen while it is past it.
    drag: Option<(Point<Pixels>, Task<()>)>,
    /// How far a finger has scrolled the rows beyond a whole one, in rows.
    scrolled: f32,
    /// The scrollbar on the right of the rows.
    scrollbar: Scrollbar,
    /// Hides the scrollbar a while after the lines scroll.
    scrollbar_hiding: Option<Task<()>>,
}

/// The shell of a terminal ended by itself.
pub(super) struct ShellEnded;

impl EventEmitter<ShellEnded> for Panel {}

/// Where the cells are drawn.
#[derive(Clone, Copy, Default)]
struct Geometry {
    origin: Point<Pixels>,
    cell: gpui::Size<Pixels>,
}

impl Panel {
    /// A terminal `plugin` opens in the folder of `session`, with the keys while `focus` has them.
    pub(super) fn new(
        (root, controller): (WeakEntity<Root>, &Entity<TerminalController>),
        plugin: String,
        api: Option<&'static str>,
        session: Option<(String, String)>,
        focus: FocusHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        // Its view may go without being closed, as the sign-in ends: the connection, which its shell was open on, went
        // before it.
        cx.on_release(|panel, cx| drop(panel.own.leave(cx))).detach();
        Self {
            root,
            own: Own::new(controller, plugin.clone(), cx),
            plugin,
            api,
            session,
            focus,
            measured: false,
            awaiting_snapshot: false,
            composing: String::new(),
            ctrl_c_copied: false,
            cursor_on: true,
            blinking: None,
            focus_heard: Vec::new(),
            touched: false,
            geometry: Rc::default(),
            drag: None,
            scrolled: 0.,
            scrollbar: Scrollbar::default(),
            scrollbar_hiding: None,
        }
    }

    /// What its screen shows.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn shown(&self, cx: &App) -> String {
        self.own.get(cx).expect("on the screen").screen().contents()
    }

    /// gasho-hub's ID of it, while its shell is open.
    pub(super) fn id<'a>(&self, cx: &'a App) -> Option<&'a str> {
        self.own.get(cx)?.id()
    }

    /// Whether it is to be opened, at the size it was drawn at.
    pub(super) fn waits(&self, cx: &App) -> bool {
        self.measured && (self.own.get(cx)).is_some_and(|terminal| terminal.status == Status::Waiting)
    }

    fn hear_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.focus.clone();
        self.focus_heard = vec![
            cx.on_focus_in(&focus, window, |panel, _, cx| panel.blink(true, cx)),
            // gpui tells these as the window stops being the active one and is again, as a browser tells xterm.
            cx.on_focus_out(&focus, window, |panel, _, _, cx| {
                panel.touched = false;
                panel.ctrl_c_copied = false;
                panel.blink(false, cx);
            }),
        ];
    }

    /// Whether the keys go to it: it has the focus, and nothing is open over the screen.
    fn has_keys(&self, window: &Window, cx: &App) -> bool {
        self.focus.is_focused(window) && (self.root).read_with(cx, |root, cx| !root.covered(cx)).unwrap_or(false)
    }

    /// It took a message of gasho-hub.
    pub(super) fn received(&mut self, shell_ended: bool, cx: &mut Context<Self>) {
        if shell_ended {
            cx.emit(ShellEnded);
        }
        cx.notify();
        self.blink_again(cx);
    }

    /// Asked for as `request`: it fails once no answer comes for a while.
    pub(super) fn asked(&self, request: RequestId, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(OPEN_TIMEOUT).await;
            this.update(cx, |panel, cx| {
                if panel.own.timed_out(&request, cx) {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The connection to gasho-hub went away.
    pub(super) fn disconnected(&mut self, cx: &mut Context<Self>) {
        self.awaiting_snapshot = true;
        self.composing.clear();
        cx.notify();
    }

    /// The machines and plugins are known again.
    pub(super) fn known_again(&mut self, cx: &mut Context<Self>) {
        self.awaiting_snapshot = false;
        cx.notify();
    }

    fn send(&self, messages: &[ClientToHub], cx: &App) {
        (self.root)
            .read_with(cx, |root, _| {
                for message in messages {
                    if root.send_terminal(message).is_err() {
                        break;
                    }
                }
            })
            .ok();
    }

    /// Opens it, should it wait to be, once what goes on now is done.
    fn sync(&self, cx: &mut Context<Self>) {
        let (root, panel) = (self.root.clone(), cx.entity());
        cx.defer(move |cx| {
            root.update(cx, |root, cx| root.open_waiting(&panel, cx)).ok();
        });
    }

    /// The cursor blinks from now, shown first, while the terminal has the focus (`on`); not while it has not.
    fn blink(&mut self, on: bool, cx: &mut Context<Self>) {
        self.cursor_on = true;
        self.blinking = on.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(BLINK).await;
                    let turned = this.update(cx, |panel, cx| {
                        panel.cursor_on = !panel.cursor_on;
                        cx.notify();
                    });
                    if turned.is_err() {
                        break;
                    }
                }
            })
        });
        cx.notify();
    }

    /// The cursor blinks again from now, as xterm's starts again as its row is drawn again.
    fn blink_again(&mut self, cx: &mut Context<Self>) {
        if self.blinking.is_some() {
            self.blink(true, cx);
        }
    }

    fn resized(&mut self, size: Size, cx: &mut Context<Self>) {
        self.measured = true;
        if let Some(message) = (self.own.change(cx, |terminal| terminal.resize(size))).flatten() {
            self.send(&[message], cx);
            cx.notify();
        }
        self.sync(cx);
    }

    fn input(&mut self, data: &str, cx: &mut Context<Self>) {
        let typed = self.own.change(cx, |terminal| {
            terminal.scroll(-isize::MAX);
            terminal.type_keys(data)
        });
        self.send(&typed.unwrap_or_default(), cx);
        cx.notify();
        self.blink_again(cx);
    }

    /// The button pressed on the terminal: a selection starts there (one is taken there with ⇧), and goes as the pointer
    /// is dragged.
    fn press(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let at = self.geometry.get();
        self.own.change(cx, |terminal| {
            let (row, col, _) = spot(event.position, at, terminal.screen());
            if event.modifiers.shift {
                terminal.extend_selection(row, col);
            } else {
                terminal.select(row, col, event.click_count);
            }
        });
        let scrolling = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(DRAG_SCROLL).await;
                if this.update(cx, |panel, cx| panel.drag_scroll(cx)).is_err() {
                    break;
                }
            }
        });
        self.drag = Some((event.position, scrolling));
        cx.notify();
    }

    fn drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some((pointer, _)) = &mut self.drag else { return };
        *pointer = position;
        let at = self.geometry.get();
        self.own.change(cx, |terminal| {
            let (row, col, beyond) = spot(position, at, terminal.screen());
            terminal.drag_selection(row, col, beyond);
        });
        cx.notify();
    }

    fn drag_scroll(&mut self, cx: &mut Context<Self>) {
        let Some((pointer, _)) = self.drag else { return };
        let at = self.geometry.get();
        let scrolled = self.own.change(cx, |terminal| {
            let height = at.cell.height * f32::from(terminal.screen().size().0.get());
            let rows = drag_scroll_rows(f32::from(pointer.y - at.origin.y), f32::from(height));
            terminal.drag_scroll(rows);
            rows != 0
        });
        if scrolled == Some(true) {
            cx.notify();
        }
    }

    /// The button let go of: on Linux, what it selected is the primary selection, as gasho-web's terminal puts it
    /// there.
    fn release(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_none() {
            return;
        }
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        if let Some(text) = (self.own.change(cx, Terminal::selected_text)).flatten() {
            cx.write_to_primary(ClipboardItem::new_string(text));
        }
        #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
        let _ = cx;
    }

    /// The lines as drawn scrolled or changed: the scrollbar shows, and goes a while after unless the pointer is over
    /// them.
    fn scrolled(&mut self, lines: Lines, cx: &mut Context<Self>) {
        let shown = self.scrollbar.shows();
        if self.scrollbar.scrolled(lines, cx.background_executor().now()) {
            self.scrollbar_hiding = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(scrollbar::HIDE_AFTER).await;
                this.update(cx, |panel, cx| {
                    panel.on_scrollbar(cx, |bar, now| {
                        bar.hide(now);
                        None
                    });
                })
                .ok();
            }));
        }
        // What was drawn has these lines already: it is drawn again only for the bar to come in or go.
        if self.scrollbar.shows() != shown {
            cx.notify();
        }
    }

    /// `act` done to the scrollbar now: the lines scroll to the row it gives (`ydisp`).
    fn on_scrollbar(&mut self, cx: &mut Context<Self>, act: impl FnOnce(&mut Scrollbar, Instant) -> Option<usize>) {
        if let Some(above) = act(&mut self.scrollbar, cx.background_executor().now()) {
            self.own.change(cx, |terminal| {
                let screen = terminal.screen();
                let back = screen.scrollback_len().saturating_sub(above);
                let rows = back as isize - screen.scrollback() as isize;
                terminal.scroll(rows);
            });
        }
        cx.notify();
    }

    pub(super) fn has_selection(&self, cx: &App) -> bool {
        self.own.get(cx).is_some_and(Terminal::has_selection)
    }

    /// Puts what is selected in the clipboard, and leaves it selected: whether anything was.
    pub(super) fn copy_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(text) = (self.own.change(cx, Terminal::selected_text)).flatten() else {
            return false;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        true
    }

    /// Text pasted: as the shell takes it, and in brackets when it asked for them (`bracketedPasteMode`). What the IME
    /// was converting goes.
    fn paste(&mut self, text: &str, cx: &mut Context<Self>) {
        self.composing.clear();
        let text = text.replace('\x1b', "").replace("\r\n", "\r").replace('\n', "\r");
        let text = if (self.own.get(cx)).is_some_and(|terminal| terminal.screen().bracketed_paste()) {
            format!("\x1b[200~{text}\x1b[201~")
        } else {
            text
        };
        self.input(&text, cx);
    }

    /// Pastes `text`, read for the shell gasho-hub knows as `expected_id`, unless another is open by now, or none.
    pub(super) fn paste_if_id(&mut self, expected_id: &str, text: &str, cx: &mut Context<Self>) {
        if self.id(cx) == Some(expected_id) {
            self.paste(text, cx);
        }
    }

    #[cfg(not(target_family = "wasm"))]
    fn paste_from_clipboard(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.paste(&text, cx);
        }
    }

    /// Pastes the clipboard once the browser has read it: it is asked as the key is pressed, for it to let it be read.
    #[cfg(target_family = "wasm")]
    fn paste_as_read(&self, cx: &mut Context<Self>) {
        let Some(id) = self.id(cx).map(str::to_owned) else {
            return;
        };
        let read = cx.read_from_clipboard_async();
        cx.spawn(async move |this, cx| {
            // Refused, the browser has said so itself.
            if let Ok(Some(item)) = read.await
                && let Some(text) = item.text()
            {
                this.update(cx, |panel, cx| panel.paste_if_id(&id, &text, cx)).ok();
            }
        })
        .detach();
    }

    /// The menu of a right click at `at`. What is selected stays.
    fn open_context_menu(&self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let menu = Menu::Terminal {
            panel: cx.weak_entity(),
            can_copy: self.has_selection(cx),
            paste_id: self.id(cx).map(str::to_owned),
        };
        let focus = self.focus.clone();
        (self.root)
            .update(cx, |root, cx| root.open_terminal_menu(menu, focus, at, window, cx))
            .ok();
    }

    /// The C of the Ctrl+C that copied is let go of, before Ctrl or after it: the next one is a press of its own.
    fn key_up(&mut self, event: &KeyUpEvent, _: &mut Window, _: &mut Context<Self>) {
        if event.keystroke.key == "c" {
            self.ctrl_c_copied = false;
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_keys(window, cx) {
            return;
        }
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        let mac = cx.platform_info().is_mac();
        let only = |shift: bool, control: bool| {
            modifiers.shift == shift
                && modifiers.control == control
                && !modifiers.alt
                && !modifiers.platform
                && !modifiers.function
        };
        // Elsewhere than on a Mac, Ctrl+C copies what is selected, which goes, and interrupts once nothing is.
        if !mac && key.key == "c" && only(false, true) {
            if self.composing.is_empty() && self.copy_selection(cx) {
                self.own.change(cx, Terminal::clear_selection);
                self.ctrl_c_copied = true;
                cx.notify();
                cx.stop_propagation();
                return;
            }
            // Held still. X11 does not say so of a key (`is_held`): it is until it is let go of.
            if self.ctrl_c_copied {
                cx.stop_propagation();
                return;
            }
        } else {
            self.ctrl_c_copied = false;
        }
        let command = mac && modifiers.platform && !modifiers.alt && !modifiers.control;
        // ⌘C on a Mac, Ctrl+Shift+C elsewhere, Ctrl+Insert, which the browser copies gasho-web's terminal's selection on,
        // and the key of a keyboard that has one (`XF86Copy`): what is selected stays.
        let copy = (key.key == "c" && (command || !mac && only(true, true)))
            || (key.key == "insert" && only(false, true))
            || (key.key == "copy" && !modifiers.modified());
        // ⌘V on a Mac, where Ctrl+V is the shell's, Ctrl+V and Ctrl+Shift+V elsewhere, Shift+Insert and `XF86Paste`.
        let paste = (key.key == "v" && (command || !mac && (only(false, true) || only(true, true))))
            || (key.key == "insert" && only(true, false))
            || (key.key == "paste" && !modifiers.modified());
        if copy {
            self.copy_selection(cx);
            cx.stop_propagation();
        } else if paste {
            #[cfg(not(target_family = "wasm"))]
            {
                self.paste_from_clipboard(cx);
                cx.stop_propagation();
            }
            // The browser gives what it pastes on the others itself ([`EntityInputHandler::paste`]), unless they are taken
            // from it here. It does not while the IME converts: gpui keeps the key from it then.
            #[cfg(target_family = "wasm")]
            if key.key == "paste" || !self.composing.is_empty() {
                self.paste_as_read(cx);
                cx.stop_propagation();
            }
        } else if !modifiers.platform && self.composing.is_empty() {
            let application_cursor = (self.own.get(cx)).is_some_and(|terminal| terminal.screen().application_cursor());
            if let Some(data) = key_sequence(key, application_cursor, cx.platform_info().os) {
                self.input(&data, cx);
            } else if key.key_char.is_some() {
                // GPUI's platform input handler delivers printable text and IME commits.
                return;
            }
            cx.stop_propagation();
        }
    }
}

/// Whether gasho-hub has the plugin, usable or not: when it cannot open a terminal, its component says why.
pub(super) fn added(plugin: &dyn Plugin, plugins: &[PluginInfo]) -> bool {
    plugins.iter().any(|p| p.id == plugin.id())
}

impl Root {
    pub(super) fn open_terminal(&mut self, plugin: &'static dyn Plugin, window: &mut Window, cx: &mut Context<Self>) {
        if self.panel_session().is_none() {
            return;
        }
        let dock = self.dock.read(cx);
        let focus = dock.terminal_focus.clone();
        if (dock.terminal.as_ref()).is_none_or(|panel| panel.read(cx).plugin != plugin.id()) {
            self.close_panel(cx);
            let of = (cx.weak_entity(), &self.terminal_controller);
            let terminal = cx.new(|cx| {
                let mut panel = Panel::new(of, plugin.id().into(), Some(plugin.api()), None, focus.clone(), cx);
                panel.hear_focus(window, cx);
                panel
            });
            self.dock.update(cx, |dock, _| dock.terminal = Some(terminal));
            self.open_panel(SidePanel::Terminal, cx);
        }
        window.focus(&focus, cx);
    }

    /// The working server and the session whose folder the terminal `panel` is of.
    pub(super) fn terminal_session<'a>(&'a self, panel: &'a Panel) -> Option<(&'a str, &'a str)> {
        match &panel.session {
            Some((machine, session)) => Some((machine, session)),
            None => self.panel_session(),
        }
    }

    /// The connection is coming back, and the terminal with it: what is said of that.
    fn terminal_reconnecting(&self, panel: &Panel) -> Option<&'static str> {
        let (online, direct) = match &self.screen {
            Screen::Connected(live) => (matches!(live.link, Link::Online), live.direct),
            _ => (true, false),
        };
        let said = if direct { RECONNECTING_DIRECTLY } else { RECONNECTING };
        (!online || panel.awaiting_snapshot).then_some(said)
    }

    pub(super) fn terminal_problem(&self, panel: &Panel) -> Option<String> {
        let Screen::Connected(live) = &self.screen else {
            return Some(not_connected().into());
        };
        if let Some(reconnecting) = self.terminal_reconnecting(panel) {
            return Some(i18n::text(reconnecting).into());
        }
        // On the direct way there is no plugin to have the permission.
        if !live.direct
            && let Some(problem) = plugin_problem(live, panel)
        {
            return Some(problem);
        }
        let (machine, session) = self.terminal_session(panel)?;
        let Some(machine) = live.machines.list.iter().find(|m| m.id == machine) else {
            return Some(i18n::text("files-terminal-server-unknown").into());
        };
        if !machine.connected {
            return Some(i18n::text("common-working-server-offline").into());
        }
        if !machine.can_terminal {
            return Some(i18n::text("files-terminal-daemon-old").into());
        }
        if !machine.sessions.iter().any(|s| s.session_id == session) {
            return Some(i18n::text("files-terminal-no-session").into());
        }
        None
    }

    /// Whether something open over the screen has the keys: the palette, a dialog, a menu, an image. A menu has them from
    /// when it opens, before it takes the focus ([`Self::sync_menu_focus`]).
    pub(super) fn covered(&self, cx: &App) -> bool {
        self.palette_open(cx)
            || self.modal_open(cx)
            || self.menu.is_some()
            || self.detail_ref().is_some_and(|detail| detail.viewing())
    }

    /// Whether the keys go to a terminal.
    pub(super) fn terminal_focused(&self, window: &Window, cx: &App) -> bool {
        let dock = self.dock.read(cx);
        let beside = dock.terminal.as_ref().map(|_| &dock.terminal_focus);
        let of_views = trial::plugin_terminals(self).map(|(_, focus)| focus);
        beside.into_iter().chain(of_views).any(|focus| focus.is_focused(window)) && !self.covered(cx)
    }
}

/// Why the plugin the terminal `panel` is of cannot open it.
fn plugin_problem(live: &Live, panel: &Panel) -> Option<String> {
    let hub_supports_terminal = live
        .machines
        .server
        .as_ref()
        .and_then(|server| server.plugin_api.as_deref())
        .is_some_and(relays_terminals);
    if !hub_supports_terminal {
        return Some(i18n::text("files-terminal-hub-old").into());
    }
    let info = match panel.api {
        Some(api) => installed_builtin(&live.machines.plugins, &panel.plugin, api),
        None => usable(&live.machines.plugins, &panel.plugin),
    };
    let info = match info {
        Ok(info) => info,
        Err(error) => return Some(error.into()),
    };
    if !info.manifest.asks().iter().any(|permission| permission == "terminal") {
        return Some(i18n::text_with(
            "files-terminal-not-permitted",
            [("plugin", info.name().into())],
        ));
    }
    None
}

/// The button that ends the shell, while one is open.
fn end_button(open: bool, cx: &Context<Root>) -> Option<impl IntoElement + use<>> {
    open.then(|| {
        quiet_button("terminal-end", i18n::text("files-terminal-end"), true)
            .debug_selector(|| "terminal-end".into())
            .on_click(cx.listener(|root, _, _, cx| {
                if let Some(terminal) = (root.dock.read(cx).terminal.as_ref()).and_then(|panel| panel.read(cx).id(cx)) {
                    root.send_terminal(&ClientToHub::TerminalEnd {
                        terminal: terminal.into(),
                    })
                    .ok();
                }
            }))
    })
}

/// The panel's title, and the button that ends the shell.
pub(super) fn heading(view: &DockView, cx: &Context<Root>) -> Heading {
    let open = (view.terminal.as_ref()).is_some_and(|panel| panel.read(cx).id(cx).is_some());
    Heading {
        title: i18n::text("files-terminal-title").into(),
        subtitle: None,
        actions: end_button(open, cx)
            .map(IntoElement::into_any_element)
            .into_iter()
            .collect(),
        own: None,
    }
}

/// `alone`: it takes the conversation's place (a narrow window), whose top bar has its heading.
pub(super) fn render(view: &DockView, alone: bool, cx: &Context<Root>) -> AnyElement {
    let Some(panel) = &view.terminal else {
        return div().into_any_element();
    };
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .h_full()
        .when(!alone, |b| b.child(heading(view, cx).beside(cx)))
        // The panel's body (`px-4 py-4`).
        .child(div().flex().flex_col().flex_1().min_h_0().p_4().child(panel.clone()))
        .into_any_element()
}

/// The colors of what is said over the terminal: of how its shell ended, and of its opening.
/// In Light, whose grays are for a pale ground, they are Gasho's own.
fn over_colors() -> (gpui::Rgba, gpui::Rgba) {
    if is_light() {
        (rgb(0xf5f5f5), rgb(0xa1a1a1))
    } else {
        (NEUTRAL_100(), NEUTRAL_400())
    }
}

/// The terminal in its frame, as gasho-web's `Terminal`: a problem hides the terminal and says why; the shell's end, or
/// the connection coming back, is said over its bottom, and while it opens, so is that.
impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.focus_heard.is_empty() {
            self.hear_focus(window, cx);
        }
        let (reconnecting, problem) = (self.root)
            .read_with(cx, |root, _| {
                let reconnecting = root.terminal_reconnecting(self);
                let problem = reconnecting.is_none().then(|| root.terminal_problem(self)).flatten();
                (reconnecting, problem)
            })
            .unwrap_or_default();
        let status = self.own.get(cx).map(|terminal| &terminal.status);
        let ended = problem.is_none() && matches!(status, Some(Status::Failed(_) | Status::Exited(_)));
        let message = problem.clone().or_else(|| match status {
            Some(Status::Failed(error) | Status::Exited(error)) => Some(error.clone()),
            _ => None,
        });
        let opening = message.is_none()
            && reconnecting.is_none()
            && matches!(status, Some(Status::Waiting | Status::Opening { .. }));
        let said = message.or_else(|| reconnecting.map(|said| i18n::text(said).into()));
        let shown = problem.is_none().then(|| {
            let surface = div()
                .id("terminal-surface")
                .debug_selector(|| "terminal-host".into())
                .absolute()
                .inset_0()
                .p_1()
                .track_focus(&self.focus)
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|panel, event: &MouseDownEvent, window, cx| {
                        window.focus(&panel.focus, cx);
                        cx.stop_propagation();
                        panel.touched = true;
                        touch::ask_keyboard(window);
                        panel.press(event, cx);
                    }),
                )
                // On Linux, the middle button pastes the primary selection.
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(|panel, _, window, cx| {
                        window.focus(&panel.focus, cx);
                        cx.stop_propagation();
                        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
                        if let Some(text) = cx.read_from_primary().and_then(|item| item.text()) {
                            panel.paste(&text, cx);
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|panel, event: &MouseDownEvent, window, cx| {
                        panel.open_context_menu(event.position, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .on_key_down(cx.listener(Self::key_down))
                .on_key_up(cx.listener(Self::key_up))
                .on_scroll(cx.listener(|panel, event: &gpui::ScrollEvent, window, cx| {
                    let height = cell_size(window).height;
                    // A finger moved slowly goes on from the part of a row it has moved by already.
                    let left = if touch::on() { panel.scrolled } else { 0. };
                    let rows = left + event.delta.pixel_delta(height).y / height;
                    panel.scrolled = rows - rows.round();
                    panel.own.change(cx, |terminal| terminal.scroll(rows.round() as isize));
                    cx.stop_propagation();
                    cx.notify();
                }))
                .children(surface(self, cx));
            reading::left_to_right(surface)
        });
        div()
            .debug_selector(|| "terminal-frame".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(FRAME_MIN_HEIGHT))
            .overflow_hidden()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .bg(rgb(BG))
            .child(
                div()
                    .relative()
                    .min_h_0()
                    .flex_1()
                    .children(shown)
                    .when_some(said, |b, said| {
                        b.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .occlude()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .bg(alpha(0x000000, 0xbf))
                                .tw_text_xs()
                                .text_color(over_colors().0)
                                .child(said)
                                .when(ended, |b| b.child(retry_button(cx))),
                        )
                    })
                    .when(opening, |b| {
                        b.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .px_3()
                                .py_2()
                                .tw_text_xs()
                                .text_color(over_colors().1)
                                .child(i18n::text("files-terminal-opening")),
                        )
                    }),
            )
    }
}

/// 「開き直す」, after the shell ended (`rounded-md border border-white/30 px-2 py-0.5 hover:bg-white/10`).
fn retry_button(cx: &Context<Panel>) -> impl IntoElement + use<> {
    div()
        .id("terminal-retry")
        .debug_selector(|| "terminal-retry".into())
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(alpha(0xffffff, 0x4d))
        .px_2()
        .py(px(2.))
        .child(i18n::text("files-terminal-reopen"))
        .on_click(cx.listener(|panel, _, window, cx| {
            panel.own.change(cx, Terminal::retry);
            window.focus(&panel.focus, cx);
            panel.sync(cx);
            cx.notify();
        }))
        .hover_now(|b| b.bg(alpha(0xffffff, 0x1a)))
}

/// The screen of the terminal, which opens at the size it is first drawn at and is told each size it is drawn at
/// after that.
fn surface(panel: &Panel, cx: &Context<Panel>) -> Option<impl IntoElement + use<>> {
    let terminal = panel.own.get(cx)?;
    let previous_size = panel.measured.then(|| terminal.size());
    let geometry = panel.geometry.clone();
    // Their rows' height is measured as they are drawn.
    let unmeasured = lines(terminal.screen(), 0.);
    let seen = panel.scrollbar.seen();
    let weak = cx.weak_entity();
    let entity = cx.entity();
    let drawn = canvas(
        move |bounds, window, cx| {
            let cell = cell_size(window);
            geometry.set(Geometry {
                origin: bounds.origin,
                cell,
            });
            let inside = size(bounds.size.width + px(2. * ROOM), bounds.size.height + px(2. * ROOM));
            let size = fit(inside, cell);
            if previous_size != Some(size) && bounds.size.width > px(0.) && bounds.size.height > px(0.) {
                let weak = weak.clone();
                cx.defer(move |cx| {
                    weak.update(cx, |panel, cx| panel.resized(size, cx)).ok();
                });
            }
            let lines = Lines {
                height: f32::from(cell.height),
                ..unmeasured
            };
            if seen != Some(lines) {
                cx.defer(move |cx| {
                    weak.update(cx, |panel, cx| panel.scrolled(lines, cx)).ok();
                });
            }
            let track = lines.track(bounds);
            Drawn {
                cell,
                lines,
                area: window.insert_hitbox(lines.area(bounds.origin, bounds.size.width), HitboxBehavior::Normal),
                track: window.insert_hitbox(track, HitboxBehavior::Normal),
            }
        },
        move |bounds, drawn, window, cx| {
            listen_to_drags(&entity, window);
            listen_to_scrollbar(&entity, &drawn, window);
            #[cfg(all(test, target_os = "linux"))]
            PAINTED_THUMB.set(None);
            let cell = drawn.cell;
            let panel = entity.read(cx);
            let Some(terminal) = panel.own.get(cx) else { return };
            let bar = panel.scrollbar.look(drawn.lines, cx.background_executor().now());
            let bar_takes_presses = panel.scrollbar.shows();
            let focus = panel.focus.clone();
            let focused = panel.has_keys(window, cx);
            let screen = terminal.screen();
            let spans = screen_spans(screen, bounds, cell);
            let (cursor, under) = cursor_at(screen, bounds, cell);
            let under = under.filter(|_| !screen.hide_cursor());
            let composing = Some(panel.composing.clone()).filter(|text| focused && !text.is_empty());
            let look =
                (focused && window.is_window_active()).then(|| cursor_look(screen.cursor_style(), panel.cursor_on));
            let selected: Vec<_> = (0..screen.size().0.get())
                .filter_map(|row| {
                    let cols = terminal.selected_cols(row)?;
                    Some(Bounds::new(
                        point(
                            bounds.origin.x + cell.width * f32::from(cols.start),
                            bounds.origin.y + cell.height * f32::from(row),
                        ),
                        size(cell.width * f32::from(cols.end - cols.start), cell.height),
                    ))
                })
                .collect();
            for span in &spans {
                if span.style.bg != BG {
                    window.paint_quad(fill(span.bounds, rgb(span.style.bg)));
                }
            }
            for cells in selected {
                window.paint_quad(fill(cells, rgb(SELECTION)));
            }
            for span in &spans {
                paint_text(&span.text, span.bounds.origin, span.style, cell.height, window, cx);
            }
            if focused {
                window.handle_input(&focus, ElementInputHandler::new(cursor, entity.clone()), cx);
            }
            if let Some(under) = under {
                if let Some(text) = composing {
                    window.paint_quad(fill(cursor, rgb(BG)));
                    paint_text(&text, cursor.origin, CellStyle::default(), cell.height, window, cx);
                } else {
                    paint_cursor(cursor, under, look, cell.height, window, cx);
                }
            }
            if let Some(bar) = bar {
                let thumb = bar.thumb.bounds(drawn.track.bounds);
                let mut color = alpha(FG, bar.alpha);
                color.a *= bar.opacity;
                window.paint_quad(fill(thumb, color));
                if bar.moving {
                    window.request_animation_frame();
                }
                #[cfg(all(test, target_os = "linux"))]
                PAINTED_THUMB.set(Some((thumb, color)));
            }
            if bar_takes_presses {
                window.set_cursor_style(CursorStyle::Arrow, &drawn.track);
            }
        },
    );
    Some(drawn.size_full())
}

/// The terminal as laid out to be drawn.
struct Drawn {
    cell: gpui::Size<Pixels>,
    lines: Lines,
    /// Over the rows: the pointer there shows the scrollbar.
    area: Hitbox,
    /// The scrollbar's track.
    track: Hitbox,
}

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// The scrollbar's thumb as painted last, and its color.
    static PAINTED_THUMB: Cell<Option<(Bounds<Pixels>, gpui::Rgba)>> = const { Cell::new(None) };
}

/// The pointer over the rows shows the scrollbar; on the bar, it holds the thumb, which it drags wherever it goes until
/// the button is let go of.
fn listen_to_scrollbar(panel: &Entity<Panel>, drawn: &Drawn, window: &mut Window) {
    let height = drawn.lines.height;
    // The lines as they are now, and the bar.
    let state = move |panel: &Entity<Panel>, cx: &App| {
        let panel = panel.read(cx);
        Some((lines(panel.own.get(cx)?.screen(), height), panel.scrollbar))
    };
    let pressed = panel.clone();
    let track = drawn.track.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble || !track.is_hovered(window) {
            return;
        }
        let Some((lines, bar)) = state(&pressed, cx) else {
            return;
        };
        if !bar.shows() {
            return;
        }
        let along = f32::from(event.position.y - track.top());
        let mut held = false;
        pressed.update(cx, |panel, cx| {
            panel.on_scrollbar(cx, |bar, _| {
                let press = bar.press(lines, along, event.position, event.button == MouseButton::Left);
                held = press.held;
                press.to
            });
        });
        // A press the bar takes neither selects nor moves the focus.
        if held {
            cx.stop_propagation();
        }
    });
    let moved = panel.clone();
    let (area, track) = (drawn.area.clone(), drawn.track.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let Some((lines, bar)) = state(&moved, cx) else { return };
        if bar.held() {
            moved.update(cx, |panel, cx| match event.pressed_button {
                Some(MouseButton::Left) => panel.on_scrollbar(cx, |bar, _| bar.drag(lines, event.position)),
                // Let go of where the window did not hear it.
                _ => panel.on_scrollbar(cx, |bar, now| {
                    bar.release(now);
                    None
                }),
            });
        }
        // Over the thumb as it is now, which a drag moves with the pointer.
        let Some((lines, bar)) = state(&moved, cx) else { return };
        let along = f32::from(event.position.y - track.top());
        let (over, on_thumb) = (
            area.is_hovered(window),
            track.is_hovered(window) && bar.on_thumb(lines, along),
        );
        if (over, on_thumb) != bar.pointed() {
            moved.update(cx, |panel, cx| {
                panel.on_scrollbar(cx, |bar, now| {
                    bar.point(over, on_thumb, now);
                    None
                });
            });
        }
    });
    let released = panel.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && released.read(cx).scrollbar.held() {
            released.update(cx, |panel, cx| {
                panel.on_scrollbar(cx, |bar, now| {
                    bar.release(now);
                    None
                });
            });
        }
    });
    let gone = panel.clone();
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && gone.read(cx).scrollbar.pointed() != (false, false) {
            gone.update(cx, |panel, cx| {
                panel.on_scrollbar(cx, |bar, now| {
                    bar.point(false, false, now);
                    None
                });
            });
        }
    });
}

/// The lines `screen` scrolls through, in rows `height` high.
fn lines(screen: &vt100::Screen, height: f32) -> Lines {
    let kept = screen.scrollback_len();
    Lines {
        kept,
        above: kept - screen.scrollback(),
        rows: screen.size().0.get(),
        height,
    }
}

/// A drag that started on the terminal goes on past it, and ends wherever the button is let go of.
fn listen_to_drags(panel: &Entity<Panel>, window: &mut Window) {
    let moved = panel.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        match event.pressed_button {
            Some(MouseButton::Left) => moved.update(cx, |panel, cx| panel.drag(event.position, cx)),
            // Let go of where the window did not hear it.
            None => moved.update(cx, |panel, cx| panel.release(cx)),
            Some(_) => {}
        }
    });
    let released = panel.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
            released.update(cx, |panel, cx| panel.release(cx));
        }
    });
}

/// The edge between cells at `position`, as xterm's `getCoords` takes it for a selection: the row it is in, the
/// nearer edge of the cell it is on; past the screen above or below (`Ordering`), in the row nearest it.
fn spot(position: Point<Pixels>, at: Geometry, screen: &vt100::Screen) -> (u16, u16, Ordering) {
    let (rows, cols) = screen.size();
    let (rows, cols) = (f32::from(rows.get()), f32::from(cols.get()));
    let (width, height) = (f32::from(at.cell.width), f32::from(at.cell.height));
    let x = f32::from(position.x - at.origin.x);
    let y = f32::from(position.y - at.origin.y);
    let col = (((x + width / 2.) / width).ceil() - 1.).clamp(0., cols);
    let row = ((y / height).ceil() - 1.).clamp(0., rows - 1.);
    let beyond = if y < 0. {
        Ordering::Less
    } else if y > height * rows {
        Ordering::Greater
    } else {
        Ordering::Equal
    };
    (row as u16, col as u16, beyond)
}

/// How many lines a drag `y` below the screen's top scrolls each [`DRAG_SCROLL`] while past the screen, `height`
/// high (xterm's `_getMouseEventScrollAmount`): more the further past it, up to 15 lines at 50 px; toward the newest
/// line below it, back above it.
fn drag_scroll_rows(y: f32, height: f32) -> isize {
    if (0. ..=height).contains(&y) {
        return 0;
    }
    let past = (if y > height { y - height } else { y }).clamp(-50., 50.) / 50.;
    // JavaScript's `Math.round`, which rounds a half up.
    (past.signum() + (past * 14. + 0.5).floor()) as isize
}

fn key_sequence(key: &Keystroke, application_cursor: bool, os: gpui::OperatingSystem) -> Option<String> {
    let m = key.modifiers;
    let name = key.key.as_str();
    let modifier = 1 + u8::from(m.shift) + 2 * u8::from(m.alt) + 4 * u8::from(m.control);
    let cursor = match name {
        "up" => Some('A'),
        "down" => Some('B'),
        "right" => Some('C'),
        "left" => Some('D'),
        "home" => Some('H'),
        "end" => Some('F'),
        _ => None,
    };
    if let Some(code) = cursor {
        return Some(if modifier > 1 {
            format!("\x1b[1;{modifier}{code}")
        } else if application_cursor {
            format!("\x1bO{code}")
        } else {
            format!("\x1b[{code}")
        });
    }
    let numbered = match name {
        "insert" => 2,
        "delete" => 3,
        "pageup" => 5,
        "pagedown" => 6,
        "f5" => 15,
        "f6" => 17,
        "f7" => 18,
        "f8" => 19,
        "f9" => 20,
        "f10" => 21,
        "f11" => 23,
        "f12" => 24,
        _ => 0,
    };
    if numbered != 0 {
        return Some(if modifier > 1 {
            format!("\x1b[{numbered};{modifier}~")
        } else {
            format!("\x1b[{numbered}~")
        });
    }
    let data = match name {
        "f1" => "\x1bOP",
        "f2" => "\x1bOQ",
        "f3" => "\x1bOR",
        "f4" => "\x1bOS",
        "enter" => "\r",
        "escape" => "\x1b",
        "backspace" if m.control => "\x08",
        "backspace" => "\x7f",
        "tab" if m.shift => "\x1b[Z",
        "tab" => "\t",
        _ if m.control => {
            let byte = match name.as_bytes() {
                [c @ b'a'..=b'z'] => c - b'a' + 1,
                b"space" | b"@" => 0,
                b"[" => 27,
                b"\\" => 28,
                b"]" => 29,
                b"^" => 30,
                b"_" => 31,
                _ => return None,
            };
            return Some(if m.alt {
                format!("\x1b{}", char::from(byte))
            } else {
                char::from(byte).to_string()
            });
        }
        _ if m.alt => {
            use gpui::OperatingSystem::{Ios, Mac, Windows};
            let typed = match key.key_char.as_deref() {
                // Option types a character on a Mac, and with an iPad's keyboard.
                Some(_) if matches!(os, Mac | Ios) => return None,
                // Alt+Space opens the window's menu there.
                Some(_) if os == Windows && name == "space" => return None,
                Some(typed) => typed,
                None if name.len() == 1 => name,
                None => return None,
            };
            return Some(format!("\x1b{typed}"));
        }
        _ => return None,
    };
    Some(if m.alt { format!("\x1b{data}") } else { data.into() })
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CellStyle {
    fg: u32,
    bg: u32,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            fg: FG,
            bg: BG,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
        }
    }
}

impl From<&vt100::Cell> for CellStyle {
    fn from(cell: &vt100::Cell) -> Self {
        let mut fg = (cell.fgcolor(), FG);
        let mut bg = (cell.bgcolor(), BG);
        if cell.inverse() {
            std::mem::swap(&mut fg, &mut bg);
        }
        // xterm's `drawBoldTextInBrightColors`: bold text in one of the first 8 colors is in its bright one.
        if cell.bold()
            && let vt100::Color::Idx(i @ 0..=7) = fg.0
        {
            fg.0 = vt100::Color::Idx(i + 8);
        }
        Self {
            fg: color(fg.0, fg.1),
            bg: color(bg.0, bg.1),
            bold: cell.bold(),
            dim: cell.dim(),
            italic: cell.italic(),
            underline: cell.underline(),
        }
    }
}

pub(super) fn color(color: vt100::Color, default: u32) -> u32 {
    let pack = |r: u32, g: u32, b: u32| (r << 16) | (g << 8) | b;
    match color {
        vt100::Color::Default => default,
        vt100::Color::Rgb(r, g, b) => pack(r.into(), g.into(), b.into()),
        vt100::Color::Idx(i @ 0..=15) => ANSI[usize::from(i)],
        vt100::Color::Idx(i @ 16..=231) => {
            let n = u32::from(i) - 16;
            let level = |n| if n == 0 { 0 } else { 55 + 40 * n };
            pack(level(n / 36), level(n / 6 % 6), level(n % 6))
        }
        vt100::Color::Idx(i) => {
            let gray = 8 + 10 * (u32::from(i) - 232);
            pack(gray, gray, gray)
        }
    }
}

/// A cell, as xterm measures one (`CharSizeService`, `DomRenderer`): as wide as a `W`, as high as the font from its
/// ascent to its descent, in whole pixels of the screen.
fn cell_size(window: &Window) -> gpui::Size<Pixels> {
    let system = window.text_system();
    let font_id = system.resolve_font(&font(MONO));
    let width = system
        .advance(font_id, FONT_SIZE, 'W')
        .map_or(px(8.), |advance| advance.width);
    let height = row_height(
        system.ascent(font_id, FONT_SIZE),
        system.descent(font_id, FONT_SIZE),
        window.scale_factor(),
    );
    size(width, height)
}

/// A row's height, from the font's `ascent` and `descent`, in whole pixels of a screen of `scale`.
fn row_height(ascent: Pixels, descent: Pixels, scale: f32) -> Pixels {
    px(((f32::from(ascent.abs()) + f32::from(descent.abs())) * scale).ceil() / scale)
}

/// The size xterm's FitAddon gives a terminal drawn in an element of size `inside`, its room included (in whole
/// pixels, as `getComputedStyle` gives them): as many `cell`s as it holds, less the scrollbar's room beside them.
fn fit(inside: gpui::Size<Pixels>, cell: gpui::Size<Pixels>) -> Size {
    let width = f32::from(inside.width).trunc().max(0.) - scrollbar::WIDTH;
    let height = f32::from(inside.height).trunc();
    Size::new(
        (width / f32::from(cell.width)).floor().max(2.) as u16,
        (height / f32::from(cell.height)).floor().max(1.) as u16,
    )
}

/// What is under the cursor.
#[derive(Default)]
struct Under {
    style: CellStyle,
    text: String,
}

/// Where the cursor is drawn: on its row of the screen, lower as the lines above it are scrolled back (where the IME
/// converts); and what is under it while it is in view.
fn cursor_at(
    screen: &vt100::Screen,
    bounds: Bounds<Pixels>,
    cell: gpui::Size<Pixels>,
) -> (Bounds<Pixels>, Option<Under>) {
    let (rows, cols) = screen.size();
    let (row, col) = screen.cursor_position();
    let col = col.min(cols.get() - 1);
    let shown = usize::from(row) + screen.scrollback();
    let under = u16::try_from(shown)
        .ok()
        .filter(|&shown| shown < rows.get())
        .map(|shown| screen.cell(shown, col));
    let wide = under.flatten().is_some_and(vt100::Cell::is_wide);
    let cursor = Bounds::new(
        point(
            bounds.origin.x + cell.width * f32::from(col),
            bounds.origin.y + cell.height * shown as f32,
        ),
        size(cell.width * if wide { 2. } else { 1. }, cell.height),
    );
    let under = under.map(|cell| {
        cell.map(|cell| Under {
            style: CellStyle::from(cell),
            text: cell.contents().to_owned(),
        })
        .unwrap_or_default()
    });
    (cursor, under)
}

/// The cursor's shape, while the terminal has the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Block,
    Underline,
    Bar,
}

/// The cursor's shape while the terminal has the focus, and whether it shows: as the shell asked (`DECSCUSR`), else
/// gasho-web's blinking block (`cursorBlink: true`); one that blinks shows while it is `on`.
fn cursor_look(style: vt100::CursorStyle, on: bool) -> (Shape, bool) {
    use vt100::CursorStyle as Style;
    let (shape, blinks) = match style {
        Style::Default | Style::BlinkBlock => (Shape::Block, true),
        Style::SteadyBlock => (Shape::Block, false),
        Style::BlinkUnderline => (Shape::Underline, true),
        Style::SteadyUnderline => (Shape::Underline, false),
        Style::BlinkVerticalBar => (Shape::Bar, true),
        Style::SteadyVerticalBar => (Shape::Bar, false),
    };
    (shape, on || !blinks)
}

/// The cursor at `cursor`, as xterm draws it: without the focus (`look`), a line just inside its cell
/// (`cursorInactiveStyle: 'outline'`); a block in the cursor's color with the text in `cursorAccent`, which blinks off
/// to the text in the cursor's color on the background (its animation's `background-color: inherit`); a line under
/// the cell, or one at its left.
fn paint_cursor(
    cursor: Bounds<Pixels>,
    under: Under,
    look: Option<(Shape, bool)>,
    height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    let line = |bounds: Bounds<Pixels>, window: &mut Window| window.paint_quad(fill(bounds, rgb(CURSOR)));
    match look {
        None => window.paint_quad(quad(
            cursor,
            px(0.),
            transparent_black(),
            px(1.),
            rgb(CURSOR),
            BorderStyle::Solid,
        )),
        Some((Shape::Block, on)) => {
            let (ground, color) = if on { (CURSOR, CURSOR_ACCENT) } else { (BG, CURSOR) };
            window.paint_quad(fill(cursor, rgb(ground)));
            if !under.text.is_empty() {
                let style = CellStyle {
                    fg: color,
                    dim: false,
                    ..under.style
                };
                paint_text(&under.text, cursor.origin, style, height, window, cx);
            }
        }
        Some((Shape::Underline, true)) => line(
            Bounds::new(
                point(cursor.left(), cursor.bottom() - px(1.)),
                size(cursor.size.width, px(1.)),
            ),
            window,
        ),
        Some((Shape::Bar, true)) => line(Bounds::new(cursor.origin, size(px(1.), cursor.size.height)), window),
        Some(_) => {}
    }
}

struct Span {
    bounds: Bounds<Pixels>,
    style: CellStyle,
    text: String,
}

fn screen_spans(screen: &vt100::Screen, bounds: Bounds<Pixels>, cell: gpui::Size<Pixels>) -> Vec<Span> {
    let (rows, cols) = screen.size();
    let (width, height) = (cell.width, cell.height);
    let mut spans: Vec<Span> = Vec::new();
    for row in 0..rows.get() {
        let y = bounds.origin.y + height * f32::from(row);
        let row_start = spans.len();
        for col in 0..cols.get() {
            let Some(cell) = screen.cell(row, col) else { continue };
            if cell.is_wide_continuation() {
                continue;
            }
            let style = CellStyle::from(cell);
            let text = cell.contents();
            if text.is_empty() && style == CellStyle::default() {
                continue;
            }
            let text = if text.is_empty() { " " } else { text };
            let x = bounds.origin.x + width * f32::from(col);
            if spans.len() > row_start
                && let Some(last) = spans.last_mut()
                && last.style == style
                && last.bounds.right() == x
                && text.is_ascii()
                && last.text.is_ascii()
            {
                last.bounds.size.width += width;
                last.text.push_str(text);
            } else {
                let width = if cell.is_wide() { width * 2. } else { width };
                spans.push(Span {
                    bounds: Bounds::new(point(x, y), size(width, height)),
                    style,
                    text: text.into(),
                });
            }
        }
    }
    spans
}

fn paint_text(text: &str, origin: Point<Pixels>, style: CellStyle, height: Pixels, window: &mut Window, cx: &mut App) {
    let mut font = font(MONO);
    if style.bold {
        font.weight = FontWeight::BOLD;
    }
    if style.italic {
        font.style = FontStyle::Italic;
    }
    // xterm's dim text: its color at half its opacity.
    let opacity = if style.dim { 0.5 } else { 1. };
    let color = gpui::Hsla::from(rgb(style.fg)).opacity(opacity);
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: style.underline.then_some(UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        strikethrough: None,
    };
    let runs = cjk_in_sans(text, vec![run]);
    window
        .text_system()
        .shape_line(text.to_owned().into(), FONT_SIZE, &runs, None)
        .paint(origin, height, gpui::TextAlign::Left, None, window, cx)
        .ok();
}

impl EntityInputHandler for Panel {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let text = &self.composing;
        let units: Vec<_> = text.encode_utf16().collect();
        Some(String::from_utf16_lossy(units.get(range)?))
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let end = self.composing.encode_utf16().count();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let text = &self.composing;
        (!text.is_empty()).then(|| 0..text.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.composing.clear();
        cx.notify();
    }

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            self.unmark_text(window, cx);
            // [`Panel`]'s own, as the keys paste.
            self.paste(&text, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.unmark_text(window, cx);
        self.input(text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.composing = text.into();
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        None
    }

    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !touch::on() || self.touched
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::cell::Cell;
    use std::cmp::Ordering;
    use std::num::NonZeroU16;
    use std::rc::Rc;
    use std::time::Duration;

    use gasho_gpui::{
        state::{ClientToHub, HubToClient},
        terminal::{Size, Status, Terminal},
    };
    use gpui::{
        App, AppContext, Bounds, ClipboardItem, Entity, EntityInputHandler, KeyDownEvent, KeyUpEvent, Keystroke,
        Modifiers, MouseButton, MouseDownEvent, OperatingSystem, Pixels, PlatformInfo, PlatformTarget, Point,
        Subscription, TestAppContext, VisualTestContext, point, px, size,
    };
    #[cfg(feature = "canary")]
    use gpui::{FocusHandle, ScrollDelta, ScrollEvent, TouchEvent, TouchId, TouchPhase};
    use serde_json::json;

    use super::super::builtin_plugins::TERMINAL_TEST;
    use super::super::dialogs::menu_actions;
    use super::super::parts::window_for_test;
    use super::super::sidebar::heading::tests::connect_to;
    use super::super::terminal_scrollbar::{HELD, HOVER, REST};
    use super::super::tests::{hub_event, root_for_test};
    #[cfg(feature = "canary")]
    use super::super::{INPUT, touch::set_for_test};
    use super::super::{Root, Screen};
    use super::{
        BLINK, Geometry, PAINTED_THUMB, Panel, Shape, cell_size, cursor_look, drag_scroll_rows, fit, key_sequence,
        row_height, spot,
    };

    fn notified<T: 'static>(entity: &Entity<T>, cx: &mut App) -> (Rc<Cell<u32>>, Subscription) {
        let count = Rc::new(Cell::new(0));
        let counting = cx.observe(entity, {
            let count = count.clone();
            move |_, _| count.set(count.get() + 1)
        });
        (count, counting)
    }

    #[test]
    fn the_terminal_s_output_draws_the_terminal_and_not_the_conversation() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let panel = root.update(cx, |root, cx| {
                let (weak, focus) = (cx.weak_entity(), root.dock.read(cx).terminal_focus.clone());
                let of = (weak, &root.terminal_controller);
                let panel = cx.new(|cx| {
                    let panel = Panel::new(
                        of,
                        TERMINAL_TEST.id().into(),
                        Some(TERMINAL_TEST.api()),
                        None,
                        focus,
                        cx,
                    );
                    open_as_t1(&panel, cx);
                    panel
                });
                root.dock.update(cx, |dock, _| dock.terminal = Some(panel.clone()));
                panel
            });
            let (terminal, _counting) = notified(&panel, cx);
            let (conversation, _counting) = notified(&root.read(cx).transcript_view.clone(), cx);
            let (window_state, _counting) = notified(&root, cx);

            let output = hub_event(json!({"type": "terminal.output", "terminal": "t1", "data": "$ ls"}));
            root.update(cx, |root, cx| root.ws_event(output, cx));
            let screen = panel.read(cx).shown(cx);
            assert_eq!(screen.trim_end(), "$ ls");
            assert_eq!(terminal.get(), 1);
            assert_eq!(conversation.get(), 0);
            assert_eq!(window_state.get(), 0, "the window's state is not looked over");
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn open_as_t1(panel: &Panel, cx: &mut App) {
        (panel.own).change(cx, |terminal| terminal.status = Status::Open("t1".into()));
    }

    /// The terminal beside the conversation.
    fn beside<'a>(root: &Root, cx: &'a App) -> &'a Terminal {
        let panel = root.dock.read(cx).terminal.as_ref().expect("a terminal is open");
        panel.read(cx).own.get(cx).expect("on the screen")
    }

    fn output(data: &str) -> HubToClient {
        HubToClient::TerminalOutput {
            terminal: "t1".into(),
            data: data.into(),
            reset: false,
        }
    }

    /// A window drawing s1 on m1 with its terminal beside it, open as t1, the shell having written `data`: drawn while
    /// the connection to gasho-hub comes back, which gasho-web's terminal is drawn in (it hides it for a problem).
    fn terminal_window<'a>(app: &'a mut TestAppContext, data: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
                }))
                .unwrap(),
            ]
            .into();
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        cx.update(|window, _| window.activate_window());
        root.update_in(cx, |root, window, cx| {
            root.open_terminal(TERMINAL_TEST, window, cx);
            let panel = root.dock.read(cx).terminal.clone().unwrap();
            panel.update(cx, |panel, cx| {
                panel.awaiting_snapshot = true;
                open_as_t1(panel, cx);
            });
        });
        cx.run_until_parked();
        root.update(cx, |root, cx| root.terminal_message(output(data), cx));
        drawn(&root, cx);
        (root, cx)
    }

    /// The terminal drawn again, for what it draws to be read.
    fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn at(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
    }

    // gasho-web's `Terminal` in the panel's body (`px-4 py-4`): a frame with a border (`rounded-lg border`), the
    // terminal's element in it (`absolute inset-0 p-1`). FitAddon fits the terminal to that element's width and height
    // in whole pixels, its room included, less 14 px beside it for the scrollbar: the size the shell is opened at.
    #[gpui::test]
    fn the_terminal_is_framed_and_sized_as_gasho_web_s(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "");
        let (body, heading) = (at("dock-body", cx), at("panel-heading", cx));
        let (frame, host) = (at("terminal-frame", cx), at("terminal-host", cx));
        assert_eq!(frame.left() - body.left(), px(16.));
        assert_eq!(body.right() - frame.right(), px(16.));
        assert_eq!(frame.top() - heading.bottom(), px(16.));
        assert_eq!(body.bottom() - frame.bottom(), px(16.));
        assert_eq!(host.origin, frame.origin + point(px(1.), px(1.)));
        assert_eq!(host.size.width, frame.size.width - px(2.));
        assert_eq!(host.size.height, frame.size.height - px(2.));
        let cell = cx.update(|window, _| cell_size(window));
        let fitted = Size::new(
            ((f32::from(host.size.width).trunc() - 14.) / f32::from(cell.width)).floor() as u16,
            (f32::from(host.size.height).trunc() / f32::from(cell.height)).floor() as u16,
        );
        root.read_with(cx, |root, cx| {
            assert_eq!(beside(root, cx).size(), fitted);
        });
    }

    /// Each run of the terminal's text, with its color and its ground's.
    #[cfg(feature = "canary")]
    fn colored(root: &Entity<Root>, cx: &VisualTestContext) -> Vec<(String, u32, u32)> {
        root.read_with(cx, |root, cx| {
            super::screen_spans(beside(root, cx).screen(), Bounds::default(), size(px(8.), px(16.)))
                .into_iter()
                .map(|span| (span.text.to_string(), span.style.fg, span.style.bg))
                .collect()
        })
    }

    /// Light (theme-setting) leaves the terminal dark, and what is laid over it in the colors of the dark theme.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn the_terminal_is_as_dark_in_light(app: &mut TestAppContext) {
        use super::super::theme::{self, builtin::BuiltinTheme};

        let (root, cx) = terminal_window(app, "plain\x1b[31mred\x1b[7mon red\x1b[0m");
        let dark = colored(&root, cx);
        assert_eq!(
            dark,
            [
                ("plain".to_owned(), 0xe6e6e6, 0x16171b),
                ("red".to_owned(), 0xf0716b, 0x16171b),
                ("on red".to_owned(), 0x16171b, 0xf0716b),
            ]
        );
        let said = super::over_colors();
        cx.update(|_, cx| theme::draw_with(&BuiltinTheme::Light.values(), cx));
        drawn(&root, cx);
        assert_eq!(theme::BACKGROUND(), theme::rgb(0xffffff));
        assert_eq!(colored(&root, cx), dark);
        assert_eq!(super::over_colors(), said);
    }

    // FitAddon's `proposeDimensions`, from the width and height in whole pixels: 2 columns and a row at least.
    #[test]
    fn fitaddon_fits_as_many_cells_as_go_in() {
        let cell = size(px(7.8), px(15.));
        assert_eq!(fit(size(px(500.9), px(300.9)), cell), Size::new(62, 20));
        assert_eq!(fit(size(px(20.), px(10.)), cell), Size::new(2, 1));
    }

    // xterm's row: as high as the font from its ascent to its descent, in whole pixels of the screen.
    #[test]
    fn a_row_is_as_high_as_the_font_in_whole_pixels_of_the_screen() {
        assert_eq!(row_height(px(12.1), px(-3.2), 1.), px(16.));
        assert_eq!(row_height(px(12.1), px(-3.2), 2.), px(15.5));
    }

    // xterm's `getCoords` for a selection: the nearer edge of the cell; past the screen, the row nearest it.
    #[test]
    fn the_pointer_is_at_the_nearer_edge_of_a_cell() {
        let parser = vt100::Parser::new(NonZeroU16::new(2).unwrap(), NonZeroU16::new(10).unwrap(), 0);
        let at = Geometry {
            origin: point(px(100.), px(50.)),
            cell: size(px(8.), px(16.)),
        };
        let screen = parser.screen();
        assert_eq!(spot(point(px(103.), px(51.)), at, screen), (0, 0, Ordering::Equal));
        assert_eq!(spot(point(px(105.), px(70.)), at, screen), (1, 1, Ordering::Equal));
        assert_eq!(spot(point(px(300.), px(90.)), at, screen), (1, 10, Ordering::Greater));
        assert_eq!(spot(point(px(90.), px(40.)), at, screen), (0, 0, Ordering::Less));
    }

    // xterm's `_getMouseEventScrollAmount`: a line past the screen, more the further, 15 from 50 px.
    #[test]
    fn a_drag_past_the_screen_scrolls_faster_the_further_past() {
        assert_eq!(drag_scroll_rows(100., 300.), 0);
        assert_eq!(drag_scroll_rows(301., 300.), 1);
        assert_eq!(drag_scroll_rows(350., 300.), 15);
        assert_eq!(drag_scroll_rows(400., 300.), 15);
        assert_eq!(drag_scroll_rows(-25., 300.), -8);
    }

    // The shapes a shell asks for (`DECSCUSR`), gasho-web's blinking block else.
    #[test]
    fn the_cursor_is_as_the_shell_asks() {
        use vt100::CursorStyle as Style;
        assert_eq!(cursor_look(Style::Default, true), (Shape::Block, true));
        assert_eq!(cursor_look(Style::Default, false), (Shape::Block, false));
        assert_eq!(cursor_look(Style::SteadyBlock, false), (Shape::Block, true));
        assert_eq!(cursor_look(Style::BlinkUnderline, false), (Shape::Underline, false));
        assert_eq!(cursor_look(Style::SteadyVerticalBar, false), (Shape::Bar, true));
    }

    // gasho-web's cursor (`cursorBlink: true`): it shows half of each second while the terminal has the focus, from
    // when what it draws changes; without the focus, it does not blink.
    #[gpui::test]
    fn the_cursor_blinks_while_the_terminal_has_the_focus(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        let on = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                root.dock.read(cx).terminal.as_ref().unwrap().read(cx).cursor_on
            })
        };
        let wait = |cx: &mut VisualTestContext, time| {
            cx.executor().advance_clock(time);
            cx.run_until_parked();
        };
        assert!(on(cx));
        wait(cx, BLINK);
        assert!(!on(cx));
        wait(cx, BLINK);
        assert!(on(cx));
        wait(cx, BLINK);
        assert!(!on(cx));
        root.update(cx, |root, cx| root.terminal_message(output("x"), cx));
        assert!(on(cx), "what the shell writes shows it");
        wait(cx, BLINK / 2);
        assert!(on(cx));
        wait(cx, BLINK / 2);
        assert!(!on(cx));
        cx.update(|window, cx| window.blur(cx));
        cx.run_until_parked();
        assert!(on(cx));
        wait(cx, BLINK * 3);
        assert!(on(cx));
    }

    /// Whether the terminal has the keys of a keyboard, and whether it takes text: the platform has the keyboard of a
    /// device used by touch up for it then.
    fn typed_in(root: &Entity<Root>, cx: &mut VisualTestContext) -> (bool, bool) {
        cx.update(|window, cx| {
            let panel = root
                .read(cx)
                .dock
                .read(cx)
                .terminal
                .clone()
                .expect("a terminal is open");
            let takes = panel.update(cx, |panel, cx| panel.accepts_text_input(window, cx));
            (root.read(cx).terminal_focused(window, cx), takes)
        })
    }

    // 4rtofl/Gasho.GPUI#829's 完了の条件 7: the terminal has the focus as it opens, and the keyboard is up once a finger
    // touched it, wherever; not as the focus comes back by itself.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn on_a_device_used_by_touch_the_terminal_takes_text_once_it_is_touched(app: &mut TestAppContext) {
        set_for_test(true);
        let (root, cx) = terminal_window(app, "$ ");
        assert_eq!(typed_in(&root, cx), (true, false), "as it opens");
        // Away from the cursor, and from what is said over the terminal's bottom while the connection comes back.
        let middle = at("terminal-host", cx).center();
        for phase in [TouchPhase::Started, TouchPhase::Ended] {
            cx.simulate_event(TouchEvent {
                id: TouchId(1),
                phase,
                position: middle,
                predicted_position: None,
                force: None,
            });
        }
        drawn(&root, cx);
        assert_eq!(typed_in(&root, cx), (true, true), "touched");

        let focus = |to: FocusHandle, cx: &mut VisualTestContext| {
            cx.update(|window, cx| window.focus(&to, cx));
            drawn(&root, cx);
        };
        let [message, terminal] = root.read_with(cx, |root, cx| {
            [root.focus(INPUT, cx), root.dock.read(cx).terminal_focus.clone()]
        });
        focus(message, cx);
        focus(terminal, cx);
        assert_eq!(typed_in(&root, cx), (true, false), "the focus came back");
    }

    // 4rtofl/Gasho.GPUI#829: moved slowly, less than half a row at a time, a finger scrolls the rows as far as it goes.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn on_a_device_used_by_touch_the_terminal_follows_a_finger_moved_slowly(app: &mut TestAppContext) {
        let lines: String = (0..200).map(|i| format!("line {i}\r\n")).collect();
        let (root, cx) = terminal_window(app, &lines);
        let middle = at("terminal-host", cx).center();
        let height = cx.update(|window, _| cell_size(window).height);
        for touch in [false, true] {
            set_for_test(touch);
            for _ in 0..15 {
                cx.simulate_event(ScrollEvent {
                    position: middle,
                    delta: ScrollDelta::Pixels(point(px(0.), height * 0.4)),
                    ..Default::default()
                });
            }
            let back = root.read_with(cx, |root, cx| beside(root, cx).screen().scrollback());
            assert_eq!(back, if touch { 6 } else { 0 }, "used by touch: {touch}");
        }
    }

    // 4rtofl/Gasho.GPUI#829's 完了の条件 10.
    #[gpui::test]
    fn elsewhere_the_terminal_takes_text_as_it_opens(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        assert_eq!(typed_in(&root, cx), (true, true));
    }

    // gasho-web's terminal: a drag selects text, Ctrl+Shift+C (and Ctrl+Insert) copy it, a double-click selects a word;
    // on Linux, what is selected is the primary selection.
    #[gpui::test]
    fn a_drag_selects_the_terminal_s_text_and_ctrl_shift_c_copies_it(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world\r\nsecond line");
        let host = at("terminal-host", cx);
        let cell = cx.update(|window, _| cell_size(window));
        // In the left half of a cell: at its left edge.
        let cell_at = |row: f32, col: f32| {
            host.origin + point(px(4.) + cell.width * (col + 0.25), px(4.) + cell.height * (row + 0.5))
        };
        let none = Modifiers::none();
        cx.simulate_mouse_down(cell_at(0., 6.), MouseButton::Left, none);
        cx.simulate_mouse_move(cell_at(1., 6.), MouseButton::Left, none);
        cx.simulate_mouse_up(cell_at(1., 6.), MouseButton::Left, none);
        cx.simulate_keystrokes("ctrl-shift-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("world\nsecond")
        );
        assert_eq!(
            cx.update(|_, cx| cx.read_from_primary())
                .and_then(|item| item.text())
                .as_deref(),
            Some("world\nsecond")
        );

        cx.simulate_event(MouseDownEvent {
            position: cell_at(1., 2.),
            modifiers: none,
            button: MouseButton::Left,
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_mouse_up(cell_at(1., 2.), MouseButton::Left, none);
        cx.simulate_keystrokes("ctrl-insert");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("second")
        );
        root.read_with(cx, |root, cx| {
            assert_eq!(beside(root, cx).selected_cols(1), Some(0..6));
        });
    }

    // 4rtofl/Gasho.Epic#1310: its columns go from the left still.
    #[gpui::test]
    fn the_terminal_stays_from_left_to_right_where_the_language_is_read_from_the_right(app: &mut TestAppContext) {
        gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::ARABIC);
        let (_root, cx) = terminal_window(app, "hello world");
        let host = at("terminal-host", cx);
        assert!(host.right() < px(700.), "in the panel on the left: {host:?}");
        let cell = cx.update(|window, _| cell_size(window));
        let cell_at = |col: f32| host.origin + point(px(4.) + cell.width * (col + 0.25), px(4.) + cell.height * 0.5);
        cx.simulate_mouse_down(cell_at(0.), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(cell_at(5.), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(cell_at(5.), MouseButton::Left, Modifiers::none());
        cx.simulate_keystrokes("ctrl-shift-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("hello")
        );
    }

    // gasho-web's terminal's scrollbar (xterm's): on the right of the rows and as high, it shows as the lines scroll and
    // while the pointer is over them, coming in over 100ms and going over 800ms half a second after; its thumb is lit
    // under the pointer and more while held, and a drag on it, or a press on its track, scrolls the lines and selects
    // nothing.
    #[gpui::test]
    fn the_scrollbar_shows_as_the_lines_scroll_and_its_thumb_scrolls_them(app: &mut TestAppContext) {
        let written: String = (1..=100).map(|n| format!("{n}\r\n")).collect();
        let (root, cx) = terminal_window(app, &written);
        let wait = |cx: &mut VisualTestContext, millis| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            drawn(&root, cx);
        };
        let thumb = || PAINTED_THUMB.get().map(|(bounds, _)| bounds);
        let lit = |alpha: u8, opacity: f32| {
            let (_, color) = PAINTED_THUMB.get().expect("the thumb is drawn");
            (color.a - f32::from(alpha) / 255. * opacity).abs() < 1e-3
        };
        let scrolled = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let terminal = beside(root, cx);
                let screen = terminal.screen();
                let rows = screen.size().0.get();
                assert!(
                    (0..rows).all(|row| terminal.selected_cols(row).is_none()),
                    "nothing is selected"
                );
                (screen.scrollback_len(), screen.scrollback(), rows)
            })
        };
        let host = at("terminal-host", cx);
        let cell = cx.update(|window, _| cell_size(window));
        let (kept, back, rows) = scrolled(cx);
        assert!(kept > 0);
        assert_eq!(back, 0);

        wait(cx, 100);
        assert!(lit(REST, 1.));
        let bar = thumb().unwrap();
        assert_eq!(bar.right(), host.right() - px(4.));
        assert_eq!(bar.size.width, px(14.));
        assert_eq!(
            bar.bottom(),
            host.top() + px(4.) + cell.height * f32::from(rows),
            "at the bottom"
        );
        wait(cx, 400);
        wait(cx, 400);
        assert!(lit(REST, 0.5), "going since half a second after");
        wait(cx, 400);
        assert_eq!(thumb(), None);

        let none = Modifiers::none();
        cx.simulate_mouse_move(host.origin + point(px(40.), px(100.)), None, none);
        wait(cx, 100);
        assert!(lit(REST, 1.));
        wait(cx, 2000);
        assert!(lit(REST, 1.), "while the pointer is over the rows");
        let grip = thumb().unwrap().center();
        cx.simulate_mouse_move(grip, None, none);
        drawn(&root, cx);
        assert!(lit(HOVER, 1.));

        let before = thumb().unwrap();
        cx.simulate_mouse_down(grip, MouseButton::Left, none);
        drawn(&root, cx);
        assert!(lit(HELD, 1.));
        cx.simulate_mouse_move(grip - point(px(0.), px(100.)), MouseButton::Left, none);
        drawn(&root, cx);
        let moved = f32::from(thumb().unwrap().top() - before.top());
        assert!((moved + 100.).abs() <= 1., "the thumb goes with the pointer: {moved}");
        let (_, back, _) = scrolled(cx);
        assert!(back > 0);
        cx.simulate_mouse_up(grip - point(px(0.), px(100.)), MouseButton::Left, none);

        let top = point(before.center().x, host.top() + px(34.));
        cx.simulate_mouse_down(top, MouseButton::Left, none);
        cx.simulate_mouse_up(top, MouseButton::Left, none);
        drawn(&root, cx);
        assert_eq!(scrolled(cx).1, kept, "the thumb's middle there, as far up as it goes");
        assert_eq!(thumb().unwrap().top(), host.top() + px(4.));

        cx.simulate_mouse_move(host.origin - point(px(20.), px(20.)), None, none);
        wait(cx, 400);
        assert!(lit(REST, 0.5));
        wait(cx, 400);
        assert_eq!(thumb(), None);
    }

    /// What `keys` (gpui's `alt-b->b`: the key, and the character it types) sends to the shell, on `os`.
    fn sequence(keys: &'static str, os: OperatingSystem) -> Option<String> {
        key_sequence(&Keystroke::parse(keys).unwrap(), false, os)
    }

    // 4rtofl/Gasho.GPUI#870's 完了の条件 1: X11, Wayland and Windows say the character typed with Alt held too.
    #[test]
    fn alt_and_a_character_send_esc_and_the_character_elsewhere_than_on_a_mac() {
        use OperatingSystem::{Android, FreeBsd, Linux, Unknown, Windows};
        for os in [Linux, FreeBsd, Windows, Android, Unknown] {
            for (keys, sent) in [
                ("alt-b->b", "\x1bb"),
                ("alt-shift-b->B", "\x1bB"),
                ("alt-.->.", "\x1b."),
                // Shift is not said of a symbol: its key is the one typed.
                ("alt-_->_", "\x1b_"),
                // A key of a layout that is not Latin, whose name is the ASCII one there.
                ("alt-b->и", "\x1bи"),
                ("alt-b", "\x1bb"),
            ] {
                assert_eq!(sequence(keys, os).as_deref(), Some(sent), "{keys} on {os:?}");
            }
        }
        let space = Keystroke {
            modifiers: Modifiers::alt(),
            key: "space".into(),
            key_char: Some(" ".into()),
        };
        assert_eq!(key_sequence(&space, false, Linux).as_deref(), Some("\x1b "));
        assert_eq!(key_sequence(&space, false, Windows), None, "the window's menu");
    }

    // AltGr types a character: X11 and Wayland do not say it as Alt, and Windows says it as Ctrl and Alt.
    #[test]
    fn a_character_typed_with_altgr_is_not_sent_as_a_key() {
        assert_eq!(sequence("@->@", OperatingSystem::Linux), None);
        assert_eq!(sequence("ctrl-alt-7->{", OperatingSystem::Windows), None);
    }

    // 4rtofl/Gasho.GPUI#870's 完了の条件 2.
    #[test]
    fn option_and_a_character_are_left_to_be_typed_on_a_mac() {
        for os in [OperatingSystem::Mac, OperatingSystem::Ios] {
            for keys in ["alt-b->∫", "alt-shift-b->ı", "alt-l->@", "alt-.->≥"] {
                assert_eq!(sequence(keys, os), None, "{keys} on {os:?}");
            }
        }
    }

    // 4rtofl/Gasho.GPUI#870's 完了の条件 3.
    #[test]
    fn ctrl_and_alt_and_the_named_keys_with_alt_are_sent_as_ever() {
        for os in [OperatingSystem::Linux, OperatingSystem::Windows, OperatingSystem::Mac] {
            for (keys, sent) in [
                ("ctrl-b", "\x02"),
                ("ctrl-alt-b", "\x1b\x02"),
                ("alt-left", "\x1b[1;3D"),
                ("alt-shift-up", "\x1b[1;4A"),
                ("alt-delete", "\x1b[3;3~"),
                ("alt-backspace", "\x1b\x7f"),
                ("alt-enter", "\x1b\r"),
            ] {
                assert_eq!(sequence(keys, os).as_deref(), Some(sent), "{keys} on {os:?}");
            }
            assert_eq!(sequence("b->b", os), None, "typed as text");
        }
    }

    /// What `typing` in the terminal sends to the shell: kept while the terminal opens, and sent as it does.
    fn sent(root: &Entity<Root>, cx: &mut VisualTestContext, typing: impl FnOnce(&mut VisualTestContext)) -> String {
        let panel = root.read_with(cx, |root, cx| root.dock.read(cx).terminal.clone().unwrap());
        panel.update(cx, |panel, cx| {
            let asks = |terminal: &mut Terminal| terminal.open("r1".into(), "p".into(), "m1".into(), "s1".into());
            panel.own.change(cx, asks);
        });
        typing(cx);
        let opened = HubToClient::TerminalOpened {
            request_id: "r1".into(),
            machine: "m1".into(),
            terminal: Some("t1".into()),
            error: None,
        };
        let messages = panel.update(cx, |panel, cx| {
            panel.own.change(cx, |terminal| terminal.receive(opened))
        });
        let typed = messages.into_iter().flatten().filter_map(|message| match message {
            ClientToHub::TerminalInput { data, .. } => Some(data),
            _ => None,
        });
        typed.collect()
    }

    // 4rtofl/Gasho.GPUI#870's 完了の条件 1 and 2, by the host's OS: a page's app on a Mac is a Mac's.
    #[gpui::test]
    fn alt_and_a_character_are_typed_in_the_terminal_as_on_its_os(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        let on = |cx: &mut VisualTestContext, os, target| cx.set_platform_info(PlatformInfo { os, target });
        on(cx, OperatingSystem::Linux, PlatformTarget::Native);
        let typed = sent(&root, cx, |cx| {
            cx.simulate_keystrokes("alt-b->b alt-shift-b->B alt-.->.")
        });
        assert_eq!(typed, "\x1bb\x1bB\x1b.");
        for target in [PlatformTarget::Native, PlatformTarget::Web] {
            on(cx, OperatingSystem::Mac, target);
            let typed = sent(&root, cx, |cx| cx.simulate_keystrokes("alt-b->∫ alt-l->@"));
            assert_eq!(typed, "∫@", "{target:?}");
        }
    }

    // 4rtofl/Gasho.GPUI#870's 完了の条件 4.
    #[gpui::test]
    fn alt_and_a_character_send_nothing_while_the_ime_converts(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        // The key alone, without the text a simulated one types.
        let press = |cx: &mut VisualTestContext| {
            cx.simulate_event(KeyDownEvent {
                keystroke: Keystroke::parse("alt-b->b").unwrap(),
                is_held: false,
                prefer_character_input: false,
            });
        };
        let panel = root.read_with(cx, |root, cx| root.dock.read(cx).terminal.clone().unwrap());
        panel.update_in(cx, |panel, window, cx| {
            panel.replace_and_mark_text_in_range(None, "に", None, window, cx);
        });
        assert_eq!(sent(&root, cx, press), "");
        panel.update_in(cx, |panel, window, cx| panel.unmark_text(window, cx));
        assert_eq!(sent(&root, cx, press), "\x1bb", "once it is done");
    }

    // 4rtofl/Gasho.Epic#1890: the terminal keeps every key of the window's but those with the platform's, ⌘ or the
    // Windows key, which the window takes.
    #[gpui::test]
    fn the_terminal_keeps_the_window_s_keys_but_those_with_the_platform_s(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        // The sidebar folded, the palette, what is open beside the conversation, and whether the terminal has the keys.
        let shown = |cx: &mut VisualTestContext| {
            root.update_in(cx, |root, window, cx| {
                let route = match &root.screen {
                    Screen::Connected(live) => live.route.clone(),
                    _ => unreachable!(),
                };
                let open = (root.sidebar.collapsed, root.palette_open(cx), root.modal_open(cx));
                (route, open, root.panel.clone(), root.terminal_focused(window, cx))
            })
        };
        let before = shown(cx);
        assert!(before.3, "the terminal has the keys");
        for (key, to_the_shell) in [
            ("ctrl-b", "\x02"),
            ("ctrl-k", "\x0b"),
            ("ctrl-c", "\x03"),
            ("ctrl-n", "\x0e"),
            ("alt-left", "\x1b[1;3D"),
            ("ctrl-alt-w", "\x1b\x17"),
            ("ctrl-alt-down", "\x1b[1;7B"),
            ("escape", "\x1b"),
            ("tab", "\t"),
            ("shift-tab", "\x1b[Z"),
        ] {
            assert_eq!(sent(&root, cx, |cx| cx.simulate_keystrokes(key)), to_the_shell, "{key}");
            assert_eq!(shown(cx), before, "{key}");
        }

        let typed = sent(&root, cx, |cx| cx.simulate_keystrokes("ctrl-cmd-b"));
        assert_eq!(typed, "", "not the shell's");
        assert!(shown(cx).1.0, "the sidebar is folded");
        cx.simulate_keystrokes("ctrl-cmd-k");
        cx.run_until_parked();
        assert!(shown(cx).1.1, "the palette is open");
        // Under it, the terminal has no key: Esc closes the palette.
        let typed = sent(&root, cx, |cx| cx.simulate_keystrokes("escape"));
        assert_eq!(typed, "");
        assert!(!shown(cx).1.1);
    }

    /// The panel of the terminal beside the conversation.
    fn panel_of(root: &Entity<Root>, cx: &VisualTestContext) -> Entity<Panel> {
        root.read_with(cx, |root, cx| {
            root.dock.read(cx).terminal.clone().expect("a terminal is open")
        })
    }

    /// The key alone, without the text a simulated one types; `held`, as the platform repeats it.
    fn press_key(cx: &mut VisualTestContext, key: &'static str, held: bool) {
        cx.simulate_event(KeyDownEvent {
            keystroke: Keystroke::parse(key).unwrap(),
            is_held: held,
            prefer_character_input: false,
        });
    }

    fn let_go(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
    }

    fn on_os(cx: &mut VisualTestContext, os: OperatingSystem) {
        cx.set_platform_info(PlatformInfo {
            os,
            target: PlatformTarget::Native,
        });
    }

    fn clipboard(cx: &VisualTestContext) -> Option<String> {
        cx.read_from_clipboard().and_then(|item| item.text())
    }

    fn put_in_clipboard(cx: &VisualTestContext, text: &str) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
    }

    /// Selects the word the first row starts with.
    fn select_first_word(root: &Entity<Root>, cx: &mut VisualTestContext) {
        panel_of(root, cx).update(cx, |panel, cx| {
            panel.own.change(cx, |terminal| terminal.select(0, 0, 2));
            cx.notify();
        });
        assert!(has_selection(root, cx));
    }

    fn has_selection(root: &Entity<Root>, cx: &VisualTestContext) -> bool {
        root.read_with(cx, |root, cx| beside(root, cx).has_selection())
    }

    /// What a paste of it is to the shell: without its ESC, its lines ended as Enter ends them.
    const COPIED: &str = "a\x1b[31m\r\nb\nc";
    const PASTED: &str = "a[31m\rb\rc";

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 1. X11 does not say that a key is held: its repeats come as presses with no
    // release between them.
    #[gpui::test]
    fn ctrl_c_copies_what_is_selected_once_and_then_interrupts(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        for os in [OperatingSystem::Linux, OperatingSystem::Windows] {
            on_os(cx, os);
            put_in_clipboard(cx, "before");
            select_first_word(&root, cx);
            let typed = sent(&root, cx, |cx| press_key(cx, "ctrl-c", false));
            assert_eq!(typed, "", "{os:?}");
            assert_eq!(clipboard(cx).as_deref(), Some("hello"), "{os:?}");
            assert!(!has_selection(&root, cx), "{os:?}");

            let typed = sent(&root, cx, |cx| {
                press_key(cx, "ctrl-c", true);
                press_key(cx, "ctrl-c", true);
                press_key(cx, "ctrl-c", false);
            });
            assert_eq!(typed, "", "{os:?}: held still");

            let_go(cx, "ctrl-c");
            let typed = sent(&root, cx, |cx| press_key(cx, "ctrl-c", false));
            assert_eq!(typed, "\x03", "{os:?}: pressed again");
            let_go(cx, "ctrl-c");
            assert_eq!(clipboard(cx).as_deref(), Some("hello"), "{os:?}");
        }
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 1: another key, too, ends the press that copied.
    #[gpui::test]
    fn ctrl_c_interrupts_after_another_key_than_the_one_that_copied(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        on_os(cx, OperatingSystem::Linux);
        select_first_word(&root, cx);
        let typed = sent(&root, cx, |cx| {
            press_key(cx, "ctrl-c", false);
            press_key(cx, "left", false);
            press_key(cx, "ctrl-c", false);
        });
        assert_eq!(typed, "\x1b[D\x03");
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 1: a key held since before is let go of while C is held still.
    #[gpui::test]
    fn ctrl_c_is_held_until_c_itself_is_let_go_of(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        on_os(cx, OperatingSystem::Linux);
        let copied = |cx: &VisualTestContext| panel_of(&root, cx).read_with(cx, |panel, _| panel.ctrl_c_copied);
        // Ctrl is let go of before C, or after it.
        for released in ["c", "ctrl-c"] {
            select_first_word(&root, cx);
            let typed = sent(&root, cx, |cx| {
                press_key(cx, "ctrl-c", false);
                for other in ["left", "ctrl-v"] {
                    let_go(cx, other);
                    assert!(copied(cx), "{other} is let go of");
                    press_key(cx, "ctrl-c", true);
                    press_key(cx, "ctrl-c", false);
                }
            });
            assert_eq!(typed, "", "held still");
            let_go(cx, released);
            assert!(!copied(cx), "{released} is let go of");
            assert_eq!(sent(&root, cx, |cx| press_key(cx, "ctrl-c", false)), "\x03");
            let_go(cx, released);
        }
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 2.
    #[gpui::test]
    fn the_keys_of_linux_and_windows_paste_as_the_shell_takes_it(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        put_in_clipboard(cx, COPIED);
        for bracketed in [false, true] {
            let expected = if bracketed {
                root.update(cx, |root, cx| root.terminal_message(output("\x1b[?2004h"), cx));
                format!("\x1b[200~{PASTED}\x1b[201~")
            } else {
                PASTED.to_owned()
            };
            for os in [OperatingSystem::Linux, OperatingSystem::Windows] {
                on_os(cx, os);
                for key in ["ctrl-v", "ctrl-shift-v", "shift-insert", "paste"] {
                    let typed = sent(&root, cx, |cx| press_key(cx, key, false));
                    assert_eq!(typed, expected, "{key} on {os:?}");
                }
            }
        }
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 2.
    #[gpui::test]
    fn the_other_keys_that_copy_keep_the_selection(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        for os in [OperatingSystem::Linux, OperatingSystem::Windows] {
            on_os(cx, os);
            for key in ["ctrl-shift-c", "ctrl-insert", "copy"] {
                put_in_clipboard(cx, "before");
                select_first_word(&root, cx);
                let typed = sent(&root, cx, |cx| press_key(cx, key, false));
                assert_eq!(typed, "", "{key} on {os:?}");
                assert_eq!(clipboard(cx).as_deref(), Some("hello"), "{key} on {os:?}");
                assert!(has_selection(&root, cx), "{key} on {os:?}");
            }
        }
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 2.
    #[gpui::test]
    fn on_a_mac_cmd_copies_and_pastes_and_ctrl_is_the_shell_s(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        on_os(cx, OperatingSystem::Mac);
        put_in_clipboard(cx, "before");
        select_first_word(&root, cx);
        assert_eq!(sent(&root, cx, |cx| press_key(cx, "ctrl-c", false)), "\x03");
        assert_eq!(clipboard(cx).as_deref(), Some("before"), "Ctrl+C copies nothing");
        assert_eq!(sent(&root, cx, |cx| press_key(cx, "ctrl-v", false)), "\x16");

        select_first_word(&root, cx);
        assert_eq!(sent(&root, cx, |cx| press_key(cx, "cmd-c", false)), "");
        assert_eq!(clipboard(cx).as_deref(), Some("hello"));
        assert!(has_selection(&root, cx));
        put_in_clipboard(cx, COPIED);
        assert_eq!(sent(&root, cx, |cx| press_key(cx, "cmd-v", false)), PASTED);
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 3.
    #[gpui::test]
    fn while_the_ime_converts_ctrl_c_copies_nothing_and_a_paste_ends_it(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        on_os(cx, OperatingSystem::Linux);
        put_in_clipboard(cx, "before");
        select_first_word(&root, cx);
        let panel = panel_of(&root, cx);
        panel.update_in(cx, |panel, window, cx| {
            panel.replace_and_mark_text_in_range(None, "に", None, window, cx);
        });
        assert_eq!(sent(&root, cx, |cx| press_key(cx, "ctrl-c", false)), "");
        assert_eq!(clipboard(cx).as_deref(), Some("before"));
        assert!(has_selection(&root, cx));
        assert_eq!(panel.read_with(cx, |panel, _| panel.composing.clone()), "に");

        assert_eq!(sent(&root, cx, |cx| press_key(cx, "ctrl-v", false)), "before");
        assert_eq!(panel.read_with(cx, |panel, _| panel.composing.clone()), "");
    }

    fn right_click(root: &Entity<Root>, at: Point<Pixels>, cx: &mut VisualTestContext) {
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        drawn(root, cx);
    }

    /// Whether 「コピー」 and 「貼り付け」 can be used in the menu open; none while none is.
    fn offered(root: &Entity<Root>, cx: &VisualTestContext) -> Option<Vec<bool>> {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            let open = root.menu.as_ref()?;
            Some(menu_actions(live, &open.menu).iter().map(Option::is_some).collect())
        })
    }

    fn has_keys(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        root.update_in(cx, |root, window, cx| root.terminal_focused(window, cx))
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 4. In a plugin's view: `a_view_s_terminal_has_the_menu_too`
    // (plugin_view/embed_tests.rs).
    #[gpui::test]
    fn a_right_click_opens_a_menu_that_copies_and_pastes(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        let inputs = root.update(cx, |root, cx| connect_to(root, vec!["terminal.input"], cx));
        let host = at("terminal-host", cx);
        let place = host.origin + point(px(60.), px(60.));
        put_in_clipboard(cx, "before");

        // By the pointer.
        select_first_word(&root, cx);
        right_click(&root, place, cx);
        at("context-menu", cx);
        assert_eq!(offered(&root, cx), Some(vec![true, true]));
        assert!(has_selection(&root, cx), "the selection stays");
        assert!(!has_keys(&root, cx), "the menu has the keys");
        let copy = at("menu-terminal-copy", cx).center();
        cx.simulate_click(copy, Modifiers::none());
        drawn(&root, cx);
        assert_eq!(offered(&root, cx), None, "it closes");
        assert_eq!(clipboard(cx).as_deref(), Some("hello"));
        assert!(has_selection(&root, cx));
        assert!(has_keys(&root, cx), "the terminal has the keys again");

        put_in_clipboard(cx, COPIED);
        right_click(&root, place, cx);
        let paste = at("menu-terminal-paste", cx).center();
        cx.simulate_click(paste, Modifiers::none());
        drawn(&root, cx);
        let input = inputs().expect("it is pasted");
        assert_eq!((&input["terminal"], &input["data"]), (&json!("t1"), &json!(PASTED)));
        assert!(has_keys(&root, cx));

        // By the keys.
        select_first_word(&root, cx);
        right_click(&root, place, cx);
        cx.simulate_keystrokes("down enter");
        drawn(&root, cx);
        assert_eq!(offered(&root, cx), None);
        assert_eq!(clipboard(cx).as_deref(), Some("hello"));
        assert!(has_keys(&root, cx));
        right_click(&root, place, cx);
        cx.simulate_keystrokes("down down enter");
        drawn(&root, cx);
        assert_eq!(inputs().expect("it is pasted")["data"], "hello");
        assert!(has_keys(&root, cx));
        assert_eq!(inputs(), None, "the keys of the menu are not the shell's");
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 4.
    #[gpui::test]
    fn the_terminal_has_the_keys_again_once_its_menu_is_left(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        let inputs = root.update(cx, |root, cx| connect_to(root, vec!["terminal.input"], cx));
        let place = at("terminal-host", cx).origin + point(px(60.), px(60.));
        select_first_word(&root, cx);
        right_click(&root, place, cx);
        cx.simulate_keystrokes("escape");
        drawn(&root, cx);
        assert_eq!(offered(&root, cx), None);
        assert!(has_selection(&root, cx));
        assert!(has_keys(&root, cx));

        // A press out of it only closes it, as of the other menus.
        let elsewhere = place - point(px(20.), px(20.));
        for button in [MouseButton::Left, MouseButton::Right] {
            right_click(&root, place, cx);
            cx.simulate_mouse_down(elsewhere, button, Modifiers::none());
            cx.simulate_mouse_up(elsewhere, button, Modifiers::none());
            drawn(&root, cx);
            assert_eq!(offered(&root, cx), None, "{button:?}");
            assert!(has_selection(&root, cx), "{button:?}");
            assert!(has_keys(&root, cx), "{button:?}");
        }
        right_click(&root, elsewhere, cx);
        assert_eq!(offered(&root, cx), Some(vec![true, true]));
        let opened_at = root.read_with(cx, |root, _| root.menu.as_ref().map(|open| open.at));
        assert_eq!(opened_at, Some(elsewhere));
        cx.simulate_keystrokes("escape");
        drawn(&root, cx);
        assert_eq!(offered(&root, cx), None);
        assert!(has_keys(&root, cx));
        assert_eq!(inputs(), None, "Esc is the menu's");
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 4.
    #[gpui::test]
    fn the_menu_offers_what_can_be_done(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "hello world");
        let place = at("terminal-host", cx).origin + point(px(60.), px(60.));
        let offers = |cx: &mut VisualTestContext| {
            right_click(&root, place, cx);
            let offers = offered(&root, cx);
            cx.simulate_keystrokes("escape");
            drawn(&root, cx);
            offers
        };
        assert_eq!(offers(cx), Some(vec![false, true]), "nothing is selected");

        select_first_word(&root, cx);
        let exited = HubToClient::TerminalExit {
            terminal: "t1".into(),
            code: Some(0),
            error: None,
        };
        root.update(cx, |root, cx| root.terminal_message(exited, cx));
        drawn(&root, cx);
        assert_eq!(offers(cx), Some(vec![true, false]), "its shell ended");

        panel_of(&root, cx).update(cx, |panel, cx| {
            let asks = |terminal: &mut Terminal| terminal.open("r1".into(), "p".into(), "m1".into(), "s1".into());
            panel.own.change(cx, asks);
        });
        drawn(&root, cx);
        assert_eq!(offers(cx), Some(vec![true, false]), "its shell opens");
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 4 and 5: what is pasted is for the shell the menu was opened on.
    #[gpui::test]
    fn the_menu_pastes_in_no_other_shell_than_the_one_it_was_opened_on(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        let inputs = root.update(cx, |root, cx| connect_to(root, vec!["terminal.input"], cx));
        let place = at("terminal-host", cx).origin + point(px(60.), px(60.));
        put_in_clipboard(cx, COPIED);
        for status in [Status::Open("t2".into()), Status::Exited("exited".into())] {
            let becomes = format!("{status:?}");
            panel_of(&root, cx).update(cx, |panel, cx| open_as_t1(panel, cx));
            right_click(&root, place, cx);
            assert_eq!(offered(&root, cx), Some(vec![false, true]));
            panel_of(&root, cx).update(cx, |panel, cx| {
                panel.own.change(cx, |terminal| terminal.status = status);
            });
            cx.simulate_keystrokes("down enter");
            drawn(&root, cx);
            assert_eq!(offered(&root, cx), None, "{becomes}");
            assert_eq!(inputs(), None, "{becomes}");
            assert!(has_keys(&root, cx), "{becomes}");
        }
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 5: as a browser gives a paste.
    #[gpui::test]
    fn a_paste_of_the_platform_is_as_the_shell_takes_it(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        let panel = panel_of(&root, cx);
        let paste = |cx: &mut VisualTestContext| {
            panel.update_in(cx, |panel, window, cx| {
                panel.replace_and_mark_text_in_range(None, "に", None, window, cx);
                EntityInputHandler::paste(panel, ClipboardItem::new_string(COPIED.into()), window, cx);
                assert_eq!(panel.composing, "");
            });
        };
        assert_eq!(sent(&root, cx, paste), PASTED);
        root.update(cx, |root, cx| root.terminal_message(output("\x1b[?2004h"), cx));
        assert_eq!(sent(&root, cx, paste), format!("\x1b[200~{PASTED}\x1b[201~"));
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 5: the clipboard may be read once another shell is open in its place.
    #[gpui::test]
    fn what_was_read_for_a_shell_is_pasted_in_it_alone(app: &mut TestAppContext) {
        let (root, cx) = terminal_window(app, "$ ");
        let inputs = root.update(cx, |root, cx| connect_to(root, vec!["terminal.input"], cx));
        let panel = panel_of(&root, cx);
        panel.update(cx, |panel, cx| panel.paste_if_id("t0", COPIED, cx));
        assert_eq!(inputs(), None);
        panel.update(cx, |panel, cx| panel.paste_if_id("t1", COPIED, cx));
        let input = inputs().expect("it is pasted");
        assert_eq!((&input["terminal"], &input["data"]), (&json!("t1"), &json!(PASTED)));
        assert_eq!(inputs(), None);
    }
}

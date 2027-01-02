// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window of macOS, whose titlebar is hidden (4rtofl/Gasho.Epic#1976): the app is drawn to the window's top, and the
//! three buttons that macOS draws there (close, minimize, zoom) lie over it, at the window's top left. Room is kept for
//! them ([`Place`]): a row over the sidebar's logo, the window's top left corner while the sidebar is folded, the left of
//! a narrow window's top bar. In full screen macOS hides them, and nothing is kept.
//!
//! The window is dragged by those rows and by what Windows' is ([`super::window_controls`]'s places): macOS takes no
//! place for its titlebar from gpui, so a press held and moved there starts the move, and a double click is told as
//! the titlebar's (`window_controls::tell`).
//!
//! Whether the window is drawn so is decided in [`shown`] alone: on macOS, always; elsewhere, only for a look at it.

use std::cell::Cell;
use std::ffi::OsStr;

use gpui::{Div, Pixels, Point, SharedString, TitlebarOptions, Window, div, point, prelude::*, px};

use super::theme::border;
use super::{Root, Screen, sidebar, trial, window_controls};

/// How wide each button is drawn.
pub const DISC: f32 = 12.;
/// What is between two of them.
const GAP: f32 = 8.;
/// What is at the left of the first, as macOS has it under its own titlebar.
pub const LEFT: f32 = 8.;
/// How wide the three are together.
pub const WIDTH: f32 = 3. * DISC + 2. * GAP;
/// The room kept for them from the window's left: as much after them as before.
pub const ROOM: f32 = LEFT + WIDTH + LEFT;
/// The row they are on: as high as the row of the tabs, with its line.
pub const ROW: f32 = super::session_tabs::ROW;

/// The box of a button, which AppKit draws the button at the middle of.
pub struct Frame {
    pub width: f32,
    pub height: f32,
}

/// AppKit's box of each button.
pub const BUTTON: Frame = Frame {
    width: 14.,
    height: 16.,
};

/// The variable that draws the window as on macOS elsewhere too: `GASHO_GPUI_TRAFFIC_LIGHTS=1`. It is there for a look
/// at it, to take its pictures on Linux, where nothing draws the buttons.
#[cfg_attr(test, allow(dead_code))]
const VARIABLE: &str = "GASHO_GPUI_TRAFFIC_LIGHTS";

/// Whether room is kept for the three buttons: on macOS always, and elsewhere while [`VARIABLE`] is `1`. In a test, only
/// once [`show_for_test`] asked for it, on every platform.
pub fn shown() -> bool {
    #[cfg(test)]
    {
        TEST_SHOWN.with(Cell::get)
    }
    #[cfg(not(test))]
    {
        static SHOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *SHOWN.get_or_init(|| decide(cfg!(target_os = "macos"), std::env::var_os(VARIABLE).as_deref()))
    }
}

/// [`shown`] on macOS (`macos`) or elsewhere, with [`VARIABLE`] as `variable`.
#[cfg_attr(test, allow(dead_code))]
fn decide(macos: bool, variable: Option<&OsStr>) -> bool {
    macos || variable == Some(OsStr::new("1"))
}

#[cfg(test)]
thread_local! {
    static TEST_SHOWN: Cell<bool> = const { Cell::new(false) };
}

/// Draws this test's windows as on macOS ([`shown`]) or not, the buttons not moved yet.
#[cfg(test)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(super) fn show_for_test(shown: bool) {
    TEST_SHOWN.with(|cell| cell.set(shown));
    PUT.set(None);
    PLACE.set(None);
}

/// Keeps room in `place`, as [`lay`] finds it for a window.
#[cfg(test)]
pub(super) fn place_for_test(place: Option<Place>) {
    PLACE.set(place);
}

/// Whether macOS draws the three buttons over the app: there, where the system's titlebar is hidden.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
fn over_the_app() -> bool {
    cfg!(target_os = "macos") && shown()
}

/// The window's titlebar: the system's hidden on Windows, where the app draws its own, and on macOS, which is told where
/// its buttons are.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn titlebar(title: SharedString) -> TitlebarOptions {
    titlebar_for(title, window_controls::hides_system_titlebar(), over_the_app())
}

/// [`titlebar`] on Windows (`windows`), on macOS (`lights`) or elsewhere.
#[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
fn titlebar_for(title: SharedString, windows: bool, lights: bool) -> TitlebarOptions {
    TitlebarOptions {
        title: Some(title),
        appears_transparent: windows || lights,
        traffic_light_position: lights.then(|| position(ROW)),
    }
}

/// Whether the app moves the window itself, and AppKit by nothing: it would move it by all of the titlebar's height at
/// the window's top, by a tab pressed there too, which is put in order by dragging it.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn owns_titlebar_drag() -> bool {
    over_the_app()
}

/// Where the first button's box is from the window's top left, on a row `row` high: at the middle of its height, at
/// whole pixels.
pub fn position(row: f32) -> Point<Pixels> {
    point(
        px(LEFT - (BUTTON.width - DISC) / 2.),
        px(((row - BUTTON.height) / 2.).floor()),
    )
}

/// Where room is kept for the buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// A row over the sidebar's logo, at the usual width.
    Sidebar,
    /// The window's top left corner, the sidebar folded: the row of the tabs begins past them, and the sidebar under them.
    Corner,
    /// The left of the top bar of a narrow window; a row over the logo of its drawer.
    TopBar,
    /// The left of the bar of a panel, which has it in place of the top bar of a narrow window.
    PanelBar,
    /// The window's top, with no sidebar.
    Top,
}

impl Place {
    /// How high the row they are on is.
    pub fn row(self) -> f32 {
        match self {
            Self::TopBar => sidebar::TOP_BAR,
            Self::Sidebar | Self::Corner | Self::PanelBar | Self::Top => ROW,
        }
    }
}

thread_local! {
    /// Where room is kept in the window being drawn.
    static PLACE: Cell<Option<Place>> = const { Cell::new(None) };
    /// Whether the row of the tabs of the page being laid out begins the page, at the window's top.
    static TABS_FIRST: Cell<bool> = const { Cell::new(false) };
    /// Whether something told over the page is at the window's top in the page's place.
    static TOLD_OVER: Cell<bool> = const { Cell::new(false) };
    /// Whether it has its place in the page.
    static TABS_LAID_OUT: Cell<bool> = const { Cell::new(false) };
    /// Where the buttons were put last.
    static PUT: Cell<Option<Point<Pixels>>> = const { Cell::new(None) };
}

/// Where room is kept in `root`'s window as it is: nowhere in full screen, where macOS hides the buttons.
fn place_of(root: &Root, window: &Window) -> Option<Place> {
    if !shown() || window.is_fullscreen() {
        return None;
    }
    Some(match &root.screen {
        Screen::Connected(_) if sidebar::is_narrow(f32::from(super::touch::room(window).width)) => {
            if super::trial::panel_has_bar(root) {
                Place::PanelBar
            } else {
                Place::TopBar
            }
        }
        Screen::Connected(_) if root.sidebar.collapsed => Place::Corner,
        Screen::Connected(_) => Place::Sidebar,
        _ => Place::Top,
    })
}

/// Reads where room is kept in `root`'s window, before it is laid out, and tells macOS where its buttons are then.
pub(super) fn lay(root: &Root, window: &Window) -> Option<Place> {
    // Behind a video that has the window be the whole screen, the page is laid out as it was before (`laid_out_in`).
    let place = if trial::video_has_window() {
        place()
    } else {
        place_of(root, window)
    };
    PLACE.set(place);
    if let Some(place) = place {
        let at = position(place.row());
        // gpui (0.3.0) has it on macOS alone.
        if PUT.replace(Some(at)) != Some(at) {
            #[cfg(target_os = "macos")]
            window.set_traffic_light_position(at);
        }
    }
    place
}

/// Where room is kept in the window being drawn.
pub(super) fn place() -> Option<Place> {
    PLACE.get()
}

/// Whether the buttons lie over the window's top left.
pub(super) fn over_window() -> bool {
    place().is_some()
}

/// Where macOS was last told its buttons are.
#[cfg(all(test, target_os = "linux"))]
fn put() -> Option<Point<Pixels>> {
    PUT.get()
}

/// A page is about to be laid out, whose row of tabs, if it has one, begins it (`tabs_first`) or lies elsewhere.
/// Something told over the page (`told_over`) is at the window's top in its place: beside the folded sidebar it begins
/// past the buttons as it is, and the page under it keeps no room for them.
pub(super) fn new_page(tabs_first: bool, told_over: bool) {
    TABS_FIRST.set(tabs_first && !told_over);
    TOLD_OVER.set(told_over);
    TABS_LAID_OUT.set(false);
}

/// The page being laid out has the row of the tabs. They are drawn after it ([`super::session_tabs::view`]): the [`band`]
/// is drawn with the page, and cannot wait for them.
pub(super) fn tabs_laid_out() {
    TABS_LAID_OUT.set(true);
}

/// What the row of the tabs keeps at its left: past the folded sidebar, the rest of the buttons' room.
pub(super) fn tabs_room() -> Option<f32> {
    (place() == Some(Place::Corner) && TABS_FIRST.get()).then_some(ROOM - sidebar::COLLAPSED)
}

/// The row over a page with no row of tabs beside the folded sidebar, as high as that row and with its line: the
/// window is dragged by it.
pub(super) fn band() -> Option<Div> {
    (place() == Some(Place::Corner) && !(TABS_FIRST.get() && TABS_LAID_OUT.get()) && !TOLD_OVER.get())
        .then(|| row("traffic-lights-band", ROW).w_full().border_b_1())
}

/// The window's top left corner over the folded sidebar: the row of the tabs, or the [`band`], goes on from it.
pub(super) fn corner() -> Option<Div> {
    (place() == Some(Place::Corner)).then(|| row("traffic-lights-row", ROW).w(px(sidebar::COLLAPSED)).border_b_1())
}

/// How high the row over the sidebar's logo is, if it has one: beside the page, and in a narrow window's drawer.
pub(super) fn sidebar_row() -> Option<f32> {
    match place()? {
        place @ (Place::Sidebar | Place::TopBar | Place::PanelBar) => Some(place.row()),
        Place::Corner | Place::Top => None,
    }
}

/// A row `height` high with nothing in it but the buttons macOS draws: the window is dragged by it.
pub(super) fn row(selector: &'static str, height: f32) -> Div {
    window_controls::drags(div().flex_none().h(px(height)).border_color(border()), selector)
}

#[cfg(all(test, target_os = "linux"))]
mod tests;

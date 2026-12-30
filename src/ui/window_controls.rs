// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window's own titlebar, which the app draws in place of Windows' (4rtofl/Gasho.Epic#1058): Windows' is hidden
//! (gpui's `appears_transparent`), the window is dragged by the sidebar's top and by what is empty at the top of the
//! page beside it, and the window's top right corner holds the buttons that minimize, maximize or restore, and close it.
//! gpui hands an element's [`WindowControlArea`] to Windows as its titlebar and buttons (`WM_NCHITTEST`), which then
//! move, snap and close the window as its own titlebar does.
//!
//! What Windows takes for its titlebar hears no click. So the window is dragged by a page's top only where the page tells
//! that nothing is pressed ([`page`], [`vacant`], [`words`]).
//!
//! Whether the window is drawn so is decided in [`shown`] alone: on Windows, always; elsewhere, only for a look at it.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::OsStr;

use std::rc::Rc;

use gpui::{
    App, Bounds, Canvas, DispatchPhase, Div, Global, Hitbox, HitboxBehavior, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Rgba, ScrollHandle, Window, WindowControlArea, canvas, div, point,
    prelude::*, px,
};

use super::anim::{HoverColorsExt, mix_oklab};
use super::icons::icon;
use super::theme::{FOREGROUND, FOREGROUND_ON_DARK, MUTED_FG, MUTED_ON_DARK, alpha, rgb};

/// The width of each button, as Windows 11's own.
pub const BUTTON_WIDTH: f32 = 46.;
/// The room the buttons take at the right of the row they lie on.
pub const WIDTH: f32 = 3. * BUTTON_WIDTH;
/// Their height over a page: the row of the tabs', under its line (37 high with it).
pub const HEIGHT: f32 = 36.;
/// The priority of the buttons' `deferred`, over the dialogs' and the palette's.
pub(super) const PRIORITY: usize = super::palette::PRIORITY + 1;
/// The red of Windows 11's close button under the pointer.
const CLOSE_RED: u32 = 0xc42b1c;
/// The size the icons are drawn at: their SVG's own (24), one to a pixel, so that their lines of 1px lie on the
/// pixels'. It is even, as the buttons' width and heights, for the icons to lie at whole pixels in them.
const ICON: f32 = 24.;
/// The buttons' icons ([`super::icons`]): minimize, maximize, restore (the window maximized) and close, of their own
/// and not Lucide's, which fill their frame each as it does (4rtofl/Gasho.Epic#1160).
const MINIMIZE: &str = "window-minimize";
const MAXIMIZE: &str = "window-maximize";
const RESTORE: &str = "window-restore";
const CLOSE: &str = "window-close";

/// The variable that draws the window as on Windows elsewhere too: `GASHO_GPUI_WINDOW_CONTROLS=1`. It is there for a
/// look at it, to take its pictures on Linux: only Windows does what the buttons and the dragged sidebar ask.
#[cfg_attr(test, allow(dead_code))]
const VARIABLE: &str = "GASHO_GPUI_WINDOW_CONTROLS";

/// Whether the window has the app's titlebar in place of the system's: on Windows always, and elsewhere while
/// [`VARIABLE`] is `1`. In a test, only once [`show_for_test`] asked for it, on every platform.
pub fn shown() -> bool {
    #[cfg(test)]
    {
        TEST_SHOWN.with(Cell::get)
    }
    #[cfg(not(test))]
    {
        static SHOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *SHOWN.get_or_init(|| decide(cfg!(target_os = "windows"), std::env::var_os(VARIABLE).as_deref()))
    }
}

/// Whether the system's titlebar is hidden: on Windows, where the app's is always [`shown`]. Elsewhere [`VARIABLE`]
/// draws the app's under the system's, which is kept.
#[cfg(not(target_family = "wasm"))]
pub fn hides_system_titlebar() -> bool {
    cfg!(target_os = "windows") && shown()
}

/// [`shown`] on Windows (`windows`) or elsewhere, with [`VARIABLE`] as `variable`.
#[cfg_attr(test, allow(dead_code))]
fn decide(windows: bool, variable: Option<&OsStr>) -> bool {
    windows || variable == Some(OsStr::new("1"))
}

/// Whether the window is dragged by places of the app's: with the app's titlebar, and on macOS, whose own is hidden
/// too ([`super::traffic_lights`]) while the window is not in full screen.
pub(super) fn places() -> bool {
    shown() || super::traffic_lights::over_window()
}

#[cfg(test)]
thread_local! {
    static TEST_SHOWN: Cell<bool> = const { Cell::new(false) };
}

/// Draws this test's windows as on Windows ([`shown`]) or not: gpui's tests draw each window on the thread of their
/// test.
#[cfg(test)]
pub(super) fn show_for_test(shown: bool) {
    TEST_SHOWN.with(|cell| cell.set(shown));
}

/// Where the window is dragged by, as it was last laid out.
#[derive(Default)]
struct Places {
    /// The hitboxes of each place, by its name. Those of one no longer drawn stay, and gpui finds them under no pointer.
    drags: BTreeMap<&'static str, Vec<Hitbox>>,
    /// What the page being laid out tells of itself, until its [`top`] takes it.
    page: PageTold,
    /// Whether the mouse is held since it was pressed on one of them, on macOS, the window not moved yet.
    held: Rc<Cell<bool>>,
}

impl Global for Places {}

/// What a page tells of what it holds.
#[derive(Default)]
struct PageTold {
    /// It does tell ([`page`]).
    tells: bool,
    /// What its boxes hold, taken for something pressed.
    held: Vec<Bounds<Pixels>>,
    /// The boxes that told of what they hold themselves, and so are not held as a whole.
    boxes: Vec<Bounds<Pixels>>,
}

impl PageTold {
    /// `held` are in one of its boxes: those of them that are boxes of its own have told already, laid out before it.
    fn hold(&mut self, held: &[Bounds<Pixels>]) {
        let boxes = &self.boxes;
        let pressed = held.iter().filter(|held| !boxes.iter().any(|told| same(told, held)));
        self.held.extend(pressed);
    }
}

/// `el` is where the window is dragged, a double click maximizing or restoring it (Windows' `HTCAPTION`; on macOS, what
/// it is set to do), while the window has the app's titlebar. What lies over it and is pressed holds the mouse from it
/// ([`holds`]).
pub(super) fn drags(el: Div, selector: &'static str) -> Div {
    if places() {
        el.debug_selector(move || selector.into())
            .child(place(selector, |bounds, _, _| vec![bounds]))
    } else {
        el
    }
}

/// The window is dragged by what `empty` finds of the room this lies over, all of what it is in. It holds the mouse from
/// nothing under it.
fn place(
    name: &'static str,
    empty: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) -> Vec<Bounds<Pixels>> + 'static,
) -> Canvas<()> {
    canvas(
        move |bounds, window, cx| {
            let drags = (empty(bounds, window, cx).into_iter())
                .map(|bounds| window.insert_hitbox(bounds, HitboxBehavior::Normal))
                .collect();
            cx.default_global::<Places>().drags.insert(name, drags);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Tells gpui every place the window is dragged by. [`super::parts::Shell`] draws it, on every frame: gpui (0.3.0) keeps
/// the hitboxes of a view it draws from its cache, but not that the window is dragged by them, so that an element's own
/// `window_control_area` is lost in the frames that [`super::Root`] is drawn so in.
///
/// macOS takes no such place from gpui (0.3.0: its `on_hit_test_window_control` does nothing). There the app moves the
/// window itself, once the mouse pressed on one of them is moved, and tells a double click on one as the titlebar's.
pub(super) fn tell() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |_, (), window, cx| {
            #[cfg(all(test, target_os = "linux"))]
            told::new_frame();
            let windows = shown();
            let Some(places) = cx.try_global::<Places>() else {
                return;
            };
            let drags: Vec<Hitbox> = places.drags.values().flatten().cloned().collect();
            for hitbox in &drags {
                #[cfg(all(test, target_os = "linux"))]
                told::tell(hitbox);
                if windows {
                    window.insert_window_control_hitbox(WindowControlArea::Drag, hitbox.clone());
                }
            }
            if !windows {
                follow(drags, places.held.clone(), window);
            }
        },
    )
    .absolute()
    .size_0()
}

/// Moves the window once the left button, pressed on one of `drags`, is held and moved, and tells macOS a double click
/// on one of them as its titlebar's. What is pressed there itself is over them, or left out of them.
fn follow(drags: Vec<Hitbox>, held: Rc<Cell<bool>>, window: &mut Window) {
    let pressed = held.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
            return;
        }
        // As gpui finds the place under the pointer for Windows: through what lies over it and keeps only the hover
        // for itself, and not through what holds the mouse ([`holds`]).
        let over = drags.iter().any(|hitbox| hitbox.should_handle_scroll(window));
        pressed.set(over && event.click_count == 1);
        if over && event.click_count == 2 {
            double_click(window);
        }
    });
    let moved = held.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        if moved.replace(false) && event.pressed_button == Some(MouseButton::Left) {
            start_move(window);
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, _, _, _| held.set(false));
}

/// Starts the window's move with the mouse held. A test's window has none (gpui's panics): it is counted.
#[cfg_attr(test, allow(unused_variables))]
fn start_move(window: &Window) {
    #[cfg(all(test, target_os = "linux"))]
    told::moved();
    #[cfg(not(test))]
    window.start_window_move();
}

/// A double click on the titlebar, which macOS answers as it is set to: it zooms the window, minimizes it or does
/// nothing.
#[cfg_attr(test, allow(unused_variables))]
fn double_click(window: &Window) {
    #[cfg(all(test, target_os = "linux"))]
    told::double_clicked();
    #[cfg(not(test))]
    window.titlebar_double_click();
}

/// Another page is about to be laid out: what was told of one with no [`top`] after it, as a dialog's, is not of it.
pub(super) fn new_page(cx: &mut App) {
    if places() {
        cx.default_global::<Places>().page = PageTold::default();
    }
}

/// A `div()` that a page with no row of tabs is made of. In the page's [`top`], what it holds is taken for something
/// pressed, and all the rest is empty, beside it too.
///
/// Not for one with `track_scroll` (and so `scrollbars`): gpui tells nothing of what lies in that.
pub(super) fn page() -> Div {
    telling(|told, held| {
        told.tells = true;
        told.hold(held);
    })
}

/// A `div()` in a [`page`]: what it holds is taken for something pressed in its place, and the rest of it is empty.
pub(super) fn vacant() -> Div {
    telling(PageTold::hold)
}

/// A `div()` in a [`page`] with nothing pressed in it: all of it is empty, its words too.
pub(super) fn words() -> Div {
    telling(|_, _| {})
}

fn telling(tell: impl Fn(&mut PageTold, &[Bounds<Pixels>]) + 'static) -> Div {
    if !places() {
        return div();
    }
    div()
        // The first of its children is as large as it is, for where it lies itself.
        .child(div().absolute().inset_0())
        .on_children_prepainted(move |children, _, cx| {
            if let [own, held @ ..] = &children[..] {
                let told = &mut cx.default_global::<Places>().page;
                tell(told, held);
                told.boxes.push(*own);
            }
        })
}

/// Whether `inside`, a box without its border, is that of `outside`.
fn same(inside: &Bounds<Pixels>, outside: &Bounds<Pixels>) -> bool {
    let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);
    near(inside.left(), outside.left())
        && near(inside.top(), outside.top())
        && near(inside.right(), outside.right())
        && near(inside.bottom(), outside.bottom())
}

/// The top of the page it lies over, as high as the window's buttons, `beside` narrower at its right for what lies beside
/// the page: the window is dragged by what the page tells is empty in it. Drawn after the page.
pub(super) fn top(name: &'static str, beside: f32) -> Option<impl IntoElement> {
    places().then(|| {
        place(name, |bounds, window, cx| {
            let told = std::mem::take(&mut cx.default_global::<Places>().page);
            // A narrow window has its top bar.
            if told.tells && !narrow(window) {
                rest(bounds, &told.held)
            } else {
                Vec::new()
            }
        })
        .h(px(HEIGHT))
        // The scrollbar at the page's right is dragged itself.
        .right(px(beside + super::scrollbar::THICKNESS))
    })
}

/// Over the row that `scroll` scrolls: the window is dragged by what is empty beside and between what it holds. Drawn
/// after the row.
pub(super) fn along(name: &'static str, scroll: ScrollHandle) -> impl IntoElement {
    place(name, move |bounds, window, _| {
        if narrow(window) {
            return Vec::new();
        }
        let held: Vec<_> = (0..scroll.children_count())
            .filter_map(|i| scroll.bounds_for_item(i))
            // gpui keeps where they lie before they are scrolled.
            .map(|held| held + scroll.offset())
            .collect();
        rest(bounds, &held)
    })
}

fn narrow(window: &Window) -> bool {
    super::sidebar::is_narrow(f32::from(super::touch::room(window).width))
}

/// What `held` leaves of `room`.
fn rest(room: Bounds<Pixels>, held: &[Bounds<Pixels>]) -> Vec<Bounds<Pixels>> {
    held.iter().fold(vec![room], |rest, held| {
        rest.into_iter().flat_map(|room| around(room, held)).collect()
    })
}

/// What `held` leaves of `room`: over it, under it, and at its left and right.
fn around(room: Bounds<Pixels>, held: &Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let held = room.intersect(held);
    if held.is_empty() {
        return vec![room];
    }
    let (left, right) = (room.left(), room.right());
    [
        (point(left, room.top()), point(right, held.top())),
        (point(left, held.bottom()), point(right, room.bottom())),
        (point(left, held.top()), point(held.left(), held.bottom())),
        (point(held.right(), held.top()), point(right, held.bottom())),
    ]
    .into_iter()
    .map(|(from, to)| Bounds::from_corners(from, to))
    .filter(|rest| !rest.is_empty())
    .collect()
}

/// `el`, over a place the window is dragged by ([`drags`]), keeps the mouse for itself while the window has the app's
/// titlebar: the hitboxes gpui finds for Windows stop at it, and a press on it is not taken for one on the titlebar.
pub(super) fn holds<E: InteractiveElement>(el: E) -> E {
    if places() { el.occlude() } else { el }
}

/// The three buttons, `height` high, the window `maximized` or not: gpui's [`WindowControlArea`]s, which Windows
/// presses (and snaps the window by, from the maximize button). They hold the mouse from what lies under them, which is
/// dark in every theme or not (`over_dark`).
pub(super) fn render(maximized: bool, height: f32, over_dark: bool) -> impl IntoElement {
    let [rest, lit] = if over_dark {
        [MUTED_ON_DARK(), FOREGROUND_ON_DARK()]
    } else {
        [MUTED_FG(), FOREGROUND()]
    };
    let under_pointer = (lit, alpha(lit, 0x14));
    div()
        .id("window-controls")
        .debug_selector(|| "window-controls".into())
        .flex()
        .flex_none()
        .h(px(height))
        .occlude()
        .child(button(
            "window-minimize",
            WindowControlArea::Min,
            MINIMIZE,
            rest,
            under_pointer,
        ))
        .child(button(
            "window-maximize",
            WindowControlArea::Max,
            if maximized { RESTORE } else { MAXIMIZE },
            rest,
            under_pointer,
        ))
        .child(button(
            "window-close",
            WindowControlArea::Close,
            CLOSE,
            rest,
            (rgb(0xffffff), rgb(CLOSE_RED)),
        ))
}

/// A button: its icon muted (`rest`), and under the pointer brighter on a ground 8% of the text's color, or white on
/// red for the close button (`lit` on `ground`), as Windows 11's change.
fn button(
    id: &'static str,
    area: WindowControlArea,
    name: &'static str,
    rest: Rgba,
    (lit, ground): (Rgba, Rgba),
) -> impl IntoElement {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .relative()
        .w(px(BUTTON_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(area)
        .hover_along(move |b, along| {
            b.bg(mix_oklab(alpha(ground, 0).into(), ground.into(), along))
                .child(icon(name, ICON, rest))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .opacity(along)
                        .child(icon(name, ICON, lit)),
                )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_always_has_the_app_s_titlebar_and_elsewhere_only_with_the_variable_at_1() {
        assert!(decide(true, None));
        assert!(decide(true, Some(OsStr::new("0"))));
        assert!(!decide(false, None));
        assert!(!decide(false, Some(OsStr::new("0"))));
        assert!(!decide(false, Some(OsStr::new(""))));
        assert!(decide(false, Some(OsStr::new("1"))));
    }

    #[test]
    fn the_buttons_icons_are_served_here() {
        use gpui::AssetSource;

        for name in [MINIMIZE, MAXIMIZE, RESTORE, CLOSE] {
            let svg = super::super::icons::Icons.load(&format!("icons/{name}.svg")).unwrap();
            assert!(svg.is_some(), "{name}");
        }
    }

    /// Where an icon's lines lie drawn [`ICON`] square, in px from its top left, as gpui reads its SVG to draw it.
    #[derive(Debug)]
    struct Drawn {
        left: f32,
        top: f32,
        width: f32,
        height: f32,
        /// The width of each of its lines, in px.
        lines: Vec<f32>,
    }

    fn drawn(name: &str) -> Drawn {
        use gpui::AssetSource;

        fn lines(group: &usvg::Group, scale: f32, widths: &mut Vec<f32>) {
            for node in group.children() {
                match node {
                    usvg::Node::Group(group) => lines(group, scale, widths),
                    usvg::Node::Path(path) => {
                        let stroke = path.stroke().unwrap_or_else(|| panic!("{path:?} is a line"));
                        widths.push(stroke.width().get() * path.abs_transform().sx * scale);
                    }
                    other => panic!("{other:?} is no line"),
                }
            }
        }

        let svg = super::super::icons::Icons
            .load(&format!("icons/{name}.svg"))
            .unwrap()
            .unwrap_or_else(|| panic!("{name} is an icon"));
        let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).unwrap();
        let scale = ICON / tree.size().width();
        let outline = tree.root().abs_stroke_bounding_box();
        let mut widths = vec![];
        lines(tree.root(), scale, &mut widths);
        Drawn {
            left: outline.left() * scale,
            top: outline.top() * scale,
            width: outline.width() * scale,
            height: outline.height() * scale,
            lines: widths,
        }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    // 4rtofl/Gasho.Epic#1160: the icons of maximize and restore were larger than those of minimize and close (Lucide's
    // `square` 13.3px wide and `copy` 14.7px, drawn 16px square, `minus` 10.7px and `x` 9px). As Windows 11's buttons',
    // they are as large as one another.
    #[test]
    fn the_buttons_icons_are_as_large_as_one_another() {
        let sizes: Vec<_> = [MINIMIZE, MAXIMIZE, RESTORE, CLOSE]
            .into_iter()
            .map(|name| {
                let d = drawn(name);
                (name, d.width, d.height)
            })
            .collect();
        assert!(
            sizes.iter().all(|(_, w, _)| near(*w, sizes[0].1)),
            "as wide as one another: {sizes:?}"
        );
        assert!(
            sizes[1..].iter().all(|(_, _, h)| near(*h, sizes[1].2)),
            "maximize, restore and close as high as one another: {sizes:?}"
        );
    }

    // Each fills a frame 10px square at the middle of its button, as Windows 11's (Segoe Fluent Icons' ChromeMinimize,
    // ChromeMaximize, ChromeRestore and ChromeClose); minimize is a line 10px wide across it. The frame's edges lie on
    // the pixels' at 100%, the icon at whole pixels in the button, so that its lines of 1px are not blurred over two.
    #[test]
    fn each_icon_fills_a_frame_10_px_square_at_the_middle_of_its_button() {
        let frame = (ICON - 10.) / 2.;
        for name in [MAXIMIZE, RESTORE, CLOSE] {
            let d = drawn(name);
            assert!(
                near(d.left, frame) && near(d.top, frame) && near(d.width, 10.) && near(d.height, 10.),
                "{name}: {d:?}"
            );
        }
        let d = drawn(MINIMIZE);
        assert!(near(d.left, frame) && near(d.width, 10.), "{d:?}");
        assert!(near(d.height, 1.), "a line: {d:?}");
        assert!(
            (d.top + d.height / 2. - ICON / 2.).abs() <= 0.5,
            "across the frame's middle: {d:?}"
        );
        assert!(near(d.top, d.top.round()), "on a row of pixels: {d:?}");
        assert_eq!(frame, frame.round(), "on the pixels' edges");
        for room in [BUTTON_WIDTH, HEIGHT, super::super::sidebar::TOP_BAR] {
            let side = (room - ICON) / 2.;
            assert_eq!(side, side.round(), "the icon at whole pixels in {room}");
        }
    }

    #[test]
    fn the_buttons_icons_lines_are_1_px_wide() {
        for name in [MINIMIZE, MAXIMIZE, RESTORE, CLOSE] {
            let d = drawn(name);
            assert!(!d.lines.is_empty(), "{name}");
            assert!(d.lines.iter().all(|w| near(*w, 1.)), "{name}: {d:?}");
        }
    }

    // Restore is the square of maximize and one behind it, 2px to its upper right, drawn only where the front one does
    // not hide it: its outline is maximize's square.
    #[test]
    fn restore_is_two_squares_in_the_outline_of_maximize_s() {
        let (restore, maximize) = (drawn(RESTORE), drawn(MAXIMIZE));
        assert!(
            near(restore.left, maximize.left)
                && near(restore.top, maximize.top)
                && near(restore.width, maximize.width)
                && near(restore.height, maximize.height),
            "{restore:?} in {maximize:?}"
        );
        assert_eq!(
            restore.lines.len(),
            2,
            "the front square and what is seen of the one behind: {restore:?}"
        );
    }

    #[test]
    fn what_is_empty_of_a_room_is_all_that_nothing_held_covers() {
        let rect = |left: f32, top: f32, right: f32, bottom: f32| {
            Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom)))
        };
        let room = rect(10., 0., 110., 36.);
        assert_eq!(rest(room, &[]), [room]);
        assert_eq!(rest(room, &[rect(0., 40., 200., 60.)]), [room], "under it");
        assert!(rest(room, &[rect(0., -10., 200., 60.)]).is_empty(), "all over it");
        // One in it, one over it and one that goes out of its right.
        let held = [
            rect(20., 10., 30., 20.),
            rect(25., 15., 60., 30.),
            rect(100., -5., 300., 12.),
        ];
        let empty = rest(room, &held);
        for x in 0..120 {
            for y in 0..40 {
                let at = point(px(x as f32 + 0.5), px(y as f32 + 0.5));
                let expected = room.contains(&at) && !held.iter().any(|held| held.contains(&at));
                let found = empty.iter().filter(|empty| empty.contains(&at)).count();
                assert_eq!(found, usize::from(expected), "{at:?} in {empty:?}");
            }
        }
    }

    #[test]
    fn a_test_draws_the_system_s_titlebar_until_it_asks_for_the_app_s() {
        assert!(!shown());
        show_for_test(true);
        assert!(shown());
        show_for_test(false);
        assert!(!shown());
    }
}

/// Where gpui is told that the window is dragged, for the tests. It answers Windows (`WM_NCHITTEST`) by the hitboxes it
/// is told while a frame is painted and those under the pointer, and lets nothing else ask it.
#[cfg(all(test, target_os = "linux"))]
pub(super) mod told {
    use std::cell::{Cell, RefCell};

    use gpui::{CursorStyle, Hitbox, Modifiers, Pixels, Point, VisualTestContext, point, px};

    use super::super::parts::cursor_at;

    thread_local! {
        /// What was told in the frame painted last.
        static TOLD: RefCell<Vec<Hitbox>> = const { RefCell::new(Vec::new()) };
        /// How many times the window began to move, and a double click was told as the titlebar's, on macOS.
        static MOVES: Cell<usize> = const { Cell::new(0) };
        static DOUBLE_CLICKS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn moved() {
        MOVES.set(MOVES.get() + 1);
    }

    pub(super) fn double_clicked() {
        DOUBLE_CLICKS.set(DOUBLE_CLICKS.get() + 1);
    }

    /// How many times the window began to move by the app, as it does on macOS.
    pub(in super::super) fn moves() -> usize {
        MOVES.get()
    }

    /// How many double clicks were told as the titlebar's, on macOS.
    pub(in super::super) fn double_clicks() -> usize {
        DOUBLE_CLICKS.get()
    }

    /// Another frame is painted, with nothing told yet.
    pub(super) fn new_frame() {
        TOLD.take();
    }

    pub(super) fn tell(hitbox: &Hitbox) {
        TOLD.with_borrow_mut(|told| told.push(hitbox.clone()));
    }

    /// Whether the window is dragged by what is under the pointer, in the frame painted last.
    pub(in super::super) fn under_pointer(cx: &mut VisualTestContext) -> bool {
        cx.update(|window, _| TOLD.with_borrow(|told| told.iter().any(|hitbox| hitbox.should_handle_scroll(window))))
    }

    /// Whether the window is dragged by what is at `at`, once the pointer is there.
    pub(in super::super) fn at(cx: &mut VisualTestContext, at: Point<Pixels>) -> bool {
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.run_until_parked();
        under_pointer(cx)
    }

    /// Goes over the window's top from `left` to `right`, as high as the window's buttons: in how many of the places
    /// looked at the window is dragged. In none of them is anything pressed or typed in, which shows a pointer of its
    /// own.
    pub(in super::super) fn sweep(cx: &mut VisualTestContext, left: Pixels, right: Pixels) -> usize {
        swept(cx, left, right).0
    }

    /// [`sweep`], and in how many of the places something is pressed or typed in.
    pub(in super::super) fn swept(cx: &mut VisualTestContext, left: Pixels, right: Pixels) -> (usize, usize) {
        let (mut dragged, mut pressed) = (0, 0);
        for y in [4., 20., 34.] {
            let mut at = point(left + px(4.), px(y));
            while at.x < right {
                let cursor = cursor_at(cx, at);
                if under_pointer(cx) {
                    assert_eq!(cursor, CursorStyle::Arrow, "what is pressed at {at:?} drags the window");
                    dragged += 1;
                } else if cursor != CursorStyle::Arrow {
                    pressed += 1;
                }
                at.x += px(16.);
            }
        }
        (dragged, pressed)
    }
}

/// The window drawn as on Windows, on Linux: where its buttons and the places it is dragged by lie, and what makes
/// room for them.
#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gpui::{
        Bounds, Entity, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
        VisualTestContext, point, size,
    };
    use serde_json::json;

    use super::super::parts::{drawn, window_for_test};
    use super::super::tests::root_for_test;
    use super::super::{LaunchPlacement, Live, Root, Route, Screen, SidePanel, sidebar, trial};
    use super::*;

    /// A window `width` wide on s1 of m1, whose worktree /repo runs `sessions` sessions, drawn as on Windows or not.
    fn window(
        app: &mut TestAppContext,
        controls: bool,
        sessions: usize,
        width: f32,
    ) -> (Entity<Root>, &mut VisualTestContext) {
        show_for_test(controls);
        let sessions: Vec<serde_json::Value> = (1..=sessions)
            .map(|i| {
                json!({
                    "sessionId": format!("s{i}"), "cwd": "/repo", "managed": true, "status": "idle", "startedAt": i
                })
            })
            .collect();
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![
                serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "sessions": sessions}))
                    .unwrap(),
            ]
            .into();
            root
        });
        cx.simulate_resize(size(px(width), px(800.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn laid(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    fn go(root: &Entity<Root>, cx: &mut VisualTestContext, route: Route) {
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.route = route;
        });
        redraw(root, cx);
    }

    /// The buttons at the window's top right, `height` high in a window `width` wide, each 46 wide: minimize,
    /// maximize (the window is not maximized: its icon is a square), close.
    fn assert_buttons(cx: &mut VisualTestContext, width: f32, height: f32) -> Bounds<Pixels> {
        let controls = laid(cx, "window-controls");
        assert_eq!(controls.origin, gpui::point(px(width - WIDTH), px(0.)));
        assert_eq!(controls.size, size(px(WIDTH), px(height)));
        for (i, id) in ["window-minimize", "window-maximize", "window-close"]
            .into_iter()
            .enumerate()
        {
            let button = laid(cx, id);
            assert_eq!(button.left(), controls.left() + px(i as f32 * BUTTON_WIDTH), "{id}");
            assert_eq!(button.size, size(px(BUTTON_WIDTH), px(height)), "{id}");
        }
        controls
    }

    // 4rtofl/Gasho.Epic#1058: the session's screen as on Windows: the sidebar's header drags the window, the buttons are
    // at the right of the tabs' row, which ends where they begin and is 138 narrower, its tabs scrolling in it.
    #[test]
    fn on_windows_the_tabs_end_where_the_window_s_buttons_begin_and_the_sidebar_s_top_drags_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, 12, 1400.);
        assert!(cx.debug_bounds("window-controls").is_none());
        assert!(cx.debug_bounds("sidebar-drag").is_none());
        let (bar, tabs, toggle) = (laid(cx, "tab-bar"), laid(cx, "tabs"), laid(cx, "tabs-header"));
        assert_eq!(bar.right(), px(1400.));
        assert_eq!(toggle.right(), px(1400. - 8.), "as before, `mr-2`");

        show_for_test(true);
        redraw(&root, cx);
        let controls = assert_buttons(cx, 1400., HEIGHT);
        let shrunk = laid(cx, "tabs");
        assert_eq!(laid(cx, "tab-bar").right(), px(1400.));
        assert_eq!(laid(cx, "tabs-header").right(), controls.left() - px(8.));
        assert_eq!(shrunk.size.width, tabs.size.width - px(WIDTH));
        assert!(
            laid(cx, "tab-bar").bottom() >= controls.bottom(),
            "on the row, above its line"
        );
        // The last of the tabs, out of view, scrolls in the row.
        let last = laid(cx, "tab-s12");
        assert!(last.right() > shrunk.right());

        let logo = laid(cx, "sidebar-logo");
        let drag = laid(cx, "sidebar-drag");
        let width = root.read_with(cx, |root, _| root.sidebar.shown_width());
        assert_eq!(drag.origin, gpui::point(px(0.), px(0.)));
        assert_eq!(
            drag.size,
            // Inside the sidebar's line at its right.
            size(px(width - 1.), px(56.)),
            "the header's row, past its padding"
        );
        assert_eq!(logo.left(), px(18.), "where it was");
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.executor().advance_clock(std::time::Duration::from_millis(800));
        redraw(&root, cx);
        assert_eq!(
            laid(cx, "sidebar-drag").size,
            size(px(sidebar::COLLAPSED), px(56.)),
            "folded, the glyph's row"
        );
    }

    // In a narrow window, the top bar holds the buttons at its right, as high as it, and drags the window where
    // nothing is pressed.
    #[test]
    fn on_windows_a_narrow_window_s_top_bar_holds_the_buttons_and_drags_the_window() {
        let mut app = TestAppContext::single();
        let (_root, cx) = window(&mut app, true, 3, 700.);
        let bar = laid(cx, "top-bar");
        let controls = assert_buttons(cx, 700., sidebar::TOP_BAR);
        let drag = laid(cx, "top-bar-drag");
        assert_eq!(drag.origin, bar.origin);
        assert_eq!(
            drag.size,
            size(bar.size.width, bar.size.height - px(1.)),
            "over its line"
        );
        assert_eq!(laid(cx, "top-bar-header").right(), controls.left() - px(12. - 4.));
        assert!(laid(cx, "tabs").right() <= px(700.));
        assert!(laid(cx, "tab-bar").top() >= bar.bottom());
    }

    // The other screens: the buttons lie over the page's top right, and what would be under them is moved aside, the
    // page as high as before.
    #[test]
    fn on_windows_the_buttons_lie_over_no_button_or_text_of_the_other_screens() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1100.);
        go(&root, cx, Route::Home);
        let controls = assert_buttons(cx, 1100., HEIGHT);
        let launch = laid(cx, "home-launch");
        assert!(!launch.intersects(&controls), "{launch:?} under {controls:?}");

        root.update(cx, |root, _| root.notice = Some("送れませんでした".into()));
        redraw(&root, cx);
        let close = laid(cx, "notice-close");
        assert_eq!(close.right(), controls.left() - px(16.));
        assert!(laid(cx, "notice").top() == px(0.));
    }

    #[test]
    fn without_windows_the_notice_s_close_button_is_at_the_window_s_right() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, 3, 1100.);
        go(&root, cx, Route::Home);
        root.update(cx, |root, _| root.notice = Some("送れませんでした".into()));
        redraw(&root, cx);
        assert_eq!(laid(cx, "notice-close").right(), px(1100. - 16.));
    }

    // With no sidebar, before the connection, the window is dragged by its top left of the buttons.
    #[test]
    fn on_windows_a_screen_with_no_sidebar_is_dragged_by_the_window_s_top() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1100.);
        assert!(cx.debug_bounds("window-drag-top").is_none(), "the sidebar drags it");
        root.update(cx, |root, _| root.screen = Screen::Retry);
        redraw(&root, cx);
        let drag = laid(cx, "window-drag-top");
        assert_eq!(drag.origin, gpui::point(px(0.), px(0.)));
        assert_eq!(drag.size, size(px(1100. - WIDTH), px(HEIGHT)));
        assert_buttons(cx, 1100., HEIGHT);
    }

    fn live(root: &mut Root) -> &mut Live {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live
    }

    /// The screens with no row of tabs, each with what it is laid out in.
    fn screens() -> Vec<(Route, Option<&'static str>)> {
        let unlisted = Route::Worktree {
            machine: "m1".into(),
            path: "/elsewhere".into(),
        };
        let mut screens = vec![
            (Route::Home, Some("home-content")),
            (Route::Devices, None),
            (Route::Plugins, None),
            (Route::Automations, Some("automations-content")),
            (Route::Accounts, Some("accounts-page")),
            (unlisted, None),
        ];
        // Gasho Canary has the settings in a dialog over the window, which is not dragged by it.
        if !trial::SETTINGS_MODAL {
            screens.push((Route::Settings, None));
        }
        screens
    }

    /// Where the page begins, beside the sidebar.
    fn page_left(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
        px(root.read_with(cx, |root, _| root.sidebar.shown_width()))
    }

    /// Whether the window is dragged by what is at `at` in a frame that draws [`Root`] from gpui's cache, as each of
    /// something that moves over it does.
    fn drags_in_a_cached_frame(root: &Entity<Root>, cx: &mut VisualTestContext, at: Point<Pixels>) -> bool {
        told::at(cx, at);
        // What lights under the pointer is lit, and asks for no more frames.
        cx.executor().advance_clock(std::time::Duration::from_millis(800));
        redraw(root, cx);
        let layer = root.read_with(cx, |root, _| root.parts.over_root.entity_id());
        let (frames, root_drawn) = (drawn::times(layer), drawn::times(root.entity_id()));
        cx.update(|_, cx| cx.notify(layer));
        cx.run_until_parked();
        assert!(drawn::times(layer) > frames, "a frame was drawn");
        assert_eq!(drawn::times(root.entity_id()), root_drawn, "Root from the cache");
        told::under_pointer(cx)
    }

    // 4rtofl/Gasho.Epic#1916: at the usual width, the row of the tabs is all there is at the window's top beside the
    // sidebar, and the window was not dragged by what is empty in it.
    #[test]
    fn on_windows_the_window_is_dragged_by_what_is_empty_in_the_tabs_row() {
        let mut app = TestAppContext::single();
        let (_root, cx) = window(&mut app, true, 3, 1400.);
        let (tabs, launch) = (laid(cx, "tabs"), laid(cx, "tabs-launch"));
        let empty = point((launch.right() + tabs.right()) / 2., tabs.center().y);
        assert!(told::at(cx, empty), "right of the tabs");
    }

    // The sidebar is a view of its own: the window is dragged by its top in the frames that draw the sidebar and not
    // [`Root`], and in those that draw what is beside it, the sidebar from gpui's cache.
    #[test]
    fn on_windows_the_window_is_dragged_by_the_sidebar_s_top_whichever_of_them_is_drawn() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        for folded in [false, true] {
            if folded {
                root.update(cx, |root, cx| root.toggle_sidebar(cx));
                cx.executor().advance_clock(std::time::Duration::from_millis(800));
                redraw(&root, cx);
            }
            let top = laid(cx, "sidebar-drag");
            let at = point(top.center().x, top.top() + px(4.));
            assert!(drags_in_a_cached_frame(&root, cx, at), "folded: {folded}");
            let (sidebar, conversation) =
                root.read_with(cx, |root, _| (root.sidebar_view.entity_id(), root.conversation_shown()));
            for view in [sidebar, conversation] {
                let (view_drawn, root_drawn) = (drawn::times(view), drawn::times(root.entity_id()));
                cx.update(|_, cx| cx.notify(view));
                cx.run_until_parked();
                assert!(drawn::times(view) > view_drawn, "a frame was drawn");
                assert_eq!(drawn::times(root.entity_id()), root_drawn, "Root from the cache");
                assert!(told::under_pointer(cx), "folded: {folded}");
                let under = point(at.x, top.bottom() + px(30.));
                assert!(!told::at(cx, under), "under its top");
                assert!(told::at(cx, at));
            }
        }
    }

    // The tabs are a view of their own too: drawn alone, or from gpui's cache beside what is.
    #[test]
    fn on_windows_the_window_is_dragged_by_the_tabs_row_whichever_of_them_is_drawn() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        let (tabs, launch) = (laid(cx, "tabs"), laid(cx, "tabs-launch"));
        let empty = point((launch.right() + tabs.right()) / 2., tabs.center().y);
        assert!(drags_in_a_cached_frame(&root, cx, empty));
        let views = root.read_with(cx, |root, _| [root.tabs_view.entity_id(), root.conversation_shown()]);
        for view in views {
            let (view_drawn, root_drawn) = (drawn::times(view), drawn::times(root.entity_id()));
            cx.update(|_, cx| cx.notify(view));
            cx.run_until_parked();
            assert!(drawn::times(view) > view_drawn, "a frame was drawn");
            assert_eq!(drawn::times(root.entity_id()), root_drawn, "Root from the cache");
            assert!(told::under_pointer(cx), "right of the tabs");
            let tab = laid(cx, "tab-s2").center();
            assert!(!told::at(cx, tab), "a tab");
            assert!(told::at(cx, empty));
        }
    }

    #[test]
    fn on_windows_nothing_pressed_in_the_tabs_row_drags_the_window() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        for id in [
            "tabs-history",
            "tab-s1",
            "tab-s2",
            "tab-close-s2",
            "tabs-launch",
            "tabs-header",
            "window-close",
        ] {
            let at = laid(cx, id).center();
            assert!(!told::at(cx, at), "{id}");
        }
        let left = page_left(&root, cx);
        told::sweep(cx, left, px(1400.));

        let s2 = laid(cx, "tab-s2");
        cx.simulate_click(point(s2.left() + px(16.), s2.center().y), Modifiers::none());
        root.update(cx, |root, _| {
            let route = &live(root).route;
            assert!(
                matches!(route, Route::Session { session_id, .. } if session_id == "s2"),
                "a tab pressed opens"
            );
        });
    }

    #[test]
    fn on_windows_the_tabs_are_put_in_order_by_dragging_them_over_the_place_the_window_is_dragged_by() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        let held = Some(MouseButton::Left);
        let (s1, s3, launch) = (laid(cx, "tab-s1"), laid(cx, "tab-s3"), laid(cx, "tabs-launch"));
        cx.simulate_mouse_down(s1.center(), MouseButton::Left, Modifiers::none());
        // Past the last tab and "+", over what is empty.
        let to = point(launch.right() + px(60.), s1.center().y);
        cx.simulate_mouse_move(s1.center() + point(px(10.), px(0.)), held, Modifiers::none());
        cx.simulate_mouse_move(to, held, Modifiers::none());
        cx.simulate_mouse_move(to, held, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.executor().advance_clock(std::time::Duration::from_millis(800));
        redraw(&root, cx);
        assert_eq!(laid(cx, "tab-s1").left(), s3.left(), "the last");
        assert_eq!(laid(cx, "tab-s2").left(), s1.left(), "the first");
    }

    // More tabs than there is room for: a wheel turned over them scrolls them, and what comes under the pointer then
    // is pressed or drags the window as it is.
    #[test]
    fn on_windows_the_tabs_scroll_as_before_and_the_window_is_dragged_by_what_is_empty_where_they_come() {
        let mut app = TestAppContext::single();
        let (_root, cx) = window(&mut app, true, 30, 1400.);
        let (tabs, first) = (laid(cx, "tabs"), laid(cx, "tab-s1").left());
        let wheel = |delta: Point<Pixels>, cx: &mut VisualTestContext| {
            cx.simulate_event(ScrollEvent {
                position: tabs.center(),
                delta: ScrollDelta::Pixels(delta),
                ..Default::default()
            });
            cx.run_until_parked();
            (laid(cx, "tab-s1").left() - first).round()
        };
        assert_eq!(wheel(point(px(0.), px(-48.)), cx), px(-48.), "down");
        assert_eq!(wheel(point(px(-20.), px(-5.)), cx), px(-68.), "across");
        // Over the padding at the row's end, 16px, once it is scrolled there.
        let end = point(tabs.right() - px(6.), tabs.center().y);
        assert!(!told::at(cx, end), "a tab is there");
        wheel(point(px(0.), px(-100_000.)), cx);
        assert!(told::at(cx, end), "past \"+\"");
        let launch = laid(cx, "tabs-launch").center();
        assert!(!told::at(cx, launch));
    }

    // 36px at the top of each screen with no row of tabs, but what is pressed there.
    #[test]
    fn on_windows_the_window_is_dragged_by_what_is_empty_at_the_top_of_a_screen_with_no_tabs() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1100.);
        for (route, _) in screens() {
            go(&root, cx, route.clone());
            let left = page_left(&root, cx);
            assert!(told::at(cx, point(left + px(8.), px(8.))), "{route:?}");
            assert!(told::sweep(cx, left, px(1100.)) > 0, "{route:?}");
            assert!(
                !told::at(cx, point(left + px(8.), px(HEIGHT + 1.))),
                "{route:?}: below them"
            );
        }
        // Between the title and the button of the home's header.
        go(&root, cx, Route::Home);
        let (header, launch) = (laid(cx, "home-header"), laid(cx, "home-launch"));
        let between = point(launch.left() - px(40.), px(HEIGHT - 4.));
        assert!(header.contains(&between), "{between:?} in {header:?}");
        assert!(told::at(cx, between));
    }

    /// Opens `panel` beside the session, and draws it.
    fn open_beside(root: &Entity<Root>, cx: &mut VisualTestContext, panel: SidePanel) {
        root.update(cx, |root, cx| {
            root.panel = panel;
            root.dock.update(cx, |_, cx| cx.notify());
        });
        redraw(root, cx);
    }

    fn folder() -> SidePanel {
        SidePanel::Folder { path: "/repo".into() }
    }

    /// Whether the panel lies over the conversation, the window being too narrow for both.
    fn lies_over(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        root.read_with(cx, |root, cx| {
            root.dock_layout(root.room(), cx)
                .expect("a panel is open beside the session")
                .overlay
        })
    }

    // 4rtofl/Gasho.Epic#1951: the panel began at the window's top, its heading beside the window's buttons and the row of
    // the tabs as much narrower as it is wide.
    #[test]
    fn on_windows_a_panel_is_under_the_tabs_row_which_goes_on_to_the_window_s_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 12, 1400.);
        let row = |cx: &mut VisualTestContext| ["tab-bar", "tabs", "tabs-header"].map(|id| laid(cx, id));
        let alone = row(cx);
        let controls = laid(cx, "window-controls");
        let panels = [
            folder(),
            SidePanel::File {
                path: "/repo/a.txt".into(),
            },
            SidePanel::Graph { repo: None },
        ];
        for panel in panels {
            open_beside(&root, cx, panel.clone());
            assert!(!lies_over(&root, cx), "{panel:?}: beside the conversation");
            let (dock, [bar, tabs, header]) = (laid(cx, "dock"), row(cx));
            assert_eq!(dock.top(), bar.bottom(), "{panel:?}");
            assert_eq!((dock.right(), dock.bottom()), (px(1400.), px(800.)), "{panel:?}");
            assert_eq!([bar, tabs, header], alone, "{panel:?}: the row as with no panel");
            assert_eq!(bar.left(), page_left(&root, cx), "{panel:?}");
            assert_eq!(header.right(), controls.left() - px(8.), "{panel:?}");
        }
    }

    #[test]
    fn on_windows_the_heading_of_a_panel_under_the_tabs_row_makes_no_room_for_the_window_s_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        open_beside(&root, cx, folder());
        let (heading, close) = (laid(cx, "panel-heading"), laid(cx, "panel-close"));
        assert_eq!(heading.right() - close.right(), px(12.), "`px-4`, and × `-mr-1`");
        assert!(heading.top() >= laid(cx, "window-controls").bottom());
    }

    #[test]
    fn on_windows_a_panel_over_the_conversation_is_under_the_tabs_row() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 900.);
        let alone = laid(cx, "tab-bar");
        open_beside(&root, cx, folder());
        assert!(lies_over(&root, cx));
        let (dock, bar) = (laid(cx, "dock"), laid(cx, "tab-bar"));
        assert_eq!(bar, alone);
        assert_eq!(dock.top(), bar.bottom());
        assert_eq!((dock.right(), dock.bottom()), (px(900.), px(800.)));
    }

    #[test]
    fn on_windows_the_window_is_dragged_by_what_is_empty_in_the_tabs_row_over_a_panel() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        open_beside(&root, cx, folder());
        let (tabs, launch, dock) = (laid(cx, "tabs"), laid(cx, "tabs-launch"), laid(cx, "dock"));
        assert!(launch.right() < dock.left(), "the tabs end before the panel");
        for x in [
            (launch.right() + dock.left()) / 2.,
            dock.left() + px(20.),
            dock.center().x,
        ] {
            assert!(told::at(cx, point(x, tabs.center().y)), "{x:?} in the row");
        }
        for id in [
            "tabs-history",
            "tab-s1",
            "tab-s3",
            "tab-close-s2",
            "tabs-launch",
            "tabs-header",
            "window-close",
            "panel-heading",
            "panel-close",
        ] {
            let at = laid(cx, id).center();
            assert!(!told::at(cx, at), "{id}");
        }
        let left = page_left(&root, cx);
        assert!(told::sweep(cx, left, px(1400.)) > 0);
    }

    #[test]
    fn without_windows_a_panel_begins_at_the_window_s_top_beside_the_tabs_row() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, 3, 1400.);
        open_beside(&root, cx, folder());
        let (dock, bar) = (laid(cx, "dock"), laid(cx, "tab-bar"));
        assert!(!lies_over(&root, cx));
        assert_eq!((dock.top(), dock.bottom()), (px(0.), px(800.)));
        assert_eq!((bar.top(), bar.right()), (px(0.), dock.left()));
        let (heading, close) = (laid(cx, "panel-heading"), laid(cx, "panel-close"));
        assert_eq!(heading.right() - close.right(), px(12.));

        cx.simulate_resize(size(px(900.), px(800.)));
        open_beside(&root, cx, folder());
        let (dock, bar) = (laid(cx, "dock"), laid(cx, "tab-bar"));
        assert!(lies_over(&root, cx));
        assert_eq!((dock.top(), dock.bottom()), (px(0.), px(800.)));
        assert_eq!((bar.top(), bar.right()), (px(0.), px(900.)));
    }

    // In a narrow window the panel is in the conversation's place, its heading in the top bar.
    #[test]
    fn a_narrow_window_s_panel_is_laid_out_the_same_on_windows() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, 3, 700.);
        let at = |cx: &mut VisualTestContext| {
            open_beside(&root, cx, folder());
            assert!(cx.debug_bounds("dock").is_none(), "beside nothing");
            assert!(cx.debug_bounds("tab-bar").is_none(), "in the conversation's place");
            ["top-bar", "top-bar-back", "panel-content"].map(|id| laid(cx, id))
        };
        let elsewhere = at(cx);
        assert_eq!(elsewhere[2].top(), elsewhere[0].bottom());
        show_for_test(true);
        assert_eq!(at(cx), elsewhere);
    }

    /// The session open is no longer one that Gasho started, and its page says so.
    fn not_shown(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, _| {
            let machines = &mut live(root).machines;
            machines.received = true;
            machines.list[0].sessions[0].managed = false;
        });
        redraw(root, cx);
        laid(cx, "session-not-gasho");
    }

    // gasho-web's `SessionNotShown`, which has no row of tabs either, with a panel beside it, whose buttons are pressed.
    #[test]
    fn on_windows_the_window_is_dragged_by_the_top_of_a_session_not_shown_and_not_by_its_panel_s_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 1, 1400.);
        not_shown(&root, cx);
        open_beside(&root, cx, folder());
        let dock = laid(cx, "dock");
        let left = page_left(&root, cx);
        assert!(told::at(cx, point(left + px(8.), px(8.))));
        assert!(told::sweep(cx, left, dock.left()) > 0);
        assert!(
            told::at(cx, point(dock.center().x, px(8.))),
            "what is empty over the panel"
        );
        assert!(told::sweep(cx, dock.left(), px(1400.)) > 0);
        for id in ["panel-heading", "panel-close"] {
            let at = laid(cx, id).center();
            assert!(!told::at(cx, at), "{id}");
        }
    }

    // 4rtofl/Gasho.Epic#1951: with no row of tabs to be under, the panel is as low as under one, and the page stays where
    // it is.
    #[test]
    fn on_windows_the_panel_of_a_session_not_shown_is_as_low_as_under_the_tabs_row() {
        for (width, over) in [(1400., false), (900., true)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, true, 1, width);
            let row = laid(cx, "tab-bar");
            not_shown(&root, cx);
            let said = laid(cx, "session-not-gasho").top();
            open_beside(&root, cx, folder());
            assert_eq!(lies_over(&root, cx), over);
            let (dock, page) = (laid(cx, "dock"), laid(cx, "session-not-shown"));
            assert_eq!(dock.top(), row.bottom(), "{width}");
            assert_eq!((dock.right(), dock.bottom()), (px(width), px(800.)), "{width}");
            assert_eq!(page.top(), px(0.), "{width}");
            assert_eq!(page.right(), if over { px(width) } else { dock.left() });
            assert_eq!(laid(cx, "session-not-gasho").top(), said, "{width}");
            // The line over it, where the row's is.
            let above = laid(cx, "over-panel");
            assert_eq!((above.top(), above.bottom()), (row.top(), row.bottom()), "{width}");
            assert_eq!((above.left(), above.right()), (dock.left(), dock.right()), "{width}");
            let (heading, close) = (laid(cx, "panel-heading"), laid(cx, "panel-close"));
            assert_eq!(heading.right() - close.right(), px(12.), "{width}");
            let empty = point(dock.left() + px(40.), px(8.));
            assert!(told::at(cx, empty), "{width}: over the panel");
        }
    }

    #[test]
    fn without_windows_the_panel_of_a_session_not_shown_begins_at_the_window_s_top() {
        for width in [1400., 900.] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, false, 1, width);
            not_shown(&root, cx);
            open_beside(&root, cx, folder());
            let dock = laid(cx, "dock");
            assert_eq!((dock.top(), dock.bottom()), (px(0.), px(800.)), "{width}");
            assert!(cx.debug_bounds("over-panel").is_none(), "{width}");
        }
    }

    // What the page scrolls to its top is pressed as it is lower.
    #[test]
    fn on_windows_what_scrolls_to_the_top_of_a_screen_is_pressed_there() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1100.);
        cx.simulate_resize(size(px(1100.), px(300.)));
        go(&root, cx, Route::Home);
        let left = page_left(&root, cx);
        for down in [24., 120., 200.] {
            root.update(cx, |root, cx| {
                root.home.read(cx).scroll.set_offset(point(px(0.), px(-down)))
            });
            redraw(&root, cx);
            assert_eq!(
                root.read_with(cx, |root, cx| root.home.read(cx).scroll.offset().y),
                px(-down)
            );
            assert!(
                told::at(cx, point(left + px(8.), px(8.))),
                "beside what it holds, {down} down"
            );
            told::sweep(cx, left, px(1100.));
        }
        // Wide enough for the home, 1280 at most, to end before the window's buttons.
        cx.simulate_resize(size(px(2000.), px(300.)));
        redraw(&root, cx);
        root.update(cx, |root, cx| {
            root.home.read(cx).scroll.set_offset(point(px(0.), px(-24.)))
        });
        redraw(&root, cx);
        let launch = laid(cx, "home-launch");
        let at = point(launch.center().x, px(HEIGHT - 4.));
        assert!(launch.contains(&at), "{launch:?} at the top");
        assert!(launch.right() < laid(cx, "window-controls").left(), "{launch:?}");
        assert!(!told::at(cx, at));
        cx.simulate_click(at, Modifiers::none());
        root.update(cx, |root, cx| {
            assert!(live(root).launcher_at(LaunchPlacement::Home, cx), "pressed");
        });
    }

    // A screen that is a view of its own is drawn after [`Root`], which holds only its place: what tells where the window
    // is dragged is laid out after the screen all the same, and in the frames that draw the screen from the cache.
    #[test]
    fn on_windows_a_screen_of_its_own_is_dragged_by_what_is_empty_and_by_nothing_pressed_or_typed_in() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1100.);
        // With something pressed on each.
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            // Two, for the button of the first's accounts to be scrolled up to the window's top.
            live.machines.list = ["m1", "m2"]
                .map(|id| {
                    serde_json::from_value(json!({
                        "id": id, "name": id, "connected": true, "sessions": [],
                        "canAutomations": true, "automations": [{"id": "a1", "name": "ci-fix", "enabled": true}],
                        "canManageAccounts": true, "agents": {"claude": {"status": "loggedIn"}},
                    }))
                    .unwrap()
                })
                .to_vec()
                .into();
            live.machines.received = true;
            let run = super::super::automations::RunRow {
                machine: "m1".into(),
                run: serde_json::from_value(json!({
                    "id": "p1", "automationId": "a1", "name": "ci-fix", "at": 0, "event": {"kind": "manual", "at": 0},
                }))
                .unwrap(),
            };
            root.automations
                .update(cx, |automations, _| automations.page.runs = Some(vec![run]));
        });
        // Low, for all that each holds to be scrolled up to the window's top, however little it is.
        cx.simulate_resize(size(px(1100.), px(120.)));
        let mut seen = 0;
        for (route, _) in screens() {
            go(&root, cx, route.clone());
            if root.read_with(cx, |root, _| root.screen_view().is_none()) {
                continue;
            }
            seen += 1;
            let left = page_left(&root, cx);
            let empty = point(left + px(8.), px(8.));
            assert!(told::at(cx, empty), "{route:?}");
            assert!(drags_in_a_cached_frame(&root, cx, empty), "{route:?}, from the cache");
            let mut pressed = 0;
            for step in 0..24 {
                // What each holds to be pressed is not as far down in Gasho as in Gasho Canary.
                if step >= 6 && pressed > 0 {
                    break;
                }
                pressed += told::swept(cx, left, px(1100.)).1;
                cx.simulate_event(ScrollEvent {
                    position: point(left + px(200.), px(60.)),
                    delta: ScrollDelta::Pixels(point(px(0.), px(-32.))),
                    ..Default::default()
                });
                redraw(&root, cx);
            }
            assert!(pressed > 0, "{route:?}: something pressed came to the window's top");
        }
        assert!(seen > 0);
    }

    // What lies over the page keeps the mouse from what the window is dragged by.
    #[test]
    fn on_windows_the_window_is_not_dragged_through_the_palette() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1100.);
        go(&root, cx, Route::Home);
        let at = point(page_left(&root, cx) + px(8.), px(8.));
        root.update(cx, |root, cx| root.overlay.as_mut(cx).palette = Some(0));
        redraw(&root, cx);
        assert!(!told::at(cx, at));
        root.update(cx, |root, cx| root.drop_palette(cx));
        redraw(&root, cx);
        assert!(told::at(cx, at));
    }

    // gpui 0.3.0 draws a cached view as it was without telling Windows again that the window is dragged by what is in
    // it: while a conversation came, or anything moved over [`Root`], no place dragged the window.
    #[test]
    fn on_windows_the_window_is_dragged_as_before_in_the_frames_that_draw_root_from_the_cache() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        let sidebar = laid(cx, "sidebar-drag").center();
        assert!(told::at(cx, sidebar), "the sidebar's top");
        assert!(
            drags_in_a_cached_frame(&root, cx, sidebar),
            "the sidebar's top, from the cache"
        );
    }

    #[test]
    fn on_windows_what_is_empty_drags_the_window_and_what_is_pressed_does_not_in_the_frames_from_the_cache() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 1400.);
        let (tabs, launch) = (laid(cx, "tabs"), laid(cx, "tabs-launch"));
        let empty = point((launch.right() + tabs.right()) / 2., tabs.center().y);
        assert!(drags_in_a_cached_frame(&root, cx, empty), "the tabs' row");
        for id in ["tab-s2", "tabs-launch", "tabs-header"] {
            let at = laid(cx, id).center();
            assert!(!drags_in_a_cached_frame(&root, cx, at), "{id}");
        }
        go(&root, cx, Route::Home);
        let left = page_left(&root, cx);
        assert!(
            drags_in_a_cached_frame(&root, cx, point(left + px(8.), px(8.))),
            "the home"
        );
    }

    #[test]
    fn on_windows_a_narrow_window_is_dragged_by_its_top_bar_in_the_frames_from_the_cache() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 3, 700.);
        let (bar, header) = (laid(cx, "top-bar-drag"), laid(cx, "top-bar-header"));
        let empty = point(header.left() - px(20.), bar.center().y);
        assert!(told::at(cx, empty), "the top bar");
        assert!(!told::at(cx, header.center()));
        assert!(drags_in_a_cached_frame(&root, cx, empty), "the top bar, from the cache");
        assert!(!drags_in_a_cached_frame(&root, cx, header.center()));
    }

    // Elsewhere no place is told, and the screens are laid out the same with and without them.
    #[test]
    fn without_windows_no_place_drags_the_window_and_the_screens_are_laid_out_the_same() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, 3, 1100.);
        let session = root.update(cx, |root, _| live(root).route.clone());
        let left = page_left(&root, cx);
        assert_eq!(told::sweep(cx, left, px(1100.)), 0, "the tabs' row");
        for (route, content) in screens() {
            go(&root, cx, route.clone());
            assert_eq!(told::sweep(cx, left, px(1100.)), 0, "{route:?}");
            let Some(content) = content else { continue };
            let before = laid(cx, content);
            show_for_test(true);
            redraw(&root, cx);
            assert_eq!(laid(cx, content), before, "{route:?}");
            show_for_test(false);
        }
        go(&root, cx, session);
        let ids = ["tabs-history", "tab-s1", "tab-s3", "tabs-launch"];
        let before = ids.map(|id| laid(cx, id));
        show_for_test(true);
        redraw(&root, cx);
        assert_eq!(ids.map(|id| laid(cx, id)), before);
    }
}

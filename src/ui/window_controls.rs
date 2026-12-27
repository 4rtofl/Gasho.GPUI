// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window's own titlebar, which the app draws in place of Windows' (4rtofl/Gasho.Epic#1058): Windows' is hidden
//! (gpui's `appears_transparent`), the sidebar's top is where the window is dragged, and the window's top right corner
//! holds the buttons that minimize, maximize or restore, and close it. gpui hands an element's
//! [`WindowControlArea`] to Windows as its titlebar and buttons (`WM_NCHITTEST`), which then move, snap and close the
//! window as its own titlebar does.
//!
//! Whether the window is drawn so is decided in [`shown`] alone: on Windows, always; elsewhere, only for a look at it.

#[cfg(test)]
use std::cell::Cell;
use std::ffi::OsStr;

use gpui::{Div, Rgba, WindowControlArea, div, prelude::*, px};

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

/// `el` is where the window is dragged, a double click maximizing or restoring it (Windows' `HTCAPTION`), while the
/// window has the app's titlebar. What lies over it and is pressed holds the mouse from it ([`holds`]).
pub(super) fn drags(el: Div, selector: &'static str) -> Div {
    if shown() {
        el.window_control_area(WindowControlArea::Drag)
            .debug_selector(move || selector.into())
    } else {
        el
    }
}

/// `el`, over a place the window is dragged by ([`drags`]), keeps the mouse for itself while the window has the app's
/// titlebar: the hitboxes gpui finds for Windows stop at it, and a press on it is not taken for one on the titlebar.
pub(super) fn holds<E: InteractiveElement>(el: E) -> E {
    if shown() { el.occlude() } else { el }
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
    fn a_test_draws_the_system_s_titlebar_until_it_asks_for_the_app_s() {
        assert!(!shown());
        show_for_test(true);
        assert!(shown());
        show_for_test(false);
        assert!(!shown());
    }
}

/// The window drawn as on Windows, on Linux: where its buttons and the places it is dragged by lie, and what makes
/// room for them.
#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{Root, Route, Screen, sidebar};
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
}

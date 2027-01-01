// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app icon's badge: how many sessions wait for a confirmation, as gasho-web's Badging API shows it
//! (`lib/push.ts`). GPUI 0.3.0 has no API for it. On Linux it is the Unity LauncherEntry D-Bus signal the docks read
//! (Dash to Dock, KDE's task manager, Plank), sent with the zbus ashpd brings; on macOS, the Dock tile's badge label; on
//! Windows, the overlay icon of the windows' taskbar buttons, drawn as Chromium draws the Badging API's badge there.

use gpui::App;

/// What the app icon's badge shows, told to the OS only as it changes.
#[derive(Default)]
pub struct AppBadge {
    shown: Option<usize>,
    /// The counts for the task that tells the docks, started with the first.
    #[cfg(target_os = "linux")]
    docks: Option<async_channel::Sender<usize>>,
    /// The counts for the task that draws the badge and puts it on the taskbar, started with the first.
    #[cfg(target_os = "windows")]
    taskbar: Option<async_channel::Sender<usize>>,
}

impl AppBadge {
    /// The count shown: none before the first.
    pub fn shown(&self) -> Option<usize> {
        self.shown
    }

    /// Shows `count` on the app icon, nothing for 0.
    pub fn show(&mut self, count: usize, cx: &App) {
        if self.shown.replace(count) == Some(count) {
            return;
        }
        #[cfg(target_os = "linux")]
        {
            let docks = self.docks.get_or_insert_with(|| {
                let (counts, told) = async_channel::unbounded();
                cx.background_executor()
                    .spawn(async move {
                        if let Err(e) = tell_docks(told).await {
                            eprintln!("アプリのアイコンに確認待ちの数を出せませんでした: {e}");
                        }
                    })
                    .detach();
                counts
            });
            docks.try_send(count).ok();
        }
        #[cfg(target_os = "macos")]
        show_on_dock(count);
        #[cfg(target_os = "windows")]
        {
            let taskbar = self.taskbar.get_or_insert_with(|| {
                let (counts, told) = async_channel::unbounded::<usize>();
                let svg = cx.svg_renderer();
                let background = cx.background_executor().clone();
                // On the main thread, where gpui has initialized COM (`OleInitialize`) for the taskbar's object. One
                // count at a time, so that a badge drawn late never covers the one after it.
                cx.foreground_executor()
                    .spawn(async move {
                        while let Ok(count) = told.recv().await {
                            let svg = svg.clone();
                            let badge = background.spawn(async move { badge::draw(&svg, count) }).await;
                            if let Err(e) = badge.and_then(|badge| show_on_taskbar(count, badge.as_deref())) {
                                eprintln!("アプリのアイコンに確認待ちの数を出せませんでした: {e}");
                            }
                        }
                    })
                    .detach();
                counts
            });
            taskbar.try_send(count).ok();
        }
        #[cfg(target_family = "wasm")]
        if let Err(e) = crate::web_host::set_badge(count) {
            eprintln!("アプリのアイコンに確認待ちの数を出せませんでした: {e}");
        }
        #[cfg(target_os = "android")]
        if let Err(e) = crate::android_host::set_badge(count) {
            eprintln!("アプリのアイコンに確認待ちの数を出せませんでした: {e}");
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = cx;
    }
}

/// Tells the docks each count, in order, over one connection kept while the app runs: a dock drops the badge of a
/// sender that leaves the session bus. The app is named by the `.desktop` file its windows' app_id names
/// (`gasho-gpui`, src/main.rs), which the docks match its windows with.
#[cfg(target_os = "linux")]
async fn tell_docks(counts: async_channel::Receiver<usize>) -> Result<(), String> {
    use ashpd::zbus::Connection;
    use ashpd::zvariant::Value;
    use std::collections::HashMap;

    let connection = Connection::session().await.map_err(|e| e.to_string())?;
    while let Ok(count) = counts.recv().await {
        let properties = HashMap::from([
            ("count", Value::from(count as i64)),
            ("count-visible", Value::from(count > 0)),
        ]);
        connection
            .emit_signal(
                None::<&str>,
                "/com/canonical/unity/launcherentry/gasho_gpui",
                "com.canonical.Unity.LauncherEntry",
                "Update",
                &("application://gasho-gpui.desktop", properties),
            )
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Puts `count` on the Dock tile, or takes it off for 0. On the main thread, as AppKit asks.
#[cfg(target_os = "macos")]
#[expect(
    unexpected_cfgs,
    reason = "objc 0.2's `class!` and `msg_send!` test `feature = \"cargo-clippy\"`, which Cargo no longer sets"
)]
fn show_on_dock(count: usize) {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    /// `NSUTF8StringEncoding`.
    const UTF8: usize = 4;
    // SAFETY: `+[NSApplication sharedApplication]` returns the app, which gpui has made and never releases, and
    // `dockTile` its tile. The label is made from `text`'s UTF-8 bytes, which live for the call, and released after
    // `setBadgeLabel:`, which copies it; nil takes the badge off. Each message is sent with the types AppKit declares.
    unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let tile: *mut Object = msg_send![app, dockTile];
        if count == 0 {
            let _: () = msg_send![tile, setBadgeLabel: std::ptr::null_mut::<Object>()];
            return;
        }
        let text = count.to_string();
        let label: *mut Object = msg_send![class!(NSString), alloc];
        let label: *mut Object = msg_send![label, initWithBytes: text.as_ptr() length: text.len() encoding: UTF8];
        let _: () = msg_send![tile, setBadgeLabel: label];
        let _: () = msg_send![label, release];
    }
}

/// Puts `badge` on the taskbar buttons of the app's windows, or takes it off for none: what Chromium's
/// `SetOverlayIcon` does (chrome/browser/taskbar/taskbar_decorator_win.cc), with the count for screen readers.
#[cfg(target_os = "windows")]
fn show_on_taskbar(count: usize, badge: Option<&[u8]>) -> Result<(), String> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
    use windows::Win32::UI::WindowsAndMessaging::{CreateIconFromResourceEx, DestroyIcon, LR_DEFAULTCOLOR};
    use windows::core::{HSTRING, PCWSTR};

    use crate::i18n;

    /// The version `CreateIconFromResourceEx` asks for.
    const ICON_VERSION: u32 = 0x0003_0000;
    let side = badge::SIDE as i32;
    // SAFETY: COM is initialized on this thread, the main one (gpui's `OleInitialize`), and `TaskbarList` is the class
    // `ITaskbarList3` is asked of.
    let taskbar: ITaskbarList3 =
        unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) }.map_err(|e| e.to_string())?;
    // SAFETY: called on the object made above before anything else, as the interface asks.
    unsafe { taskbar.HrInit() }.map_err(|e| e.to_string())?;
    let icon = match badge {
        // SAFETY: the resource is a whole 32-bit icon of `side` pixels a side (`badge::icon_resource`), read for the call.
        Some(badge) => Some(
            unsafe {
                CreateIconFromResourceEx(
                    &badge::icon_resource(badge),
                    true,
                    ICON_VERSION,
                    side,
                    side,
                    LR_DEFAULTCOLOR,
                )
            }
            .map_err(|e| e.to_string())?,
        ),
        None => None,
    };
    let description = HSTRING::from(if count == 0 {
        String::new()
    } else {
        i18n::text_with("app-badge", [("count", i18n::plain(count))])
    });
    let shown = app_windows().into_iter().try_for_each(|window| {
        // SAFETY: `window` is a window of this process, the icon is valid or null (none), and the description lives for
        // the call. The taskbar keeps a copy of the icon.
        unsafe { taskbar.SetOverlayIcon(window, icon.unwrap_or_default(), PCWSTR(description.as_ptr())) }
    });
    if let Some(icon) = icon {
        // SAFETY: the icon was made above and is no longer used: the taskbar keeps its own copy.
        unsafe { DestroyIcon(icon) }.ok();
    }
    shown.map_err(|e| e.to_string())
}

/// The app's windows: this process's windows of gpui's window class (`Zed::Window`, gpui_platform_windows), found as
/// gpui gives no window's handle without raw-window-handle, which Gasho does not depend on.
#[cfg(target_os = "windows")]
fn app_windows() -> Vec<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetWindowThreadProcessId};
    use windows::core::BOOL;

    unsafe extern "system" fn add_if_app(window: HWND, found: LPARAM) -> BOOL {
        let mut process = 0;
        let mut class = [0u16; 32];
        // SAFETY: `window` is the one `EnumWindows` passes; `process` and `class` live for the calls.
        let class_length = unsafe {
            GetWindowThreadProcessId(window, Some(&raw mut process));
            GetClassNameW(window, &mut class)
        };
        let class = String::from_utf16_lossy(&class[..usize::try_from(class_length).unwrap_or(0)]);
        if process == std::process::id() && class == "Zed::Window" {
            // SAFETY: `found` points at `app_windows`' `Vec`, which nothing else uses until `EnumWindows` returns.
            unsafe { &mut *(found.0 as *mut Vec<HWND>) }.push(window);
        }
        true.into()
    }

    let mut found: Vec<HWND> = Vec::new();
    // SAFETY: `EnumWindows` calls `add_if_app` on this thread before it returns, with `found` for the LPARAM.
    unsafe { EnumWindows(Some(add_if_app), LPARAM(&raw mut found as isize)) }.ok();
    found
}

/// The badge Chromium draws for the Badging API on Windows' taskbar (`DrawTaskbarDecorationString`,
/// chrome/browser/taskbar/taskbar_decorator_win.cc), drawn with gpui's SVG renderer (resvg). Built on every OS for its
/// tests.
#[cfg(any(target_os = "windows", test))]
mod badge {
    use gpui::{DevicePixels, SvgRenderer, SvgSize, size};

    use crate::not_shown;

    /// The side of the badge: Chromium's `kOverlayIconSize`, an overlay's size at 96 dpi.
    pub const SIDE: usize = 16;
    /// Chromium's `kRadius`: the badge is a circle.
    const RADIUS: f32 = SIDE as f32 / 2.;
    /// Chromium's `kMaxBounds`: the widest and tallest the text's ink may be, the side less `kMinMargin` (3px) each side.
    const MAX_INK: f32 = SIDE as f32 - 2. * 3.;
    /// Chromium's `kMaxTextSize` and `kMinTextSize`, in pixels.
    const TEXT_SIZES: std::ops::RangeInclusive<u8> = 7..=24;
    /// Chromium's `kBackgroundColor`, the color of Windows 10's own badges; the text is white.
    const BACKGROUND: &str = "#26252D";
    /// The font Chromium draws in, Skia's default: Windows' message font, Segoe UI in most languages (Yu Gothic UI, whose
    /// digits differ little, in Japanese). The other OSes' sans-serif for the tests.
    const FONT_FAMILY: &str = "Segoe UI, sans-serif";
    /// The font size the text's ink is measured at, then scaled to each size tried: resvg draws the outlines unhinted.
    const MEASURED_AT: f32 = 100.;

    /// The text of the badge: past 99, "99+", as Chromium's `GetBadgeString` saturates (`kMaxBadgeContent`,
    /// `IDS_SATURATED_BADGE_CONTENT`).
    pub fn text(count: usize) -> String {
        if count > 99 { "99+".into() } else { count.to_string() }
    }

    /// The ink of a line of text from the start of its baseline, in ems.
    #[derive(Clone, Copy, Debug)]
    pub struct Ink {
        pub left: f32,
        pub top: f32,
        pub width: f32,
        pub height: f32,
    }

    /// Draws the badge for `count`: `SIDE` rows of `SIDE` BGRA pixels from the top, the alpha not premultiplied. None
    /// for 0, which takes the badge off, as gasho-web's `clearAppBadge()`.
    pub fn draw(svg: &SvgRenderer, count: usize) -> Result<Option<Vec<u8>>, String> {
        if count == 0 {
            return Ok(None);
        }
        let text = text(count);
        let ink = ink(svg, &text)?;
        let font_size = font_size(ink);
        // Centred on the ink, at whole pixels as Skia places a font without subpixel positioning.
        let x = (RADIUS - ink.width * font_size / 2. - ink.left * font_size).round();
        let y = (RADIUS - ink.height * font_size / 2. - ink.top * font_size).round();
        let document = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIDE}" height="{SIDE}"><circle cx="{RADIUS}" cy="{RADIUS}" r="{RADIUS}" fill="{BACKGROUND}"/><text x="{x}" y="{y}" font-family="{FONT_FAMILY}" font-size="{font_size}" fill="#FFFFFF">{text}</text></svg>"##
        );
        render(svg, &document, SIDE, SIDE).map(Some)
    }

    /// The largest size of `TEXT_SIZES` whose ink fits `MAX_INK` both ways, else the least, as Chromium's loop finds it.
    pub fn font_size(ink: Ink) -> f32 {
        TEXT_SIZES
            .rev()
            .map(f32::from)
            .find(|size| ink.width * size <= MAX_INK && ink.height * size <= MAX_INK)
            .unwrap_or(f32::from(*TEXT_SIZES.start()))
    }

    /// Measures the ink of `text` in `FONT_FAMILY`, as Skia's `measureText` gives its bounds.
    pub fn ink(svg: &SvgRenderer, text: &str) -> Result<Ink, String> {
        let em = MEASURED_AT;
        let width = (em * (text.chars().count() + 2) as f32) as usize;
        let height = (em * 3.) as usize;
        let (x, y) = (em, em * 2.);
        let document = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><text x="{x}" y="{y}" font-family="{FONT_FAMILY}" font-size="{em}">{text}</text></svg>"#
        );
        let pixels = render(svg, &document, width, height)?;
        let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
        for (i, _) in pixels
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, pixel)| pixel[3] > 0)
        {
            let (column, row) = (i % width, i / width);
            left = left.min(column);
            right = right.max(column + 1);
            top = top.min(row);
            bottom = bottom.max(row + 1);
        }
        if left == usize::MAX {
            return Err(not_shown!(format!("「{text}」を描くフォントがありません")));
        }
        Ok(Ink {
            left: (left as f32 - x) / em,
            top: (top as f32 - y) / em,
            width: (right - left) as f32 / em,
            height: (bottom - top) as f32 / em,
        })
    }

    fn render(svg: &SvgRenderer, document: &str, width: usize, height: usize) -> Result<Vec<u8>, String> {
        let parsed = svg.parse_svg(document.as_bytes()).map_err(|e| e.to_string())?;
        let size = size(DevicePixels(width as i32), DevicePixels(height as i32));
        let image = svg
            .render_parsed(&parsed, SvgSize::ExactSize(size))
            .map_err(|e| e.to_string())?;
        image
            .as_bytes(0)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| not_shown!("SVG の画像が空です").into())
    }

    /// The icon resource `CreateIconFromResourceEx` makes an icon of, as an .ico file holds it: a BITMAPINFOHEADER
    /// twice as tall as the icon (colors, then mask), the BGRA rows from the bottom, then the 1-bit AND mask, all 0 as
    /// the alpha says what shows.
    pub fn icon_resource(badge: &[u8]) -> Vec<u8> {
        /// `sizeof(BITMAPINFOHEADER)`.
        const HEADER: u32 = 40;
        let side = SIDE as i32;
        let mask_row = SIDE.div_ceil(32) * 4;
        let mut resource = Vec::with_capacity(HEADER as usize + badge.len() + mask_row * SIDE);
        resource.extend(HEADER.to_le_bytes());
        resource.extend(side.to_le_bytes());
        resource.extend((2 * side).to_le_bytes());
        // One plane of 32 bits a pixel.
        resource.extend(1u16.to_le_bytes());
        resource.extend(32u16.to_le_bytes());
        // BI_RGB, then the sizes and color counts left to Windows.
        resource.extend([0; 24]);
        for row in badge.as_chunks::<{ SIDE * 4 }>().0.iter().rev() {
            resource.extend_from_slice(row);
        }
        resource.resize(resource.len() + mask_row * SIDE, 0);
        resource
    }
}

#[cfg(test)]
mod tests {
    use super::badge::{self, Ink, SIDE};
    use gpui::SvgRenderer;
    use std::sync::Arc;

    /// The pixel at `x`, `y` of a badge, as BGRA.
    fn pixel(badge: &[u8], x: usize, y: usize) -> [u8; 4] {
        let at = (y * SIDE + x) * 4;
        badge[at..at + 4].try_into().unwrap()
    }

    /// The first and last columns and rows the white text shows in, its edges' blend with the background included.
    fn text_extent(badge: &[u8]) -> (usize, usize, usize, usize) {
        let lit: Vec<(usize, usize)> = (0..SIDE)
            .flat_map(|y| (0..SIDE).map(move |x| (x, y)))
            .filter(|&(x, y)| pixel(badge, x, y)[1] > 0x40)
            .collect();
        assert!(!lit.is_empty(), "the badge shows no text");
        let columns = lit.iter().map(|&(x, _)| x);
        let rows = lit.iter().map(|&(_, y)| y);
        (
            columns.clone().min().unwrap(),
            columns.max().unwrap(),
            rows.clone().min().unwrap(),
            rows.max().unwrap(),
        )
    }

    // Chromium's `GetBadgeString`: the count, and "99+" past 99.
    #[test]
    fn the_badge_shows_the_count_up_to_99() {
        assert_eq!(badge::text(1), "1");
        assert_eq!(badge::text(99), "99");
        assert_eq!(badge::text(100), "99+");
    }

    // Chromium's loop: the largest of 24px down to 7px whose ink is at most 10px wide and tall, else 7px.
    #[test]
    fn the_text_is_the_largest_that_fits_10px_from_24px_to_7px() {
        let ink = |width, height: f32| Ink {
            left: 0.,
            top: -height,
            width,
            height,
        };
        assert_eq!(badge::font_size(ink(0.3, 0.3)), 24.);
        assert_eq!(badge::font_size(ink(0.5, 0.7)), 14.);
        assert_eq!(badge::font_size(ink(1., 0.7)), 10.);
        assert_eq!(badge::font_size(ink(1.6, 0.7)), 7.);
    }

    #[test]
    fn no_badge_is_drawn_for_none_waiting() {
        let svg = SvgRenderer::new(Arc::new(()));
        assert_eq!(badge::draw(&svg, 0), Ok(None));
    }

    // Chromium's `DrawTaskbarDecorationString`: white text centred on a 16px circle of #26252D, in its 10px when the
    // text fits them at 7px or more. Else ("99+" in most fonts) it is drawn at 7px across more, as Chromium draws it.
    #[test]
    fn the_badge_is_the_count_in_white_centred_on_a_dark_circle() {
        let svg = SvgRenderer::new(Arc::new(()));
        let mut heights = Vec::new();
        for count in [1, 42, 120] {
            let badge = badge::draw(&svg, count).unwrap().unwrap();
            assert_eq!(badge.len(), SIDE * SIDE * 4);
            assert_eq!(pixel(&badge, 0, 0)[3], 0, "outside the circle");
            assert_eq!(
                pixel(&badge, 8, 1),
                [0x2D, 0x25, 0x26, 0xFF],
                "the circle above the text"
            );
            assert_eq!(
                pixel(&badge, 8, 14),
                [0x2D, 0x25, 0x26, 0xFF],
                "the circle below the text"
            );
            let (left, right, top, bottom) = text_extent(&badge);
            // Whether the text fits depends on the font (each OS's sans-serif here): it fits once a size of 7px or
            // more is measured to, as Chromium's loop finds one.
            let ink = badge::ink(&svg, &badge::text(count)).unwrap();
            let size = badge::font_size(ink);
            if ink.width * size <= 10. && ink.height * size <= 10. {
                assert!(right - left < 11 && bottom - top < 11, "{count}: the text fits 10px");
            }
            // Within the half pixel the text is moved by to whole pixels, and its edges' blend.
            assert!(
                (left + right).abs_diff(SIDE - 1) <= 2,
                "{count}: centred across, {left}..={right}"
            );
            assert!(
                (top + bottom).abs_diff(SIDE - 1) <= 2,
                "{count}: centred down, {top}..={bottom}"
            );
            heights.push(bottom - top);
        }
        assert!(
            heights[0] > heights[1].max(heights[2]),
            "one digit is drawn larger: {heights:?}"
        );
    }

    #[test]
    fn the_icon_resource_is_the_badge_from_the_bottom_with_an_empty_mask() {
        let badge: Vec<u8> = (0..SIDE * SIDE * 4).map(|i| (i % 251) as u8).collect();
        let resource = badge::icon_resource(&badge);
        let row = SIDE * 4;
        assert_eq!(resource.len(), 40 + SIDE * row + SIDE * 4);
        assert_eq!(resource[0..4], 40u32.to_le_bytes(), "biSize");
        assert_eq!(resource[4..8], 16i32.to_le_bytes(), "biWidth");
        assert_eq!(resource[8..12], 32i32.to_le_bytes(), "biHeight: colors and mask");
        assert_eq!(resource[12..16], [1, 0, 32, 0], "biPlanes, biBitCount");
        assert!(
            resource[16..40].iter().all(|&b| b == 0),
            "BI_RGB, the rest left to Windows"
        );
        assert_eq!(
            resource[40..40 + row],
            badge[(SIDE - 1) * row..],
            "the bottom row first"
        );
        assert_eq!(
            resource[40 + (SIDE - 1) * row..40 + SIDE * row],
            badge[..row],
            "the top row last"
        );
        assert!(resource[40 + SIDE * row..].iter().all(|&b| b == 0), "the AND mask");
    }
}

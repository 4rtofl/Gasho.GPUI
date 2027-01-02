// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the app's screens start: on the [`gpui::Application`] of whoever starts them. On a computer and in a page it is
//! the program's (src/main.rs), and on Android the app's that holds this library (docs/android-host.md).

use gpui::{App, Application, WindowOptions, prelude::*};

use crate::ui;

/// An update that did not go through, after which the app opens: never one in a page, nor on Android.
pub use crate::ui::Back;

/// Reads a file and ends the process, when the program was started for that rather than to show its window.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub fn read_if_asked() {
    ui::file_viewer::read_if_asked();
}

/// Takes away the files saved before for other apps to open and no longer used, while the app starts.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub fn clear_unused_files() {
    ui::file_viewer::clear_unused_files();
}

/// Opens the window, after the update `back` if one did not go through, and calls `opened` once it is open. Returns as
/// `app`'s platform does: once the app ended on a computer.
pub fn run(app: Application, back: Option<Back>, opened: impl FnOnce() + 'static) {
    app.with_assets(ui::icons::Icons).run(move |cx: &mut App| {
        // The Dock's and the taskbar's icon on macOS and Linux; Windows has it from the exe, and a page and Android none.
        #[cfg(target_os = "macos")]
        crate::app_icon::show(None);
        #[cfg(target_os = "windows")]
        crate::notify::register();
        ui::fonts::load(cx, crate::trial::LANGUAGES.iter().map(|language| language.tag));
        // gpui hides the pointer at each key that an action takes too, unless told to do so only as text is typed.
        cx.set_cursor_hide_mode(gpui::CursorHideMode::OnTyping);
        #[cfg(any(target_family = "wasm", target_os = "android"))]
        ui::touch::tell();
        let opening = cx.open_window(window_options(cx), move |window, cx| {
            // gpui's Wayland window leaves the titlebar's title out of its xdg_toplevel: set here, it gets it.
            window.set_window_title(crate::edition::NAME);
            // The frame asked for here draws the first screen: at the one after it, the screen is drawn.
            #[cfg(target_family = "wasm")]
            window.on_next_frame(|window, _| window.on_next_frame(|_, _| crate::web_host::ready()));
            let shell = cx.new(|cx| ui::Shell::new(back, window, cx));
            // Its entry on Linux says what the app is in the language that the shell read from the settings.
            #[cfg(target_os = "linux")]
            crate::app_icon::show(
                (crate::self_update::place::Place::here().ok())
                    .and_then(|place| place.menu_program().map(std::path::Path::to_owned)),
            );
            shell
        });
        cx.spawn(async move |cx| {
            opening.await.expect("open the window");
            opened();
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}

#[cfg(not(any(target_family = "wasm", target_os = "android")))]
fn window_options(cx: &App) -> WindowOptions {
    use gpui::{Bounds, WindowBounds, px, size};

    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(720.), px(480.))),
        app_id: Some(crate::edition::APP_ID.into()),
        // On Windows, the app draws the titlebar in place of the system's (`ui::window_controls`). On macOS the system's
        // is hidden too, its three buttons over the app, which moves the window itself (`ui::traffic_lights`).
        titlebar: Some(ui::traffic_lights::titlebar(crate::edition::NAME.into())),
        app_owns_titlebar_drag: ui::traffic_lights::owns_titlebar_drag(),
        ..Default::default()
    }
}

/// The window is the page, or Android's screen, of its size and with no titlebar.
#[cfg(any(target_family = "wasm", target_os = "android"))]
fn window_options(_cx: &App) -> WindowOptions {
    WindowOptions {
        titlebar: None,
        // It is not focused while a sheet of the phone's is over it, and is seen all the same.
        inactive_frame_interval: None,
        ..Default::default()
    }
}

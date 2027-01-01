// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// A release build for Windows opens no console beside its window; `cargo run` keeps one, for what the app prints.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ui;

use gpui::{App, WindowOptions, prelude::*};

#[cfg(not(target_family = "wasm"))]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    use gasho_gpui::self_update::{self, Identity};

    // Started by ssh to ask what it asks: it answers from the app that started ssh, with no window.
    #[cfg(feature = "canary")]
    if let Some(code) = gasho_gpui::server_setup::askpass::answer_if_asked() {
        return ExitCode::from(code);
    }
    #[cfg(feature = "canary")]
    ui::file_viewer::read_if_asked();
    // `gasho-gpui wasm-check <app.wasm>` in Gasho Canary: runs a component as an app part and says what it drew, with
    // no window (crates/core/src/trial's `wasm_check`). Gasho has no such command, and starts as ever.
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = gasho_gpui::trial::wasm_check(&args) {
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }
    let me = Identity::of_this_build();
    let opened = match self_update::command(std::env::args_os().skip(1), &me) {
        self_update::Command::Done(code) => return code.into(),
        self_update::Command::Open(opening) => opening,
    };
    #[cfg(feature = "canary")]
    ui::file_viewer::clear_unused_files();
    run(gpui_platform::application(), opened.back.clone(), move || {
        // Told to the process that updated the app, if one did: it would put the version before back.
        opened.opened(&me);
    });
    ExitCode::SUCCESS
}

/// The page starts the app by loading it (docs/web-host.md).
#[cfg(target_family = "wasm")]
fn main() {
    use gasho_gpui::web_host;

    gpui_platform::web_init();
    if let Err(why) = web_host::check() {
        web_host::failed(&why);
        return;
    }
    web_host::tell_panics();
    // One thread: more need a nightly Rust, and a page that is cross-origin isolated. The browser's fonts draw the emoji,
    // and the Hangul and the Chinese characters Gen Interface JP lacks; no other symbol (`ui::fonts`).
    run(
        gpui::Application::with_platform(std::rc::Rc::new(
            gpui_platform_web::WebPlatform::new_with_backend_and_font_fallback(
                false,
                gpui_platform_web::WebBackendPreference::Auto,
                gpui_platform_web::CanvasFontFallback::EmojiAndCjk,
            ),
        )),
        None,
        || {},
    );
}

/// Opens the window, after the update `back` if one did not go through, and calls `opened` once it is open.
fn run(app: gpui::Application, back: Option<ui::Back>, opened: impl FnOnce() + 'static) {
    app.with_assets(ui::icons::Icons).run(move |cx: &mut App| {
        // The Dock's and the taskbar's icon on macOS and Linux; Windows has it from the exe, and a page none.
        #[cfg(target_os = "macos")]
        gasho_gpui::app_icon::show();
        #[cfg(target_os = "windows")]
        gasho_gpui::notify::register();
        ui::fonts::load(cx, gasho_gpui::trial::LANGUAGES.iter().map(|language| language.tag));
        // gpui hides the pointer at each key that an action takes too, unless told to do so only as text is typed.
        cx.set_cursor_hide_mode(gpui::CursorHideMode::OnTyping);
        #[cfg(target_family = "wasm")]
        ui::touch::tell();
        let opening = cx.open_window(window_options(cx), move |window, cx| {
            // gpui's Wayland window leaves the titlebar's title out of its xdg_toplevel: set here, it gets it.
            window.set_window_title(gasho_gpui::edition::NAME);
            // The frame asked for here draws the first screen: at the one after it, the screen is drawn.
            #[cfg(target_family = "wasm")]
            window.on_next_frame(|window, _| window.on_next_frame(|_, _| gasho_gpui::web_host::ready()));
            let shell = cx.new(|cx| ui::Shell::new(back, window, cx));
            // Its entry on Linux says what the app is in the language that the shell read from the settings.
            #[cfg(target_os = "linux")]
            gasho_gpui::app_icon::show();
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

#[cfg(not(target_family = "wasm"))]
fn window_options(cx: &App) -> WindowOptions {
    use gpui::{Bounds, WindowBounds, px, size};

    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(720.), px(480.))),
        app_id: Some(gasho_gpui::edition::APP_ID.into()),
        // On Windows, the app draws the titlebar in place of the system's (`ui::window_controls`). On macOS the system's
        // is hidden too, its three buttons over the app, which moves the window itself (`ui::traffic_lights`).
        titlebar: Some(ui::traffic_lights::titlebar(gasho_gpui::edition::NAME.into())),
        app_owns_titlebar_drag: ui::traffic_lights::owns_titlebar_drag(),
        ..Default::default()
    }
}

/// The window is the page, of its size and with no titlebar.
#[cfg(target_family = "wasm")]
fn window_options(_cx: &App) -> WindowOptions {
    WindowOptions {
        titlebar: None,
        // The page is not focused while a sheet of the phone's is over it, and is seen all the same.
        inactive_frame_interval: None,
        ..Default::default()
    }
}

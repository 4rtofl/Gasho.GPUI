// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// A release build for Windows opens no console beside its window; `cargo run` keeps one, for what the app prints.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ui;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};

fn main() {
    gpui_platform::application()
        .with_assets(ui::icons::Icons)
        .run(|cx: &mut App| {
            // The Dock's and the taskbar's icon on macOS and Linux; Windows has it from the exe.
            if cfg!(target_os = "macos") {
                gasho_gpui::app_icon::show();
            }
            ui::fonts::load(cx);
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(720.), px(480.))),
                    app_id: Some(gasho_gpui::edition::APP_ID.into()),
                    titlebar: Some(TitlebarOptions {
                        title: Some(gasho_gpui::edition::NAME.into()),
                        // On Windows, the app draws the titlebar in place of the system's (`ui::window_controls`).
                        appears_transparent: ui::window_controls::hides_system_titlebar(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    // gpui's Wayland window leaves the titlebar's title out of its xdg_toplevel: set here, it gets it.
                    window.set_window_title(gasho_gpui::edition::NAME);
                    let shell = cx.new(|cx| ui::Shell::new(window, cx));
                    // Its entry on Linux says what the app is in the language that the shell read from the settings.
                    if cfg!(target_os = "linux") {
                        gasho_gpui::app_icon::show();
                    }
                    shell
                },
            );
            cx.spawn(async move |cx| {
                opening.await.expect("open the window");
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
}

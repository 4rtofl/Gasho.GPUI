// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// A release build for Windows opens no console beside its window; `cargo run` keeps one, for what the app prints.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ui;

use std::process::ExitCode;

use gasho_gpui::self_update::{self, Identity};
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};

fn main() -> ExitCode {
    // `gasho-gpui wasm-check <app.wasm>` in Gasho Canary: runs a component as an app part and says what it drew, with
    // no window (src/trial's `wasm_check`). Gasho has no such command, and starts as ever.
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = gasho_gpui::trial::wasm_check(&args) {
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }
    let me = Identity::of_this_build();
    let opened = match self_update::command(std::env::args_os().skip(1), &me) {
        self_update::Command::Done(code) => return code.into(),
        self_update::Command::Open(opening) => opening,
    };
    gpui_platform::application()
        .with_assets(ui::icons::Icons)
        .run(move |cx: &mut App| {
            // The Dock's and the taskbar's icon on macOS and Linux; Windows has it from the exe.
            gasho_gpui::app_icon::show();
            ui::fonts::load(cx);
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            let back = opened.back.clone();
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
                move |window, cx| {
                    // gpui's Wayland window leaves the titlebar's title out of its xdg_toplevel: set here, it gets it.
                    window.set_window_title(gasho_gpui::edition::NAME);
                    cx.new(|cx| ui::Shell::new(back, window, cx))
                },
            );
            cx.spawn(async move |cx| {
                opening.await.expect("open the window");
                // Told to the process that updated the app, if one did: it would put the version before back.
                opened.opened(&me);
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
    ExitCode::SUCCESS
}

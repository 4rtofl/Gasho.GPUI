// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The program: it starts the screens ([`gasho_gpui::app`]) on the platform it runs on.

// A release build for Windows opens no console beside its window; `cargo run` keeps one, for what the app prints.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_family = "wasm"))]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    use gasho_gpui::app;
    use gasho_gpui::self_update::{self, Identity};

    // Started by ssh to ask what it asks: it answers from the app that started ssh, with no window.
    #[cfg(feature = "canary")]
    if let Some(code) = gasho_gpui::server_setup::askpass::answer_if_asked() {
        return ExitCode::from(code);
    }
    #[cfg(feature = "canary")]
    app::read_if_asked();
    // `gasho-gpui wasm-check <app.wasm>` in Gasho Canary: runs a component as an app part and says what it drew, with
    // no window (crates/core/src/trial's `wasm_check`). Gasho has no such command, and starts as ever.
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = gasho_gpui::trial::wasm_check(&args) {
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }
    let me = Identity::of_this_build();
    #[cfg(all(windows, feature = "canary"))]
    if let Some(code) = gasho_gpui::server_setup::msi::done_if_asked() {
        return ExitCode::from(code);
    }
    let opened = match self_update::command(std::env::args_os().skip(1), &me) {
        self_update::Command::Done(code) => return code.into(),
        self_update::Command::Open(opening) => opening,
    };
    // Only now: what is done above writes no log, and its standard output is read by who started it.
    gasho_gpui::runlog::start();
    #[cfg(feature = "canary")]
    app::clear_unused_files();
    app::run(gpui_platform::application(), opened.back.clone(), move || {
        // Told to the process that updated the app, if one did: it would put the version before back.
        opened.opened(&me);
        #[cfg(all(windows, feature = "canary"))]
        gasho_gpui::server_setup::msi::opened();
    });
    ExitCode::SUCCESS
}

/// The page starts the app by loading it (docs/web-host.md).
#[cfg(target_family = "wasm")]
fn main() {
    use gasho_gpui::{app, web_host};

    // Before web_init, which sets a logger of its own unless there is one: this one shows the console the same.
    gasho_gpui::runlog::start();
    gpui_platform::web_init();
    if let Err(why) = web_host::check() {
        web_host::failed(&why);
        return;
    }
    web_host::tell_panics();
    // One thread: more need a nightly Rust, and a page that is cross-origin isolated. The browser's fonts draw the emoji,
    // and the Hangul and the Chinese characters Gen Interface JP lacks; no other symbol (`ui::fonts`).
    app::run(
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

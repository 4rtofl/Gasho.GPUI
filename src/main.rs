mod ui;

use gpui::{App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};

fn main() {
    Application::new().with_assets(ui::icons::Icons).run(|cx: &mut App| {
        ui::fonts::load(cx);
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(720.), px(480.))),
                app_id: Some("gasho-gpui".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Gasho".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                // gpui's Wayland window leaves the titlebar's title out of its xdg_toplevel: set here, it gets it.
                window.set_window_title("Gasho");
                cx.new(|cx| ui::Shell::new(window, cx))
            },
        )
        .expect("open the window");
        cx.activate(true);
    });
}

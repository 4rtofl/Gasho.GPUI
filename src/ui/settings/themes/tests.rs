// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「テーマ」 pressed in a window of 設定 › 表示, against the manifests of the theme plugins it has the colors of
//! (`tests/fixtures/themes`, as Gasho.Plugins has them).

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use gasho_gpui::config;
use gpui::{Entity, Modifiers, SharedString, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::super::super::theme::{self, AMBER_400, BACKGROUND, EMERALD, overlay, rgb};
use super::super::super::trial::theme_at_start;
use super::super::super::{Screen, ws};
use super::super::Category;
use super::super::screen_tests::{at, config_path, machine, redraw, screen, show};
use super::*;

const GASHO: &str = "gasho";
const LIGHT: &str = "light";
const AYU: &str = "ayu-dark";
const VSCODE: &str = "vscode-dark-2026";
const TOKYO_NIGHT: &str = "tokyo-night";
const DISCORD: &str = "discord";

/// The theme plugin `id` as gasho-hub tells it.
fn plugin(id: &str, enabled: bool) -> Value {
    let manifest = match id {
        AYU => include_str!("../../../../tests/fixtures/themes/ayu-dark.json"),
        VSCODE => include_str!("../../../../tests/fixtures/themes/vscode-dark-2026.json"),
        _ => panic!("no theme plugin {id}"),
    };
    let manifest: Value = serde_json::from_str(manifest).unwrap();
    json!({"id": id, "enabled": enabled, "hash": "h", "manifest": manifest})
}

/// Asserts that every color drawn with is the one the plugin `id`'s manifest sets, or Gasho's own, but for those of a
/// code, which the plugins do not have: setting them changes none.
fn assert_drawn_as(id: &str) {
    let plugins: Vec<PluginInfo> = if id == GASHO {
        Vec::new()
    } else {
        vec![serde_json::from_value(plugin(id, true)).unwrap()]
    };
    let background = match id {
        AYU => 0x10141c,
        VSCODE => 0x121314,
        _ => 0x0a0a0a,
    };
    assert_eq!(BACKGROUND(), rgb(background), "{id}");
    let mut values = theme::of_plugins(&plugins);
    let own = BuiltinTheme::of_id(id).expect("a theme").values().into_iter();
    values.extend(own.filter(|(name, _)| name.starts_with("code-")));
    assert!(!theme::set(&values), "{id}");
}

/// Light's colors: `:root` of gasho-web's `index.css`, its oklch in sRGB.
const ROOT: [(Var, u32); 16] = [
    (Var::Background, 0xffffff),
    (Var::Foreground, 0x0a0a0a),
    (Var::Card, 0xffffff),
    (Var::Surface, 0xfafafa),
    (Var::SurfaceRaised, 0xffffff),
    (Var::SurfaceHover, 0xf2f2f2),
    (Var::Primary, 0x171717),
    (Var::PrimaryForeground, 0xfafafa),
    (Var::MutedForeground, 0x737373),
    (Var::Destructive, 0xe7000b),
    (Var::Border, 0xe5e5e5),
    (Var::BorderHover, 0xcecece),
    (Var::Input, 0xe5e5e5),
    (Var::Ring, 0xa1a1a1),
    // `--sidebar` and `--sidebar-border`, which this app draws with these steps.
    (Var::Neutral950, 0xfafafa),
    (Var::Neutral800, 0xe5e5e5),
];

/// Asserts that the window is drawn in Light's colors, the fixed ones and egpui's components' too.
fn assert_drawn_in_light(cx: &mut VisualTestContext) {
    for (var, color) in ROOT {
        assert_eq!(theme::color(var), rgb(color), "{var:?}");
    }
    assert_eq!(rgb(AMBER_400), rgb(0x973c00));
    assert_eq!(overlay(0x1a), gpui::rgba(0x0000001a));
    assert_eq!(egpui_appearance(cx), egpui::Appearance::Light);
}

/// Asserts that the window is drawn in Tokyo Night's colors, and stays a dark theme.
fn assert_drawn_in_tokyo_night(cx: &mut VisualTestContext) {
    assert_eq!(BACKGROUND(), rgb(0x1a1b26));
    assert_eq!(theme::color(Var::Foreground), rgb(0xa9b1d6));
    assert_eq!(theme::color(Var::Primary), rgb(0x7aa2f7));
    assert_eq!(theme::color(Var::PrimaryForeground), rgb(0x1a1b26));
    let fallback = gpui::rgba(0x12345678);
    assert_eq!(theme::selected_fg(fallback), rgb(0x7aa2f7));
    assert_eq!(theme::selected_bg(fallback), rgb(0x292e42));
    assert_eq!(theme::row_hover_bg(fallback), rgb(0x1f2335));
    assert_eq!(theme::input_focus_border(fallback), rgb(0x7aa2f7));
    assert!(!theme::set(&BuiltinTheme::TokyoNight.values()));
    assert_eq!(rgb(AMBER_400), rgb(0xffb900));
    assert_eq!(rgb(EMERALD), rgb(0x00bc7d));
    assert_eq!(overlay(0x1a), gpui::rgba(0xffffff1a));
    assert_eq!(egpui_appearance(cx), egpui::Appearance::Dark);
}

/// Discord's colors: Ash / Dark palette, 0xRRGGBBAA.
const DISCORD_COLORS: [(Var, u32); 16] = [
    (Var::Background, 0x313338ff),
    (Var::Foreground, 0xdbdee1ff),
    (Var::Card, 0x383a40ff),
    (Var::Surface, 0x2b2d31ff),
    (Var::SurfaceRaised, 0x383a40ff),
    (Var::SurfaceHover, 0x404249ff),
    (Var::Primary, 0x5865f2ff),
    (Var::PrimaryForeground, 0xffffffff),
    (Var::MutedForeground, 0xa3aab3ff),
    (Var::Destructive, 0xff7a7eff),
    (Var::Border, 0xffffff24),
    (Var::BorderHover, 0xffffff3d),
    (Var::Input, 0xffffff2e),
    (Var::Ring, 0x5865f2ff),
    (Var::Neutral950, 0x1e1f22ff),
    (Var::Neutral800, 0x3f4147ff),
];

/// Asserts that the window is drawn in Discord's colors, keeping dark-theme fixed colors and egpui's Dark appearance.
fn assert_drawn_in_discord(cx: &mut VisualTestContext) {
    for (var, color) in DISCORD_COLORS {
        assert_eq!(theme::color(var), gpui::rgba(color), "{var:?}");
    }
    assert!(!theme::set(&BuiltinTheme::Discord.values()));
    assert_eq!(rgb(AMBER_400), rgb(0xffb900));
    assert_eq!(rgb(EMERALD), rgb(0x00bc7d));
    assert_eq!(overlay(0x1a), gpui::rgba(0xffffff1a));
    assert_eq!(egpui_appearance(cx), egpui::Appearance::Dark);
}

/// What egpui's components take the window's theme for.
fn egpui_appearance(cx: &mut VisualTestContext) -> egpui::Appearance {
    cx.update(|_, cx| cx.global::<egpui::Theme>().appearance)
}

/// 「表示」 in a window of its own, gasho-hub having `plugins`, and the file its settings are kept in.
fn display<'a>(app: &'a mut TestAppContext, plugins: &[Value]) -> (Entity<Root>, PathBuf, &'a mut VisualTestContext) {
    let server = json!({"version": "1.0.0", "homeNotificationKinds": ["done", "error"]});
    let (root, cx) = screen(app, server, machine(&[], &json!([])));
    let path = config_path();
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    tell(&root, cx, plugins);
    show(&root, cx, Category::Display);
    (root, path, cx)
}

/// gasho-hub tells its `plugins`.
fn tell(root: &Entity<Root>, cx: &mut VisualTestContext, plugins: &[Value]) {
    let told = serde_json::from_value(json!({"type": "plugins", "plugins": plugins})).unwrap();
    root.update(cx, |root, cx| root.ws_event(ws::Event::Message(told), cx));
    redraw(root, cx);
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    let theme = at(cx, &format!("theme-{id}"));
    cx.simulate_click(theme.center(), Modifiers::none());
    redraw(root, cx);
}

/// The themes marked as in use.
fn marked(cx: &mut VisualTestContext) -> Vec<&'static str> {
    BuiltinTheme::ALL
        .into_iter()
        .map(BuiltinTheme::id)
        .filter(|id| cx.debug_bounds(format!("theme-{id}-in-use").leak()).is_some())
        .collect()
}

#[gpui::test]
fn the_themes_are_offered_and_gasho_s_own_is_in_use(app: &mut TestAppContext) {
    let (_, _, cx) = display(app, &[]);
    assert_eq!(
        BuiltinTheme::ALL.map(BuiltinTheme::name),
        [
            "Gasho（標準）",
            "ライト",
            "ayu Dark",
            "VS Code Dark 2026",
            "Tokyo Night",
            "Discord"
        ]
    );
    let [gasho, light, ayu, vscode, tokyo, discord] =
        [GASHO, LIGHT, AYU, VSCODE, TOKYO_NIGHT, DISCORD].map(|id| at(cx, &format!("theme-{id}")));
    assert!(
        gasho.right() < light.left() && light.right() < ayu.left(),
        "side by side"
    );
    assert!(
        gasho.bottom() < vscode.top() && vscode.right() < tokyo.left() && tokyo.right() < discord.left(),
        "as many to a row as it has room for"
    );
    assert_eq!(marked(cx), [GASHO]);
    assert_drawn_as(GASHO);
}

#[gpui::test]
fn discord_is_found_by_settings_search(app: &mut TestAppContext) {
    use super::super::nav::{categories, search};

    let (root, _, cx) = display(app, &[]);
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let rows = categories(
            live,
            root.chat_text_size,
            &root.notify,
            root.ctrl_enter_send,
            super::super::super::trial::language_summary_of(root),
        );
        for query in ["Discord", "discord"] {
            let found = search(&rows, query);
            assert!(
                found.iter().any(|row| row.id == Category::Display),
                "{query} finds Display"
            );
        }
    });
}

#[gpui::test]
fn a_theme_picked_is_drawn_with_at_once_in_the_colors_of_its_plugin(app: &mut TestAppContext) {
    let (root, _, cx) = display(app, &[]);
    for id in [AYU, VSCODE, GASHO] {
        press(&root, cx, id);
        assert_eq!(marked(cx), [id]);
        assert_drawn_as(id);
    }
}

#[gpui::test]
fn the_next_run_draws_with_the_theme_picked_from_its_first_frame(app: &mut TestAppContext) {
    let (root, path, cx) = display(app, &[]);
    press(&root, cx, VSCODE);
    let saved = config::load(&path).unwrap();
    assert_eq!(picked(saved.as_ref()), Some(BuiltinTheme::VscodeDark2026));
    // A run starts in Gasho's own colors, and sets these before it draws.
    theme::set(&Default::default());
    theme::set(&theme_at_start(saved.as_ref()));
    assert_drawn_as(VSCODE);
}

#[gpui::test]
fn light_picked_is_drawn_with_at_once_and_from_the_next_run_s_first_frame(app: &mut TestAppContext) {
    let (root, path, cx) = display(app, &[]);
    press(&root, cx, LIGHT);
    assert_eq!(marked(cx), [LIGHT]);
    assert_drawn_in_light(cx);

    let saved = config::load(&path).unwrap();
    assert_eq!(picked(saved.as_ref()), Some(BuiltinTheme::Light));
    theme::set(&Default::default());
    theme::set(&theme_at_start(saved.as_ref()));
    assert_drawn_in_light(cx);
}

#[gpui::test]
fn tokyo_night_picked_is_drawn_with_at_once_and_from_the_next_run_s_first_frame(app: &mut TestAppContext) {
    let (root, path, cx) = display(app, &[]);
    press(&root, cx, TOKYO_NIGHT);
    assert_eq!(marked(cx), [TOKYO_NIGHT]);
    assert_drawn_in_tokyo_night(cx);

    let saved = config::load(&path).unwrap();
    assert_eq!(picked(saved.as_ref()), Some(BuiltinTheme::TokyoNight));
    theme::set(&Default::default());
    theme::set(&theme_at_start(saved.as_ref()));
    assert_drawn_in_tokyo_night(cx);
}

#[gpui::test]
fn leaving_tokyo_night_restores_each_components_own_state_colors(app: &mut TestAppContext) {
    let (root, _, cx) = display(app, &[]);
    let fallback = gpui::rgba(0x12345678);
    for id in [GASHO, LIGHT, AYU, VSCODE, DISCORD] {
        press(&root, cx, TOKYO_NIGHT);
        assert_drawn_in_tokyo_night(cx);
        press(&root, cx, id);
        assert_eq!(marked(cx), [id]);
        assert_eq!(theme::selected_fg(fallback), fallback, "{id}");
        assert_eq!(theme::selected_bg(fallback), fallback, "{id}");
        assert_eq!(theme::row_hover_bg(fallback), fallback, "{id}");
        assert_eq!(theme::input_focus_border(fallback), fallback, "{id}");
        assert_eq!(theme::selected_subtle_fg(fallback), fallback, "{id}");
        assert!(!theme::has_input_focus_border(), "{id}");
    }
}

#[gpui::test]
fn discord_picked_is_drawn_with_at_once_and_from_the_next_run_s_first_frame(app: &mut TestAppContext) {
    let (root, path, cx) = display(app, &[]);
    press(&root, cx, DISCORD);
    assert_eq!(marked(cx), [DISCORD]);
    assert_drawn_in_discord(cx);

    let saved = config::load(&path).unwrap();
    assert_eq!(picked(saved.as_ref()), Some(BuiltinTheme::Discord));
    theme::set(&Default::default());
    theme::set(&theme_at_start(saved.as_ref()));
    assert_drawn_in_discord(cx);

    // Switching back from Light restores dark fixed colors and egpui's Dark appearance.
    press(&root, cx, LIGHT);
    assert_drawn_in_light(cx);
    press(&root, cx, DISCORD);
    assert_eq!(marked(cx), [DISCORD]);
    assert_drawn_in_discord(cx);
}

#[gpui::test]
fn a_dark_theme_picked_after_light_has_its_own_colors_back(app: &mut TestAppContext) {
    let (root, _, cx) = display(app, &[]);
    for id in [GASHO, AYU, VSCODE] {
        press(&root, cx, LIGHT);
        assert_drawn_in_light(cx);
        press(&root, cx, id);
        assert_drawn_as(id);
        assert_eq!(rgb(AMBER_400), rgb(0xffb900), "{id}");
        assert_eq!(rgb(EMERALD), rgb(0x00bc7d), "{id}");
        assert_eq!(overlay(0x1a), gpui::rgba(0xffffff1a), "{id}");
        assert_eq!(egpui_appearance(cx), egpui::Appearance::Dark, "{id}");
    }
    press(&root, cx, LIGHT);
    assert_drawn_in_light(cx);
    press(&root, cx, TOKYO_NIGHT);
    assert_drawn_in_tokyo_night(cx);
}

#[gpui::test]
fn the_theme_plugin_enabled_is_followed_until_a_theme_is_picked(app: &mut TestAppContext) {
    let (root, path, cx) = display(app, &[plugin(AYU, true)]);
    assert_eq!(marked(cx), [AYU]);
    assert_drawn_as(AYU);
    tell(&root, cx, &[plugin(AYU, false)]);
    assert_eq!(marked(cx), [GASHO]);
    assert_drawn_as(GASHO);
    // Followed, not picked: the settings keep no choice.
    assert_eq!(config::load(&path).unwrap().unwrap().picked_theme, None);

    tell(&root, cx, &[plugin(AYU, true)]);
    press(&root, cx, VSCODE);
    for plugins in [vec![plugin(AYU, false)], vec![plugin(AYU, true)], vec![]] {
        tell(&root, cx, &plugins);
        assert_eq!(marked(cx), [VSCODE]);
        assert_drawn_as(VSCODE);
    }
}

#[gpui::test]
fn the_theme_followed_stays_once_it_is_picked_itself(app: &mut TestAppContext) {
    let (root, _, cx) = display(app, &[plugin(AYU, true)]);
    press(&root, cx, AYU);
    tell(&root, cx, &[plugin(AYU, false)]);
    assert_eq!(marked(cx), [AYU]);
    assert_drawn_as(AYU);
}

#[test]
fn a_theme_this_version_does_not_have_is_as_none_picked() {
    let saved: Config = serde_json::from_value(json!({
        "server": "http://127.0.0.1:7742", "theme": {"background": "#10141c"}, "pickedTheme": "of-a-later-version"
    }))
    .unwrap();
    assert_eq!(picked(Some(&saved)), None);
    assert_eq!(theme_at_start(Some(&saved)), saved.theme);
}

#[gpui::test]
fn the_card_tells_why_a_theme_could_not_be_kept(app: &mut TestAppContext) {
    let (root, path, cx) = display(app, &[]);
    let error = |cx: &mut VisualTestContext| {
        let said = cx.debug_bounds("settings-notes").is_some();
        let error = root.read_with(cx, |root, cx| root.settings_page(cx).theme_error.clone());
        assert_eq!(said, error.is_some());
        error
    };
    assert_eq!(error(cx), None);
    root.update(cx, |root, _| {
        root.path = Err("設定ファイルの場所が分かりません。".into())
    });
    press(&root, cx, AYU);
    assert_eq!(
        error(cx).as_ref().map(SharedString::as_str),
        Some("テーマを保存できませんでした。設定ファイルの場所が分かりません。")
    );
    // Drawn with all the same, for this run.
    assert_drawn_as(AYU);
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    press(&root, cx, AYU);
    assert_eq!(error(cx), None);
}

/// gasho-hub is told of the changes made before and after a theme is picked, and of nothing between them.
#[gpui::test]
fn picking_a_theme_tells_gasho_hub_nothing(app: &mut TestAppContext) {
    let (root, _, cx) = display(app, &[]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (sent_tx, sent_rx) = mpsc::channel::<Value>();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut socket = tungstenite::accept(stream).unwrap();
        while let Ok(message) = socket.read() {
            if let Ok(text) = message.to_text()
                && let Ok(wire) = serde_json::from_str(text)
            {
                let _ = sent_tx.send(wire);
            }
        }
    });
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        let (connected_tx, connected_rx) = mpsc::channel();
        let client = ws::Client::start(
            &format!("http://{addr}"),
            &root.connection.connected_for_test().device,
            ws::Options::default(),
            move |event| {
                if event == ws::Event::Connected {
                    let _ = connected_tx.send(());
                }
            },
        )
        .unwrap();
        connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        live.ws = Some((client, cx.spawn(async |_, _| {})));
    });
    let next = || sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    redraw(&root, cx);
    root.update(cx, |root, cx| root.set_home_kind("done", false, cx));
    while next()["kinds"] != json!(["error"]) {}

    press(&root, cx, AYU);
    assert_drawn_as(AYU);
    root.update(cx, |root, cx| root.set_home_kind("done", true, cx));
    assert_eq!(next()["kinds"], json!(["done", "error"]));

    root.update(cx, |root, _| {
        if let Screen::Connected(live) = &mut root.screen
            && let Some((client, _)) = live.ws.take()
        {
            client.join();
        }
    });
    server.join().unwrap();
}

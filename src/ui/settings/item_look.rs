// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「サイドバーの項目の表示」 in 設定 › サイドバー (the trial feature sidebar-tiles, 4rtofl/Gasho.Epic#1231, Gasho Canary's
//! alone): whether the sidebar's items show with their names, or as tiles with their icon alone ([`sidebar::tiles`]),
//! each beside a small picture of it. What is picked shows at once, and is kept on this device.
//!
//! [`sidebar::tiles`]: super::super::sidebar::tiles

use gasho_gpui::i18n;
use gpui::{AnyElement, Context, Div, FontWeight, Role, SharedString, div, prelude::*, px, relative};

use super::super::Root;
use super::super::anim::{HoverColors, HoverColorsExt};
use super::super::icons::icon;
use super::super::sidebar::view::SidebarView;
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::{
    BACKGROUND, FOREGROUND, MUTED_FG, MUTED_ON_GRAY, NEUTRAL_600, RADIUS_XL, SECONDARY, TwText, alpha, border,
};
use super::{Settings, error, headed, notes};

/// What names the card for the tests.
const KEY: &str = "item-look";

/// A sidebar's items as the pictures show them: the icon and the id of the name of each.
const PICTURED: [(&str, &str); 5] = [
    ("home", "sidebar-home"),
    ("key-round", "sidebar-devices"),
    ("puzzle", "sidebar-plugins"),
    ("ellipsis", "sidebar-more"),
    ("settings", "sidebar-settings"),
];

/// The card, over 「サイドバーの項目」.
pub(in crate::ui) fn card(sidebar: &SidebarView, settings: &Settings, cx: &Context<Root>) -> Div {
    let tiles = sidebar.item_tiles;
    let choices = div()
        .debug_selector(|| format!("settings-body-{KEY}"))
        .grid()
        .grid_cols(2)
        .gap_3()
        .child(choice(false, !tiles, settings, cx))
        .child(choice(true, tiles, settings, cx));
    headed(
        KEY.to_owned(),
        (Some("panel-left"), i18n::text("settings-item-look").into()),
        Some(i18n::text("settings-item-look-description").into()),
        None,
        notes(error(sidebar.tiles.error.as_ref())),
        settings,
        cx,
    )
    .child(div().flex().flex_col().px_4().pb_4().child(choices))
}

/// The items as tiles, or with their names: its picture over its name, with a round mark filled while it is `picked`.
fn choice(tiles: bool, picked: bool, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let (id, name) = if tiles {
        ("item-look-tiles", "settings-item-look-tiles")
    } else {
        ("item-look-names", "settings-item-look-names")
    };
    let name = SharedString::from(i18n::text(name));
    let edge = if picked { alpha(FOREGROUND(), 0xb3) } else { border() };
    let choice = div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::RadioButton)
        .aria_label(name.clone())
        .aria_selected(picked)
        .min_w_0()
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .rounded(px(RADIUS_XL))
        .border_1()
        .when(picked, |b| b.bg(alpha(FOREGROUND(), 0x0d)))
        .when(!picked, |b| b.cursor_pointer())
        .child(picture(tiles))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_sm()
                .child(div().flex_none().size_4().rounded_full().when_else(
                    picked,
                    |b| {
                        b.debug_selector(move || format!("{id}-picked"))
                            .border(px(5.))
                            .border_color(FOREGROUND())
                    },
                    |b| b.border(px(1.5)).border_color(NEUTRAL_600()),
                ))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x_1()
                        .child(div().font_weight(FontWeight::MEDIUM).child(name))
                        .when(!tiles, |b| {
                            b.child(
                                div()
                                    .tw_text_xs()
                                    .text_color(MUTED_ON_GRAY())
                                    .child(i18n::text("settings-item-look-standard")),
                            )
                        }),
                ),
        )
        .hover_colors(HoverColors::default().border(edge, if picked { edge } else { alpha(FOREGROUND(), 0x4d) }));
    pressable(
        choice,
        &settings.stops.get(id, cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.show_items_as_tiles(tiles, cx))),
    )
}

/// A small picture of the top of the sidebar: the items with their names, or as tiles over lines of the list, which has
/// more room under them.
fn picture(tiles: bool) -> Div {
    let picture = div()
        .h(px(124.))
        .p(px(10.))
        .overflow_hidden()
        .rounded(px(9.))
        .bg(BACKGROUND())
        .flex()
        .flex_col();
    if !tiles {
        return picture.gap(px(6.)).children(PICTURED.map(|(glyph, name)| {
            div()
                .h(px(16.))
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(10.5))
                .text_color(MUTED_FG())
                .child(icon(glyph, 13., MUTED_FG()))
                .child(div().min_w_0().truncate().child(i18n::text(name)))
        }));
    }
    let tile = |(glyph, _): (&'static str, &'static str)| {
        div()
            .flex_1()
            .min_w_0()
            .h(px(26.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.))
            .bg(alpha(FOREGROUND(), 0x0b))
            .border_1()
            .border_color(alpha(FOREGROUND(), 0x1a))
            .child(icon(glyph, 13., MUTED_FG()))
    };
    let line = |share: f32| div().h(px(6.)).w(relative(share)).rounded_full().bg(SECONDARY());
    picture
        .gap(px(13.))
        .child(div().flex().gap_1().children(PICTURED.map(tile)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(9.))
                .children([0.62, 0.78, 0.54].map(line)),
        )
}

impl Root {
    /// Shows the sidebar's items as tiles, or as rows with their names, and keeps it for the next run.
    fn show_items_as_tiles(&mut self, tiles: bool, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.sidebar_view.as_mut(cx).item_tiles = tiles;
        let error = self
            .write_sidebar(cx)
            .err()
            .map(|e| i18n::text_with("settings-item-look-not-saved", [("error", e.to_string().into())]).into());
        self.sidebar_view.as_mut(cx).tiles.error = error;
        cx.notify();
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use gasho_gpui::config;
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
    use serde_json::{Value, json};

    use super::super::super::{Root, Route, parts::window_for_test, tests::root_for_test};
    use super::super::Section;

    /// The settings of a device registered, in a directory of their own.
    fn settings_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gasho-item-look-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gpui.json");
        let paired = json!({"server": "http://127.0.0.1:7742", "deviceId": "dev", "token": "tok", "name": "test"});
        std::fs::write(&path, paired.to_string()).unwrap();
        path
    }

    /// A window that has read its settings in `path`, as the app does when it opens.
    fn window<'a>(app: &'a mut TestAppContext, path: &Path) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.path = Ok(path.to_owned());
            root.restore_sidebar(config::load(path).unwrap().unwrap().sidebar, cx);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        show(&root, cx, Route::Home);
        (root, cx)
    }

    fn show(root: &Entity<Root>, cx: &mut VisualTestContext, route: Route) {
        root.update(cx, |root, cx| {
            root.go(route, cx);
            root.change_settings(cx, |settings| settings.show_sidebar());
        });
        settle(root, cx);
    }

    fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_millis(800));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
    }

    fn drawn(cx: &mut VisualTestContext, id: &'static str) -> bool {
        cx.debug_bounds(id).is_some()
    }

    fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str) {
        let choice = cx.debug_bounds(id).expect("the card's choice").center();
        cx.simulate_click(choice, Modifiers::none());
        settle(root, cx);
    }

    fn written(path: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    // 完了の条件 2 and 3.
    #[test]
    fn the_items_show_as_picked_at_once_and_so_again_once_the_settings_are_read() {
        let path = settings_file("picked");
        pick_tiles(&path);
        // The app opened again.
        pick_names(&path);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    fn pick_tiles(path: &Path) {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, path);
        assert!(!drawn(cx, "sidebar-tiles"));
        show(&root, cx, Route::Settings);
        let card = cx.debug_bounds("settings-card-item-look").expect("the card");
        let items = format!("settings-card-{}", Section::SidebarItems as usize);
        let items = cx.debug_bounds(items.leak()).expect("「サイドバーの項目」");
        assert!(card.bottom() <= items.top(), "over 「サイドバーの項目」");
        assert!(drawn(cx, "item-look-names-picked"), "the names at first");
        pick(&root, cx, "item-look-tiles");
        assert!(drawn(cx, "item-look-tiles-picked") && !drawn(cx, "item-look-names-picked"));
        show(&root, cx, Route::Home);
        assert!(drawn(cx, "sidebar-tiles"));
        assert_eq!(written(path)["sidebar"]["itemTiles"], true);
    }

    fn pick_names(path: &Path) {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, path);
        assert!(drawn(cx, "sidebar-tiles"));
        show(&root, cx, Route::Settings);
        assert!(drawn(cx, "item-look-tiles-picked"));
        pick(&root, cx, "item-look-names");
        show(&root, cx, Route::Home);
        assert!(!drawn(cx, "sidebar-tiles") && drawn(cx, "nav-home"));
        assert!(written(path)["sidebar"]["itemTiles"].is_null());
    }

    #[test]
    fn a_pick_that_could_not_be_kept_shows_and_says_why() {
        let path = settings_file("unkept");
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &path);
        show(&root, cx, Route::Settings);
        root.update(cx, |root, _| root.path = Err("設定ファイルの場所が分かりません".into()));
        pick(&root, cx, "item-look-tiles");
        root.read_with(cx, |root, cx| {
            assert!(root.sidebar_view.read(cx).item_tiles);
            let error = root
                .sidebar_view
                .read(cx)
                .tiles
                .error
                .as_ref()
                .expect("said under the card's title");
            assert!(error.contains("保存できませんでした"), "{error}");
        });
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

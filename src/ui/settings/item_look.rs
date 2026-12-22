// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「サイドバーの項目の表示」 in 設定 › サイドバー (the trial feature sidebar-tiles, 4rtofl/Gasho.Epic#1231, Gasho Canary's
//! alone): whether the sidebar's items show with their names, or as tiles with their icon alone ([`sidebar::tiles`]),
//! each beside a small picture of it. What is picked shows at once, and is kept on this device.
//!
//! [`sidebar::tiles`]: super::super::sidebar::tiles

use gpui::{Context, Div, div};

use super::super::{Root, SidebarState};
use super::Settings;

/// The card, over 「サイドバーの項目」.
pub(in crate::ui) fn card(_: &SidebarState, _: &Settings, _: &Context<Root>) -> Div {
    div()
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
            root.restore_sidebar(config::load(path).unwrap().unwrap().sidebar);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        show(&root, cx, Route::Home);
        (root, cx)
    }

    fn show(root: &Entity<Root>, cx: &mut VisualTestContext, route: Route) {
        root.update(cx, |root, cx| {
            root.go(route, cx);
            root.settings.show_sidebar();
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
        assert!(card.bottom() < items.top(), "over 「サイドバーの項目」");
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
        root.read_with(cx, |root, _| {
            assert!(root.sidebar.item_tiles);
            let error = root.sidebar.tiles.error.as_ref().expect("said under the card's title");
            assert!(error.contains("保存できませんでした"), "{error}");
        });
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

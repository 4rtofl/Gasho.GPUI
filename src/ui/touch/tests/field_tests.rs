// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 1 and 2 of the fields besides the message box (4rtofl/Gasho.GPUI#829): the registration's, whose form is
//! higher than what the keyboard leaves of the window, and those low in a page or a dialog, whichever they are.

use super::super::super::auth::SHUT_OUT;
use super::list_tests::{moved, without};
use super::*;

/// That the field typed in lies in what is seen of what it is in.
#[track_caller]
pub(super) fn assert_typed_in_view(cx: &mut VisualTestContext) {
    let (field, seen) = cx.update(|window, cx| {
        let typed = super::super::typed_in(window, cx).expect("a field is typed in");
        (typed.bounds, typed.seen(window))
    });
    assert_within(field, seen);
}

/// The registration's form at its highest: it asks for the server, and says why it could not register.
fn refusing(app: &mut TestAppContext, touch: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = registering(app, touch, None);
    root.update(cx, |root, cx| {
        root.message = Some(gasho_gpui::i18n::text(SHUT_OUT).into());
        cx.notify();
    });
    settle(&root, cx);
    (root, cx)
}

#[track_caller]
fn assert_in_the_middle(card: Bounds<Pixels>, top: f32, foot: f32) {
    let off = card.center().y - px((top + foot) / 2.);
    assert!(off.abs() < px(1.), "{card:?} from {top} to {foot}");
}

// 完了の条件 1.
#[test]
fn the_registration_starts_at_the_top_of_what_the_keyboard_leaves_and_scrolls() {
    let mut app = TestAppContext::single();
    let (root, cx) = refusing(&mut app, true);
    assert_in_the_middle(laid(cx, "auth-card"), TOP, HEIGHT - FOOT);

    see(&root, cx, KEYBOARD);
    let card = laid(cx, "auth-card");
    assert!(
        card.size.height > px(KEYBOARD - TOP),
        "{card:?} is higher than what is seen"
    );
    assert_eq!(card.top(), px(TOP + 16.));
    let at = point(px(WIDTH / 2.), px(KEYBOARD - 40.));
    moved(cx, true, at, point(px(0.), px(-600.)));
    settle(&root, cx);
    assert!(laid(cx, "auth-card").bottom() <= px(KEYBOARD));

    see(&root, cx, HEIGHT - FOOT);
    assert_in_the_middle(laid(cx, "auth-card"), TOP, HEIGHT - FOOT);

    // The one of a server that does not answer, which is lower, stays in the middle.
    root.update(cx, |root, cx| {
        root.screen = Screen::Retry;
        cx.notify();
    });
    for foot in [HEIGHT - FOOT, KEYBOARD] {
        see(&root, cx, foot);
        assert_in_the_middle(laid(cx, "auth-card"), TOP, foot);
    }
}

// 完了の条件 10, of 1.
#[test]
fn the_registration_stays_in_the_middle_of_a_low_window_not_used_by_touch() {
    let mut app = TestAppContext::single();
    let (root, cx) = refusing(&mut app, false);
    for high in [HEIGHT, KEYBOARD - TOP] {
        cx.simulate_resize(size(px(WIDTH), px(high)));
        settle(&root, cx);
        assert_in_the_middle(laid(cx, "auth-card"), 0., high);
    }
}

// 完了の条件 2.
#[test]
fn each_field_of_the_registration_is_typed_in_over_the_keyboard() {
    for index in [None, Some(NAME), Some(URL)] {
        // And with less left than any keyboard leaves, for none of them to be seen as it is.
        for foot in [KEYBOARD, TOP + 200.] {
            let mut app = TestAppContext::single();
            let (root, cx) = refusing(&mut app, true);
            let at = match index {
                None => laid(cx, "register-code").center(),
                Some(index) => {
                    let field = root.read_with(cx, |root, _| root.inputs[index].clone());
                    let bounds = field.read_with(cx, |field, _| field.bounds());
                    bounds.expect("it is drawn").center()
                }
            };
            tap(cx, at);
            settle(&root, cx);
            see(&root, cx, foot);
            assert_typed_in_view(cx);

            // Scrolled away by the finger, it stays there.
            let card = laid(cx, "auth-card");
            moved(
                cx,
                true,
                point(px(WIDTH / 2.), px(TOP + 100.)),
                point(px(0.), px(-300.)),
            );
            settle(&root, cx);
            let away = laid(cx, "auth-card");
            assert!(away.top() < card.top(), "{away:?}, from {card:?}");
            settle(&root, cx);
            assert_eq!(laid(cx, "auth-card"), away);
        }
    }
}

// 完了の条件 2.
#[test]
fn a_setting_of_a_plugin_is_typed_in_over_the_keyboard() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let settings: serde_json::Map<String, Value> = (10..30)
        .map(|i| {
            let setting = json!({"label": format!("設定 {i}"), "scope": "server", "type": "string", "default": format!("値 {i}")});
            (format!("s{i}"), setting)
        })
        .collect();
    let plugins = json!([{"id": "p", "enabled": true, "values": {},
        "manifest": {"name": "P", "version": "1.0.0", "settings": settings}}]);
    let scroll = root.update(cx, |root, cx| {
        root.go(Route::Settings, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.plugins = serde_json::from_value(plugins).expect("a plugin");
        root.change_settings(cx, |settings| settings.show_plugin("p"));
        root.plugin_fields(cx);
        root.settings_page(cx).scroll.clone()
    });
    settle(&root, cx);
    to_end(&root, cx, &scroll);
    let field = root.read_with(cx, |root, cx| {
        let last = root
            .additional_fields(cx)
            .find(|field| field.read(cx).text() == "値 29");
        last.cloned().expect("the last setting has its field")
    });
    assert_brought_over(&root, cx, &field, &scroll);
}

// 完了の条件 2: of a dialog's own field, and of egpui's to search the repositories offered.
#[test]
fn a_repository_is_searched_and_typed_over_the_keyboard_in_the_dialog_that_registers_it() {
    for searched in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 0);
        let folders = |from: usize, to: usize| {
            let folder = |i: usize| json!({"path": format!("/r/{i}"), "worktreeCount": 1});
            (from..to).map(folder).collect::<Vec<_>>()
        };
        let machine = json!([{"id": "m1", "name": "box", "connected": true,
            "repos": folders(0, 10), "folderRepos": folders(10, 40)}]);
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = serde_json::from_value(machine).expect("a machine");
                root.open_repos(window, cx);
            })
        });
        settle(&root, cx);
        if searched {
            cx.update(|window, cx| {
                let search = root.read(cx).dialog_focus.searches(cx).next().expect("a list").clone();
                window.focus(&search.focus_handle(cx), cx);
            });
        } else {
            let field = root.read_with(cx, |root, _| root.dialog_focus.repo_fields["m1"].clone());
            let at = field.read_with(cx, |field, _| field.bounds()).expect("it is drawn");
            assert!(at.top() > px(KEYBOARD), "{at:?} is where the keyboard comes");
            tap(cx, at.center());
        }
        settle(&root, cx);
        see(&root, cx, KEYBOARD);
        assert_typed_in_view(cx);
    }
}

/// The finger rests on `selector` until the menu of the field there opens, and `item` of it is touched.
fn pick_held(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str, item: &str) {
    let at = laid(cx, selector).center();
    press_long(cx, at);
    send(cx, TouchPhase::Ended, at);
    settle(root, cx);
    let at = laid(cx, item).center();
    tap(cx, at);
    settle(root, cx);
}

// 完了の条件 5: of the registration's code, copied from the device that made it.
#[test]
fn a_long_press_on_the_registration_s_code_pastes_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, true, None);
    let code = root.read_with(cx, |root, _| root.code.clone().expect("the boxes"));
    let typed = |cx: &mut VisualTestContext| code.read_with(cx, |code, _| code.code());

    cx.write_to_clipboard(ClipboardItem::new_string("、。".into()));
    pick_held(&root, cx, "register-code", "input-menu-paste");
    assert_eq!(typed(cx), "", "nothing of a code in it");
    assert!(cx.debug_bounds("input-menu").is_none(), "the menu closes");

    cx.write_to_clipboard(ClipboardItem::new_string(" abcd-2345\n".into()));
    pick_held(&root, cx, "register-code", "input-menu-paste");
    assert_eq!(typed(cx), "ABCD2345");
    let name = root.read_with(cx, |root, _| root.inputs[NAME].clone());
    assert!(
        keyboard_up(&name, cx),
        "the name is typed next, as once the code is typed"
    );
}

// 完了の条件 5: a long press opens its menu in place of the one another opened.
#[test]
fn a_long_press_closes_the_menu_another_opened() {
    let hold = |root: &Entity<Root>, cx: &mut VisualTestContext, at: Point<Pixels>| {
        press_long(cx, at);
        send(cx, TouchPhase::Ended, at);
        settle(root, cx);
    };
    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, true, None);
    let name = root.read_with(cx, |root, _| root.inputs[NAME].clone());
    let at = name
        .read_with(cx, |name, _| name.bounds())
        .expect("it is drawn")
        .center();
    hold(&root, cx, at);
    laid(cx, "input-menu-copy");
    let code = laid(cx, "register-code");
    hold(&root, cx, code.origin + point(px(10.), px(10.)));
    laid(cx, "input-menu-paste");
    assert!(
        cx.debug_bounds("input-menu-copy").is_none(),
        "the name's menu goes as the code's opens"
    );

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let message = laid(cx, "message-input").center();
    hold(&root, cx, message);
    laid(cx, "input-menu");
    let tab = laid(cx, "tab-s2").center();
    hold(&root, cx, tab);
    laid(cx, "context-menu");
    assert!(cx.debug_bounds("input-menu").is_none(), "the message's menu goes");
}

// 完了の条件 10, of 5.
#[test]
fn a_long_press_on_the_registration_s_code_opens_nothing_on_a_device_not_used_by_touch() {
    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, false, None);
    let at = laid(cx, "register-code").center();
    press_long(cx, at);
    settle(&root, cx);
    assert!(cx.debug_bounds("input-menu").is_none());
}

/// The window with a reply's table of 30 rows far down a page.
fn with_table(app: &mut TestAppContext, touch: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let rows: Vec<Value> = (0..30).map(|i| json!({"name": format!("行 {i}"), "n": i})).collect();
    let block = json!({"component": "data-table", "rows": rows, "columns": [
        {"key": "name", "label": "名前", "type": "text"}, {"key": "n", "label": "数", "type": "number"},
    ]});
    with_figure(app, touch, &block)
}

/// The window with the figure of `block` far down a page.
pub(super) fn with_figure<'a>(
    app: &'a mut TestAppContext,
    touch: bool,
    block: &Value,
) -> (Entity<Root>, &'a mut VisualTestContext) {
    let above: String = (0..40).map(|i| format!("段落 {i}\n\n")).collect();
    let below: String = (0..40).map(|i| format!("\n段落 {i}\n")).collect();
    let reply = format!("{above}```gasho-ui\n{block}\n```\n{below}");
    let entries = vec![
        json!({"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "表にして"}]}),
        json!({"uuid": "e1", "role": "assistant", "blocks": [{"type": "text", "text": reply}]}),
    ];
    let (root, cx) = window_saying(app, touch, entries);
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        transcript.loaded = true;
        transcript.turns =
            serde_json::from_value(json!([{"index": 0, "uuid": "e0", "prompt": "表にして"}])).expect("a turn");
    });
    settle(&root, cx);
    (root, cx)
}

/// The page scrolled for `selector` to be at `top`.
pub(super) fn page_to(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str, top: f32) {
    let by = px(top) - laid(cx, selector).top();
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("the session is open").paging.scroll;
        scroll.set_offset(scroll.offset() + point(px(0.), by));
    });
    settle(root, cx);
}

// 完了の条件 2 and 5: of the search of a reply's table, under which the message box is.
#[test]
fn a_reply_s_table_is_searched_over_the_keyboard_and_pasted_into_by_a_long_press() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_table(&mut app, true);
    page_to(&root, cx, "table-search", 600.);
    let high = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            root.detail_ref().expect("open").paging.scroll.max_offset().y
        })
    };
    let all = high(&root, cx);
    let at = laid(cx, "table-search").center();
    assert!(
        at.y > px(KEYBOARD) && at.y < laid(cx, "composer-column").top(),
        "{at:?}"
    );
    tap(cx, at);
    settle(&root, cx);
    see(&root, cx, KEYBOARD);
    assert_typed_in_view(cx);
    let [search, column] = ["table-search", "composer-column"].map(|selector| laid(cx, selector));
    let latest = column.top() - px(52.);
    assert!(
        search.bottom() <= latest,
        "{search:?}, under the way to the latest at {latest:?}"
    );
    cx.simulate_input("行 17");
    settle(&root, cx);
    assert!(high(&root, cx) < all - px(200.), "it is typed where it was touched");
    pick_held(&root, cx, "table-search", "input-menu-select-all");
    let at = laid(cx, "input-menu-cut").center();
    tap(cx, at);
    settle(&root, cx);

    see(&root, cx, HEIGHT - FOOT);
    page_to(&root, cx, "table-search", 400.);
    cx.write_to_clipboard(ClipboardItem::new_string("行 17".into()));
    pick_held(&root, cx, "table-search", "input-menu-paste");
    assert!(high(&root, cx) < all - px(200.), "the row 17 alone is left");
    pick_held(&root, cx, "table-search", "input-menu-select-all");
    let at = laid(cx, "input-menu-cut").center();
    tap(cx, at);
    settle(&root, cx);
    assert!((high(&root, cx) - all).abs() < px(20.), "every row is back");
}

// 完了の条件 10, of 4rtofl/Gasho.GPUI#829's search too: what egpui's own does by a finger, the app's does.
#[test]
fn a_reply_s_table_with_no_row_that_says_the_words_has_a_button_to_clear_them() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_table(&mut app, true);
    page_to(&root, cx, "table-search", 300.);
    let at = laid(cx, "table-search").center();
    tap(cx, at);
    settle(&root, cx);
    assert!(cx.debug_bounds("table-search-clear").is_none());
    cx.simulate_input("どこにも無い");
    settle(&root, cx);
    page_to(&root, cx, "table-search", 300.);
    let at = laid(cx, "table-search-clear").center();
    tap(cx, at);
    settle(&root, cx);
    assert!(cx.debug_bounds("table-search-clear").is_none(), "the rows are back");
}

// 完了の条件 10, of 2 and 5: egpui's own search.
#[test]
fn a_reply_s_table_has_the_search_it_had_on_a_device_not_used_by_touch() {
    let mut app = TestAppContext::single();
    let (_, cx) = with_table(&mut app, false);
    assert!(cx.debug_bounds("table-search").is_none());
}

// 完了の条件 5: of egpui's field to search the repositories offered.
#[test]
fn a_long_press_on_the_search_of_the_repositories_offered_pastes_copies_and_cuts() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let folders: Vec<Value> = (0..30)
        .map(|i| json!({"path": format!("/r/{i}"), "worktreeCount": 1}))
        .collect();
    let machine = json!([{"id": "m1", "name": "box", "connected": true, "repos": [], "folderRepos": folders}]);
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(machine).expect("a machine");
            root.open_repos(window, cx);
        })
    });
    settle(&root, cx);
    let typed = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            let search = root.dialog_focus.searches(cx).next().expect("a list");
            search.read(cx).value().to_owned()
        })
    };
    cx.write_to_clipboard(ClipboardItem::new_string("r/2".into()));
    pick_held(&root, cx, "repos-search", "input-menu-paste");
    assert_eq!(typed(cx), "r/2");
    pick_held(&root, cx, "repos-search", "input-menu-select-all");
    let at = laid(cx, "input-menu-cut").center();
    tap(cx, at);
    settle(&root, cx);
    assert_eq!(typed(cx), "");
    let kept = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(kept.as_deref(), Some("r/2"));
}

// 完了の条件 2 and 5: of a field added later too. The app's own does both by itself.
#[test]
fn every_field_of_egpui_tells_where_it_is_typed_in_and_opens_its_menu() {
    for field in ["OTPInput::new(", "Combobox::new(", "egpui::TextInput::new("] {
        for with in ["touch::typed(", "menu::field("] {
            let files = without(field, with);
            assert!(files.is_empty(), "`{field}` is to be drawn in `{with}`: {files:?}");
        }
    }
    // A table's own search can be told neither: the app's field takes its place.
    let files = without("DataTable::new(", ".searchable(many && !touch::on())");
    assert!(files.is_empty(), "a table's search is to be the app's: {files:?}");
}

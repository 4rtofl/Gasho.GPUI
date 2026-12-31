// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 8 of the lists egpui draws, which take a move across for one down (4rtofl/Gasho.GPUI#829); and 10, that
//! they do so still on a device not used by touch.

use std::path::Path;
use std::rc::Rc;

use gpui::{ScrollDelta, ScrollEvent, SharedString};

use super::super::super::dialogs::{Dialog, Repos};
use super::super::super::sheet::sheet;
use super::super::ScrollsAcross as _;
use super::*;

const LEFT: Point<Pixels> = Point {
    x: px(-120.),
    y: px(0.),
};
/// To the left, a little of it up, as a finger goes.
const ASKEW: Point<Pixels> = Point {
    x: px(-120.),
    y: px(-20.),
};
const UP: Point<Pixels> = Point {
    x: px(0.),
    y: px(-120.),
};

/// A finger moved by `by` from `at`; where the device is not used by touch, as much on a trackpad.
pub(super) fn moved(cx: &mut VisualTestContext, touch: bool, at: Point<Pixels>, by: Point<Pixels>) {
    if touch {
        send(cx, TouchPhase::Started, at);
        for part in [1. / 3., 2. / 3., 1.] {
            send(cx, TouchPhase::Moved, at + by * part);
        }
        send(cx, TouchPhase::Cancelled, at + by);
    } else {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(by),
            ..Default::default()
        });
    }
    cx.run_until_parked();
}

/// That the list at `at`, whose place `top` tells, goes down as it is moved down alone where `touch`, and by a move
/// across as well elsewhere, as gpui's lists do.
#[track_caller]
fn assert_moved_down_alone(
    cx: &mut VisualTestContext,
    touch: bool,
    at: Point<Pixels>,
    top: impl Fn(&mut VisualTestContext) -> Pixels,
) {
    let from = top(cx);
    if touch {
        for by in [LEFT, ASKEW] {
            moved(cx, touch, at, by);
            assert_eq!(top(cx), from, "moved by {by:?}");
        }
    } else {
        moved(cx, touch, at, LEFT);
        assert!(top(cx) < from, "across, it goes down");
    }
    let from = top(cx);
    moved(cx, touch, at, UP);
    assert!(top(cx) < from, "down");
}

/// The window with 40 worktrees, its drawer open.
fn with_worktrees(app: &mut TestAppContext, touch: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, touch, 0);
    let session = |i: usize| {
        let path = format!("/w{i}");
        json!({
            "sessionId": format!("w{i}"), "managed": true, "cwd": path, "status": "idle", "lastActivityAt": i,
            "worktree": {"path": path, "repo": path, "branch": "main"},
        })
    };
    let sessions: Vec<Value> = (0..40).map(session).collect();
    let machine =
        json!([{"id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "sessions": sessions}]);
    root.update(cx, |root, cx| {
        root.go(Route::Home, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(machine).expect("a machine");
        root.open_drawer(cx);
    });
    settle(&root, cx);
    (root, cx)
}

// 完了の条件 8.
#[test]
fn a_finger_moved_across_the_sidebar_does_not_scroll_it_down() {
    for touch in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx) = with_worktrees(&mut app, touch);
        let list = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).list_scroll.clone());
        assert!(list.max_offset().y > px(400.), "{:?}", list.max_offset());
        let at = list.bounds().center();
        assert_moved_down_alone(cx, touch, at, |_| list.offset().y);
    }
}

/// A sheet higher than the window, with a line in it that scrolls sideways.
struct Sheeted {
    line: ScrollHandle,
}

impl Render for Sheeted {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        super::super::measure(window);
        let line = div()
            .id("line")
            .debug_selector(|| "sheet-line".into())
            .w_full()
            .h(px(60.))
            .overflow_x_scroll()
            .track_scroll(&self.line)
            .child(div().w(px(2000.)).h(px(20.)));
        let body = div()
            .debug_selector(|| "sheet-held".into())
            .flex()
            .flex_col()
            .child(div().h(px(100.)))
            .child(line)
            .child(div().h(px(2000.)));
        div().size_full().child(sheet("s", body, 1, Rc::new(|_, _| {})))
    }
}

// 完了の条件 8: what scrolls sideways in the list goes on to.
#[test]
fn a_finger_moved_across_a_sheet_scrolls_what_goes_sideways_in_it_and_not_the_sheet() {
    for touch in [true, false] {
        set_for_test(touch);
        let mut app = TestAppContext::single();
        let line = ScrollHandle::new();
        let (sheeted, cx) = app.add_window_view({
            let line = line.clone();
            move |_, _| Sheeted { line }
        });
        cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_secs(1));
            sheeted.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let top = |cx: &mut VisualTestContext| laid(cx, "sheet-held").top();
        if touch {
            let (from, at) = (top(cx), laid(cx, "sheet-line").center());
            moved(cx, touch, at, LEFT);
            assert!(line.offset().x < px(-60.), "{:?}", line.offset());
            assert_eq!(top(cx), from);
        }
        let at = laid(cx, "sheet-line").center() + point(px(0.), px(200.));
        assert_moved_down_alone(cx, touch, at, top);
    }
}

/// The repository offered to register that is picked in the middle of the list, once that was moved by `by`.
fn offered(touch: bool, by: Point<Pixels>) -> SharedString {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, touch, 0);
    let folders: Vec<Value> = (0..30)
        .map(|i| json!({"path": format!("/r/{i}"), "worktreeCount": 1}))
        .collect();
    let machine = json!([{"id": "m1", "name": "box", "connected": true, "repos": [], "folderRepos": folders}]);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(machine).expect("a machine");
        live.show_dialog(Dialog::Repos(Repos::default()), cx);
        cx.notify();
    });
    settle(&root, cx);
    let at = laid(cx, "repos-offered").center();
    moved(cx, touch, at, by);
    settle(&root, cx);
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(&root, cx);
    root.read_with(cx, |root, cx| root.dialog_focus.offered_picked("m1", cx))
        .expect("one is under the finger")
}

// 完了の条件 8.
#[test]
fn a_finger_moved_across_the_repositories_offered_does_not_scroll_them_down() {
    let first = offered(true, Point::default());
    assert_eq!(offered(true, LEFT), first);
    assert_eq!(offered(true, ASKEW), first);
    assert_ne!(offered(true, UP), first);

    let first = offered(false, Point::default());
    assert_ne!(offered(false, LEFT), first, "as gpui scrolls a list across");
}

// 完了の条件 8: the lists over the message box, of the skills ("/") and of the emoji (":").
#[test]
fn a_finger_moved_across_what_the_message_box_offers_does_not_scroll_it_down() {
    for (touch, text) in [(true, "/"), (true, ":ca"), (false, "/"), (false, ":ca")] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, touch, 0);
        let list = root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let machine = &mut live.machines.list[0];
            machine.can_list_skills = true;
            let detail = live.detail.as_mut().expect("the session is open");
            let skills: Vec<Value> = (0..30).map(|i| json!({"name": format!("skill-{i}")})).collect();
            detail.skills = Some(serde_json::from_value(json!(skills)).expect("skills"));
            detail.skills_at = Some(std::time::Instant::now());
            if text == "/" {
                detail.slash_scroll.clone()
            } else {
                detail.emoji_scroll.clone()
            }
        });
        let at = laid(cx, "message-input").center();
        tap(cx, at);
        let field = input(&root, cx);
        field.update(cx, |field, cx| field.set_text_at(text, text.len(), cx));
        root.update(cx, |root, cx| root.sync_slash(cx));
        settle(&root, cx);
        assert!(list.max_offset().y > px(0.), "{text} offers more than are seen");
        let at = list.bounds().center();
        assert_moved_down_alone(cx, touch, at, |_| list.offset().y);
    }
}

/// The app's source under `dir`, each file without its comments and its tests.
pub(super) fn source(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("the app's source") {
        let path = entry.expect("a file of it").path();
        let name = path.file_name().expect("its name").to_string_lossy().into_owned();
        if path.is_dir() {
            source(&path, found);
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
            let text = std::fs::read_to_string(&path).expect("its text");
            let app = text.split("\nmod tests {").next().unwrap_or_default();
            let code = app.lines().filter(|line| !line.trim_start().starts_with("//"));
            found.push((path.display().to_string(), code.collect::<Vec<_>>().join("\n")));
        }
    }
}

/// Whether `code` calls `what`, and not something whose name ends in it.
fn calls(code: &str, what: &str) -> bool {
    let named = |c: char| c.is_alphanumeric() || c == '_';
    (code.match_indices(what)).any(|(at, _)| !code[..at].ends_with(named))
}

/// The files of the screens and their parts that call `what` and do not have `with`.
pub(super) fn without(what: &str, with: &str) -> Vec<String> {
    let mut found = Vec::new();
    // The parts of gasho-gpui-ui-kit are on the screens too (4rtofl/Gasho.Epic#1882).
    for dir in ["src/ui", "crates/ui-kit/src"] {
        source(&Path::new(env!("CARGO_MANIFEST_DIR")).join(dir), &mut found);
    }
    for read in ["fn scroll_down", "pub fn swap", "pub fn sideways_only"] {
        assert!(found.iter().any(|(_, code)| code.contains(read)), "{read} is read");
    }
    let missing = found
        .into_iter()
        .filter(|(_, code)| calls(code, what) && !code.contains(with));
    missing.map(|(file, _)| file).collect()
}

/// What scrolls sideways alone.
struct Wide {
    line: ScrollHandle,
}

impl Render for Wide {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("wide")
            .size_full()
            .scroll_across()
            .track_scroll(&self.line)
            .child(div().w(px(2000.)).h(px(20.)))
    }
}

// 完了の条件 8, of the other way: a file's editor, a reply's code and tables.
#[test]
fn a_finger_moved_down_what_scrolls_sideways_does_not_move_it() {
    for touch in [true, false] {
        set_for_test(touch);
        let mut app = TestAppContext::single();
        let line = ScrollHandle::new();
        let (_, cx) = app.add_window_view({
            let line = line.clone();
            move |_, _| Wide { line }
        });
        cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        cx.run_until_parked();
        let at = point(px(WIDTH / 2.), px(HEIGHT / 2.));
        moved(cx, touch, at, UP);
        assert_eq!(line.offset().x == px(0.), touch, "{:?}", line.offset());
        moved(cx, touch, at, LEFT);
        assert!(line.offset().x < px(-60.), "{:?}", line.offset());
    }
}

// 完了の条件 8: of a list added later too.
#[test]
fn every_list_that_scrolls_down_is_kept_from_a_move_across() {
    for down in ["overflow_y_scroll(", "uniform_list("] {
        let files = without(down, "fn scroll_down");
        assert!(files.is_empty(), "`{down}` is to be `scroll_down()`: {files:?}");
    }
    let files = without("overflow_x_scroll(", "fn scroll_across");
    assert!(files.is_empty(), "it is to be `scroll_across()`: {files:?}");
    // What scrolls down of egpui's (0.3.5), which has no way to be told.
    let lists = [
        "Sidebar",
        "SheetBody",
        "Combobox",
        "PromptSuggestions",
        "PromptModelList",
        "ModelPicker",
        "CommandMenu",
        "SpotlightSearch",
        "SpringSelect",
        "AdvancedDataTable",
        "ActivityFeed",
        "NotificationBell",
        "ProductTour",
        "SchedulePlanner",
        "CodeSnippetDeck",
        "ChatConversationThread",
    ];
    for list in lists {
        let files = without(&format!("{list}::new("), "touch::across");
        assert!(files.is_empty(), "`{list}` is to hold `touch::across()`: {files:?}");
    }
    let files = without("DataTable::new(", ".wrap_rows()");
    assert!(files.is_empty(), "a table is to be as high as its rows: {files:?}");
}

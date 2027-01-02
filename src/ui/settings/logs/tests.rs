// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「ログ」, by what 4rtofl/Gasho.GPUI#1258 asks of it, in its order: a test named `cN_…` is of its condition N. How far a
//! log is read, and what is asked for, is tried without a window in `crates/core/tests/suite/logs.rs`.

use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::schedule::{day_of, start_of_day};
use gasho_gpui::trial::machines::Part;
use gasho_gpui::usage::now_ms;
use gpui::{
    Bounds, Context, Entity, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollEvent, TestAppContext, TestDispatcher,
    VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use crate::ui::anim::set_motion_reduced;
use crate::ui::detail::layer_tests::Written;
use crate::ui::parts::drawn as drawings;
use crate::ui::settings::Category;
use crate::ui::sidebar::heading::tests::connect_to;
use crate::ui::tab_stops::session_tests::{redraw, session};
use crate::ui::tests::hub_event;
use crate::ui::{Link, Live, Root, Route, Screen, ws};

/// 2027-01-02 12:04:05.678 on [`jst`].
const AT: i64 = 1_798_859_045_678;
const LOADING: &str = "読み込み中…";
const OFFLINE: &str = "つながっていないため、ログを読めません。";

/// Japan's clock.
fn jst(_: i64) -> i64 {
    9 * 3600
}

/// A gasho-daemon whose log can be read.
fn machine(id: &str, name: &str) -> Value {
    let session = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true});
    json!({"id": id, "name": name, "connected": true, "canReadLogs": true, "sessions": [session]})
}

fn without(mut of: Value, field: &str) -> Value {
    of.as_object_mut().expect("fields").remove(field);
    of
}

fn with(mut of: Value, field: &str, value: Value) -> Value {
    of[field] = value;
    of
}

/// What gasho-hub told of itself, whose log can be read.
fn server() -> Value {
    json!({"version": "1.140.0", "canReadLogs": true})
}

/// Two gasho-daemon, gasho-hub and a gasho-senju, whose logs can all be read.
fn all() -> Value {
    json!({
        "list": [machine("m1", "box"), machine("m2", "mac")],
        "server": server(),
        "senju": [{"id": "s1", "name": "desk", "connected": true, "canReadLogs": true}],
    })
}

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

/// gasho-hub tells `told`, as [`all`] has it.
fn tells(root: &mut Root, told: &Value) {
    let machines = &mut live(root).machines;
    machines.received = true;
    machines.list = serde_json::from_value(told["list"].clone()).expect("machines");
    machines.server = serde_json::from_value(told["server"].clone()).expect("a server");
    machines.senju = serde_json::from_value(told["senju"].clone()).expect("senju");
}

/// The same, as gasho-hub sends it once a connection is made.
fn snapshot(told: &Value) -> ws::Event {
    hub_event(json!({
        "type": "snapshot", "machines": told["list"], "server": told["server"], "senju": told["senju"],
    }))
}

/// The connection is another one, on which gasho-hub has told nothing yet.
fn connected_again(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        live(root).link = Link::Online;
        root.ws_event(ws::Event::Connected, cx);
        live(root).link = Link::Online;
    });
    settle(root, cx);
}

/// The window in front, whose gasho-hub told `told`; and what is asked of the logs there, in order.
fn window<'a>(
    app: &'a mut TestAppContext,
    told: &Value,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    cx.update(|_, cx| set_motion_reduced(cx, true));
    let sent = root.update(cx, |root, cx| {
        root.window_active = true;
        tells(root, told);
        root.sync_forms(cx);
        root.logs.update(cx, |view, _| view.clock = jst);
        connect_to(root, vec!["log.get"], cx)
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    settle(&root, cx);
    (root, cx, sent)
}

/// [`window`]'s app, writing down the words it draws.
fn written_app(written: &Arc<Written>) -> TestAppContext {
    TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone())
}

/// The window drawn until what opens is in its place, in less time than words typed wait for.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(50));
        redraw(root, cx);
    }
}

/// The window left to itself for `seconds`: nothing else has it drawn.
fn wait(cx: &mut VisualTestContext, seconds: u64) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
}

/// Writes down the words in the window now, and no others, laid out again in another size as 「モニタ」's tests have it.
fn write_down(written: &Written, root: &Entity<Root>, cx: &mut VisualTestContext) {
    let size = cx.update(|window, _| window.rem_size());
    written.clear();
    for size in [size + px(1.), size] {
        cx.update(|window, _| {
            window.set_rem_size(size);
            window.refresh();
        });
        redraw(root, cx);
    }
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

/// The texts of the lines drawn from the first on. [`write_down`] does not tell of them, nor of a command: what has a size
/// of its own is not laid out again with the window's.
fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    let read: Vec<String> = root.read_with(cx, |root, cx| {
        let lines = root.logs.read(cx).reading.lines();
        lines.iter().map(|line| line.text.clone()).collect()
    });
    (read.into_iter().enumerate())
        .map_while(|(i, text)| drawn(cx, &format!("logs-line-{i}")).map(|_| text))
        .collect()
}

#[track_caller]
fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    drawn(cx, selector).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

#[track_caller]
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let center = at(cx, selector).center();
    cx.simulate_click(center, Modifiers::none());
    settle(root, cx);
}

/// Picks the option `i` of the field `id`.
#[track_caller]
fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str, i: usize) {
    press(root, cx, &format!("{id}-field"));
    let option = at(cx, &format!("{id}-option-{i}"));
    let list = at(cx, &format!("{id}-list"));
    assert!(list.contains(&option.center()), "the option {i} of {id} is in view");
    press(root, cx, &format!("{id}-option-{i}"));
}

/// 「ログ」 opened from the screen.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.go(Route::Settings, cx));
    settle(root, cx);
    press(root, cx, "settings-category:ログ");
}

/// The line `n`, the older the more.
fn line(n: i64) -> Value {
    json!({"at": AT - n * 1000, "level": "info", "source": "hub", "text": format!("line {n}.")})
}

fn lines(of: Range<i64>) -> Value {
    of.map(line).collect()
}

/// gasho-hub's answer to `asked`, drawn: nothing else has the window drawn.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, asked: &Value, page: &Value) {
    let mut message = json!({"type": "log.page", "requestId": asked["requestId"], "lines": []});
    let given = page.as_object().expect("fields").clone();
    message.as_object_mut().expect("fields").extend(given);
    root.update(cx, |root, cx| root.ws_event(hub_event(message), cx));
    cx.run_until_parked();
}

/// What was asked, without the id it is answered by.
fn without_id(asked: &Value) -> Value {
    without(asked.clone(), "requestId")
}

fn asks_daemon(id: &str) -> Value {
    json!({"type": "log.get", "target": "daemon", "machine": id, "limit": 200})
}

/// The lines scrolled `by`, as by the wheel.
fn scroll(root: &Entity<Root>, cx: &mut VisualTestContext, by: f32) {
    let position = at(cx, "logs-lines").center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-by))),
        ..Default::default()
    });
    redraw(root, cx);
}

/// Scrolled down until `selector` is drawn.
fn scroll_to(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    for _ in 0..200 {
        if drawn(cx, selector).is_some() {
            return;
        }
        scroll(root, cx, 150.);
    }
    panic!("{selector} did not come into view");
}

/// What a screen reader is told of what is drawn: the role and the name of each.
fn read_aloud(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: Value = serde_json::from_str(&tree.expect("a tree")).expect("JSON");
    let text = |of: &Value| of.as_str().unwrap_or_default().to_owned();
    (tree["nodes"].as_object().expect("nodes").values())
        .map(|node| (text(&node["aria"]["role"]), text(&node["aria"]["label"])))
        .collect()
}

#[test]
fn c1_the_log_of_the_one_picked_comes_the_newest_line_first() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    root.update(cx, |root, cx| root.go(Route::Settings, cx));
    settle(&root, cx);
    let [devices, logs, monitor] =
        ["端末", "ログ", "モニタ"].map(|name| at(cx, &format!("settings-category:{name}")).top());
    assert!(devices < logs && logs < monitor);
    assert_eq!(sent(), None, "nothing is asked for until it is opened");

    press(&root, cx, "settings-category:ログ");
    let asked = sent().expect("the log of the first");
    assert_eq!(without_id(&asked), asks_daemon("m1"));
    write_down(&written, &root, cx);
    assert!(written.drew("box・Daemon") && written.drew(LOADING));

    answer(&root, cx, &asked, &json!({"lines": lines(0..3)}));
    assert!(
        written.drew("2027-01-02 12:04:05.678 info hub: line 0."),
        "{:?}",
        written.lines()
    );
    let tops: Vec<_> = (0..3).map(|i| at(cx, &format!("logs-line-{i}")).top()).collect();
    assert!(tops.is_sorted(), "{tops:?}");
    write_down(&written, &root, cx);
    assert!(written.drew("これより古いログはありません。") && !written.drew(LOADING));
    assert_eq!(sent(), None, "it is not read again by itself");

    // The others, each asked for what it is.
    for (i, name, asks) in [
        (
            2,
            "中継サーバー",
            json!({"type": "log.get", "target": "hub", "limit": 200}),
        ),
        (
            3,
            "desk・Senju",
            json!({"type": "log.get", "target": "senju", "device": "s1", "limit": 200}),
        ),
        (1, "mac・Daemon", asks_daemon("m2")),
    ] {
        pick(&root, cx, "logs-source", i);
        assert_eq!(without_id(&sent().expect(name)), asks);
        write_down(&written, &root, cx);
        assert!(written.drew(name) && shown(&root, cx).is_empty(), "{name}");
    }
}

#[test]
fn c1_it_is_read_anew_as_it_is_asked_to_be() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..3), "cursor": "a"}));
    assert!(sent().is_some(), "older ones, whose end is in view");
    press(&root, cx, "logs-refresh");
    let asked = sent().expect("asked again");
    assert_eq!(without_id(&asked), asks_daemon("m1"), "from the newest");
    answer(&root, cx, &asked, &json!({"lines": lines(7..8)}));
    assert!(written.drew("2027-01-02 12:03:58.678 info hub: line 7."));
    assert_eq!(shown(&root, cx), ["line 7."]);
}

#[gpui::test]
fn c2_older_lines_are_read_as_the_last_comes_near_and_what_is_read_stays_in_its_place(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..200), "cursor": "day-2"}));
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_some());
    assert!(
        drawn(cx, "logs-line-100").is_none(),
        "those alone that are in view are drawn"
    );
    assert_eq!(sent(), None, "older ones are not asked for yet");

    scroll_to(&root, cx, "logs-line-195");
    let asked = sent().expect("older ones");
    assert_eq!(without_id(&asked), with(asks_daemon("m1"), "cursor", json!("day-2")));
    assert_eq!(sent(), None, "once");
    assert!(drawn(cx, "logs-line-0").is_none());

    // Those of the day before, out of a file compressed: the line read does not move.
    let (read, place) = (195, at(cx, "logs-line-195"));
    answer(
        &root,
        cx,
        &asked,
        &json!({"lines": lines(86_400..86_600), "cursor": "day-1"}),
    );
    settle(&root, cx);
    assert_eq!(at(cx, &format!("logs-line-{read}")), place);
    scroll_to(&root, cx, "logs-line-210");
    assert_eq!(sent(), None, "until the end comes near again");
    let text = root.read_with(cx, |root, cx| {
        let view = root.logs.read(cx);
        super::written(&view.reading.lines()[200], view.clock).0
    });
    assert_eq!(text, "2027-01-01 12:04:05.678 info hub: line 86400.");

    scroll_to(&root, cx, "logs-line-395");
    let asked = sent().expect("still older ones");
    answer(&root, cx, &asked, &json!({"lines": lines(90_000..90_001)}));
    scroll_to(&root, cx, "logs-state");
    for _ in 0..10 {
        scroll(&root, cx, 150.);
    }
    assert!(drawn(cx, "logs-line-400").is_some());
    assert_eq!(sent(), None, "there is nothing older");
}

/// Most of the lines are never laid out: the bar goes by about how high they are.
#[gpui::test]
fn c2_the_scrollbar_is_of_all_the_lines_read(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..200), "cursor": "a"}));
    let high = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            let list = &root.logs.read(cx).list;
            f32::from(list.max_offset_for_scrollbar().y + list.viewport_bounds().size.height)
        })
    };
    let of = |lines: f32| lines * 22.0..lines * 22.0 + 200.;
    settle(&root, cx);
    assert!(of(200.).contains(&high(cx)), "{}", high(cx));
    // In another width, each is laid out anew.
    cx.simulate_resize(size(px(900.), px(900.)));
    settle(&root, cx);
    assert!(of(200.).contains(&high(cx)), "{}", high(cx));

    // At the bar's end the last of them is in view, and the bar is longer once there are more.
    root.update(cx, |root, cx| {
        root.logs.update(cx, |view, cx| {
            let end = view.list.max_offset_for_scrollbar().y;
            view.list.set_offset_from_scrollbar(point(px(0.), -end));
            cx.notify();
        });
    });
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-199").is_some());
    let asked = sent().expect("older ones");
    answer(&root, cx, &asked, &json!({"lines": lines(200..400)}));
    settle(&root, cx);
    assert!(of(400.).contains(&high(cx)), "{}", high(cx));
}

#[test]
fn c2_pages_with_no_line_are_gone_past_eight_times_and_then_it_asks_whether_to_go_on() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    for i in 0..9 {
        let asked = sent().unwrap_or_else(|| panic!("the page {i}"));
        answer(&root, cx, &asked, &json!({"cursor": format!("c{i}")}));
    }
    settle(&root, cx);
    assert_eq!(sent(), None, "it stops there");
    write_down(&written, &root, cx);
    assert!(written.drew("ここまでには、当てはまる行がありません。") && !written.drew(LOADING));
    press(&root, cx, "logs-on");
    let asked = sent().expect("it goes on from there");
    assert_eq!(asked["cursor"], json!("c8"));
    answer(&root, cx, &asked, &json!({"lines": lines(0..1)}));
    assert!(drawn(cx, "logs-line-0").is_some() && drawn(cx, "logs-on").is_none());
}

#[gpui::test]
fn c3_what_is_shown_is_picked_by_level_words_and_days(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    sent().expect("the whole");

    pick(&root, cx, "logs-level", 2);
    let warn = with(asks_daemon("m1"), "level", json!("warn"));
    assert_eq!(without_id(&sent().expect("asked")), warn);

    press(&root, cx, "logs-search-place");
    cx.simulate_input("relay ");
    cx.run_until_parked();
    assert_eq!(sent(), None, "not at each letter");
    wait(cx, 1);
    let words = with(warn, "text", json!("relay"));
    assert_eq!(without_id(&sent().expect("asked")), words);
    cx.simulate_input("x");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(sent().expect("at once by Enter")["text"], json!("relay x"));
    wait(cx, 1);
    assert_eq!(sent(), None, "and not once more");

    // Esc clears the words, and then leaves the field, before it closes the settings.
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    let asked = sent().expect("asked");
    assert_eq!(asked.get("text"), None);
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    assert!(drawn(cx, "logs-lines").is_some());

    let today = day_of(now_ms() as i64, jst);
    pick(&root, cx, "logs-since", 3);
    let asked = sent().expect("asked");
    assert_eq!(asked["since"], json!(start_of_day(today - 2, jst)));
    assert_eq!(asked.get("until"), None);
    pick(&root, cx, "logs-until", 2);
    let asked = sent().expect("asked");
    assert_eq!(
        (&asked["since"], &asked["until"]),
        (&json!(start_of_day(today - 2, jst)), &json!(start_of_day(today, jst))),
        "to the end of yesterday"
    );
    assert_eq!(asked["level"], json!("warn"), "with the others as they are");
}

#[test]
fn c3_an_answer_to_what_was_asked_before_is_passed_over() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let first = sent().expect("asked");

    // Right after the filter is changed, and right after another is picked.
    pick(&root, cx, "logs-level", 3);
    let second = sent().expect("asked");
    answer(&root, cx, &first, &json!({"lines": lines(0..3)}));
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_none());
    pick(&root, cx, "logs-source", 1);
    let third = sent().expect("asked");
    answer(&root, cx, &second, &json!({"lines": lines(3..6)}));
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_none());
    write_down(&written, &root, cx);
    assert!(written.drew(LOADING));

    answer(&root, cx, &third, &json!({"lines": lines(6..7)}));
    answer(&root, cx, &second, &json!({"lines": lines(3..6)}));
    settle(&root, cx);
    assert_eq!(shown(&root, cx), ["line 6."]);
}

#[test]
fn c3_where_no_line_is_found_it_says_so() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({}));
    write_down(&written, &root, cx);
    assert!(written.drew("ログはまだありません。"));
    pick(&root, cx, "logs-level", 3);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"skipped": 2}));
    write_down(&written, &root, cx);
    assert!(written.drew("当てはまる行はありません。") && written.drew("読めなかった行：2"));
}

#[test]
fn c4_the_lines_shown_are_written_in_a_file_as_the_command_prints_them() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    press(&root, cx, "logs-export");
    assert!(!cx.did_prompt_for_new_path(), "there is nothing to write yet");

    let warn = json!({"at": AT - 5000, "level": "warn", "text": "two\nlines"});
    answer(&root, cx, &asked, &json!({"lines": [line(0), warn], "cursor": "a"}));
    settle(&root, cx);
    let folder = std::env::temp_dir().join(format!("gasho-gpui-logs-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let file = folder.join("picked.log");
    press(&root, cx, "logs-export");
    assert!(cx.did_prompt_for_new_path());
    let to = file.clone();
    cx.simulate_new_path_selection(move |_| Some(to));
    settle(&root, cx);
    assert_eq!(
        std::fs::read_to_string(&file).expect("written"),
        "2027-01-02 12:04:00.678 warn two\n    lines\n2027-01-02 12:04:05.678 info hub: line 0.\n"
    );
    write_down(&written, &root, cx);
    assert!(written.says("保存しました: "));

    // Where it cannot be written, it says so; where no place is picked, it says nothing.
    press(&root, cx, "logs-export");
    let to = folder.join("none/picked.log");
    cx.simulate_new_path_selection(move |_| Some(to));
    settle(&root, cx);
    write_down(&written, &root, cx);
    assert!(written.says("保存できませんでした: "));
    press(&root, cx, "logs-refresh");
    answer(&root, cx, &sent_last(&sent), &json!({"lines": lines(0..1)}));
    settle(&root, cx);
    press(&root, cx, "logs-export");
    cx.simulate_new_path_selection(|_| None);
    settle(&root, cx);
    assert!(drawn(cx, "logs-said").is_none());
    std::fs::remove_dir_all(&folder).expect("removed");
}

/// Written to its end all the same, it is not said of the one shown by then.
#[gpui::test]
fn c4_what_came_of_writing_the_lines_is_not_said_of_another_log(app: &mut TestAppContext) {
    type Change = fn(&Entity<Root>, &mut VisualTestContext);
    let changes: [(&str, Change); 3] = [
        ("another picked", |root, cx| pick(root, cx, "logs-source", 1)),
        ("another level", |root, cx| pick(root, cx, "logs-level", 2)),
        ("read anew", |root, cx| press(root, cx, "logs-refresh")),
    ];
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let folder = std::env::temp_dir().join(format!("gasho-gpui-logs-of-another-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    for (i, (name, change)) in changes.into_iter().enumerate() {
        answer(&root, cx, &sent_last(&sent), &json!({"lines": lines(0..1)}));
        settle(&root, cx);
        press(&root, cx, "logs-export");
        assert!(cx.did_prompt_for_new_path(), "{name}");
        change(&root, cx);
        let file = folder.join(format!("{i}.log"));
        let to = file.clone();
        cx.simulate_new_path_selection(move |_| Some(to));
        settle(&root, cx);
        assert_eq!(
            std::fs::read_to_string(&file).expect(name),
            "2027-01-02 12:04:05.678 info hub: line 0.\n"
        );
        assert!(drawn(cx, "logs-said").is_none(), "{name}");
    }
    std::fs::remove_dir_all(&folder).expect("removed");
}

/// The last of what was asked until now.
#[track_caller]
fn sent_last(sent: &impl Fn() -> Option<Value>) -> Value {
    std::iter::from_fn(sent).last().expect("asked")
}

#[test]
fn c5_an_older_one_is_asked_for_nothing_and_it_says_to_update_it() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let told = json!({
        "list": [without(machine("m1", "box"), "canReadLogs")],
        "server": without(server(), "canReadLogs"),
        "senju": [{"id": "s1", "name": "desk", "connected": true}],
    });
    let (root, cx, sent) = window(&mut app, &told);
    open(&root, cx);
    for (i, says) in [
        (0, "次を更新すると読めます：gasho-daemon、中継サーバー"),
        (1, "次を更新すると読めます：中継サーバー"),
        (2, "次を更新すると読めます：gasho-senju、中継サーバー"),
    ] {
        if i > 0 {
            pick(&root, cx, "logs-source", i);
        }
        write_down(&written, &root, cx);
        assert!(written.drew(says) && !written.drew(LOADING), "{says}");
    }
    pick(&root, cx, "logs-level", 1);
    press(&root, cx, "logs-refresh");
    wait(cx, 30);
    assert_eq!(sent(), None);

    // Updated while it is shown, it is asked.
    root.update(cx, |root, _| tells(root, &all()));
    settle(&root, cx);
    assert!(sent().is_some());
}

#[test]
fn c6_one_that_is_not_connected_can_be_picked_and_it_says_so() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let gone = with(without(machine("m2", "mac"), "canReadLogs"), "connected", json!(false));
    let away = with(all(), "list", json!([gone, machine("m1", "box")]));
    let (root, cx, sent) = window(&mut app, &away);
    open(&root, cx);
    let asked = sent().expect("the first that can be read");
    assert_eq!(without_id(&asked), asks_daemon("m1"));
    pick(&root, cx, "logs-source", 0);
    write_down(&written, &root, cx);
    assert!(written.drew(OFFLINE) && !written.drew(LOADING));
    assert_eq!(at(cx, "logs-state").left(), at(cx, "logs-search-place").left());
    assert!(!written.says("更新すると読めます"), "it is not said to be older");
    assert!(drawn(cx, "logs-command").is_none());
    assert_eq!(sent(), None);

    // Connected while it is shown, it is asked; gone before it answers, it is asked again once it is back.
    for _ in 0..2 {
        root.update(cx, |root, _| tells(root, &all()));
        settle(&root, cx);
        assert_eq!(without_id(&sent().expect("asked")), asks_daemon("m2"));
        root.update(cx, |root, _| tells(root, &away));
        settle(&root, cx);
        write_down(&written, &root, cx);
        assert!(written.drew(OFFLINE));
    }
}

#[test]
fn c6_what_was_asked_for_as_the_connection_went_is_asked_for_again_with_what_was_read_kept() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let first = sent().expect("asked");
    answer(&root, cx, &first, &json!({"lines": lines(0..3), "cursor": "a"}));
    settle(&root, cx);
    let older = sent().expect("older ones");
    assert_eq!(older["cursor"], json!("a"));

    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
        live(root).link = Link::Reconnecting;
    });
    settle(&root, cx);
    write_down(&written, &root, cx);
    assert!(written.drew(OFFLINE));
    assert_eq!(shown(&root, cx), ["line 0.", "line 1.", "line 2."]);
    while sent().is_some() {}
    answer(&root, cx, &older, &json!({"lines": lines(50..53)}));
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-3").is_none(), "what comes late of the one before");

    // Whether it can still be read is not known until gasho-hub tells who is there now.
    connected_again(&root, cx);
    wait(cx, 3);
    settle(&root, cx);
    assert_eq!(sent(), None, "before the snapshot");
    write_down(&written, &root, cx);
    assert!(written.drew(OFFLINE) && !written.drew(LOADING));

    root.update(cx, |root, cx| root.ws_event(snapshot(&all()), cx));
    settle(&root, cx);
    let again = sent().expect("asked again");
    assert_eq!(again["cursor"], json!("a"), "from where it was");
    assert_ne!(again["requestId"], older["requestId"]);
    assert_eq!(sent(), None, "once");
    answer(&root, cx, &again, &json!({"lines": lines(3..5)}));
    assert!(drawn(cx, "logs-line-4").is_some());
}

/// As where gasho-daemon or gasho-hub was put back to an older version while it was not connected.
#[test]
fn c6_one_that_is_older_once_it_is_connected_again_is_asked_for_nothing() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..3), "cursor": "a"}));
    settle(&root, cx);
    sent().expect("older ones");
    for older in [
        with(
            all(),
            "list",
            json!([without(machine("m1", "box"), "canReadLogs"), machine("m2", "mac")]),
        ),
        with(
            with(all(), "server", without(server(), "canReadLogs")),
            "list",
            json!([without(machine("m1", "box"), "canReadLogs")]),
        ),
    ] {
        connected_again(&root, cx);
        root.update(cx, |root, cx| root.ws_event(snapshot(&older), cx));
        settle(&root, cx);
        wait(cx, 3);
        assert_eq!(sent(), None, "{older}");
        write_down(&written, &root, cx);
        assert!(
            written.drew("次を更新すると読めます：gasho-daemon、中継サーバー"),
            "{:?}",
            written.lines()
        );
    }
}

#[test]
fn c6_while_the_gasho_server_is_not_connected_its_command_is_told() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, _) = window(&mut app, &all());
    root.update(cx, |root, cx| {
        root.go(Route::Settings, cx);
        root.open_logs(Part::Hub, cx);
        live(root).link = Link::Reconnecting;
    });
    settle(&root, cx);
    assert!(written.drew(OFFLINE) && written.drew("gasho-hub logs"));

    // One known to be older does not have the command; nothing may be known of it, too.
    for (server, told) in [(without(server(), "canReadLogs"), false), (Value::Null, true)] {
        let told_of = with(all(), "server", server);
        root.update(cx, |root, _| tells(root, &told_of));
        settle(&root, cx);
        write_down(&written, &root, cx);
        assert!(written.drew(OFFLINE));
        assert_eq!(drawn(cx, "logs-command").is_some(), told, "{told_of}");
    }
    root.update(cx, |root, _| live(root).link = Link::Online);
    settle(&root, cx);
    assert!(drawn(cx, "logs-command").is_none());
}

#[test]
fn c6_where_no_answer_comes_or_it_is_refused_it_says_why_and_can_be_tried_again() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let (root, cx, sent) = window(&mut app, &all());
    open(&root, cx);
    let late = sent().expect("asked");
    written.clear();
    wait(cx, 21);
    assert!(
        written.drew("答えが返ってきませんでした。"),
        "with nothing else to draw it"
    );
    answer(&root, cx, &late, &json!({"lines": lines(0..3)}));
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_none(), "what comes after that");

    for (reason, says) in [
        ("timeout", "答えが返ってきませんでした。"),
        ("offline", OFFLINE),
        ("unsupported", "次を更新すると読めます：gasho-daemon、中継サーバー"),
        ("off", "ログを残さない設定になっています。"),
        ("unreadable", "ログを読めませんでした。"),
        ("invalid", "ログを読めませんでした。"),
        ("one of a newer gasho-hub", "ログを読めませんでした。"),
    ] {
        press(&root, cx, "logs-on");
        let asked = sent().expect(reason);
        answer(&root, cx, &asked, &json!({"error": "a sentence", "reason": reason}));
        write_down(&written, &root, cx);
        assert!(written.drew(says), "{reason}: {:?}", written.lines());
        assert_eq!(sent(), None, "{reason}: not by itself");
    }
    press(&root, cx, "logs-on");
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..1)}));
    assert!(drawn(cx, "logs-line-0").is_some());
}

#[gpui::test]
fn c6_what_could_not_be_sent_is_sent_once_it_can_be(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    let held = root.update(cx, |root, _| live(root).ws.take());
    open(&root, cx);
    wait(cx, 3);
    root.update(cx, |root, _| live(root).ws = held);
    wait(cx, 1);
    assert_eq!(without_id(&sent().expect("asked")), asks_daemon("m1"));
    wait(cx, 3);
    assert_eq!(sent(), None, "once");
}

#[gpui::test]
fn what_comes_once_it_is_closed_is_passed_over_and_it_is_read_anew_as_it_is_opened(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let late = sent().expect("asked");
    root.update(cx, |root, cx| root.close_settings(cx));
    settle(&root, cx);
    answer(&root, cx, &late, &json!({"lines": lines(0..3), "cursor": "a"}));
    settle(&root, cx);
    assert_eq!(sent(), None);
    root.read_with(cx, |root, cx| assert!(root.logs.read(cx).reading.lines().is_empty()));

    open(&root, cx);
    let asked = sent().expect("asked anew");
    answer(&root, cx, &late, &json!({"lines": lines(0..3)}));
    settle(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_none());
    answer(&root, cx, &asked, &json!({"lines": lines(0..3)}));
    assert!(drawn(cx, "logs-line-0").is_some());
}

/// By each way there is to leave it, and back with nothing drawn between.
#[gpui::test]
fn what_was_asked_for_is_let_go_of_as_it_is_left(app: &mut TestAppContext) {
    type Leave = fn(&mut Root, &mut Context<Root>);
    let ways: [(&str, Leave); 5] = [
        ("closed", |root, cx| root.close_settings(cx)),
        ("another category", |root, cx| {
            root.pick_settings_category(Category::Display, cx);
        }),
        ("the list", |root, cx| root.settings_list(cx)),
        ("the machines", |root, cx| root.show_machines(cx)),
        ("opened at their start", |root, cx| root.go(Route::Settings, cx)),
    ];
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let mut late = sent().expect("asked");
    for (way, leave) in ways {
        root.update(cx, |root, cx| {
            leave(root, cx);
            if !root.settings_modal_open() {
                root.go(Route::Settings, cx);
            }
            root.pick_settings_category(Category::Logs, cx);
        });
        settle(&root, cx);
        let asked = sent().unwrap_or_else(|| panic!("{way}: asked anew"));
        assert_eq!(sent(), None, "{way}: once");
        answer(&root, cx, &late, &json!({"lines": lines(0..3)}));
        settle(&root, cx);
        assert!(drawn(cx, "logs-line-0").is_none(), "{way}");
        late = asked;
    }
    answer(&root, cx, &late, &json!({"lines": lines(0..3)}));
    assert!(drawn(cx, "logs-line-0").is_some());
}

#[test]
fn c7_the_note_that_says_to_see_the_log_opens_it() {
    let written = Arc::new(Written::default());
    let mut app = written_app(&written);
    let stuck = json!({"canUpdate": true, "progress":
        {"version": "1.141.0", "step": "restart", "at": now_ms() - 180_000.}});
    let gone = with(
        with(machine("m1", "box"), "connected", json!(false)),
        "update",
        stuck.clone(),
    );
    let told = with(all(), "list", json!([machine("m2", "mac"), gone]));
    let (root, cx, _) = window(&mut app, &told);
    let see = |root: &Entity<Root>, cx: &mut VisualTestContext, part: Part| {
        root.update(cx, |root, cx| {
            root.go(Route::Settings, cx);
            root.pick_settings_category(Category::Devices, cx);
            root.open_machine(Some(part.clone()), cx);
        });
        settle(root, cx);
        press(root, cx, "machine-see-log");
        root.read_with(cx, |root, cx| {
            assert_eq!(root.settings_page(cx).category(), Some(Category::Logs));
            assert_eq!(root.logs.read(cx).part, Some(part));
        });
    };
    see(&root, cx, Part::Daemon("m1".into()));
    write_down(&written, &root, cx);
    assert!(written.drew("box・Daemon") && written.drew(OFFLINE));

    // gasho-hub's, which cannot be read either.
    root.update(cx, |root, _| {
        tells(root, &with(told.clone(), "server", with(server(), "update", stuck)));
        live(root).link = Link::Reconnecting;
    });
    see(&root, cx, Part::Hub);
    write_down(&written, &root, cx);
    assert!(written.drew("中継サーバー") && drawn(cx, "logs-command").is_some());

    // Where nothing says to see it, there is no button.
    root.update(cx, |root, cx| {
        tells(root, &all());
        live(root).link = Link::Online;
        root.pick_settings_category(Category::Devices, cx);
        root.open_machine(Some(Part::Daemon("m1".into())), cx);
    });
    settle(&root, cx);
    assert!(drawn(cx, "machine-see-log").is_none());
}

#[gpui::test]
fn c8_the_controls_and_the_lines_lie_apart_in_a_wide_and_a_narrow_window(app: &mut TestAppContext) {
    const PARTS: [&str; 8] = [
        "settings-title-logs",
        "logs-source-field",
        "logs-refresh",
        "logs-export",
        "logs-search-place",
        "logs-level-field",
        "logs-since-field",
        "logs-until-field",
    ];
    let long = "a-machine-with-a-name-far-longer-than-there-is-room-for";
    let (root, cx, sent) = window(app, &with(all(), "list", json!([machine("m1", long)])));
    open(&root, cx);
    let asked = sent().expect("asked");
    let wide = json!({"at": AT, "level": "error", "text": "word ".repeat(40)});
    let solid = json!({"at": AT, "level": "warn", "text": "x".repeat(150)});
    answer(
        &root,
        cx,
        &asked,
        &json!({"lines": [wide, solid, line(2)], "skipped": 3}),
    );
    for width in [1280., 900., 320.] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        let window = Bounds::new(point(px(0.), px(0.)), size(px(width), px(900.)));
        let lines = at(cx, "logs-lines");
        let parts: Vec<_> = PARTS
            .into_iter()
            .chain(["logs-skipped"])
            .map(|part| (part, at(cx, part)))
            .collect();
        for (i, (part, bounds)) in parts.iter().enumerate() {
            assert!(
                bounds.left() >= window.left() && bounds.right() <= window.right(),
                "{width}: {part} {bounds:?}"
            );
            assert!(bounds.bottom() <= lines.top(), "{width}: {part} over the lines");
            for (other, others) in &parts[i + 1..] {
                assert!(!bounds.intersects(others), "{width}: {part} and {other}");
            }
        }
        assert!(lines.size.height > px(300.), "{width}: {lines:?}");
        let rows: Vec<_> = (0..3).map(|i| at(cx, &format!("logs-line-{i}"))).collect();
        for row in &rows {
            assert!(
                row.left() >= lines.left() && row.right() <= lines.right(),
                "{width}: {row:?}"
            );
        }
        assert!(
            rows[0].bottom() <= rows[1].top() && rows[1].bottom() <= rows[2].top(),
            "{width}: {rows:?}"
        );
        assert!(
            rows[1].size.height > rows[2].size.height,
            "{width}: a long word is on lines of its own"
        );
    }
}

#[gpui::test]
fn a_page_draws_neither_the_window_s_state_nor_the_settings_nor_the_conversation(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    let window_s = root.entity_id();
    let (rest, logs) = root.read_with(cx, |root, _| {
        let rest = [
            root.conversation_shown(),
            root.settings.entity_id(),
            root.sidebar_view.entity_id(),
            root.composer.entity_id(),
            root.tabs_view.entity_id(),
            root.dock.entity_id(),
            root.monitor.entity_id(),
            window_s,
        ];
        (rest, root.logs.entity_id())
    });
    let times = || rest.map(drawings::times);
    let (before, logs_before) = (times(), drawings::times(logs));
    answer(&root, cx, &asked, &json!({"lines": lines(0..3), "cursor": "a"}));
    let asked = sent().expect("older ones");
    answer(&root, cx, &asked, &json!({"lines": lines(3..200), "cursor": "b"}));
    assert_eq!(times(), before, "the rest of the window");
    assert!(drawings::times(logs) > logs_before);
    assert!(drawn(cx, "logs-line-3").is_some());

    // A page that is not waited for draws nothing at all.
    cx.run_until_parked();
    let logs_before = drawings::times(logs);
    answer(&root, cx, &asked, &json!({"lines": lines(0..3)}));
    assert_eq!((times(), drawings::times(logs)), (before, logs_before));
}

#[gpui::test]
fn the_lines_are_picked_with_the_mouse_and_copied(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..200)}));
    settle(&root, cx);
    let copied = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("ctrl-c");
        cx.run_until_parked();
        cx.read_from_clipboard().and_then(|item| item.text())
    };
    let (from, to) = (at(cx, "logs-line-0"), at(cx, "logs-line-1"));
    let (from, to) = (
        point(from.left() + px(1.), from.center().y),
        point(to.right() - px(1.), to.center().y),
    );
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    redraw(&root, cx);
    let both = "2027-01-02 12:04:05.678 info hub: line 0.\n2027-01-02 12:04:04.678 info hub: line 1.";
    assert_eq!(copied(cx).as_deref(), Some(both));

    // Scrolled away since, it is copied all the same.
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("another".into())));
    scroll_to(&root, cx, "logs-line-60");
    assert_eq!(copied(cx).as_deref(), Some(both));
}

#[gpui::test]
fn the_keys_scroll_the_lines_and_a_screen_reader_is_told_them_and_the_controls(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, &all());
    cx.simulate_accessibility_activation();
    open(&root, cx);
    let asked = sent().expect("asked");
    answer(&root, cx, &asked, &json!({"lines": lines(0..200)}));
    settle(&root, cx);
    let lines = root.read_with(cx, |root, cx| root.settings_page(cx).stops.get("logs-lines", cx));
    cx.update(|window, cx| window.focus(&lines, cx));
    redraw(&root, cx);
    cx.simulate_keystrokes("pagedown");
    redraw(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_none());
    cx.simulate_keystrokes("end");
    redraw(&root, cx);
    assert!(drawn(cx, "logs-line-199").is_some());
    cx.simulate_keystrokes("home");
    redraw(&root, cx);
    assert!(drawn(cx, "logs-line-0").is_some());

    let heard = read_aloud(cx);
    for (role, name) in [
        ("ComboBox", "ログを読む相手"),
        ("ComboBox", "レベル"),
        ("ComboBox", "はじめの日"),
        ("ComboBox", "終わりの日"),
        ("SearchInput", "語で絞り込む"),
        ("Button", "新しくする"),
        ("Button", "書き出す"),
        ("List", "ログ"),
        ("ListItem", "2027-01-02 12:04:05.678 info hub: line 0."),
    ] {
        assert!(heard.contains(&(role.into(), name.into())), "{role} {name}: {heard:?}");
    }
}

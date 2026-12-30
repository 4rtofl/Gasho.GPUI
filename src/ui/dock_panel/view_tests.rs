// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The panel beside the conversation as a view of its own (4rtofl/Gasho.Epic#1884), also in the conversation's place:
//! what is done in it draws neither the rest of the window's state nor the conversation again, and it keeps where it is
//! scrolled to, its focus and what is written in it.

use gasho_gpui::terminal_controller::Folder;
use gpui::{
    Bounds, Entity, EntityId, Focusable, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, point, size,
};
use serde_json::{Value, json};

use super::super::builtin_plugins::TERMINAL_TEST;
use super::super::input::TextInput;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::{hub_event, root_for_test};
use super::*;

/// Wide, the panel is beside the conversation; narrow, in its place.
const WIDTHS: [f32; 2] = [1400., 700.];

/// The session s1 on m1, `width` wide.
fn window(app: &mut TestAppContext, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| super::super::anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        live(&mut root).machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        }]))
        .expect("a working server");
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(width), px(900.)));
    cx.run_until_parked();
    (root, cx)
}

fn live(root: &mut Root) -> &mut super::super::Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

fn told(root: &Entity<Root>, cx: &mut VisualTestContext, message: Value) {
    root.update(cx, |root, cx| root.answered_for_test(hub_event(message), cx));
    cx.run_until_parked();
}

/// The file at `path` open in the panel, read as `body`.
fn read(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, body: Value) {
    root.update(cx, |root, cx| root.open_file(path.into(), cx));
    let mut file = json!({"path": path, "size": 1, "mtime": 0, "writable": true, "hash": "h1"});
    let fields = file.as_object_mut().expect("a file");
    fields.extend(body.as_object().expect("its body").clone());
    told(
        root,
        cx,
        json!({"type": "file", "machine": "m1", "sessionId": "s1", "path": path, "file": file}),
    );
    settle(root, cx);
}

/// The folder src open in the panel, with 80 files.
fn list(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.open_folder("src".into(), cx));
    let entries: Vec<Value> = (0..80)
        .map(|i| json!({"name": format!("{i:02}.rs"), "kind": "file", "size": 1}))
        .collect();
    let dir = json!({"path": "src", "entries": entries, "truncated": false});
    told(
        root,
        cx,
        json!({"type": "dir", "machine": "m1", "sessionId": "s1", "path": "src", "dir": dir}),
    );
    settle(root, cx);
}

/// The editor of the file open, with the focus.
fn edit(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    root.update(cx, |root, cx| root.edit_panel_file(cx));
    cx.run_until_parked();
    let editor = root.read_with(cx, |root, cx| root.panel_file_input(cx).expect("the editor").clone());
    cx.update(|window, cx| window.focus(&editor.focus_handle(cx), cx));
    // gpui draws the whole window again as the keyboard is used after the mouse.
    cx.simulate_keystrokes("f1");
    settle(root, cx);
    editor
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Drawn until what is measured as it is drawn is known.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        redraw(root, cx);
    }
}

fn at(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn"))
}

fn dock(root: &Entity<Root>, cx: &mut VisualTestContext) -> EntityId {
    root.read_with(cx, |root, _| root.dock.entity_id())
}

/// The panel is drawn again, and neither the window's state nor the conversation.
const PANEL_ONLY: (usize, usize, bool) = (0, 0, true);

/// How many times the window's state and the conversation were drawn again as `act` was done, and whether the panel
/// was.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize, bool) {
    let dock = dock(root, cx);
    let times = |cx: &mut VisualTestContext| {
        let conversation = root.read_with(cx, |root, _| root.parts.conversation.entity_id());
        [root.entity_id(), conversation, dock].map(drawn::times)
    };
    let before = times(cx);
    act(cx);
    cx.run_until_parked();
    let after = times(cx);
    (after[0] - before[0], after[1] - before[1], after[2] > before[2])
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>, held: Option<MouseButton>) {
    cx.simulate_mouse_move(at, held, Modifiers::none());
}

fn scroll(cx: &mut VisualTestContext, position: Point<Pixels>, by: f32) {
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
}

// 完了の条件 1.
#[gpui::test]
fn what_is_written_in_the_panel_is_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1400.);
    read(&root, cx, "notes.txt", json!({"text": "本文"}));
    let editor = edit(&root, cx);
    assert!(!root.read_with(cx, |root, cx| root.inputs.contains(&editor)
        || root.message_box(cx) == editor));
    cx.simulate_input("追記");
    cx.run_until_parked();
    assert!(editor.read_with(cx, |editor, _| editor.text().contains("追記")));
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_panel_draws_only_it(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        list(&root, cx);
        let row = at(cx, "file-facts/src/00.rs").center();
        move_to(cx, row, None);
        cx.run_until_parked();
        for id in ["file-facts/src/02.rs", "files-crumb-0"] {
            let over = at(cx, id).center();
            let drawn = drawn_by(&root, cx, |cx| move_to(cx, over, None));
            assert_eq!(drawn, PANEL_ONLY, "over {id}, {width} wide");
        }
    }
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_panel_draws_only_it_and_it_stays_scrolled(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        list(&root, cx);
        let over = at(cx, "panel-content").center();
        move_to(cx, over, None);
        cx.run_until_parked();
        let top = at(cx, "folder-list").top();
        assert_eq!(
            drawn_by(&root, cx, |cx| scroll(cx, over, -100.)),
            PANEL_ONLY,
            "{width} wide"
        );
        assert_eq!(at(cx, "folder-list").top(), top - px(100.), "{width} wide");
        settle(&root, cx);
        assert_eq!(
            at(cx, "folder-list").top(),
            top - px(100.),
            "the window's state drawn again"
        );
    }
}

// 完了の条件 2. In the conversation's place, the top bar has the panel's buttons: the first letter written draws them.
#[gpui::test]
fn typing_in_the_file_being_edited_draws_only_the_panel(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        read(&root, cx, "notes.txt", json!({"text": "本文"}));
        edit(&root, cx);
        cx.simulate_input("あ");
        cx.run_until_parked();
        for typed in ["い", "abc"] {
            let drawn = drawn_by(&root, cx, |cx| cx.simulate_input(typed));
            assert_eq!(drawn, PANEL_ONLY, "{typed}, {width} wide");
        }
    }
}

// 完了の条件 2: so does the name of a new file.
#[gpui::test]
fn typing_a_new_file_s_name_draws_only_the_panel(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        list(&root, cx);
        root.update_in(cx, |root, window, cx| root.start_panel_creation(window, cx));
        cx.simulate_keystrokes("f1");
        settle(&root, cx);
        let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("memo"));
        assert_eq!(drawn, PANEL_ONLY, "{width} wide");
        let name = root.read_with(cx, |root, cx| {
            root.panel_file_input(cx).expect("the name").read(cx).text().to_owned()
        });
        assert_eq!(name, "memo");
    }
}

// 完了の条件 2.
#[gpui::test]
fn picking_the_text_of_a_file_draws_only_the_panel(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        let text: String = (0..20).map(|i| format!("{i} 行目の長い本文\n")).collect();
        read(&root, cx, "log.txt", json!({"text": text}));
        let from = at(cx, "panel-file-text").origin + point(px(60.), px(20.));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        for lines in [2., 4.] {
            let to = from + point(px(40.), px(20. * lines));
            let drawn = drawn_by(&root, cx, |cx| move_to(cx, to, Some(MouseButton::Left)));
            assert_eq!(drawn, PANEL_ONLY, "{width} wide");
        }
        cx.simulate_mouse_up(from, MouseButton::Left, Modifiers::none());
    }
}

// 完了の条件 2.
#[gpui::test]
fn zooming_and_dragging_an_image_draws_only_the_panel(app: &mut TestAppContext) {
    /// A black PNG, 800×600.
    const IMAGE: &str = "iVBORw0KGgoAAAANSUhEUgAAAyAAAAJYAQAAAACyDb/dAAAAUUlEQVR42u3BAQ0AAADCoPdPbQ8HFAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD8G+y4AAFJyw/RAAAAAElFTkSuQmCC";

    for width in WIDTHS {
        let (root, cx) = window(app, width);
        read(
            &root,
            cx,
            "a.png",
            json!({"image": {"mime": "image/png", "data": IMAGE}}),
        );
        let over = at(cx, "panel-content").center();
        move_to(cx, over, None);
        settle(&root, cx);
        assert_eq!(
            drawn_by(&root, cx, |cx| scroll(cx, over, 900.)),
            PANEL_ONLY,
            "zoomed, {width} wide"
        );
        cx.simulate_mouse_down(over, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        let to = over + point(px(20.), px(10.));
        let drawn = drawn_by(&root, cx, |cx| move_to(cx, to, Some(MouseButton::Left)));
        assert_eq!(drawn, PANEL_ONLY, "dragged, {width} wide");
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    }
}

// 完了の条件 2.
#[gpui::test]
fn how_the_panel_shows_what_it_shows_draws_only_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1400.);
    let dir = super::super::test_hub::temp_dir("dock-view");
    let path = dir.join("gpui.json");
    std::fs::write(&path, r#"{"server":"http://127.0.0.1:7742"}"#).expect("a config");
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    let kept = || {
        gasho_gpui::config::load(&path)
            .expect("read")
            .expect("written")
            .panel_flags
    };

    read(&root, cx, "notes.txt", json!({"text": "本文"}));
    let drawn = drawn_by(&root, cx, |cx| root.update(cx, |root, cx| root.toggle_file_wrap(cx)));
    assert_eq!(drawn, PANEL_ONLY, "its lines wrapped");
    assert!(kept().files_wrap);
    root.update(cx, |root, cx| root.open_graph(None, cx));
    settle(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| {
        root.update(cx, |root, cx| root.toggle_graph_branches(cx));
    });
    assert_eq!(drawn, PANEL_ONLY, "its branches folded");
    assert!(kept().branches_folded);
    std::fs::remove_dir_all(dir).expect("the test's folder");
}

/// The terminal open in the panel, whose shell was asked for: the answer that opens it.
fn terminal(root: &Entity<Root>, cx: &mut VisualTestContext) -> Value {
    let request = root.update_in(cx, |root, window, cx| {
        root.open_terminal(TERMINAL_TEST, window, cx);
        let panel = root.dock.read(cx).terminal.clone().expect("the terminal");
        let folder = Folder {
            machine: "m1".into(),
            session_id: "s1".into(),
        };
        let asked = panel.update(cx, |panel, cx| panel.own.open(folder, cx));
        asked.expect("it waits to be opened").0
    });
    settle(root, cx);
    json!({"type": "terminal.opened", "requestId": request.as_str(), "machine": "m1", "terminal": "t1"})
}

// 完了の条件 2.
#[gpui::test]
fn what_the_shell_writes_draws_only_the_panel(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        let opened = terminal(&root, cx);
        told(&root, cx, opened);
        let output = json!({"type": "terminal.output", "terminal": "t1", "data": "$ ls"});
        let drawn = drawn_by(&root, cx, |cx| told(&root, cx, output));
        assert_eq!(drawn, PANEL_ONLY, "{width} wide");
    }
}

// 完了の条件 4: the heading of the panel in the conversation's place is in the top bar, which follows what it heads.
#[gpui::test]
fn the_button_that_ends_the_shell_comes_and_goes_with_it(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        let opened = terminal(&root, cx);
        assert!(cx.debug_bounds("terminal-end").is_none(), "{width} wide");
        told(&root, cx, opened);
        at(cx, "terminal-end");
        told(&root, cx, json!({"type": "terminal.exit", "terminal": "t1"}));
        assert!(cx.debug_bounds("terminal-end").is_none(), "ended, {width} wide");
    }
}

// 完了の条件 4: 「保存」 can be pressed once something is written, there too.
#[gpui::test]
fn what_is_written_is_saved_with_the_button_over_it(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        read(&root, cx, "notes.txt", json!({"text": "本文"}));
        let editor = edit(&root, cx);
        let sent = root.update(cx, |root, cx| {
            super::super::sidebar::heading::tests::connect(root, "file.write", cx)
        });
        settle(&root, cx);
        let save = |cx: &mut VisualTestContext| {
            let button = at(cx, "save-panel-file").center();
            cx.simulate_click(button, Modifiers::none());
            cx.run_until_parked();
        };
        save(cx);
        assert!(sent().is_none(), "nothing is written, {width} wide");
        // The press took the keys from it.
        cx.update(|window, cx| window.focus(&editor.focus_handle(cx), cx));
        cx.simulate_input("追記");
        cx.run_until_parked();
        save(cx);
        let wire = sent().unwrap_or_else(|| panic!("saved, {width} wide"));
        assert_eq!(wire["path"], "notes.txt");
        assert!(wire["content"].as_str().is_some_and(|text| text.contains("追記")));
    }
}

// 完了の条件 2.
#[gpui::test]
fn the_file_being_edited_keeps_the_focus_and_the_text_as_the_rest_is_drawn(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        read(&root, cx, "notes.txt", json!({"text": "本文"}));
        let editor = edit(&root, cx);
        cx.simulate_input("追記");
        settle(&root, cx);
        assert!(
            cx.update(|window, cx| editor.focus_handle(cx).is_focused(window)),
            "{width} wide"
        );
        assert!(editor.read_with(cx, |editor, _| editor.text().contains("追記")));
    }
}

// 完了の条件 4: widened and narrowed, the panel goes beside the conversation and in its place, on what it showed.
#[gpui::test]
fn the_panel_goes_on_beside_the_conversation_and_in_its_place(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1400.);
    read(&root, cx, "notes.txt", json!({"text": "本文"}));
    let editor = edit(&root, cx);
    cx.simulate_input("追記");
    for width in [700., 1400.] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        assert_eq!(cx.debug_bounds("dock").is_some(), width == 1400., "{width} wide");
        assert_eq!(
            cx.debug_bounds("top-bar-panel").is_some(),
            width == 700.,
            "{width} wide"
        );
        at(cx, "panel-content");
        assert!(
            cx.update(|window, cx| editor.focus_handle(cx).is_focused(window)),
            "{width} wide"
        );
    }
}

// 完了の条件 4: the drawer of the sidebar lies over the panel in the conversation's place, and keeps the wheel from it.
#[gpui::test]
fn the_sidebar_s_drawer_lies_over_the_panel_in_the_conversation_s_place(app: &mut TestAppContext) {
    let (root, cx) = window(app, 700.);
    list(&root, cx);
    let over = at(cx, "panel-content").center();
    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(&root, cx);
    let top = at(cx, "folder-list").top();
    scroll(cx, over, -100.);
    settle(&root, cx);
    assert_eq!(at(cx, "folder-list").top(), top);
}

// 完了の条件 4: Tab goes through the panel in the conversation's place after the buttons over it, down its rows.
#[gpui::test]
fn tab_goes_down_the_panel_in_the_conversation_s_place(app: &mut TestAppContext) {
    let (root, cx) = window(app, 700.);
    list(&root, cx);
    let gone: Vec<String> = cx.update(|window, cx| {
        window.blur(cx);
        (0..12)
            .map(|_| {
                window.focus_next(cx);
                root.read(cx).focus_described(window, cx)
            })
            .collect()
    });
    let first = gone.iter().position(|at| at == "files:files-crumb/");
    let first = first.unwrap_or_else(|| panic!("the panel in {gone:?}"));
    let rows = ["files:file-tree-entry/src/00.rs", "files:file-tree-entry/src/01.rs"];
    assert_eq!(gone[first + 1..first + 3], rows, "{gone:?}");
}

// 完了の条件 4: the connection lost, what is written stays; the registration ended, the panel is closed.
#[gpui::test]
fn the_panel_outlives_a_lost_connection_and_not_the_registration(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1400.);
    read(&root, cx, "notes.txt", json!({"text": "本文"}));
    let editor = edit(&root, cx);
    cx.simulate_input("追記");
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    settle(&root, cx);
    at(cx, "panel-content");
    let shown = root.read_with(cx, |root, cx| root.panel_file_input(cx).cloned());
    assert_eq!(shown.as_ref(), Some(&editor));

    root.update(cx, |root, cx| root.ws_event(gasho_gpui::ws::Event::Unauthorized, cx));
    cx.run_until_parked();
    assert!(root.read_with(cx, |root, cx| root.panel == SidePanel::None
        && root.panel_file_input(cx).is_none()));
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_typing_in_the_file_being_edited(app: &mut TestAppContext) {
    for width in WIDTHS {
        let (root, cx) = window(app, width);
        root.update(cx, |root, _| {
            live(root).machines.list[0]
                .sessions
                .extend((0..500).map(|i| gasho_gpui::state::SessionInfo {
                    session_id: format!("w{i}"),
                    cwd: format!("/worktrees/{i}"),
                    managed: true,
                    ..Default::default()
                }));
        });
        read(&root, cx, "notes.txt", json!({"text": "本文\n".repeat(100)}));
        edit(&root, cx);
        let mut times: Vec<u128> = Vec::new();
        let drawn = drawn_by(&root, cx, |cx| {
            for _ in 0..60 {
                let start = std::time::Instant::now();
                cx.simulate_input("a");
                cx.run_until_parked();
                times.push(start.elapsed().as_micros());
            }
        });
        times.sort_unstable();
        eprintln!(
            "{width} wide, a letter typed: median {} µs, 95% {} µs, draws {drawn:?}",
            times[30], times[57]
        );
    }
}

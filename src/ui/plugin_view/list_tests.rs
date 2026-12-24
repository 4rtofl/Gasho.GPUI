// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The lists of a view (rows, tables, boards) and the tab of a worktree, of revision 2, in a window
//! (4rtofl/Gasho.GPUI#851's 9, 10 and 16).

use std::cell::RefCell;
use std::rc::Rc;

use gasho_gpui::plugin_tree::{SessionRef, Target, WorktreeRef};
use gasho_gpui::plugin_views::ViewFor;
use gpui::{
    Background, Bounds, Entity, Hsla, Modifiers, MouseButton, Pixels, Quad, Rgba, TestAppContext, VisualTestContext,
    point, px, rgb,
};
use serde_json::{Value, json};

use super::super::Root;
use super::super::tab_stops::session_tests::redraw;
use super::super::theme::{EMERALD_400, MUTED_FG, RADIUS_LG, RED_400, SURFACE_RAISED};
use super::PluginView;
use super::part_tests::{click, event, part, showing, shows, text};
use super::tests::{control, draws, kept_by, opened, place, window, written};
use super::typing_tests::{button, of, wait, with};
use super::view::Said;

fn list_row(key: &str, more: Value) -> Value {
    let val = json!({"title": key, "wrap": false, "meta": [], "trailing": [], "children": [], "selected": false});
    part(key, "row", with(val, more))
}

/// A board of the columns `todo` and `done`, each with `more`, of `todo` cards and then `done` ones.
fn board((todo, done): (usize, usize), columns: [Value; 2], more: Value) -> Value {
    let [first, second] = columns;
    let cards = |from: usize, count: usize| (from..from + count).collect::<Vec<_>>();
    let columns = [
        with(
            json!({"id": "todo", "title": "やる", "trailing": [], "cards": cards(0, todo)}),
            first,
        ),
        with(
            json!({"id": "done", "title": "済み", "trailing": [], "cards": cards(todo, done)}),
            second,
        ),
    ];
    part("bd", "board", with(json!({"columns": columns}), more))
}

fn plain() -> [Value; 2] {
    [json!({}), json!({})]
}

/// The cards a and b, and the card c, in a board that says as one is moved.
fn three(columns: [Value; 2], more: Value) -> Value {
    of(&[
        text("a", "カード a"),
        text("b", "カード b"),
        text("c", "カード c"),
        board((2, 1), columns, with(json!({"onMove": "moved"}), more)),
    ])
}

fn moved(card: &str, from: &str, to: &str, index: u32) -> (String, Value) {
    let val = json!({"card": card, "fromColumn": from, "toColumn": to, "index": index});
    ("moved".into(), json!({"tag": "move", "val": val}))
}

/// The keys go to the control `what` of the node `key`.
fn at(root: &Entity<Root>, view: &Entity<PluginView>, what: &str, key: &str, cx: &mut VisualTestContext) {
    let stop = format!("{what}-{}", kept_by(view, key, cx));
    cx.update(|window, cx| {
        let stop = view.read(cx).stops.get(&stop, cx);
        window.focus(&stop, cx);
    });
    redraw(root, cx);
}

fn keys(root: &Entity<Root>, keys: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(keys);
    redraw(root, cx);
}

#[track_caller]
fn column(id: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let name: &'static str = match id {
        "todo" => "board-column-todo",
        _ => "board-column-done",
    };
    cx.debug_bounds(name).expect("the column is drawn")
}

/// 4rtofl/Gasho.GPUI#851 (9): what a row has besides its title is under that, from where that starts, and a press on it
/// presses the row, but one on a button in it.
#[test]
fn a_row_has_more_under_its_title() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = || {
        of(&[
            button("meta", json!({})),
            button("end", json!({})),
            text("log", "ログの行"),
            button("in", json!({})),
            list_row(
                "r",
                json!({"icon": {"name": "circle", "tone": "neutral"}, "subtitle": "#17", "meta": [0], "trailing": [1],
                    "children": [2, 3], "press": {"tag": "action", "val": "open"}}),
            ),
        ])
    };
    let view = showing(&root, &sent, tree(), cx);
    for piece in ["r", "#17", "ログの行"] {
        assert!(seen.drew(piece), "{piece}");
    }
    let of = |key: &str, cx: &mut VisualTestContext| control(&view, "button", key, cx);
    let whole = control(&view, "row", "r", cx);
    let (meta, end, inner) = (of("meta", cx), of("end", cx), of("in", cx));
    assert_eq!(
        (meta.left(), inner.left()),
        (whole.left() + px(32.), whole.left() + px(32.))
    );
    assert!(end.bottom() <= meta.top() && meta.bottom() < inner.top());
    assert!(end.left() > meta.right() && inner.bottom() <= whole.bottom());

    click(&root, inner, cx);
    assert_eq!(event(&root, &sent, cx).0, "in");
    draws(&root, &sent().unwrap(), tree(), cx);
    redraw(&root, cx);
    // On the text over that button.
    let on_text = point(inner.left() + px(4.), inner.top() - px(12.));
    cx.simulate_click(on_text, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(event(&root, &sent, cx).0, "open");
}

/// 4rtofl/Gasho.GPUI#851 (21): the ground of a row that is picked is that of all of it, with what is under its title.
#[gpui::test]
fn a_picked_row_has_its_ground_under_all_of_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |selected: bool| {
        of(&[
            text("meta", "#17"),
            text("end", "今日"),
            text("log", "ログの行"),
            list_row(
                "r",
                json!({"meta": [0], "trailing": [1], "children": [2], "selected": selected,
                    "press": {"tag": "action", "val": "open"}}),
            ),
        ])
    };
    let ground = Background::from(Hsla::from(SURFACE_RAISED()));
    // Those of the ground's color that are drawn in the row (what the view is in may have that color too): how far each
    // of their sides is from the row's, and how round they are, in device pixels.
    let grounds = |view: &Entity<PluginView>, cx: &mut VisualTestContext| {
        let row = control(view, "row", "r", cx);
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let row = row.scale(scale);
            (window.painted_quads().iter())
                .filter(|quad| quad.background == ground)
                .map(|quad| {
                    let at = quad.bounds;
                    let off = [
                        at.left().0 - row.left().0,
                        at.top().0 - row.top().0,
                        row.right().0 - at.right().0,
                        row.bottom().0 - at.bottom().0,
                    ];
                    (off, quad.corner_radii.bottom_left.0 / scale)
                })
                .filter(|(off, _)| off.iter().all(|off| *off > -1.5))
                .collect::<Vec<_>>()
        })
    };
    let view = showing(&root, &sent, tree(true), cx);
    let drawn = grounds(&view, cx);
    // gpui draws a round one in several pieces, each with the bounds of the whole.
    let all = |(off, _): &([f32; 4], f32)| off.iter().all(|off| off.abs() < 1.5);
    assert!(!drawn.is_empty() && drawn.iter().all(all), "{drawn:?}");
    assert!(drawn.iter().any(|(_, round)| *round == RADIUS_LG), "{drawn:?}");
    shows(&root, &view, &sent, tree(false), cx);
    assert!(grounds(&view, cx).is_empty());
}

/// 4rtofl/Gasho.GPUI#851 (26): a button at the end of a row leaves it as high as one of a title alone.
#[gpui::test]
fn a_button_at_the_end_of_a_row_leaves_it_as_high_as_it_was(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let press = json!({"tag": "action", "val": "open"});
    let tree = of(&[
        button("b", json!({})),
        list_row("alone", json!({"press": press})),
        list_row("with", json!({"press": press, "trailing": [0]})),
        part("all", "rows", json!([1, 2])),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let [alone, with] = ["alone", "with"].map(|key| control(&view, "row", key, cx));
    let button = control(&view, "button", "b", cx);
    assert_eq!([alone.size.height, with.size.height], [px(32.); 2]);
    assert_eq!(button.right(), with.right() - px(8.));
    assert!(button.top() >= with.top() && button.bottom() <= with.bottom());
}

/// 4rtofl/Gasho.GPUI#851 (9): a long title goes on in the next lines where it says so, and is cut else.
#[gpui::test]
fn a_long_title_goes_on_in_the_next_lines(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |wrap: bool| {
        let press = json!({"tag": "action", "val": "open"});
        of(&[list_row(
            "r",
            json!({"title": "とても長い題 ".repeat(30), "wrap": wrap, "press": press}),
        )])
    };
    let view = showing(&root, &sent, tree(false), cx);
    let one = control(&view, "row", "r", cx).size;
    shows(&root, &view, &sent, tree(true), cx);
    let more = control(&view, "row", "r", cx).size;
    assert_eq!(more.width, one.width);
    assert!(more.height > one.height * 1.5, "{one:?}, {more:?}");
}

/// 4rtofl/Gasho.GPUI#851 (9): the tooltip of a row says what it leaves out.
#[test]
fn a_row_says_more_as_it_is_pointed_at() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = of(&[
        list_row(
            "r",
            json!({"tooltip": "題の全文", "press": {"tag": "action", "val": "open"}}),
        ),
        list_row("last", json!({})),
        part("all", "rows", json!([0, 1])),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let whole = control(&view, "row", "r", cx);
    cx.simulate_mouse_move(whole.center(), None, Modifiers::none());
    wait(&root, 2_000, cx);
    assert!(seen.drew("題の全文"));
}

/// The cells of a table of revision 2 are in the middle of their row.
#[gpui::test]
fn the_cells_of_a_table_are_in_the_middle_of_their_row(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let nodes = [
        button("x", json!({})),
        button("y", json!({})),
        part(
            "high",
            "stack",
            json!({"direction": "column", "gap": "small", "align": "start", "spread": false, "children": [0, 1]}),
        ),
        button("z", json!({})),
        part(
            "t",
            "table",
            json!({"columns": [{"label": "左", "numeric": false}, {"label": "右", "numeric": false}], "rows": [[2, 3]]}),
        ),
    ];
    let view = showing(&root, &sent, of(&nodes), cx);
    let [x, y, z] = ["x", "y", "z"].map(|key| control(&view, "button", key, cx));
    assert_eq!(z.center().y, (x.top() + y.bottom()) / 2.);
}

/// 4rtofl/Gasho.GPUI#851 (16): a column of a board says how many cards it has, unless the plugin says it, and is as wide
/// as the plugin says, within limits.
#[test]
fn a_column_has_the_count_and_the_width_the_plugin_gives() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let columns = [
        json!({"count": 17, "width": 200, "trailing": [3], "icon": {"name": "circle", "tone": "neutral"},
            "hint": "まだ始めていないもの"}),
        json!({"width": 100}),
    ];
    let tree = of(&[
        text("a", "カード a"),
        text("b", "カード b"),
        text("c", "カード c"),
        button("add", json!({})),
        board((2, 1), columns, json!({})),
    ]);
    let view = showing(&root, &sent, tree, cx);
    assert!(seen.drew("17") && seen.drew("1") && !seen.drew("2"));
    assert_eq!(
        [column("todo", cx), column("done", cx)].map(|column| column.size.width),
        [px(200.), px(180.)]
    );
    let add = control(&view, "button", "add", cx);
    assert!(add.right() <= column("todo", cx).right() && add.top() < control(&view, "card", "a", cx).top());
    click(&root, add, cx);
    assert_eq!(event(&root, &sent, cx).0, "add");
}

/// 4rtofl/Gasho.GPUI#851 (9): the edge of a column, dragged or moved by the arrows, makes it wider or narrower, also as
/// the view is opened again and in another view of the same board; two presses set it back.
#[gpui::test]
fn the_width_of_a_column_is_the_person_s(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || three([json!({}), json!({"width": 200})], json!({}));
    let view = showing(&root, &sent, tree(), cx);
    let wide = |cx: &mut VisualTestContext| [column("todo", cx), column("done", cx)].map(|column| column.size.width);
    assert_eq!(wide(cx), [px(256.), px(200.)]);

    let edge = control(&view, "edge0", "bd", cx).center();
    let to = edge + point(px(-40.), px(30.));
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(wide(cx), [px(216.), px(200.)]);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    cx.simulate_mouse_move(edge, None, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(wide(cx), [px(216.), px(200.)], "it was let go of");

    at(&root, &view, "edge1", "bd", cx);
    keys(&root, "right", cx);
    keys(&root, "shift-left", cx);
    assert_eq!(wide(cx), [px(216.), px(180.)], "no narrower than that");
    assert_eq!(sent(), None, "the plugin is not told");

    // As the view is closed and opened again.
    root.update(cx, |root, cx| root.close_bubble(cx));
    while sent().is_some() {}
    let again = showing(&root, &sent, tree(), cx);
    assert_eq!(wide(cx), [px(216.), px(180.)]);
    let edge = control(&again, "edge0", "bd", cx).center();
    for _ in 0..2 {
        cx.simulate_event(gpui::MouseDownEvent {
            position: edge,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    }
    assert_eq!(wide(cx), [px(256.), px(180.)]);
}

/// 4rtofl/Gasho.GPUI#851 (9): Alt and an arrow move the card with the focus by one place, and not over the ends.
#[gpui::test]
fn alt_and_an_arrow_move_a_card(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || three(plain(), json!({}));
    let view = showing(&root, &sent, tree(), cx);
    let goes = |key: &str, by: &str, cx: &mut VisualTestContext| {
        at(&root, &view, "card", key, cx);
        keys(&root, by, cx);
        let wire = sent()?;
        super::tests::says(
            &root,
            json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []}),
            cx,
        );
        draws(&root, &sent().unwrap(), tree(), cx);
        redraw(&root, cx);
        let action = wire["event"]["action"].as_str().unwrap().to_owned();
        Some((action, wire["event"]["value"].clone()))
    };
    assert_eq!(goes("a", "alt-down", cx), Some(moved("a", "todo", "todo", 1)));
    assert_eq!(goes("b", "alt-up", cx), Some(moved("b", "todo", "todo", 0)));
    assert_eq!(goes("b", "alt-right", cx), Some(moved("b", "todo", "done", 1)));
    assert_eq!(goes("c", "alt-left", cx), Some(moved("c", "done", "todo", 0)));
    for (key, by) in [
        ("a", "alt-up"),
        ("a", "alt-left"),
        ("b", "alt-down"),
        ("c", "alt-right"),
    ] {
        assert_eq!(goes(key, by, cx), None, "{key} {by}");
    }
}

/// 4rtofl/Gasho.GPUI#851 (9): the cards of a board that says nothing of moves stay, by the keys and by the mouse.
#[gpui::test]
fn the_cards_of_a_board_with_no_moves_stay(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[
        text("a", "カード a"),
        text("b", "カード b"),
        board((1, 1), plain(), json!({})),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let (a, b) = (control(&view, "card", "a", cx), control(&view, "card", "b", cx));
    cx.simulate_mouse_down(a.center(), MouseButton::Left, Modifiers::none());
    for to in [
        a.center() + point(px(4.), px(4.)),
        point(b.left() + px(12.), b.center().y),
    ] {
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(
        point(b.left() + px(12.), b.center().y),
        MouseButton::Left,
        Modifiers::none(),
    );
    redraw(&root, cx);
    at(&root, &view, "card", "a", cx);
    for key in ["space", "right", "enter", "alt-right"] {
        keys(&root, key, cx);
    }
    assert_eq!(sent(), None);
    assert_eq!(control(&view, "card", "a", cx), a);
}

/// 4rtofl/Gasho.GPUI#851 (9): a `card` of a board has its own frame and its own press; Alt and an arrow move it from
/// there, and so does dragging it, which does not press it.
#[gpui::test]
fn a_card_with_a_press_is_pressed_and_moved(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || {
        let press = json!({"tag": "action", "val": "open"});
        let card = json!({"tone": "neutral", "selected": false, "children": [0], "press": press});
        let columns = json!([{"id": "todo", "title": "やる", "trailing": [], "cards": [1]},
            {"id": "done", "title": "済み", "trailing": [], "cards": [2]}]);
        of(&[
            text("t", "カード a"),
            part("a", "card", card),
            text("b", "カード b"),
            part("bd", "board", json!({"columns": columns, "onMove": "moved"})),
        ])
    };
    let view = showing(&root, &sent, tree(), cx);
    let (around, tile) = (control(&view, "card", "a", cx), control(&view, "tile", "a", cx));
    assert_eq!(around, tile, "no other frame");
    let answered = |cx: &mut VisualTestContext| {
        let said = event(&root, &sent, cx);
        draws(&root, &sent().unwrap(), tree(), cx);
        redraw(&root, cx);
        said
    };
    click(&root, tile, cx);
    assert_eq!(answered(cx).0, "open");

    let b = control(&view, "card", "b", cx);
    let to = point(b.left() + px(12.), b.bottom() - px(2.));
    cx.simulate_mouse_down(tile.center(), MouseButton::Left, Modifiers::none());
    for at in [
        tile.center() + point(px(4.), px(4.)),
        to,
        to + point(px(1.), px(0.)),
        to,
    ] {
        cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(answered(cx), moved("a", "todo", "done", 1));

    // The board scrolls to where the keys move it.
    at(&root, &view, "tile", "a", cx);
    keys(&root, "enter", cx);
    assert_eq!(answered(cx).0, "open");
    keys(&root, "alt-right", cx);
    assert_eq!(answered(cx), moved("a", "todo", "done", 0));
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#851 (3): the columns of a board in a view as high as its place are as high as that, and the cards
/// scroll in each.
#[gpui::test]
fn the_cards_scroll_in_the_columns_of_a_high_board(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |fill: bool| {
        let mut nodes: Vec<_> = (0..30).map(|n| text(&format!("c{n}"), "カード")).collect();
        nodes.push(board((29, 1), plain(), json!({})));
        json!({"nodes": nodes, "fill": fill})
    };
    let view = opened(&root, "q", cx);
    view.update(cx, |view, _| view.placed.high = true);
    draws(&root, &sent().unwrap(), tree(false), cx);
    place(&root, &view, cx);
    assert!(column("todo", cx).size.height > px(600.));
    shows(&root, &view, &sent, tree(true), cx);
    place(&root, &view, cx);
    let (todo, done) = (column("todo", cx), column("done", cx));
    assert_eq!((todo.top(), todo.size.height), (px(100.), done.size.height));
    assert!(todo.bottom() <= px(700.) && todo.bottom() > px(680.), "{todo:?}");
    let key = kept_by(&view, "bd", cx);
    let scroll = view.read_with(cx, |view, _| view.kept.column_scroll(&key, "todo"));
    assert!(scroll.max_offset().y > px(0.));
}

fn worktree_tab() -> Value {
    let val = json!({"view": "files", "params": [["path", "src"]], "label": "ファイル",
        "icon": {"name": "folder", "tone": "neutral"}, "badge": "12", "tooltip": "変わったファイル"});
    of(&[part("tab", "worktree-tab", val)])
}

/// Where the presses of `view` lead from now on.
fn gone(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> Rc<RefCell<Vec<Target>>> {
    let gone = Rc::new(RefCell::new(Vec::new()));
    let heard = gone.clone();
    cx.update(|_, cx| {
        cx.subscribe(view, move |_, said: &Said, _| {
            if let Said::Go(target) = said {
                heard.borrow_mut().push(target.clone());
            }
        })
        .detach();
    });
    gone
}

/// 4rtofl/Gasho.GPUI#851 (25): the icon of the tab of a worktree has the color of its tone.
#[gpui::test]
fn the_icon_of_a_worktree_s_tab_has_the_color_of_its_tone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    // A dot is drawn as a quad, whose color can be told.
    let tree = |tone: &str| {
        let val = json!({"view": "files", "params": [], "label": "ファイル", "icon": {"name": "dot", "tone": tone}});
        of(&[part("tab", "worktree-tab", val)])
    };
    let drawn = |cx: &mut VisualTestContext| {
        let dot = cx.debug_bounds("filled-dot").expect("the icon is drawn");
        cx.update(|window, _| {
            let dot = dot.scale(window.scale_factor());
            // Not what is under it, or over all of the window: what is as large as it.
            let is_dot = |quad: &&Quad| {
                let off = (quad.bounds.size.width.0 - dot.size.width.0).abs();
                quad.bounds.contains(&dot.center()) && off < 1.5
            };
            let quads = window.painted_quads();
            quads.iter().find(is_dot).expect("it has a color").background
        })
    };
    let ground = |color: Rgba| Background::from(Hsla::from(color));
    let view = showing(&root, &sent, tree("success"), cx);
    assert_eq!(drawn(cx), ground(rgb(EMERALD_400)));
    shows(&root, &view, &sent, tree("danger"), cx);
    assert_eq!(drawn(cx), ground(rgb(RED_400)));
    shows(&root, &view, &sent, tree("neutral"), cx);
    assert_eq!(drawn(cx), ground(MUTED_FG()));
}

/// The tab of a worktree opens its view in the worktree the view with it is of, and is only words in another.
#[test]
fn a_worktree_s_tab_opens_its_view_there() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let view = showing(&root, &sent, worktree_tab(), cx);
    assert!(seen.drew("ファイル") && seen.drew("12"));
    let gone = gone(&view, cx);
    assert_eq!(
        control(&view, "worktreetab", "tab", cx).size.width,
        px(0.),
        "only words"
    );

    let worktree = WorktreeRef {
        machine: "m1".into(),
        path: "/app-wt".into(),
    };
    view.update(cx, |view, cx| {
        view.open.view_for = ViewFor::Worktree {
            machine: "m1".into(),
            path: "/app-wt".into(),
        };
        cx.notify();
    });
    redraw(&root, cx);
    let tab = control(&view, "worktreetab", "tab", cx);
    click(&root, tab, cx);
    let opens = Target::WorktreeView {
        worktree,
        view: "files".into(),
        params: vec![("path".into(), "src".into())],
    };
    assert_eq!(*gone.borrow(), [opens]);
    assert_eq!(sent(), None);
}

/// What is on the screen is told by the view's place: a press that leads there is marked.
#[gpui::test]
fn a_press_is_marked_as_what_it_opens_is_on_the_screen(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let press = json!({"tag": "open", "val": {"tag": "session", "val": {"machine": "m1", "sessionId": "s2"}}});
    let view = showing(&root, &sent, of(&[button("b", json!({"press": press}))]), cx);
    let asked: Rc<RefCell<Vec<Target>>> = Rc::default();
    let heard = asked.clone();
    view.update(cx, |view, cx| {
        view.on_screen = Some(Rc::new(move |target, _| {
            heard.borrow_mut().push(target.clone());
            true
        }));
        cx.notify();
    });
    redraw(&root, cx);
    let there = Target::Session(SessionRef {
        machine: "m1".into(),
        session_id: "s2".into(),
    });
    assert!(asked.borrow().contains(&there));
}

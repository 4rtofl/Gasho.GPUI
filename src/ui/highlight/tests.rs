// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Codes in their colors in the window (4rtofl/Gasho.GPUI#693). What is in which color is tried in `parse/tests.rs`.

use gasho_gpui::state::FileContent;
use gpui::{
    Entity, Modifiers, MouseButton, Rgba, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px,
    size,
};
use serde_json::json;

use super::super::Screen;
use super::super::fonts::laid_out::{self, Pieces};
use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::theme::builtin::BuiltinTheme;
use super::super::theme::{self, SURFACE, SURFACE_RAISED};
use super::*;

/// A window 1400 wide on s1 of m1.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [
                {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"},
                {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle"}
            ]
        }]))
        .expect("a machine");
        root
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    cx.run_until_parked();
    (root, cx)
}

fn file(path: &str, text: &str) -> FileContent {
    serde_json::from_value(json!({
        "path": path, "size": text.len(), "mtime": 0, "writable": true, "hash": "h1", "text": text
    }))
    .expect("a file")
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, text: &str) {
    root.update(cx, |root, cx| {
        root.open_file(path.into(), cx);
        root.panel_file_received(file(path, text), cx);
        cx.notify();
    });
}

/// Claude's reply `text`, in place of the one before.
fn reply(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": text}]});
    root.update(cx, |root, cx| {
        let transcript = &mut root.detail_mut().expect("the session is open").transcript;
        let entries = vec![serde_json::from_value(entry).expect("an entry")];
        assert!(transcript.apply_page("m1", "s1", entries, 0, 1, None, false));
        transcript.loaded = true;
        cx.notify();
    });
}

/// How the text `text` was drawn last, since the last look.
fn drawn(text: &str) -> Option<Pieces> {
    laid_out::take()
        .into_iter()
        .rev()
        .find(|(laid, _)| laid.as_ref() == text)
        .map(|(_, pieces)| pieces)
}

fn piece(text: &str, kind: Kind) -> (String, Hsla) {
    (text.to_owned(), kind.color())
}

/// Some lines of TOML, whose syntax is quick to read, about `bytes` long.
fn toml(bytes: usize) -> String {
    let mut text = String::with_capacity(bytes + 32);
    let mut line = 0;
    while text.len() < bytes {
        text += &format!("key-{line} = \"text\" # {line}\n");
        line += 1;
    }
    text
}

/// How much lighter one of the two colors is than the other (WCAG 2's contrast).
fn contrast(a: Rgba, b: Rgba) -> f32 {
    let luminance = |color: Rgba| {
        let linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    };
    let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
    a.max(b) / a.min(b)
}

// Conditions 1 and 8.
#[test]
fn in_each_theme_the_kinds_have_colors_of_their_own_that_can_be_read() {
    let kinds = [
        Kind::Comment,
        Kind::String,
        Kind::Keyword,
        Kind::Constant,
        Kind::Function,
        Kind::Type,
        Kind::Tag,
    ];
    for theme in BuiltinTheme::ALL {
        theme::set(&theme.values());
        let name = theme.name();
        for (i, kind) in kinds.iter().enumerate() {
            for other in &kinds[..i] {
                assert_ne!(kind.color(), other.color(), "{name}: {kind:?} and {other:?}");
            }
        }
        assert_ne!(Kind::Deleted.color(), Kind::Inserted.color(), "{name}");
        for kind in kinds.into_iter().chain([Kind::Deleted, Kind::Inserted]) {
            for ground in [SURFACE(), SURFACE_RAISED()] {
                let contrast = contrast(kind.color().into(), ground);
                assert!(contrast >= 4.5, "{name}: {kind:?} at {contrast}");
            }
        }
    }
}

// Condition 4.
#[test]
fn a_file_of_a_megabyte_shows_its_text_at_once_and_its_colors_come_from_its_top() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    // The panel is there already.
    open(&root, cx, "notes.unknown", "# a note\n");
    cx.run_until_parked();
    let text = toml(1024 * 1024 - 64);
    let first = "key-0 = \"text\" # 0";
    laid_out::take();
    // Drawn as this returns, before anything runs away from the screens.
    open(&root, cx, "big.toml", &text);
    assert_eq!(drawn(first), Some(vec![]), "its text, in one color");

    let mut colored = None;
    for _ in 0..1000 {
        if !cx.executor().tick() {
            break;
        }
        colored = drawn(first).filter(|pieces| !pieces.is_empty());
        if colored.is_some() {
            break;
        }
    }
    let colored = colored.expect("its first line in its colors");
    assert!(colored.contains(&piece("\"text\"", Kind::String)), "{colored:?}");
    assert!(colored.contains(&piece("# 0", Kind::Comment)), "{colored:?}");
    // Whether the file drawn `before` others is being read, and has more to read.
    let reading = |cx: &mut VisualTestContext, before: usize| {
        root.read_with(cx, |root, _| {
            let files = root.files.colors.files.borrow();
            let more = files[before].colors.borrow().next_step().is_some();
            (files[before].reading.get(), more)
        })
    };
    assert_eq!(reading(cx, 0), (true, true), "the rest of it is still read");

    // Another file ends the reading.
    open(&root, cx, "notes.unknown", "# a note\n");
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |root, _| root.files.colors.line_colors(0)), []);
    assert_eq!(reading(cx, 1), (false, true));

    // Shown again, it has the colors read before at once, and the rest is read.
    laid_out::take();
    open(&root, cx, "big.toml", &text);
    assert_eq!(drawn(first), Some(colored));
    assert_eq!(reading(cx, 0), (true, true));
}

// Condition 4, of a file of too many lines to number: one text where they are wrapped.
#[test]
fn a_long_file_whose_lines_are_wrapped_has_the_colors_of_those_in_view() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    root.update(cx, |root, _| root.files.wrap = true);
    let text = toml(256 * 1024);
    assert!(text.lines().count() > 5000);
    open(&root, cx, "big.toml", &text);
    cx.run_until_parked();
    // The numbers in the lines drawn in their colors.
    let in_colors = |cx: &mut VisualTestContext| -> Vec<usize> {
        laid_out::take();
        root.update(cx, |_, cx| cx.notify());
        laid_out::take()
            .into_iter()
            .filter(|(_, pieces)| pieces.contains(&piece("\"text\"", Kind::String)))
            .filter_map(|(line, _)| line.strip_prefix("key-")?.split(' ').next()?.parse().ok())
            .collect()
    };
    let at_top = in_colors(cx);
    assert_eq!(at_top.first(), Some(&0), "{at_top:?}");
    let at = cx.debug_bounds("panel-file-text").expect("the file's text").origin + point(px(40.), px(40.));
    cx.simulate_event(ScrollWheelEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(-20_000.))),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    let under = in_colors(cx);
    assert!(
        under.first().is_some_and(|line| (900..=1000).contains(line)),
        "{under:?}"
    );
    for lines in [at_top, under] {
        assert!(lines.len() < 100, "those in view alone: {lines:?}");
        assert!(lines.is_sorted_by(|a, b| a + 1 == *b), "{lines:?}");
    }
}

#[test]
fn a_file_read_again_keeps_its_colors_and_a_changed_one_those_above_the_change() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    open(&root, cx, "a.toml", "# a note\nkey = \"text\"\n");
    cx.run_until_parked();
    let note = vec![piece("# a note", Kind::Comment)];

    for text in ["# a note\nkey = \"text\"\n", "# a note\nkey = \"other\"\n"] {
        laid_out::take();
        root.update(cx, |root, cx| {
            root.panel_file_received(file("a.toml", text), cx);
            cx.notify();
        });
        assert_eq!(drawn("# a note"), Some(note.clone()), "{text:?}");
    }
    laid_out::take();
    cx.run_until_parked();
    let line = drawn("key = \"other\"").expect("the line changed is drawn again");
    assert!(line.contains(&piece("\"other\"", Kind::String)), "{line:?}");
}

// Condition 5.
#[test]
fn a_code_block_still_being_written_shows_each_line_at_once_and_keeps_the_colors_above() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    reply(&root, cx, "前の文\n\n```toml\n# a note\nkey = \"te");
    cx.run_until_parked();

    let mut code = "# a note\nkey = \"text\"".to_owned();
    for line in 0..3 {
        laid_out::take();
        reply(&root, cx, &format!("前の文\n\n```toml\n{code}"));
        let block = drawn(&code).unwrap_or_else(|| panic!("{code:?} is drawn as it comes"));
        assert_eq!(block.first(), Some(&piece("# a note", Kind::Comment)), "{block:?}");
        laid_out::take();
        cx.run_until_parked();
        let block = drawn(&code).expect("drawn again with its colors");
        assert!(block.contains(&piece("\"text\"", Kind::String)), "{block:?}");
        code += &format!("\nkey-{line} = {line}");
    }
    // What it was before is forgotten once it is not drawn.
    root.update(cx, |_, cx| cx.notify());
    root.update(cx, |_, cx| cx.notify());
    let kept = root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("the session is open");
        detail.transcript_cache.code_colors.blocks.borrow().len()
    });
    assert_eq!(kept, 1);
}

// The page turned back to, and the session come back to.
#[test]
fn a_code_block_shown_again_has_its_colors_at_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let code = "# a note\nkey = \"text\"";
    let fenced = format!("前の文\n\n```toml\n{code}\n```");
    let in_colors = || drawn(code).is_some_and(|pieces| pieces.first() == Some(&piece("# a note", Kind::Comment)));
    let frames = |cx: &mut VisualTestContext| {
        for _ in 0..3 {
            cx.run_until_parked();
            root.update(cx, |_, cx| cx.notify());
        }
        laid_out::take();
    };
    reply(&root, cx, &fenced);
    frames(cx);

    reply(&root, cx, "別の文");
    frames(cx);
    reply(&root, cx, &fenced);
    assert!(in_colors(), "after another reply");

    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    frames(cx);
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    assert!(in_colors(), "after another session");
}

/// The colors `blocks` draws the TOML `text` in.
fn draw_block(
    blocks: &Rc<BlockColors>,
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    text: &str,
) -> Vec<(Range<usize>, Hsla)> {
    root.update(cx, |_, cx| blocks.draw("toml", &text.to_owned().into(), cx))
}

// The line break before the fence that closes a block goes as the fence comes.
#[test]
fn a_code_block_that_is_closed_keeps_its_colors() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    draw_block(&blocks, &root, cx, "# a note\n");
    cx.run_until_parked();
    let note = [(0..8, Kind::Comment.color())];
    assert_eq!(draw_block(&blocks, &root, cx, "# a note\n"), note);
    assert_eq!(draw_block(&blocks, &root, cx, "# a note"), note);
}

#[test]
fn the_code_blocks_shown_last_are_kept_and_not_read_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    for block in 0..6 {
        let text = format!("# {block}\n{}", "a = 1\n".repeat(KEPT_BLOCKS / 4 / 6 + 1));
        draw_block(&blocks, &root, cx, &text);
        blocks.sweep(0);
    }
    blocks.sweep(0);
    let kept = blocks.blocks.borrow();
    let mut first_lines: Vec<String> = kept
        .values()
        .map(|block| {
            assert!(!block.coloring.reading.get());
            block.coloring.colors.borrow().text()[..3].to_owned()
        })
        .collect();
    first_lines.sort();
    assert_eq!(first_lines, ["# 3", "# 4", "# 5"]);
}

// More is written before what came first is read, as each time at first.
#[test]
fn a_code_block_written_faster_than_it_is_read_gets_its_colors_too() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let whole = toml(64 * 1024);
    let ends: Vec<usize> = whole.match_indices('\n').map(|(at, _)| at).collect();
    laid_out::take();
    let mut colored = false;
    for end in ends.iter().step_by(8).take(200) {
        let code = &whole[..*end];
        reply(&root, cx, &format!("```toml\n{code}"));
        cx.executor().tick();
        colored = drawn(code).is_some_and(|pieces| !pieces.is_empty());
        if colored {
            break;
        }
    }
    assert!(colored, "in its colors while it goes on");
}

// Condition 3.
#[test]
fn a_block_of_no_language_and_a_file_of_no_known_one_stay_in_one_color() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let code = "# a note\nkey = \"text\"";
    for fence in ["", "text", "unknown"] {
        laid_out::take();
        reply(&root, cx, &format!("前の文\n\n```{fence}\n{code}\n```"));
        cx.run_until_parked();
        assert_eq!(drawn(code), Some(vec![]), "```{fence}");
    }
    laid_out::take();
    open(&root, cx, "notes.unknown", code);
    cx.run_until_parked();
    assert_eq!(drawn("# a note"), Some(vec![]));
}

// Condition 6.
#[test]
fn a_code_in_its_colors_is_copied_as_it_was_written() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let code = "# 注\n[table]\n\tkey = \"値\" # b\n\n\tother = 1";
    let copied = |cx: &mut VisualTestContext| cx.read_from_clipboard().and_then(|item| item.text());

    reply(&root, cx, &format!("```toml\n{code}\n```"));
    cx.run_until_parked();
    let shown = code.replace('\t', "    ");
    let picks = root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").text_picks.clone()
    });
    let place = |at: usize| picks.place_in(&shown, at).expect("the block is drawn");
    let (from, to) = (place(0), place(shown.len()));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(cx).as_deref(), Some(code), "the block's");

    open(&root, cx, "a.toml", &format!("{code}\n"));
    cx.run_until_parked();
    assert!(root.read_with(cx, |root, _| root.files.colors.line_colors(0).len()) > 0);
    let text = cx.debug_bounds("panel-file-text").expect("the file's text");
    cx.simulate_click(text.center(), Modifiers::none());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(cx).as_deref(), Some(code), "the file's");
}

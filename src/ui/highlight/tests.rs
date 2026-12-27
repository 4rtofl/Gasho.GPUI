// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Codes in their colors in the window (4rtofl/Gasho.GPUI#693). What is in which color is tried in `parse/tests.rs`.

use gasho_gpui::state::FileContent;
use gpui::{
    Entity, Modifiers, MouseButton, Rgba, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::Screen;
use super::super::fonts::laid_out::{self, drawn};
use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::theme::builtin::BuiltinTheme;
use super::super::theme::{self, BACKGROUND, FOREGROUND, PRIMARY, SURFACE, SURFACE_RAISED, alpha};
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

fn piece(text: &str, kind: Kind) -> (String, Hsla) {
    (text.to_owned(), kind.color())
}

/// Whether the first line of the file drawn has colors.
fn first_line_in_colors(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| {
        let files = root.dock.read(cx).files.colors.files.borrow();
        let colors = files[0].colors.borrow();
        colors.line(0).count() > 0
    })
}

/// The numbers in the lines of [`toml`] drawn in their colors since the last look.
fn lines_in_colors() -> Vec<usize> {
    laid_out::take()
        .into_iter()
        .filter(|(_, pieces)| pieces.contains(&piece("\"text\"", Kind::String)))
        .filter_map(|(line, _)| line.strip_prefix("key-")?.split(' ').next()?.parse().ok())
        .collect()
}

/// The same lines, each once and in their order, however many times the window was drawn.
fn lines_in_view() -> Vec<usize> {
    let mut lines = lines_in_colors();
    lines.sort_unstable();
    lines.dedup();
    lines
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
        // A code block's ground in the message of one's own.
        let bubble = (BACKGROUND().blend(alpha(PRIMARY(), 0x1a))).blend(alpha(FOREGROUND(), 0x08));
        for kind in kinds.into_iter().chain([Kind::Deleted, Kind::Inserted]) {
            for ground in [SURFACE(), SURFACE_RAISED(), bubble] {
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
        root.read_with(cx, |root, cx| {
            let file = &root.dock.read(cx).files.colors.files.borrow()[before];
            let left = root.dock.read(cx).files.colors.reading.left.borrow();
            let reading = left.iter().any(|code| code.ptr_eq(&Rc::downgrade(file)));
            (reading, !file.colors.borrow().is_read())
        })
    };
    assert_eq!(reading(cx, 0), (true, true), "the rest of it is still read");

    // Another file ends the reading.
    open(&root, cx, "notes.unknown", "# a note\n");
    cx.run_until_parked();
    assert!(!first_line_in_colors(&root, cx));
    assert_eq!(reading(cx, 1), (false, true));

    // Shown again, it has the colors read before at once, and the rest is read.
    laid_out::take();
    open(&root, cx, "big.toml", &text);
    assert_eq!(drawn(first), Some(colored));
    assert_eq!(reading(cx, 0), (true, true));
}

// Condition 4: nothing is drawn again for the lines out of view, which are most of a long file.
#[test]
fn a_file_is_drawn_again_as_the_lines_in_view_are_read_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    open(&root, cx, "notes.unknown", "# a note\n");
    cx.run_until_parked();
    // Read in ten steps, the first of which has the lines in view.
    open(&root, cx, "big.toml", &toml(128 * 1024));
    lines_in_colors();
    cx.run_until_parked();
    let first_line = lines_in_colors().into_iter().filter(|line| *line == 0).count();
    assert!((1..4).contains(&first_line), "{first_line}");
}

// Condition 4, of a file of too many lines to number: one text where they are wrapped.
#[test]
fn a_long_file_whose_lines_are_wrapped_has_the_colors_of_those_in_view() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.wrap = true));
    let text = toml(256 * 1024);
    assert!(text.lines().count() > 5000);
    open(&root, cx, "big.toml", &text);
    cx.run_until_parked();
    let in_colors = |cx: &mut VisualTestContext| {
        laid_out::take();
        root.update(cx, |_, cx| cx.notify());
        lines_in_view()
    };
    let at_top = in_colors(cx);
    assert_eq!(at_top.first(), Some(&0), "{at_top:?}");
    let at = cx.debug_bounds("panel-file-text").expect("the file's text").origin + point(px(40.), px(40.));
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(-20_000.))),
        ..ScrollEvent::default()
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

// Each row of a line that is wrapped moves those under it down.
#[test]
fn the_lines_in_their_colors_are_where_they_were_laid_out() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.wrap = true));
    let long = "long words 長い文 ".repeat(12);
    let line = |i: usize| {
        format!(
            "key-{i} = \"text\" # {}\n",
            if i.is_multiple_of(10) { &long[..] } else { "short" }
        )
    };
    let text: String = (0..6000).map(line).collect();
    open(&root, cx, "big.toml", &text);
    cx.run_until_parked();
    let at = cx.debug_bounds("panel-file-text").expect("the file's text").origin + point(px(40.), px(40.));
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(-20_000.))),
        ..ScrollEvent::default()
    });
    cx.run_until_parked();
    laid_out::take_painted();
    root.update(cx, |_, cx| cx.notify());
    let painted = laid_out::take_painted();
    let wrapped = painted.iter().filter(|(line, _)| line.ends_with(&long[..])).count();
    assert!(wrapped > 1 && painted.len() > 10, "{painted:?}");
    for (line, at) in painted {
        let start = text.find(&line[..]).expect("a line of the file");
        let place = root.read_with(cx, |root, cx| root.dock.read(cx).files.pick.place_in(0, start));
        // Half of a line under its top.
        let place = place.expect("the file's text is drawn") - point(px(0.), px(10.));
        assert!(
            (at.x - place.x).abs() < px(0.5) && (at.y - place.y).abs() < px(0.5),
            "{line:?} at {at:?}, laid out at {place:?}"
        );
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

// A conversation is drawn whole, with all its code blocks, each time it scrolls.
#[test]
fn a_long_code_block_is_in_its_colors_where_it_is_in_view_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let text = format!("```toml\n{}```", toml(32 * 1024));
    reply(&root, cx, &text);
    cx.run_until_parked();
    laid_out::take();
    reply(&root, cx, &format!("前の文\n\n{text}"));
    let lines = lines_in_view();
    assert!((10..100).contains(&lines.len()), "{lines:?}");
}

// On the web, the languages of the blocks out of view would keep the screens waiting as a conversation opens.
#[test]
fn a_code_block_out_of_view_is_read_with_the_others_or_waits_until_it_is_in_view() {
    for wait in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        let (first, last) = ("# first\nkey = 1", "# last\nkey = 2");
        root.update(cx, |root, _| {
            let detail = root.detail_mut().expect("the session is open");
            detail.transcript_cache.code_colors = Rc::new(BlockColors {
                wait,
                ..BlockColors::default()
            });
            detail.scroll_to_bottom();
        });
        let between = "文\n\n".repeat(200);
        let text = format!("```toml\n{first}\n```\n\n{between}```toml\n{last}\n```");
        reply(&root, cx, &text);
        cx.run_until_parked();
        let read = |cx: &mut VisualTestContext, code: &str| {
            root.read_with(cx, |root, _| {
                let detail = root.detail_ref().expect("the session is open");
                let blocks = detail.transcript_cache.code_colors.blocks.borrow();
                let mut colors = blocks.values().map(|block| block.coloring.colors.borrow());
                colors.any(|colors| colors.text()[..] == *code && colors.line(0).count() > 0)
            })
        };
        assert!(read(cx, last), "it is in view");
        assert_eq!(read(cx, first), !wait, "it is above what is in view");

        root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            detail.scroll.set_offset(point(px(0.), px(0.)));
            root.parts.conversation.update(cx, |_, cx| cx.notify());
        });
        cx.run_until_parked();
        assert!(read(cx, first), "scrolled to");
    }
}

// Scrolled past many, what is in view is not kept waiting for them.
#[test]
fn the_code_blocks_painted_last_are_read_first() {
    for wait in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        let blocks = BlockColors {
            wait,
            ..BlockColors::default()
        };
        let codes: Vec<SharedString> = (0..8).map(|block| format!("# {block}").into()).collect();
        root.update(cx, |_, cx| {
            let drawn: Vec<_> = codes.iter().map(|code| blocks.draw("toml", code, cx)).collect();
            for painted in [5, 2, 7, 0] {
                drawn[painted](0);
            }
        });
        let mut read = String::new();
        while cx.executor().tick() {
            for block in blocks.blocks.borrow().values() {
                let colors = block.coloring.colors.borrow();
                let block = &colors.text()[2..];
                if colors.line(0).count() > 0 && !read.contains(block) {
                    read += block;
                }
            }
        }
        if wait {
            assert_eq!(read, "0725", "those not painted are not read");
        } else {
            // Several are read at a time.
            assert!("0725".contains(&read[..1]), "{read}");
            assert_eq!(read.len(), 8, "{read}");
        }
    }
}

// A short one over a long one.
#[test]
fn a_code_block_in_view_does_not_wait_for_what_is_out_of_view_of_another() {
    let (short, long) = (SharedString::from("# short"), SharedString::from(toml(256 * 1024)));
    // Read one at a time, the long one from its top; and with others, to where it is scrolled to in the side panel.
    for (wait, line) in [(true, 0), (false, long.lines().count() - 1)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        let blocks = BlockColors {
            wait,
            ..BlockColors::default()
        };
        let is_read = |code: &SharedString| {
            let blocks = blocks.blocks.borrow();
            let mut colors = blocks.values().map(|block| block.coloring.colors.borrow());
            colors.any(|colors| colors.text() == code && colors.is_read())
        };
        for _ in 0..1000 {
            root.update(cx, |_, cx| {
                blocks.draw("toml", &short, cx)(0);
                blocks.draw("toml", &long, cx)(line);
            });
            if is_read(&short) {
                break;
            }
            cx.executor().tick();
        }
        assert!(is_read(&short));
        assert!(!is_read(&long));
    }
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
    // The session opened as in the app.
    for session in ["s2", "s1"] {
        root.update(cx, |root, cx| root.open_session("m1", session, cx));
    }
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

/// The colors `blocks` draws the first line of `text` in, a block in the language `lang`.
fn draw_block(
    blocks: &Rc<BlockColors>,
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    lang: &str,
    text: &str,
) -> Vec<(Range<usize>, Hsla)> {
    root.update(cx, |_, cx| blocks.draw(lang, &text.to_owned().into(), cx)(0))
}

/// Reads a step of `text`, one of the `blocks`.
fn read_step(blocks: &BlockColors, text: &str) {
    for block in blocks.blocks.borrow().values() {
        let mut colors = block.coloring.colors.borrow_mut();
        if colors.text()[..] == *text {
            let step = colors.next_step().expect("not read yet");
            colors.take(step.run());
        }
    }
}

#[test]
fn a_php_block_that_starts_with_spaces_is_read_by_what_comes_after_them() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    for text in ["    ", "    <p>"] {
        draw_block(&blocks, &root, cx, "php", text);
        cx.run_until_parked();
    }
    let tag = [(5..6, Kind::Tag.color())];
    assert_eq!(draw_block(&blocks, &root, cx, "php", "    <p>"), tag);
}

// The line break before the fence that closes a block goes as the fence comes.
#[test]
fn a_code_block_that_is_closed_keeps_its_colors() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    draw_block(&blocks, &root, cx, "toml", "# a note\n");
    cx.run_until_parked();
    let note = [(0..8, Kind::Comment.color())];
    assert_eq!(draw_block(&blocks, &root, cx, "toml", "# a note\n"), note);
    assert_eq!(draw_block(&blocks, &root, cx, "toml", "# a note"), note);
}

// What came of the fence is the block's until the rest of it comes.
#[test]
fn a_code_block_whose_closing_fence_comes_in_parts_keeps_its_colors() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    for text in ["# a note\n", "# a note\n`", "# a note\n``"] {
        for _ in 0..2 {
            draw_block(&blocks, &root, cx, "toml", text);
            cx.run_until_parked();
            blocks.sweep(0);
        }
    }
    let note = [(0..8, Kind::Comment.color())];
    assert_eq!(draw_block(&blocks, &root, cx, "toml", "# a note"), note);
}

// One that is not read, as out of view on the web: above it, or in another session.
#[test]
fn a_code_block_written_as_one_not_read_yet_keeps_its_colors() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let not_read = "a = 1\n# note";
    for (written, drawn_still) in [
        (not_read, true),
        (not_read, false),
        ("a = 1\n# note\nb = 2", true),
        ("a = 1\n# note\nb = 2", false),
    ] {
        let blocks = BlockColors {
            wait: true,
            ..BlockColors::default()
        };
        let mut colors = Vec::new();
        for (drawn, text) in [
            (true, "a = 1"),
            (true, "a = 1\n#"),
            (true, "a = 1\n# no"),
            (drawn_still, written),
        ] {
            blocks.sweep(0);
            colors = root.update(cx, |_, cx| {
                if drawn {
                    blocks.draw("toml", &not_read.into(), cx);
                }
                blocks.draw("toml", &text.into(), cx)(1)
            });
            cx.run_until_parked();
        }
        // As far as it was written before.
        assert_eq!(colors, [(0..4, Kind::Comment.color())], "{written:?}, {drawn_still}");
    }
}

// In a Markdown file read again, with and without another block that starts the same.
#[test]
fn a_code_block_changed_in_its_middle_keeps_the_colors_of_its_other_lines() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let before = "# above\na = 1\n# under";
    let changed = "# above\na = 2\n# under";
    let longer = "# above\na = 1\nb = 2\nc = 3\nd = 4\ne = 5\n# under";
    let changed_twice = "a = 0\n# above\na = 1\n# under\nb = 2";
    for (drawn, now, comments) in [
        (&[before][..], changed, [0, 2]),
        (&["# above", before], changed, [0, 2]),
        (&[before], longer, [0, 6]),
        (&[before], changed_twice, [1, 3]),
        // Each of the two has a line of it.
        (&["b = 1\n# above", "# under\nb = 1"], "# above\n# under", [0, 1]),
    ] {
        let blocks = Rc::new(BlockColors::default());
        for text in drawn {
            draw_block(&blocks, &root, cx, "toml", text);
        }
        cx.run_until_parked();
        blocks.sweep(0);
        let colors = root.update(cx, |_, cx| blocks.draw("toml", &now.into(), cx));
        let comment = [(0..7, Kind::Comment.color())];
        assert_eq!(
            comments.map(|line| colors(line)),
            [comment.clone(), comment],
            "{drawn:?}, {now:?}"
        );
    }
}

// On the web, one out of view is not read: here one as the changed one is, one it starts as, and one that starts as it.
#[test]
fn a_code_block_changed_as_one_not_read_keeps_the_colors_of_its_other_lines() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let before = "a = 1\n# under";
    let changed = "b = 2\nc = 3\n# under";
    for out_of_view in [changed, "b = 2\nc = 3", "b = 2\nc = 3\n# under\nd = 4"] {
        let blocks = Rc::new(BlockColors {
            wait: true,
            ..BlockColors::default()
        });
        for _ in 0..2 {
            blocks.sweep(0);
            root.update(cx, |_, cx| blocks.draw("toml", &out_of_view.into(), cx));
            draw_block(&blocks, &root, cx, "toml", before);
            cx.run_until_parked();
        }
        blocks.sweep(0);
        root.update(cx, |_, cx| blocks.draw("toml", &out_of_view.into(), cx));
        let colors = root.update(cx, |_, cx| blocks.draw("toml", &changed.into(), cx));
        assert_eq!(colors(2), [(0..7, Kind::Comment.color())], "{out_of_view:?}");
    }
}

// In a Markdown file, not drawn while it is edited, some of whose lines are each in a block of the conversation.
#[test]
fn a_code_block_changed_while_others_are_drawn_keeps_the_colors_of_its_other_lines() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    let lines = ["a = 1", "b = 2", "c = 3", "d = 4"];
    let before = format!("# above\n{}\n# under", lines.join("\n"));
    draw_block(&blocks, &root, cx, "toml", &before);
    for _ in 0..3 {
        cx.run_until_parked();
        blocks.sweep(0);
        for line in lines {
            draw_block(&blocks, &root, cx, "toml", line);
        }
    }
    let changed = before.replace("a = 1", "e = 5\na = 1");
    let colors = root.update(cx, |_, cx| blocks.draw("toml", &changed.into(), cx));
    let comment = [(0..7, Kind::Comment.color())];
    assert_eq!([colors(0), colors(6)], [comment.clone(), comment]);
}

// The longer one has more of its lines in color: those that are in others too.
#[test]
fn a_code_block_read_in_part_is_not_read_anew_for_the_colors_of_one_that_starts_the_same() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors {
        wait: true,
        ..BlockColors::default()
    });
    let draw = |cx: &mut VisualTestContext, text: &str| {
        root.update(cx, |_, cx| blocks.draw("toml", &text.to_owned().into(), cx))
    };
    let text = format!("# one\n{}# two\n# three", "a = 1\n".repeat(1000));
    let longer = format!("{text}\n# four");
    let (with_two, with_three) = ("# two\nb = 1", "# three\nb = 1");
    draw(cx, with_two);
    read_step(&blocks, with_two);
    for text in [with_three, &longer, &text] {
        draw(cx, text);
    }
    read_step(&blocks, &text);
    read_step(&blocks, with_three);
    blocks.sweep(0);
    draw(cx, &longer);
    assert_eq!(draw(cx, &text)(0), [(0..5, Kind::Comment.color())]);
}

// The side panel is drawn without the conversation as it is scrolled, and the other way round.
#[test]
fn a_code_block_in_two_places_is_drawn_again_in_both_for_the_colors_it_has_from_another() {
    let text = "# one\na = 1\n# two";
    for other in [format!("{text}\nb = 2"), format!("b = 2\n{text}")] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        let blocks = Rc::new(BlockColors {
            wait: true,
            ..BlockColors::default()
        });
        let told = Rc::new(Cell::new(false));
        cx.update(|_, cx| {
            let told = told.clone();
            cx.observe(&root, move |_, _| told.set(true)).detach();
        });
        assert!(draw_block(&blocks, &root, cx, "toml", text).is_empty());
        root.update(cx, |_, cx| drop(blocks.draw("toml", &other.clone().into(), cx)));
        read_step(&blocks, &other);
        let comment = [(0..5, Kind::Comment.color())];
        assert_eq!(draw_block(&blocks, &root, cx, "toml", text), comment);
        cx.run_until_parked();
        assert!(told.replace(false), "{other}");
        assert_eq!(draw_block(&blocks, &root, cx, "toml", text), comment);
        cx.run_until_parked();
        assert!(!told.get(), "{other}");
    }
}

// In the conversation, and then in the side panel once a longer one is drawn between them.
#[test]
fn a_code_block_drawn_twice_in_a_frame_is_in_the_same_colors_in_both_places() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = BlockColors {
        wait: true,
        ..BlockColors::default()
    };
    let text = format!("{}# two\n# three", "a = 1\n".repeat(1000));
    let longer = format!("{text}\n# four");
    let draw = |text: &str, cx: &Context<Root>| blocks.draw("toml", &text.to_owned().into(), cx);
    for text in [&longer, &text] {
        root.update(cx, |_, cx| drop(draw(text, cx)));
        read_step(&blocks, &longer);
        blocks.sweep(0);
    }
    let colors = root.update(cx, |_, cx| {
        let above = draw(&text, cx);
        draw(&longer, cx);
        let beside = draw(&text, cx);
        [above(1000), beside(1000)]
    });
    let comment = [(0..5, Kind::Comment.color())];
    assert_eq!(colors, [comment.clone(), comment]);
}

// A file of the side panel goes on, drawn without the conversation.
#[test]
fn a_code_block_in_view_is_read_though_it_goes_on_in_another_place() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    draw_block(&blocks, &root, cx, "toml", "# one\n# two");
    blocks.sweep(0);
    draw_block(&blocks, &root, cx, "toml", "# one\n# two\n# three");
    cx.run_until_parked();
    let blocks = blocks.blocks.borrow();
    assert!(blocks.values().all(|block| block.coloring.colors.borrow().is_read()));
}

// In another session, which has a longer one out of view: on the web, it is not read.
#[test]
fn a_code_block_shown_again_after_one_that_starts_as_it_does_has_its_colors_at_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors {
        wait: true,
        ..BlockColors::default()
    });
    draw_block(&blocks, &root, cx, "toml", "# a note");
    cx.run_until_parked();
    for _ in 0..3 {
        blocks.sweep(0);
        root.update(cx, |_, cx| blocks.draw("toml", &"# a note\na = 1".into(), cx));
    }
    let note = [(0..8, Kind::Comment.color())];
    assert_eq!(draw_block(&blocks, &root, cx, "toml", "# a note"), note);
}

// The word the shorter one ends with has a color, and goes on in the longer one as a word that has none.
#[test]
fn a_code_block_that_starts_as_a_shorter_one_is_read_to_its_end() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    // Its first step has no color.
    let long = format!("fort{}", "\n".repeat(8 * 1024));
    let is_read = || {
        let blocks = blocks.blocks.borrow();
        blocks.values().all(|block| block.coloring.colors.borrow().is_read())
    };
    for _ in 0..1000 {
        for text in ["for", &long] {
            draw_block(&blocks, &root, cx, "python", text);
        }
        if is_read() {
            break;
        }
        cx.executor().tick();
    }
    assert!(is_read());
}

// The side panel, drawn after the conversation, shows it still.
#[test]
fn a_code_block_that_goes_on_in_another_place_keeps_its_colors() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    let long = toml(64 * 1024);
    while draw_block(&blocks, &root, cx, "toml", &long).is_empty() {
        assert!(cx.executor().tick(), "its first lines are read before the rest");
    }
    blocks.sweep(0);
    for text in [&format!("{long}# more"), &long] {
        let colors = draw_block(&blocks, &root, cx, "toml", text);
        assert!(!colors.is_empty(), "{} bytes", text.len());
    }
}

// In the side panel, which is not drawn again with the rest of the window.
#[test]
fn a_code_block_not_drawn_for_a_while_is_read_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    draw_block(&blocks, &root, cx, "toml", "# a note\n");
    for _ in 0..3 {
        blocks.sweep(0);
    }
    cx.run_until_parked();
    let note = [(0..8, Kind::Comment.color())];
    assert_eq!(draw_block(&blocks, &root, cx, "toml", "# a note\n"), note);
}

// In the conversation and in the side panel, scrolled apart.
#[test]
fn a_code_block_in_view_in_two_places_waits_for_the_lines_of_both() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    let text: SharedString = toml(1024).into();
    root.update(cx, |_, cx| {
        for line in [3, 9] {
            blocks.draw("toml", &text, cx)(line);
        }
    });
    let in_view = || {
        let blocks = blocks.blocks.borrow();
        blocks
            .values()
            .map(|block| block.coloring.in_view.get())
            .collect::<Vec<_>>()
    };
    assert_eq!(in_view(), [(3, 10)]);
    cx.run_until_parked();
    assert_eq!(in_view(), [NONE_IN_VIEW], "what shows it is told to be drawn again");
}

#[test]
fn the_code_blocks_shown_last_are_kept() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let blocks = Rc::new(BlockColors::default());
    for block in 0..6 {
        let text = format!("# {block}\n{}", "a = 1\n".repeat(KEPT_BLOCKS / 4 / 6 + 1));
        draw_block(&blocks, &root, cx, "toml", &text);
        blocks.sweep(0);
    }
    blocks.sweep(0);
    let kept = blocks.blocks.borrow();
    let mut first_lines: Vec<String> = kept
        .values()
        .map(|block| block.coloring.colors.borrow().text()[..3].to_owned())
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
    let mut colored = false;
    for end in ends.iter().step_by(8).take(200) {
        let code = &whole[..*end];
        reply(&root, cx, &format!("```toml\n{code}"));
        cx.executor().tick();
        colored = !lines_in_colors().is_empty();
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
    assert!(first_line_in_colors(&root, cx));
    let text = cx.debug_bounds("panel-file-text").expect("the file's text");
    cx.simulate_click(text.center(), Modifiers::none());
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_keystrokes("ctrl-c");
    assert_eq!(copied(cx).as_deref(), Some(code), "the file's");
}

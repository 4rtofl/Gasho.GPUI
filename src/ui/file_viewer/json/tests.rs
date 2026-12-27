// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#730 on the values of a JSON and of a JSONL; `file_viewer/tests.rs` tries them on
//! the window.

use std::time::{Duration, Instant};

use super::super::formats::Format;
use super::*;

fn tree(read: fn(Vec<u8>) -> Contents, text: &str) -> Tree {
    match read(text.into()) {
        Contents::Json(document) => Tree::new(document),
        other => panic!("{text}: {other:?}"),
    }
}

/// The rows, each as far in as the values that hold it.
fn rows(tree: &Tree, open: &[bool]) -> Vec<String> {
    (tree.rows(open).into_iter())
        .map(|place| format!("{}{}", "  ".repeat(tree.indent(place)), tree.known(place)))
        .collect()
}

/// The value whose row is `known`.
fn at(tree: &Tree, known: &str) -> usize {
    (0..tree.nodes.len())
        .find(|&place| tree.known(place) == known)
        .unwrap_or_else(|| panic!("no {known}"))
}

// Condition 1.
#[test]
fn a_json_on_one_line_is_a_tree_whose_items_open_and_close() {
    let tree = tree(
        read,
        r#"{"items":[{"id":1,"name":"佐藤"},{"id":2,"tags":[]}],"ok":true,"none":null}"#,
    );
    let mut open = tree.open_at_first();
    let all = [
        "items = [2]",
        "  items[0] = {2}",
        "    items[0].id = 1",
        "    items[0].name = \"佐藤\"",
        "  items[1] = {2}",
        "    items[1].id = 2",
        "    items[1].tags = []",
        "ok = true",
        "none = null",
    ];
    assert_eq!(rows(&tree, &open), all);
    let items = at(&tree, "items = [2]");
    open[items] = false;
    assert_eq!(rows(&tree, &open), ["items = [2]", "ok = true", "none = null"]);
    open[items] = true;
    assert_eq!(rows(&tree, &open), all);
}

#[test]
fn a_json_of_many_values_is_open_at_first_only_as_far_as_they_are_seen_at_once() {
    let long = format!(r#"{{"list":[{}],"ok":true}}"#, [r#"{"id":1}"#; 98].join(","));
    let seen = tree(read, &long);
    let open = seen.open_at_first();
    assert_eq!(seen.rows(&open).len(), 100, "the list, its 98 objects closed, and `ok`");
    assert_eq!(rows(&seen, &open)[1], "  list[0] = {1}");

    let longer = format!(r#"{{"list":[{}],"ok":true}}"#, ["1"; 99].join(","));
    let closed = tree(read, &longer);
    assert_eq!(rows(&closed, &closed.open_at_first()), ["list = [99]", "ok = true"]);
}

#[test]
fn a_json_of_one_value_that_holds_none_is_its_row() {
    for (text, row) in [
        ("12", " = 12"),
        ("\"a\"", " = \"a\""),
        ("{}", " = {}"),
        (" [ ] ", " = [ ]"),
    ] {
        let tree = tree(read, text);
        assert_eq!(rows(&tree, &tree.open_at_first()), [row]);
    }
}

// Condition 2.
#[test]
fn each_line_of_a_jsonl_is_a_row_that_opens_and_one_that_is_no_json_leaves_the_others() {
    let text = "{\"level\":\"info\",\"at\":[1,2]}\n\n[3]\r\n{\"level\":\"er\n4";
    let tree = tree(read_lines, text);
    let mut open = tree.open_at_first();
    assert_eq!(
        rows(&tree, &open),
        ["1: = {2}", "3: = [1]", "4: = {\"level\":\"er", "5: = 4"],
        "by the numbers of their lines"
    );
    assert_eq!(tree.kind(at(&tree, "4: = {\"level\":\"er")), Kind::Broken);
    open[at(&tree, "1: = {2}")] = true;
    assert_eq!(
        rows(&tree, &open)[..4],
        ["1: = {2}", "  1:level = \"info\"", "  1:at = [2]", "3: = [1]"]
    );
}

// A log is written in pieces of so many bytes, one of which may end inside a character.
#[test]
fn a_jsonl_whose_last_character_is_there_in_part_has_its_lines_all_the_same() {
    let whole = "{\"msg\":\"開始\"}\n{\"msg\":\"処".as_bytes();
    for missing in [1, 2] {
        let cut = whole[..whole.len() - missing].to_vec();
        let Contents::Json(document) = read_lines(cut.clone()) else {
            panic!("the line before it is JSON");
        };
        let tree = Tree::new(document);
        assert_eq!(
            rows(&tree, &tree.open_at_first()),
            ["1: = {1}", "2: = {\"msg\":\""],
            "{missing}"
        );
        assert_eq!(read(cut), Contents::Unknown, "a JSON is there whole or not at all");
    }
}

#[test]
fn a_line_ends_with_a_cr_alone_too_as_in_its_text() {
    let lines = tree(read_lines, "{\"a\":1}\r{\"b\":2}\r\n[3]");
    assert_eq!(
        rows(&lines, &lines.open_at_first()),
        ["1: = {1}", "2: = {1}", "3: = [1]"]
    );
    let Contents::OnlyText { why, .. } = read("{\r\"a\": 1\r\"b\": 2\r}".into()) else {
        panic!("a comma is missing");
    };
    assert!(why.contains("（3 行目）"), "{why}");
}

#[test]
fn the_formats_are_told_by_the_name_of_the_file() {
    for (name, id) in [
        ("a.json", "json"),
        ("A.JSON", "json"),
        ("a.jsonl", "jsonl"),
        ("a.ndjson", "jsonl"),
        ("a.json.txt", "text"),
        ("json", "text"),
    ] {
        assert_eq!(Format::of(name).map(|format| format.id), Some(id), "{name}");
    }
}

// Condition 3: the window opens what holds the value found.
#[test]
fn a_name_or_a_value_is_found_whatever_its_case_and_with_all_that_holds_it() {
    let tree = tree(
        read,
        r#"{"Users":[{"name":"Sat\u014d"},{"name":"needle\n","id":314}],"note":"USERS"}"#,
    );
    let found = |query: &str| -> Vec<String> { tree.find(query).into_iter().map(|at| tree.known(at)).collect() };
    assert_eq!(found("users"), ["Users = [2]", "note = \"USERS\""]);
    assert_eq!(
        found("SATŌ"),
        ["Users[0].name = \"Satō\""],
        "as it is read, not as it is written"
    );
    assert_eq!(found("14"), ["Users[1].id = 314"]);
    assert_eq!(
        found(r"NEEDLE\n"),
        ["Users[1].name = \"needle\\n\""],
        "as its row shows it"
    );
    assert_eq!(found("ない"), Vec::<String>::new());
    assert_eq!(found(""), Vec::<String>::new());
    let holders: Vec<String> = (tree.holders(at(&tree, "Users[1].id = 314")))
        .map(|holder| tree.known(holder))
        .collect();
    assert_eq!(holders, ["Users[1] = {2}", "Users = [2]", " = {2}"]);
}

#[test]
fn a_text_that_ends_in_an_ellipsis_is_not_taken_for_one_that_is_cut() {
    assert!(!is_cut("\"読み込み中…\"", 100.));
    assert!(is_cut("\"読み込み中…\"", 5.));
    let long = tree(read, &format!("[\"{}\"]", "x".repeat(DRAWN_CHARACTERS + 1)));
    assert!(is_cut(&long.drawn_value(1), 10_000.));
}

#[test]
fn a_line_that_is_no_json_is_shown_as_it_is_and_found_as_it_is_shown() {
    let lines = tree(read_lines, "{\"a\":1}\n10:00  WARN   disk\tfull\n");
    let broken = at(&lines, r"2: = 10:00  WARN   disk\tfull");
    for query in ["warn   disk", r"DISK\tfull"] {
        assert_eq!(lines.find(query), [broken], "{query}");
        assert!(lines.locate(broken, query).is_some(), "{query}");
    }
}

// As the app's other searches find it (`palette.rs`).
#[test]
fn what_a_japanese_input_method_writes_wide_or_a_mac_apart_is_found() {
    let tree = tree(read, "{\"name\":1,\"file\":\"か\u{3099}.txt\",\"half\":\"ｶﾞｽ\"}");
    let found = |query: &str| -> Vec<String> { tree.find(query).into_iter().map(|at| tree.path(at)).collect() };
    assert_eq!(found("ｎａｍｅ"), ["name"]);
    assert_eq!(found("が"), ["file"], "a kana and its mark apart are the one letter");
    assert_eq!(found("ガス"), ["half"]);
}

// Condition 3: a row may have no room for it from the start of what it is in.
#[test]
fn what_is_found_is_seen_from_a_little_before_it_as_there_is_room() {
    let seen = |text: &str, query: &str, room: f32| {
        let tree = tree(read, text);
        let found = tree.locate(tree.find(query)[0], query).expect("it is there");
        found.seen_in(room)
    };
    let text = r#"["0123456789needle0123456789"]"#;
    assert_eq!(seen(text, "NEEDLE", 20.), None, "all of it");
    assert_eq!(seen(text, "NEEDLE", 12.), None, "it is before what is cut");
    assert_eq!(
        seen(text, "NEEDLE", 11.).as_deref(),
        Some("…23456789needle0123456789\"")
    );
    assert_eq!(seen(text, "NEEDLE", 7.5).as_deref(), Some("…789needle0123456789\""));
    assert_eq!(seen(text, "NEEDLE", 1.).as_deref(), Some("…needle0123456789\""));
    assert_eq!(seen(r#"["needle0123456789"]"#, "needle", 1.), None, "from the start");
    assert_eq!(
        seen(r#"{"0123456789needle":0}"#, "needle", 7.5).as_deref(),
        Some("…789needle")
    );
    let long = format!("[\"{}needle\"]", "x".repeat(DRAWN_CHARACTERS - 3));
    assert_eq!(
        seen(&long, "needle", 1000.).as_deref(),
        Some("…xxxxxxxxneedle\""),
        "a row has no more of it from the start, however wide it is"
    );
    // カート, not the start of the カード written with its marks apart, which half of the text ends in.
    let apart = format!("[\"{}カート\u{3099}{}カート\"]", "x".repeat(29), "y".repeat(28));
    assert_eq!(seen(&apart, "カート", 30.).as_deref(), Some("…yyyyyyyyカート\""));
    // macOS draws an emoji wider than its letters are high.
    let wide = format!("[\"{}needle\"]", "😀".repeat(10));
    assert_eq!(seen(&wide, "needle", 16.), Some(format!("…{}needle\"", "😀".repeat(7))));
    // Across where it is looked for at once, in a character that is a few folded, and in a few that are one.
    for (query, found) in [("needle", "needle"), ("株", "㈱"), ("ガス", "ｶﾞｽ")] {
        for before in LOOKED_IN - 9..LOOKED_IN + 2 {
            let text = format!("[\"{}{found}\"]", "x".repeat(before));
            assert_eq!(
                seen(&text, query, 30.),
                Some(format!("…xxxxxxxx{found}\"")),
                "{query} at {before}"
            );
        }
    }
}

// A value is copied, and searched for as it is.
#[test]
fn a_long_text_searched_for_is_found_at_once() {
    let long = "0123456789".repeat(10_000);
    let tree = tree(read, &format!("[\"ab{long}\"]"));
    let started = Instant::now();
    let found = tree.locate(1, &long).expect("it is there");
    assert_eq!((found.before.len(), found.found.len()), (2, long.len()));
    assert!(started.elapsed() < Duration::from_secs(10), "{:?}", started.elapsed());
}

// A log is written on, and an object may have a name twice.
#[test]
fn a_value_is_where_it_was_in_the_file_read_again() {
    let before = tree(read, r#"{"a":{"x":[0]},"a":{"y":[1]},"b":[[2],3]}"#);
    let now = tree(read, r#"{"new":[9],"a":{"x":[0]},"a":{"y":[1]},"b":[[2],4,5]}"#);
    let places = before.places_in(&now, &[at(&before, "b[1] = 3")]);
    let mut places: Vec<(usize, usize)> = places.into_iter().collect();
    places.sort_unstable();
    // The whole, `a` and its `x`, the other `a` and its `y`, `b`, its first and, of what holds none, its second.
    assert_eq!(
        places,
        [(0, 0), (1, 3), (2, 4), (4, 6), (5, 7), (7, 9), (8, 10), (10, 12)]
    );

    let line = |text: &str| tree(read_lines, text);
    let (before, now) = (line("[1]\n[2]\n"), line("[1]\n[2]\n[3]\n"));
    let places = before.places_in(&now, &[]);
    assert_eq!(places.len(), 2);
    assert_eq!(now.known(places[&at(&before, "2: = [1]")]), "2: = [1]");
}

// Condition 4.
#[test]
fn the_way_to_a_value_is_copied_as_it_is_written_in_code_and_the_value_as_what_it_says() {
    let text = r#"{"items":[0,1,2,{"name":"a\n\"b\" \ud83d\ude00\u3042"}],"a b":[[true]],"名前１":{ "x" : 1 },"1st":2,"":3,"m²":4}"#;
    let whole = tree(read, text);
    for (path, value) in [
        ("items[3].name", "a\n\"b\" 😀あ"),
        ("items[1]", "1"),
        ("[\"a b\"][0][0]", "true"),
        ("名前１", r#"{ "x" : 1 }"#),
        ("名前１.x", "1"),
        ("[\"1st\"]", "2"),
        ("[\"\"]", "3"),
        ("[\"m²\"]", "4"),
        ("", text),
    ] {
        let at = (0..whole.nodes.len())
            .find(|&at| whole.path(at) == path)
            .unwrap_or_else(|| panic!("no {path}"));
        assert_eq!(whole.copied(at), value, "{path}");
    }

    let lines = tree(read_lines, "[1]\n{\"a\":[{\"b\":\"c\"}]}\n");
    let deepest = at(&lines, "2:a[0].b = \"c\"");
    assert_eq!(lines.path(deepest), "a[0].b", "from what its line holds");
    let half = tree(read, r#"["\ud83d!"]"#);
    assert_eq!(half.copied(1), "\u{fffd}!", "half of a character is none");
}

// Condition 5.
#[test]
fn a_json_that_breaks_the_grammar_is_a_text_with_the_line_it_breaks_it_on() {
    for (text, line) in [
        ("{\n  \"a\": 1,\n  \"b\": \n}", 4),
        ("{\n  \"a\": 1\n  \"b\": 2\n}\n", 3),
        ("[1, 2,\n]", 2),
        ("{\"a\": 1,}", 1),
        ("{\"a\": 'b'}", 1),
        ("{a: 1}", 1),
        ("[1]\n\n[2]", 3),
        ("[\n1\n\n\n", 2),
        ("[\"a\nb\"]", 1),
        ("[\"a\\x\"]", 1),
        ("[\"\\u12g4\"]", 1),
        ("[01]", 1),
        ("[1.]", 1),
        ("[.5]", 1),
        ("[+1]", 1),
        ("[1e]", 1),
        ("[-]", 1),
        ("[NaN]", 1),
        ("[tru]", 1),
        ("[1}", 1),
        ("// a\n{}", 1),
        // Blank, but not to JSON.
        ("{\n  \"a\": 1\n}\n\u{3000}\n", 4),
    ] {
        let why = format!("JSON の文法が間違っています（{line} 行目）。テキストで表示しています。");
        assert_eq!(
            read(text.into()),
            Contents::OnlyText { text: text.into(), why },
            "{text}"
        );
    }
    let Contents::OnlyText { why, .. } = read_lines("\n{\n  \"a\": 1\n}\n".into()) else {
        panic!("no line of it is JSON");
    };
    assert!(why.contains("（2 行目）"), "{why}");
    // Too large to be shown as a text.
    let Contents::Refused(why) = read(format!("[\n{}", " ".repeat(MAX_TEXT)).into()) else {
        panic!("it is refused");
    };
    assert!(why.contains("（1 行目）"), "{why}");
}

#[test]
fn what_has_nothing_in_it_is_a_text_and_what_is_no_text_is_not_read() {
    for read in [read, read_lines] {
        assert_eq!(read(Vec::new()), Contents::Text(String::new()));
        assert_eq!(read(b" \n".to_vec()), Contents::Text(" \n".into()));
        assert_eq!(read(b"[\"\0\"]".to_vec()), Contents::Unknown);
        assert_eq!(read(b"[\"\x82\xb1\"]".to_vec()), Contents::Unknown, "Shift_JIS");
    }
    // Past where a text is looked through for one, a NUL is what is no JSON, as it is in a log a computer that lost its
    // power leaves.
    let cut_off = format!("\"{}\"\n\0\0", "a".repeat(8000));
    let Contents::OnlyText { why, .. } = read(cut_off.clone().into()) else {
        panic!("it is a text");
    };
    assert!(why.contains("（2 行目）"), "{why}");
    let log = tree(read_lines, &cut_off);
    assert_eq!([log.kind(0), log.kind(1)], [Kind::Text, Kind::Broken]);
    let with_bom = tree(read, "\u{feff}{\"a\":1}");
    assert_eq!(rows(&with_bom, &with_bom.open_at_first()), ["a = 1"]);
}

// Condition 6.
#[test]
fn a_number_keeps_all_its_digits_as_they_are_written() {
    for number in [
        "12345678901234567890",
        "-0",
        "1.10",
        "0.1e-07",
        "1E400",
        "-3.14159265358979323846",
    ] {
        let tree = tree(read, &format!("[{number}]"));
        assert_eq!(tree.known(1), format!("[0] = {number}"));
        assert_eq!(tree.copied(1), number);
    }
}

#[test]
fn a_row_has_the_start_of_what_is_long_on_one_line() {
    let long = tree(
        read,
        &format!(
            r#"["{}","a\tb\u0001", {{ "a" :{}1 }}, {{  "a  \"  b":"1  2"  }}]"#,
            "あ".repeat(700),
            "\n ".repeat(9)
        ),
    );
    assert_eq!(long.drawn_value(1), format!("\"{}…\"", "あ".repeat(DRAWN_CHARACTERS)));
    assert_eq!(long.told_value(1), format!("\"{}\"", "あ".repeat(700)));
    assert_eq!(long.copied(1), "あ".repeat(700));
    assert_eq!(long.drawn_value(2), r#""a\tb\u0001""#);
    assert_eq!(long.drawn_value(3), r#"{ "a" : 1 }"#);
    assert_eq!(
        long.drawn_value(5),
        r#"{ "a  \"  b":"1  2" }"#,
        "its strings as they are"
    );
}

#[test]
fn a_row_tells_a_line_break_from_the_two_characters_it_is_written_with() {
    let tree = tree(read, r#"{"a":["C:\\new","C:\new","say \"hi\""],"b\\n":0,"b\n":0,"":0}"#);
    let values: Vec<String> = (2..5).map(|at| tree.drawn_value(at)).collect();
    assert_eq!(
        values,
        [r#""C:\\new""#, r#""C:\new""#, r#""say \"hi\"""#],
        "as JSON writes them"
    );
    let names: Vec<Option<String>> = (5..8).map(|at| tree.drawn_name(at)).collect();
    // The empty one is seen to be there.
    assert_eq!(names, [r"b\\n", r"b\n", r#""""#].map(|name| Some(name.to_owned())));
}

// Read by calling itself for what a value holds, it would run out of the stack.
#[test]
fn values_nested_deep_are_read() {
    let depth = 200_000;
    let deep = tree(read, &format!("{}{}", "[".repeat(depth), "]".repeat(depth)));
    assert_eq!(deep.nodes.len(), depth);
    assert_eq!(deep.holders(depth - 1).count(), depth - 1);
    assert_eq!(deep.rows(&vec![true; depth]).len(), depth - 1);
    assert_eq!(deep.path(3), "[0][0][0]");
    let unclosed = read("[".repeat(depth).into());
    assert!(matches!(unclosed, Contents::OnlyText { .. }), "it breaks the grammar");
}

#[test]
fn what_the_largest_json_is_read_into_is_an_answer_taken() {
    // As many values as are read, in as large a file, whose text is as long as it can be in the answer.
    let value = format!("\"{}\"", "\\\"".repeat(7));
    let text = format!("[{}]", vec![value; MAX_VALUES - 1].join(","));
    assert!(text.len() as u64 <= Format::by_id("json").unwrap().max_bytes);
    let contents = read(text.into());
    let answer = serde_json::to_vec(&contents).unwrap();
    // `MAX_ANSWER` of `reader.rs`.
    assert!(answer.len() < 64 * 1024 * 1024, "{}", answer.len());
    assert!(serde_json::from_slice::<Contents>(&answer).unwrap() == contents);

    let more = format!("[{}]", vec!["1"; MAX_VALUES].join(","));
    assert!(matches!(read(more.into()), Contents::Refused(_)));
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `gasho-ui` blocks of a reply as gasho-web's `components/reply-visuals/reply-visual.tsx` takes them
//! (4rtofl/Gasho.GPUI#536, #528).
//!
//! `fixtures/reply_visuals_check.json` is gasho-web's `test/fixtures/reply-visuals.json` (see `reply_visual_check.rs`).
//! `fixtures/reply_visuals_to_table.json` holds, for each block of it the check passes and for some more (`extra:`),
//! the table gasho-web's `lib/reply-visuals/table.ts` (`toTable`) makes of the block its `checkVisual` tidied, and
//! `fixtures/reply_visuals_format.json` what its `lib/reply-visuals/format.ts` (`formatters(format).full`) writes of
//! numbers: both written by running them, at 4rtofl/Gasho.Web@9027947.

use gasho_gpui_core::i18n::{ENGLISH, use_language_on_this_thread};
use gasho_gpui_core::markdown::{Block, Html, parse};
use gasho_gpui_core::reply_visual::{self, COMPONENTS, DATA_TABLE, Format, Table};
use serde_json::{Value, json};

fn fixtures() -> Vec<Value> {
    serde_json::from_str(include_str!("fixtures/reply_visuals_check.json")).unwrap()
}

fn fixture(name: &str) -> String {
    let all = fixtures();
    let f = all.iter().find(|f| f["name"] == name).unwrap();
    f["json"].as_str().unwrap().to_owned()
}

fn tables() -> Vec<Value> {
    serde_json::from_str(include_str!("fixtures/reply_visuals_to_table.json")).unwrap()
}

fn table_of(value: &Value) -> Table {
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().to_owned())
            .collect()
    };
    Table {
        head: strings(&value["head"]),
        rows: value["rows"].as_array().unwrap().iter().map(strings).collect(),
        numeric: value["numeric"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_bool().unwrap())
            .collect(),
        note: value["note"].as_str().map(str::to_owned),
    }
}

/// The figure of a block, the Beta feature `reply-data-table` On.
fn figure(code: &str) -> reply_visual::Visual {
    reply_visual::read_block(code, true)
        .visual
        .unwrap_or_else(|| panic!("not drawn: {code}"))
}

// gasho-web's `toTable` of the block its check tidied: dates in order and once, the keys of an object in the order of
// Object.keys, a currency's own decimal places, a delta rounded as `Math.round` rounds.
#[test]
fn every_block_the_check_passes_is_the_table_gasho_web_makes_of_it() {
    let all = tables();
    assert_eq!(all.len(), 38);
    for f in &all {
        let name = f["name"].as_str().unwrap();
        let visual = figure(f["json"].as_str().unwrap());
        assert_eq!(visual.table, table_of(&f["table"]), "{name}");
    }
    // Of each part.
    for (id, _) in COMPONENTS.iter().chain([&DATA_TABLE]) {
        assert!(
            all.iter().any(|f| figure(f["json"].as_str().unwrap()).component == *id),
            "{id}"
        );
    }
}

#[test]
fn numbers_are_written_as_gasho_web_s_format_writes_them() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("fixtures/reply_visuals_format.json")).unwrap();
    assert!(cases.len() > 400);
    for case in cases {
        let format = Format::read(Some(&case["format"])).unwrap();
        let value = case["value"].as_f64().unwrap();
        assert_eq!(
            format.full(value),
            case["full"].as_str().unwrap(),
            "{} of {value}",
            case["format"]
        );
    }
    // A currency with no digits is written with its own decimal places: none for the won, three for the dinar.
    let currency = |code: &str| Format::read(Some(&json!({ "style": "currency", "currency": code }))).unwrap();
    assert_eq!(currency("KRW").full(1234.56), "₩1,235");
    assert_eq!(currency("BHD").full(2.5), "BHD\u{a0}2.500");
}

// `VisualFrame`: its title and caption, where its numbers come from, and what 「JSON をコピー」 copies, the JSON its
// check tidied.
#[test]
fn a_figure_is_its_title_caption_and_source_and_the_json_its_check_tidied() {
    let code = fixture("scenario:cost:2");
    let read = reply_visual::read_block(&code, false);
    let visual = read.visual.unwrap();
    let block: Value = serde_json::from_str(&code).unwrap();
    assert_eq!(visual.component, block["component"]);
    assert_eq!(visual.title.as_deref(), block["title"].as_str());
    assert_eq!(visual.caption.as_deref(), block["caption"].as_str());
    assert_eq!(visual.source.as_deref(), block["source"].as_str());
    assert_eq!(read.check.block, Some(format!("```gasho-ui\n{}\n```", visual.json)));

    // With none of them: no heading.
    let untitled = figure(&fixture("warn:no-title-no-source"));
    assert_eq!((untitled.title, untitled.caption, untitled.source), (None, None, None));
}

#[test]
fn a_reply_s_gasho_ui_block_is_read_from_its_markdown() {
    let block = fixture("ok:stat-card-minimal");
    let reply = format!("今週のまとめです。\n\n```gasho-ui\n{block}\n```\n\n以上です。");
    let blocks = parse(&reply, Html::Skip);
    let [_, Block::CodeBlock { lang, code, .. }, _] = blocks.as_slice() else {
        panic!("{blocks:?}");
    };
    assert_eq!(lang, reply_visual::LANG);
    let visual = reply_visual::read_block(code, false).visual.unwrap();
    assert_eq!(visual.component, "stat-card");
    assert_eq!(visual.table.rows, [["マージした PR", "12", "9", ""]]);
}

/// The block of the parent issue (4rtofl/Gasho.Epic#851), with more rows.
fn data_table() -> Value {
    json!({ "component": "data-table", "title": "売れ筋の商品", "source": "売上の集計",
        "columns": [
            { "key": "name",    "label": "商品",  "type": "text", "primary": true },
            { "key": "revenue", "label": "売上",  "type": "number", "format": { "style": "currency" } },
            { "key": "trend",   "label": "14 日", "type": "sparkline" },
            { "key": "change",  "label": "増減",  "type": "delta", "goodWhen": "up" }
        ],
        "rows": [
            { "name": "A", "revenue": 1200, "trend": [3, 5, 4], "change": 3.2 },
            { "name": "B", "revenue": 98000, "trend": [12.25], "change": -0.45 },
            { "name": "C", "trend": [], "change": 0 },
            { "name": "D", "revenue": 5400, "change": null }
        ],
        "defaultSort": { "key": "revenue", "dir": "desc" } })
}

#[test]
fn a_data_table_is_a_figure_only_with_the_beta_feature() {
    let block = data_table().to_string();
    assert_eq!(reply_visual::read_block(&block, false).visual, None);
    let visual = figure(&block);
    assert_eq!(visual.component, "data-table");
    assert_eq!(visual.title.as_deref(), Some("売れ筋の商品"));
    assert_eq!(visual.source.as_deref(), Some("売上の集計"));
}

#[test]
fn a_data_table_s_columns_are_the_head_and_its_rows_in_the_order_of_default_sort() {
    let table = figure(&data_table().to_string()).table;
    assert_eq!(table.head, ["商品", "売上", "14 日", "増減"]);
    assert_eq!(table.numeric, [false, true, true, true]);
    // A number by its format, a sparkline as its first and last, a delta in percentage points (a half rounded up, as
    // `Math.round` rounds it); nothing in a cell goes last.
    assert_eq!(
        table.rows,
        [
            ["B", "￥98,000", "12.3", "-0.4%"],
            ["D", "￥5,400", "", ""],
            ["A", "￥1,200", "3 → 4", "+3.2%"],
            ["C", "", "", "0%"],
        ]
    );
    assert_eq!(table.note, None);

    let sorted = |key: &str, dir: Option<&str>| -> Vec<String> {
        let mut block = data_table();
        block["defaultSort"] = match dir {
            Some(dir) => json!({ "key": key, "dir": dir }),
            None => json!({ "key": key }),
        };
        let table = figure(&block.to_string()).table;
        table.rows.into_iter().map(|row| row[0].clone()).collect()
    };
    // Ascending when no direction is given.
    assert_eq!(sorted("revenue", None), ["A", "D", "B", "C"]);
    assert_eq!(sorted("name", Some("desc")), ["D", "C", "B", "A"]);
    assert_eq!(sorted("change", Some("desc")), ["A", "C", "B", "D"]);
    // Not by a sparkline, nor by a column there is not: as written.
    assert_eq!(sorted("trend", Some("desc")), ["A", "B", "C", "D"]);
    assert_eq!(sorted("price", Some("desc")), ["A", "B", "C", "D"]);

    // With no defaultSort, as written; the block's format when the column has none.
    let mut block = data_table();
    block.as_object_mut().unwrap().remove("defaultSort");
    block["format"] = json!({ "unit": "件" });
    block["columns"][1].as_object_mut().unwrap().remove("format");
    let table = figure(&block.to_string()).table;
    assert_eq!(table.rows[0], ["A", "1,200 件", "3 件 → 4 件", "+3.2%"]);
    assert_eq!(
        table.rows.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(),
        ["A", "B", "C", "D"]
    );

    // A text column takes numbers, written as JavaScript's `String` writes them (names, as a PR's number), and is
    // sorted in the natural order of its texts.
    let files = json!({ "component": "data-table",
        "columns": [{ "key": "f", "label": "ファイル", "type": "text" }, { "key": "d", "label": "増減", "type": "delta" }],
        "rows": [{ "f": "file10.rs", "d": -0.04 }, { "f": 1234.5, "d": -1.5 }, { "f": "file9.rs", "d": 0.05 }, { "f": 98 }],
        "defaultSort": { "key": "f" } });
    let table = figure(&files.to_string()).table;
    assert_eq!(
        table.rows,
        [
            ["98", ""],
            ["1234.5", "-1.5%"],
            ["file9.rs", "+0.1%"],
            ["file10.rs", "0%"]
        ]
    );
}

// As gasho-web's check: the blocks it does not pass are not figures.
#[test]
fn a_data_table_of_another_shape_or_past_its_limits_is_not_a_figure() {
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut block = data_table();
        change(&mut block);
        block
    };
    let column = |i: usize| json!({ "key": format!("c{i}"), "label": format!("C{i}"), "type": "number" });
    let rows = |n: usize| -> Vec<Value> { (0..n).map(|i| json!({ "c0": i })).collect() };
    let wrong = [
        changed(&|b| b["columns"] = json!([])),
        changed(&|b| drop(b.as_object_mut().unwrap().remove("columns"))),
        changed(&|b| drop(b.as_object_mut().unwrap().remove("rows"))),
        changed(&|b| b["rows"] = json!([])),
        changed(&|b| b["rows"] = json!({ "name": "A" })),
        changed(&|b| b["rows"][0] = json!(["A"])),
        changed(&|b| b["columns"][0]["type"] = json!("image")),
        changed(&|b| b["columns"][0]["key"] = json!("")),
        changed(&|b| b["columns"][0]["label"] = json!(3)),
        changed(&|b| b["columns"][0]["label"] = json!("")),
        changed(&|b| b["columns"][0]["primary"] = json!("yes")),
        changed(&|b| b["columns"][1]["key"] = json!("name")),
        changed(&|b| b["columns"][1]["format"] = json!({ "style": "money" })),
        changed(&|b| b["columns"][3]["goodWhen"] = json!("high")),
        // Of another shape, on a column that does not use it too.
        changed(&|b| b["columns"][0]["format"] = json!({ "style": "money" })),
        changed(&|b| b["columns"][1]["goodWhen"] = json!("sideways")),
        // A cell of another type than its column's.
        changed(&|b| b["rows"][0]["name"] = json!(true)),
        changed(&|b| b["rows"][0]["revenue"] = json!("1200")),
        changed(&|b| b["rows"][0]["trend"] = json!([1, "2"])),
        changed(&|b| b["rows"][0]["trend"] = json!(3)),
        changed(&|b| b["rows"][0]["change"] = json!("+3.2%")),
        changed(&|b| b["defaultSort"] = json!({ "key": 3 })),
        changed(&|b| b["defaultSort"] = json!({ "key": "" })),
        changed(&|b| b["defaultSort"] = json!({ "dir": "asc" })),
        changed(&|b| b["defaultSort"] = json!({ "key": "revenue", "dir": "down" })),
        changed(&|b| b["defaultSort"] = json!("revenue")),
        // Past 8 columns, 500 rows or 2000 cells.
        json!({ "component": "data-table", "columns": (0..9).map(column).collect::<Vec<_>>(), "rows": rows(1) }),
        json!({ "component": "data-table", "columns": [column(0)], "rows": rows(501) }),
        json!({ "component": "data-table", "columns": (0..5).map(column).collect::<Vec<_>>(), "rows": rows(401) }),
    ];
    for block in wrong {
        assert_eq!(
            reply_visual::read_block(&block.to_string(), true).visual,
            None,
            "{block}"
        );
    }
    // At the limits, it is one.
    let at = [
        json!({ "component": "data-table", "columns": (0..8).map(column).collect::<Vec<_>>(), "rows": rows(250) }),
        json!({ "component": "data-table", "columns": [column(0)], "rows": rows(500) }),
        changed(&|b| b["columns"][3]["goodWhen"] = json!("neither")),
        changed(&|b| b["columns"][3]["goodWhen"] = json!("down")),
        // A format or goodWhen of the right shape where the column does not use it is passed over, as the check
        // drops it.
        changed(&|b| b["columns"][0]["format"] = json!({ "style": "percent" })),
        changed(&|b| b["columns"][1]["goodWhen"] = json!("down")),
    ];
    for block in at {
        assert!(
            reply_visual::read_block(&block.to_string(), true).visual.is_some(),
            "{block}"
        );
    }
}

// As gasho-web's `ReplyVisual` (4rtofl/Gasho.GPUI#528): a block its check passes is drawn; one it does not, with what
// of it can be read and the part it names.
#[test]
fn a_block_is_drawn_when_its_check_passes_it_and_else_says_what_can_be_read() {
    let drawn = reply_visual::read_block(
        r#"{"component": "donut-chart", "title": "内訳", "data": [{"label": "a", "value": 1}]}"#,
        false,
    );
    assert!(drawn.check.ok);
    assert_eq!(drawn.visual.unwrap().title.as_deref(), Some("内訳"));
    assert_eq!((drawn.loose, drawn.named), (None, None));

    let not = reply_visual::read_block(
        r#"{"component": "bar-chart", "data": [{"label": "月", "a": "x"}]}"#,
        false,
    );
    assert!(!not.check.ok);
    assert_eq!(not.visual, None);
    assert_eq!(not.loose.unwrap().head, ["label", "a"]);
    assert_eq!(not.named, Some("Bar Chart"));
}

// As `VisualSkeleton`'s `/"component"\s*:\s*"([a-z-]+)"/`: the first part named, as far as the block is written, by
// its name when a reply can use it.
#[test]
fn a_block_being_written_is_named_by_the_part_it_names_first() {
    let named = reply_visual::named;
    assert_eq!(
        named("{\"v\": 1, \"component\" :\n \"bar-chart\", \"da", false),
        Some("Bar Chart")
    );
    // Not written to its end yet.
    assert_eq!(named(r#"{"component": "bar-ch"#, false), None);
    // Only of lowercase letters and hyphens: the next one that is.
    assert_eq!(
        named(r#"{"component": "Bar", "component": "funnel-chart""#, false),
        Some("Funnel Chart")
    );
    // A part a reply cannot use; the table only with the Beta feature.
    assert_eq!(
        named(r#"{"component": "pie-chart", "component": "bar-chart""#, false),
        None
    );
    assert_eq!(named(r#"{"component": "data-table""#, false), None);
    assert_eq!(named(r#"{"component": "data-table""#, true), Some("Data Table"));
}

// As `looseTable`: the first of `data`, `stages`, `stats`, `days`, `bars` and `rows` that is a list of objects, by the
// keys of its items (6 at most), its first 50 rows, a column of numbers in every item aligned to the right.
#[test]
fn what_of_a_block_can_be_read_is_a_table_of_its_first_list_of_objects() {
    let loose = reply_visual::loose_table;
    let table = loose(
        r#"{"data": [1, 2], "stages": [{"label": "月", "a": 1234.56}, {"label": "火", "b": {"x": [1, "y"]}, "a": 2, "c": true, "d": null}]}"#,
    )
    .unwrap();
    assert_eq!(table.head, ["label", "a", "b", "c", "d"]);
    assert_eq!(
        table.rows,
        [
            ["月", "1,234.6", "", "", ""],
            ["火", "2", r#"{"x":[1,"y"]}"#, "true", ""]
        ]
    );
    assert_eq!(table.numeric, [false, true, false, false, false]);
    assert_eq!(table.note, None);

    let mut items: Vec<Value> = (0..60)
        .map(|i| json!({"a": i, "b": i, "c": 0, "d": 0, "e": 0, "f": 0, "g": 0}))
        .collect();
    items[55]["b"] = json!("x");
    let table = loose(&json!({"rows": items}).to_string()).unwrap();
    assert_eq!(table.head, ["a", "b", "c", "d", "e", "f"]);
    assert_eq!(table.rows.len(), 50);
    assert_eq!(table.numeric, [true, false, true, true, true, true]);

    // Arrays are objects to JavaScript: their indexes are the keys.
    let table = loose(r#"{"bars": [[1, "a"], [2, "b"]]}"#).unwrap();
    assert_eq!(table.head, ["0", "1"]);
    assert_eq!(table.rows, [["1", "a"], ["2", "b"]]);

    // None: not JSON, no list of objects, and where gasho-web's reading throws (`null` read for a key).
    assert_eq!(loose("{"), None);
    assert_eq!(loose("[1]"), None);
    assert_eq!(loose(r#"{"data": [], "rows": [1]}"#), None);
    assert_eq!(loose(r#"{"data": [{"a": 1}, null]}"#), None);
}

#[test]
fn ticks_omit_units_compact_currency_and_keep_seconds() {
    let tick = |format: Value, n| Format::read(Some(&format)).unwrap().tick(n);
    assert_eq!(tick(json!({"unit":"件","digits":0}), 12_345.), "1.2万");
    assert_eq!(tick(json!({"style":"currency"}), 12_345.), "￥1.2万");
    assert_eq!(tick(json!({"style":"percent","digits":2}), 12.345), "12.35%");
    let time = |n| tick(json!({"style":"duration"}), n);
    assert_eq!(time(59.5), "1:00");
    assert_eq!(time(500.), "8:20");
    assert_eq!(time(3601.), "1:00:01");
}

#[test]
fn numbers_and_lengths_are_written_as_the_language_writes_them() {
    let full = |format: Value, n| Format::read(Some(&format)).unwrap().full(n);
    let tick = |format: Value, n| Format::read(Some(&format)).unwrap().tick(n);
    assert_eq!(full(json!({"style":"duration"}), 500.), "8 分 20 秒");
    use_language_on_this_thread(&ENGLISH);
    assert_eq!(full(json!({"style":"duration"}), 500.), "8 min 20 sec");
    assert_eq!(full(json!({"style":"duration"}), 3900.), "1 hr 5 min");
    assert_eq!(tick(json!({"digits":0}), 12_345.), "12.3K");
    assert_eq!(tick(json!({"digits":0}), 999_960.), "1M");
}

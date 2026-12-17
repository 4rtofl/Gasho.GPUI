// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `gasho-ui` blocks of a reply as tables (4rtofl/Gasho.GPUI#257).
//!
//! `fixtures/reply_visuals.json` holds the blocks of the prototype's `common/fixtures.json` (4rtofl/Gasho.Epic#647),
//! each with whether the check passes it, and, for those it passes, the table the prototype's `toTable` makes of it.
//! `fixtures/reply_visuals_format.json` holds what the prototype's `formatters(format).full` writes of numbers.
//! `fixtures/reply_visuals_table.json` holds the `data-table` blocks of gasho-web's `test/fixtures/reply-visuals.json`
//! (4rtofl/Gasho.Epic#851), each with whether its `check.ts` passes it, and, for those it passes, the block it makes of
//! it.

use gasho_gpui::markdown::{Block, Html, parse};
use gasho_gpui::reply_visual::{self, Format, TABLE_NOTICE, Table, Visual, WEB_NOTICE};
use serde_json::{Value, json};

fn fixtures() -> Vec<Value> {
    serde_json::from_str(include_str!("fixtures/reply_visuals.json")).unwrap()
}

fn fixture(name: &str) -> String {
    let all = fixtures();
    let f = all.iter().find(|f| f["name"] == name).unwrap();
    f["json"].as_str().unwrap().to_owned()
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

#[test]
fn every_block_the_check_passes_is_the_table_the_prototype_makes() {
    let all = fixtures();
    let passed: Vec<&Value> = all.iter().filter(|f| f["ok"] == true).collect();
    assert!(passed.len() >= 20);
    for f in passed {
        let name = f["name"].as_str().unwrap();
        let visual = reply_visual::read(f["json"].as_str().unwrap()).unwrap_or_else(|| panic!("{name} not read"));
        assert_eq!(visual.component, f["component"].as_str().unwrap(), "{name}");
        assert_eq!(visual.table, table_of(&f["table"]), "{name}");
    }
}

#[test]
fn every_component_has_a_block_the_check_passes() {
    let all = fixtures();
    for (id, _) in reply_visual::COMPONENTS {
        assert!(all.iter().any(|f| f["ok"] == true && f["component"] == id), "{id}");
    }
}

#[test]
fn a_block_not_json_nor_of_a_component_a_reply_uses_is_not_read() {
    for name in [
        // Not JSON.
        "scenario:broken:1",
        "err:comment",
        // Not an object.
        "err:not-object",
        // No component, or one there is not.
        "err:no-component",
        "scenario:broken:2",
        // Components a reply cannot use.
        "scenario:broken:4",
        "err:pull-to-refresh",
        // Past 64 KB.
        "err:too-large",
    ] {
        assert_eq!(reply_visual::read(&fixture(name)), None, "{name}");
    }
}

#[test]
fn a_block_lacking_what_its_table_needs_or_with_it_of_another_type_is_not_read() {
    for name in [
        // `"value": "40"`: a string.
        "scenario:broken:3",
        "err:area-ranges-shape",
        "err:format-digits",
        "err:earnings-bad-currency",
        "err:v2",
    ] {
        assert_eq!(reply_visual::read(&fixture(name)), None, "{name}");
    }
    let lacking = [
        json!({"component": "stat-card", "stats": []}),
        json!({"component": "stat-card", "stats": [{"label": "a"}]}),
        json!({"component": "stat-card", "stats": [{"label": "a", "value": 1, "previous": "1"}]}),
        json!({"component": "bar-chart", "data": [{"label": "a", "x": 1}]}),
        json!({"component": "bar-chart", "series": [{"key": "x", "label": "X"}], "data": [{"label": "a", "x": "1"}]}),
        json!({"component": "bar-chart", "variant": "side", "series": [{"key": "x", "label": "X"}], "data": [{"label": "a"}]}),
        json!({"component": "donut-chart", "data": [{"label": 1, "value": 1}]}),
        json!({"component": "funnel-chart", "stages": {"a": 1}}),
        json!({"component": "interactive-area-chart", "ranges": {}}),
        json!({"component": "interactive-area-chart", "ranges": {"7D": [{"date": "2026-01-01"}]}}),
        json!({"component": "activity-heatmap", "days": [{"date": "2026-01-01", "value": 1}], "unit": 3}),
        json!({"component": "traffic-card", "channels": [{"id": "a", "label": "A"}], "ranges": []}),
        json!({"component": "traffic-card", "channels": [{"id": "a", "label": "A"}],
               "ranges": [{"label": "日", "points": [{"label": "1", "values": {"a": "2"}}]}]}),
        json!({"component": "earnings", "periods": [{"label": "7 日", "sources": [{"label": "a"}]}]}),
        json!({"component": "earnings", "currency": "yen", "periods": [{"label": "7 日", "sources": []}]}),
        json!({"component": "candlestick-chart", "bars": [{"time": "2026-01-01", "open": 1, "high": 2, "low": 0}]}),
        json!({"component": "donut-chart", "title": 3, "data": [{"label": "a", "value": 1}]}),
        json!({"component": "donut-chart", "format": {"style": "money"}, "data": [{"label": "a", "value": 1}]}),
        json!({"component": "donut-chart", "format": {"compact": "yes"}, "data": [{"label": "a", "value": 1}]}),
    ];
    for block in lacking {
        assert_eq!(reply_visual::read(&block.to_string()), None, "{block}");
    }
}

#[test]
fn a_block_is_read_as_its_title_caption_and_source() {
    let visual = reply_visual::read(&fixture("scenario:cost:2")).unwrap();
    let block: Value = serde_json::from_str(&fixture("scenario:cost:2")).unwrap();
    assert_eq!(visual.title, block["title"].as_str().unwrap());
    assert_eq!(visual.caption.as_deref(), block["caption"].as_str());
    assert_eq!(visual.source.as_deref(), block["source"].as_str());
    assert_eq!(WEB_NOTICE, "図は Web の画面で表示されます");

    // With no title, the component's name.
    let untitled = reply_visual::read(&fixture("warn:no-title-no-source")).unwrap();
    assert_eq!(untitled.title, "Donut Chart");
    assert_eq!((untitled.caption, untitled.source), (None, None));
    let empty = json!({"component": "funnel-chart", "title": " ", "stages": [{"label": "a", "value": 1}]});
    assert_eq!(reply_visual::read(&empty.to_string()).unwrap().title, "Funnel Chart");
}

#[test]
fn only_a_code_block_of_gasho_ui_is_read() {
    let block = fixture("ok:stat-card-minimal");
    assert!(reply_visual::of_code_block(Some("gasho-ui"), &block, false).is_some());
    assert_eq!(reply_visual::of_code_block(Some("json"), &block, true), None);
    assert_eq!(reply_visual::of_code_block(None, &block, true), None);

    // As the reply's Markdown reads it.
    let reply = format!("今週のまとめです。\n\n```gasho-ui\n{block}\n```\n\n以上です。");
    let blocks = parse(&reply, Html::Skip);
    let [_, Block::CodeBlock { lang, code, .. }, _] = blocks.as_slice() else {
        panic!("{blocks:?}");
    };
    let Visual { component, table, .. } = reply_visual::of_code_block(Some(lang), code, false).unwrap();
    assert_eq!(component, "stat-card");
    assert_eq!(table.rows, [["マージした PR", "12", "9", ""]]);
}

#[test]
fn each_component_s_table() {
    let read = |block: Value| reply_visual::read(&block.to_string()).unwrap().table;

    let stats = read(json!({"component": "stat-card", "format": {"unit": "本"}, "stats": [
        {"label": "PR", "value": 23, "previous": 17, "period": "今週"},
        {"label": "費用", "value": 18420, "format": {"style": "currency"}},
    ]}));
    assert_eq!(stats.head, ["項目", "値", "前の値", "期間"]);
    assert_eq!(
        stats.rows,
        [["PR", "23 本", "17 本", "今週"], ["費用", "￥18,420", "", ""]]
    );

    let bars = read(json!({"component": "bar-chart", "variant": "stacked",
        "series": [{"key": "a", "label": "A"}, {"key": "b", "label": "B"}],
        "data": [{"label": "x", "a": 1.25, "b": 2}, {"label": "y", "a": 3}]}));
    assert_eq!(bars.head, ["項目", "A", "B", "合計"]);
    assert_eq!(bars.rows, [["x", "1.3", "2", "3.3"], ["y", "3", "0", "3"]]);
    assert_eq!(bars.numeric, [false, true, true, true]);

    let donut = read(json!({"component": "donut-chart", "data": [
        {"label": "a", "value": 1}, {"label": "b", "value": 2}, {"label": "c", "value": -1}]}));
    assert_eq!(
        donut.rows,
        [["a", "1", "33.3%"], ["b", "2", "66.7%"], ["c", "-1", "0%"]]
    );
    assert_eq!(donut.note.as_deref(), Some("合計 3"));

    let funnel = read(json!({"component": "funnel-chart", "stages": [
        {"label": "a", "value": 0}, {"label": "b", "value": 4}, {"label": "c", "value": 1}]}));
    assert_eq!(
        funnel.rows,
        [["a", "0", "", ""], ["b", "4", "", ""], ["c", "1", "25%", ""]]
    );

    let points: Vec<Value> = (1..=20)
        .map(|d| json!({"date": format!("2026-01-{d:02}"), "value": d * 60}))
        .collect();
    let area = read(
        json!({"component": "interactive-area-chart", "format": {"style": "duration"}, "defaultRange": "30D",
        "ranges": {"7D": [{"date": "2026-01-01", "value": 1}], "30D": points, "90D": []}}),
    );
    assert_eq!(area.rows.len(), 14);
    assert_eq!(area.rows[0], ["2026-01-07", "7 分"]);
    assert_eq!(
        area.note.as_deref(),
        Some("期間「30D」を表にしています（ほかに 7D・90D）。直近の 14 点だけ（全 20 点）"),
    );
    // As JavaScript's Object.keys orders them: the array indices first.
    let indices = read(json!({"component": "interactive-area-chart", "defaultRange": "none",
        "ranges": {"week": [], "30": [], "7": [{"date": "2026-01-01", "value": 1}]}}));
    assert_eq!(
        indices.note.as_deref(),
        Some("期間「7」を表にしています（ほかに 30・week）")
    );

    let heatmap = read(json!({"component": "activity-heatmap", "days": [
        {"date": "2026-01-01", "value": 2}, {"date": "2026-01-02", "value": 0}, {"date": "2026-01-03", "value": 2}]}));
    assert_eq!(heatmap.head, ["日付", "値"]);
    assert_eq!(
        heatmap.rows,
        [["2026-01-01", "2"], ["2026-01-03", "2"], ["2026-01-02", "0"]]
    );
    assert_eq!(
        heatmap.note.as_deref(),
        Some("2026-01-01 〜 2026-01-03：合計 4、2 日に活動（多い 7 日を表にしています）"),
    );

    let traffic = read(json!({"component": "traffic-card",
        "channels": [{"id": "a", "label": "A"}, {"id": "b", "label": "B"}],
        "ranges": [{"id": "d", "label": "日", "points": [{"label": "1/1", "values": {"a": 1}}]}]}));
    assert_eq!(traffic.head, ["区間", "A", "B", "合計"]);
    assert_eq!(traffic.rows, [["1/1", "1", "0", "1"]]);
    assert_eq!(traffic.note, None);

    let earnings = read(json!({"component": "earnings", "currency": "USD", "periods": [
        {"label": "空", "sources": []},
        {"label": "7 日", "previous": 10, "sources": [
            {"label": "a", "amount": 3, "change": 12.34}, {"label": "b", "amount": 1, "change": -0.5}]}]}));
    assert_eq!(
        earnings.rows,
        [["a", "$3.00", "75%", "+12.3%"], ["b", "$1.00", "25%", "-0.5%"]]
    );
    assert_eq!(earnings.note.as_deref(), Some("7 日：合計 $4.00（前の期間 $10.00）"));

    let bars: Vec<Value> = (1..=12)
        .map(|d| json!({"time": format!("2026-01-{d:02}"), "open": 1000.5, "high": 1010, "low": 990, "close": 1001, "volume": 12345}))
        .collect();
    let candles = read(json!({"component": "candlestick-chart", "symbol": "X", "currency": "JPY", "bars": bars}));
    assert_eq!(candles.rows.len(), 10);
    assert_eq!(
        candles.rows[0],
        ["2026-01-03", "￥1,001", "￥1,010", "￥990", "￥1,001", "12,345"]
    );
    assert_eq!(
        candles.note.as_deref(),
        Some("直近の 10 本を表にしています（全 12 本）")
    );
}

#[test]
fn numbers_are_written_as_the_prototype_s_format_writes_them() {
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
fn a_data_table_is_read_only_with_the_beta_feature() {
    let block = data_table().to_string();
    assert_eq!(reply_visual::read(&block), None);
    assert_eq!(reply_visual::read_with(&block, false), None);
    assert_eq!(reply_visual::of_code_block(Some("gasho-ui"), &block, false), None);
    let visual = reply_visual::of_code_block(Some("gasho-ui"), &block, true).unwrap();
    assert_eq!(visual.component, "data-table");
    assert_eq!(visual.title, "売れ筋の商品");
    assert_eq!(visual.source.as_deref(), Some("売上の集計"));
    assert_eq!(visual.notice(), TABLE_NOTICE);
    assert_eq!(TABLE_NOTICE, "並べ替えと検索は Web の画面でできます");
    // The other components say the chart is the Web screen's, with the feature or without it.
    let donut = reply_visual::read_with(&fixture("warn:no-title-no-source"), true).unwrap();
    assert_eq!(donut.notice(), WEB_NOTICE);
    // With no title, the component's name.
    let mut untitled = data_table();
    untitled.as_object_mut().unwrap().remove("title");
    assert_eq!(
        reply_visual::read_with(&untitled.to_string(), true).unwrap().title,
        "Data Table"
    );
}

#[test]
fn a_data_table_s_columns_are_the_head_and_its_rows_in_the_order_of_default_sort() {
    let table = reply_visual::read_with(&data_table().to_string(), true).unwrap().table;
    assert_eq!(table.head, ["商品", "売上", "14 日", "増減"]);
    assert_eq!(table.numeric, [false, true, true, true]);
    // A number by its format, a sparkline as its first and last, a delta in percentage points; nothing in a cell
    // goes last.
    assert_eq!(
        table.rows,
        [
            ["B", "￥98,000", "12.3", "-0.5%"],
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
        let table = reply_visual::read_with(&block.to_string(), true).unwrap().table;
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
    let table = reply_visual::read_with(&block.to_string(), true).unwrap().table;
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
    let table = reply_visual::read_with(&files.to_string(), true).unwrap().table;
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

#[test]
fn a_data_table_of_another_shape_or_past_its_limits_is_not_read() {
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
        assert_eq!(reply_visual::read_with(&block.to_string(), true), None, "{block}");
    }
    // At the limits, it is read.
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
        assert!(reply_visual::read_with(&block.to_string(), true).is_some(), "{block}");
    }
}

fn table_fixtures() -> Vec<Value> {
    serde_json::from_str(include_str!("fixtures/reply_visuals_table.json")).unwrap()
}

fn table_fixture(name: &str) -> String {
    let all = table_fixtures();
    let f = all.iter().find(|f| f["name"] == name).unwrap();
    f["json"].as_str().unwrap().to_owned()
}

#[test]
fn a_data_table_reads_where_gasho_web_s_check_passes_it_and_as_the_block_it_makes() {
    let all = table_fixtures();
    assert_eq!(all.len(), 19);
    for f in &all {
        let name = f["name"].as_str().unwrap();
        let json = f["json"].as_str().unwrap();
        // The check passes what it only warns of.
        let on = f["off"]
            .as_array()
            .is_none_or(|off| !off.contains(&json!("reply-data-table")));
        let visual = reply_visual::read_with(json, on);
        if f["ok"] != true {
            assert_eq!(visual, None, "{name}");
            continue;
        }
        let visual = visual.unwrap_or_else(|| panic!("{name} not read"));
        assert_eq!(visual.component, "data-table", "{name}");
        // The block the check makes of it is the same table.
        let block = f["block"].as_str().unwrap();
        let code = block
            .strip_prefix("```gasho-ui\n")
            .and_then(|b| b.trim_end().strip_suffix("```"))
            .unwrap_or_else(|| panic!("{name}: {block}"));
        assert_eq!(reply_visual::read_with(code, true), Some(visual.clone()), "{name}");
        let block: Value = serde_json::from_str(json).unwrap();
        assert_eq!(
            visual.table.rows.len(),
            block["rows"].as_array().unwrap().len(),
            "{name}"
        );
    }
    // Off, not even the blocks it passes are read.
    for f in all.iter().filter(|f| f["ok"] == true) {
        assert_eq!(reply_visual::read_with(f["json"].as_str().unwrap(), false), None);
    }
}

#[test]
fn gasho_web_s_data_tables_are_written_as_it_writes_them() {
    let read = |name: &str| reply_visual::read_with(&table_fixture(name), true).unwrap();

    let tests = read("ok:table-four-types");
    assert_eq!(tests.title, "リポジトリごとの試験");
    assert_eq!(tests.caption.as_deref(), Some("直近 14 日"));
    assert_eq!(
        tests.table.head,
        ["リポジトリ", "試験の数", "所要時間", "14 日の失敗", "失敗の増減"]
    );
    // By the number of tests, the most first.
    assert_eq!(tests.table.rows[0][0], "Legacy");
    let daemon = tests.table.rows.iter().find(|r| r[0] == "Daemon").unwrap();
    assert_eq!(daemon, &["Daemon", "40 件", "1 分", "2 → 7", "-14%"]);
    let protocol = tests.table.rows.iter().find(|r| r[0] == "Protocol").unwrap();
    assert_eq!(protocol[4], "0%");

    let deps = read("ok:table-minimal");
    assert_eq!(
        deps.table.rows,
        [
            ["react", "19.2.0", "7.4 KB"],
            ["framer-motion", "12.4.1", "118 KB"],
            ["lucide-react", "0.511.0", ""],
        ]
    );

    // A sparkline of one number, a cell of null, a defaultSort with no direction: ascending.
    let costs = read("warn:table-delta-goodwhen");
    assert_eq!(
        costs.table.rows,
        [["b", "-1.5%", "1 → 3"], ["a", "+3.2%", "1"], ["c", "", ""]]
    );
    // Not by a sparkline: as written. A number in a text column as JavaScript's `String` writes it.
    let sparkline = read("warn:table-sort-sparkline");
    assert_eq!(sparkline.table.rows, [["a", "1 件 → 2 件"], ["2", "3 件 → 1 件"]]);
    // By a column there is not: as written.
    let unused = read("warn:table-unused");
    assert_eq!(unused.table.rows, [["a", "1"], ["b", "2"]]);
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
    assert_eq!(drawn.visual.unwrap().title, "内訳");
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

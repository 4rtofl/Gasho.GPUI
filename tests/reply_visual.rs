//! The `gasho-ui` blocks of a reply as tables (4rtofl/Gasho.GPUI#257).
//!
//! `fixtures/reply_visuals.json` holds the blocks of the prototype's `common/fixtures.json` (4rtofl/Gasho.Epic#647),
//! each with whether the check passes it, and, for those it passes, the table the prototype's `toTable` makes of it.
//! `fixtures/reply_visuals_format.json` holds what the prototype's `formatters(format).full` writes of numbers.

use gasho_gpui::markdown::{Block, Html, parse};
use gasho_gpui::reply_visual::{self, Format, Table, Visual, WEB_NOTICE};
use gasho_gpui::state::{BETA_FEATURES, Machines, REPLY_VISUALS};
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
    assert!(reply_visual::of_code_block(Some("gasho-ui"), &block).is_some());
    assert_eq!(reply_visual::of_code_block(Some("json"), &block), None);
    assert_eq!(reply_visual::of_code_block(None, &block), None);

    // As the reply's Markdown reads it.
    let reply = format!("今週のまとめです。\n\n```gasho-ui\n{block}\n```\n\n以上です。");
    let blocks = parse(&reply, Html::Skip);
    let [_, Block::CodeBlock { lang, code }, _] = blocks.as_slice() else {
        panic!("{blocks:?}");
    };
    let Visual { component, table, .. } = reply_visual::of_code_block(Some(lang), code).unwrap();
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

#[test]
fn reply_visuals_is_a_beta_feature_this_app_uses_while_it_is_on() {
    assert_eq!(REPLY_VISUALS, "reply-visuals");
    assert!(BETA_FEATURES.contains(&REPLY_VISUALS));
    let mut machines = Machines::default();
    let beta = |on: bool| {
        json!({"type": "beta", "beta": {
            "channel": "beta",
            "features": [{
                "id": "reply-visuals", "name": "返答の中の図", "description": "",
                "epic": "4rtofl/Gasho.Epic#647", "status": "trial", "default": false,
                "requires": {}, "on": on, "chosen": true, "enabled": on, "missing": []
            }],
            "concluded": []
        }})
    };
    assert!(!machines.beta_enabled(REPLY_VISUALS));
    machines.apply(serde_json::from_value(beta(true)).unwrap());
    assert!(machines.beta_enabled(REPLY_VISUALS));
    machines.apply(serde_json::from_value(beta(false)).unwrap());
    assert!(!machines.beta_enabled(REPLY_VISUALS));
}

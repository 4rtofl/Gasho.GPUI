// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A reply's `data-table` as gasho-web's `components/reply-visuals/data-table-figure.tsx` draws it: EGPUI's
//! DataTable, sorted by a column's heading (not a sparkline's), searched and counted when it has more than 10 rows,
//! shown 20 rows at a time, and cards on a narrow screen. No row is selected nor pressed. A sparkline is drawn in the
//! first colour of the figures, a delta as a pill green, red or grey as its goodWhen says. It grows with its rows, its
//! text wrapping, in place of scrolling in the reply's own scroll.

use std::hash::{DefaultHasher, Hash, Hasher};

use egpui::TailwindText;
use egpui::data_table::{
    CellValue, ColumnAlign, ColumnWidth, DataTable, DataTableColumn, DataTableRow, DeltaPill, Density, GoodWhen, RowId,
    Sort, Sparkline,
};
use gasho_gpui::i18n;
use gasho_gpui::reply_visual::Format;
use gasho_gpui::reply_visual::table::{SortValue, cell_text, sort_value};
use gpui::{AnyElement, App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};
use serde_json::Value;

use super::body::SERIES;
use crate::ui::theme::{BACKGROUND, NEUTRAL_400, rgb};

/// The rows shown at first, and more each time.
const PAGE: usize = 20;
/// The rows past which a search box is shown.
const SEARCH_FROM: usize = 10;

/// A row as the table takes it: its place in the block as its id (a column may be keyed "id").
struct Row {
    id: usize,
    cells: Value,
}

impl DataTableRow for Row {
    fn id(&self) -> RowId {
        self.id.into()
    }
}

/// The table of a block: one of its own, made again when the block changes.
#[derive(IntoElement)]
pub(super) struct TableFigure {
    pub(super) id: SharedString,
    pub(super) spec: Value,
    pub(super) animate: bool,
}

impl RenderOnce for TableFigure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut hash = DefaultHasher::new();
        self.spec.to_string().hash(&mut hash);
        let key = SharedString::from(format!("{}-{:x}", self.id, hash.finish()));
        let Self { id, spec, animate } = self;
        window.use_keyed_state(key, cx, move |window, cx| table(id, &spec, animate, window, cx))
    }
}

fn table(
    id: SharedString,
    spec: &Value,
    animate: bool,
    window: &mut Window,
    cx: &mut gpui::Context<DataTable<Row>>,
) -> DataTable<Row> {
    let block = Format::read(spec.get("format")).unwrap_or_default();
    let columns = spec["columns"].as_array().map(Vec::as_slice).unwrap_or_default();
    let primary = columns.iter().position(|c| c["primary"] == true).unwrap_or(0);
    let rows: Vec<Row> = spec["rows"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(id, cells)| Row {
            id,
            cells: cells.clone(),
        })
        .collect();
    let many = rows.len() > SEARCH_FROM;
    let columns: Vec<_> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| column(&id, c, i == primary, &block, animate))
        .collect();
    DataTable::new(id, rows, columns, window, cx)
        .selectable(false)
        .searchable(many)
        // A short table has no toolbar: its rows are counted at a glance.
        .show_count(many)
        .search_placeholder(i18n::text("visuals-rows-search"))
        .labels(|l| {
            l.count = |n| i18n::text_with("visuals-rows-count", [("count", i18n::plain(n))]);
            l.selected = |n| i18n::text_with("visuals-rows-selected", [("count", i18n::plain(n))]);
            l.clear_selection = i18n::text("visuals-rows-clear-selection").into();
            l.default_order = i18n::text("visuals-rows-default-order").into();
            l.sort_by = |header| i18n::text_with("visuals-rows-sort-by", [("column", header.into())]);
            l.no_results = i18n::text("visuals-rows-no-results").into();
            l.empty = i18n::text("visuals-rows-empty").into();
            l.no_matches = |query| i18n::text_with("visuals-rows-no-matches", [("query", query.into())]);
            l.clear_search = i18n::text("visuals-rows-clear-search").into();
            l.showing = |shown, total| {
                i18n::text_with(
                    "visuals-rows-showing",
                    [("shown", i18n::plain(shown)), ("total", i18n::plain(total))],
                )
            };
            l.show_more = |n| i18n::text_with("visuals-rows-show-more", [("count", i18n::plain(n))]);
        })
        .default_sort(default_sort(spec))
        .page_size(PAGE)
        // Web's `maxHeight={Infinity}`, its text cells breaking.
        .wrap_rows()
        .density(Density::Compact)
        .background(BACKGROUND())
}

fn default_sort(spec: &Value) -> Option<Sort> {
    let sort = spec.get("defaultSort")?;
    let key = sort["key"].as_str()?.to_owned();
    Some(if sort["dir"] == "desc" {
        Sort::desc(key)
    } else {
        Sort::asc(key)
    })
}

/// A cell with nothing in it.
fn empty() -> AnyElement {
    div().text_color(NEUTRAL_400()).child("—").into_any_element()
}

fn column(table: &SharedString, spec: &Value, primary: bool, block: &Format, animate: bool) -> DataTableColumn<Row> {
    let key = spec["key"].as_str().unwrap_or_default().to_owned();
    let label = spec["label"].as_str().unwrap_or_default().to_owned();
    let accessor = {
        let (spec, key) = (spec.clone(), key.clone());
        move |row: &Row| match sort_value(&spec, row.cells.get(&key)) {
            Some(SortValue::Text(text)) => CellValue::Text(text.into()),
            Some(SortValue::Number(n)) => CellValue::Number(n),
            None => CellValue::Null,
        }
    };
    let base = DataTableColumn::new(key.clone(), label)
        .primary(primary)
        .accessor(accessor);
    let (spec, block) = (spec.clone(), block.clone());
    match spec["type"].as_str() {
        Some("number") => base
            .align(ColumnAlign::Right)
            .cell(
                move |row: &Row, _: &mut Window, _: &mut App| match row.cells.get(&key) {
                    None => empty(),
                    Some(v) => div()
                        .whitespace_nowrap()
                        .tw_tabular_nums()
                        .child(cell_text(&spec, Some(v), &block))
                        .into_any_element(),
                },
            ),
        Some("delta") => {
            let good_when = match spec["goodWhen"].as_str() {
                Some("down") => GoodWhen::Down,
                Some("neither") => GoodWhen::Neither,
                _ => GoodWhen::Up,
            };
            base.align(ColumnAlign::Right).width(ColumnWidth::Px(104.)).cell(
                move |row: &Row, _: &mut Window, _: &mut App| match row.cells.get(&key).and_then(Value::as_f64) {
                    Some(v) => DeltaPill::new(v as f32).good_when(good_when).into_any_element(),
                    None => empty(),
                },
            )
        }
        Some("sparkline") => {
            let table = table.clone();
            base.sortable(false)
                // On a card, beside another cell: a line as wide as the card says no more.
                .width(ColumnWidth::Px(128.))
                .cell(move |row: &Row, _: &mut Window, _: &mut App| {
                    let points: Vec<f64> = row.cells[&key]
                        .as_array()
                        .map(|a| a.iter().filter_map(Value::as_f64).collect())
                        .unwrap_or_default();
                    match points.as_slice() {
                        [] => empty(),
                        // One point is its value: no line.
                        [_] => div()
                            .tw_tabular_nums()
                            .child(cell_text(&spec, row.cells.get(&key), &block))
                            .into_any_element(),
                        _ => Sparkline::new(
                            SharedString::from(format!("{table}-{}-{key}", row.id)),
                            points.iter().map(|&n| n as f32),
                        )
                        .width(104.)
                        .color(rgb(SERIES[0]))
                        .animated(animate)
                        .into_any_element(),
                    }
                })
        }
        _ => base.cell(
            move |row: &Row, _: &mut Window, _: &mut App| match row.cells.get(&key) {
                None => empty(),
                Some(v) => div().child(cell_text(&spec, Some(v), &block)).into_any_element(),
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_default_sort_is_the_block_s() {
        assert_eq!(default_sort(&json!({})), None);
        let sort = |dir| default_sort(&json!({"defaultSort": {"key": "n", "dir": dir}}));
        assert_eq!(sort("desc"), Some(Sort::desc("n")));
        assert_eq!(sort("asc"), Some(Sort::asc("n")));
    }
}

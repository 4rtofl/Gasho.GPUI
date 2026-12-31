// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A reply's `data-table` as gasho-web's `components/reply-visuals/data-table-figure.tsx` draws it: EGPUI's
//! DataTable, sorted by a column's heading (not a sparkline's), searched and counted when it has more than 10 rows,
//! shown 20 rows at a time, and cards on a narrow screen. No row is selected nor pressed. A sparkline is drawn in the
//! first colour of the figures, a delta as a pill green, red or grey as its goodWhen says. It grows with its rows, its
//! text wrapping, in place of scrolling in the reply's own scroll.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};

use egpui::TailwindText;
use egpui::data_table::{
    CellValue, ColumnAlign, ColumnWidth, DataTable, DataTableColumn, DataTableRow, DeltaPill, Density, GoodWhen, RowId,
    Sort, Sparkline,
};
use gasho_gpui::i18n;
use gasho_gpui::reply_visual::Format;
use gasho_gpui::reply_visual::table::{SortValue, cell_text, sort_value};
use gpui::{
    App, Entity, Focusable as _, IntoElement, RenderOnce, SharedString, StyledText, WeakFocusHandle, Window, div,
    prelude::*, px,
};
use serde_json::Value;

use super::body::SERIES;
use crate::ui::conversation_pick::{Copied, Kind, Mark, Path, Picked, TextPicks};
use crate::ui::input::{InputEvent, Placeholder, TextInput};
use crate::ui::theme::{BACKGROUND, MUTED_FG, NEUTRAL_400, overlay, quiet_button, rgb};
use crate::ui::touch;

/// The rows shown at first, and more each time.
const PAGE: usize = 20;
/// The rows past which a search box is shown.
const SEARCH_FROM: usize = 10;

/// What the search box says while empty.
const SEARCH: &str = "visuals-rows-search";
/// What the button that empties it says, where no row says what is typed in it.
const CLEAR: &str = "visuals-rows-clear-search";

/// A row as the table takes it: its place in the block as its id (a column may be keyed "id").
#[derive(Clone)]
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
    /// The OS asks for less motion: the rows do not move to their new order.
    pub(super) reduced: bool,
    pub(super) texts: Texts,
}

/// Where the text of the table's cells is picked from with the mouse (its rows are `tr`s, its cells `td`s), but what a
/// line's axis says, which EGPUI draws.
#[derive(Clone)]
pub(super) struct Texts {
    pub(super) picks: TextPicks,
    pub(super) table: Path,
}

impl Texts {
    /// `text`, what the cell of `column` in `row` of the table `id` says.
    fn cell(&self, id: &str, row: &Row, column: &str, text: impl Into<SharedString>) -> Picked<StyledText> {
        let (text, key) = (text.into(), SharedString::from(format!("{id}-{}-{column}", row.id)));
        let path = (self.table)
            .inside(format!("{id}-r{}", row.id), Kind::Block)
            .inside(key.clone(), Kind::Cell);
        let mark = Mark::new(key, text.clone(), path, Copied::Drawn);
        self.picks.piece(StyledText::new(text), mark)
    }
}

impl RenderOnce for TableFigure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut hash = DefaultHasher::new();
        self.spec.to_string().hash(&mut hash);
        // Its cells say where they are drawn to the picks it was made with.
        self.texts.picks.place().hash(&mut hash);
        let key = SharedString::from(format!("{}-{:x}", self.id, hash.finish()));
        window.use_keyed_state(key, cx, move |window, cx| table(self, window, cx))
    }
}

fn table(figure: TableFigure, window: &mut Window, cx: &mut gpui::Context<DataTable<Row>>) -> DataTable<Row> {
    let TableFigure {
        id,
        spec,
        animate,
        reduced,
        texts,
    } = figure;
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
    let search = (many && touch::on()).then(|| search_box(&rows, columns, cx));
    let columns: Vec<_> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| column(&id, c, i == primary, &block, animate, &texts))
        .collect();
    let table = DataTable::new(id, rows, columns, window, cx)
        .selectable(false)
        .searchable(many && !touch::on())
        // A short table has no toolbar: its rows are counted at a glance.
        .show_count(many)
        .search_placeholder(i18n::text(SEARCH))
        .labels(|l| {
            l.count = |n| i18n::text_with("visuals-rows-count", [("count", i18n::plain(n))]);
            l.selected = |n| i18n::text_with("visuals-rows-selected", [("count", i18n::plain(n))]);
            l.clear_selection = i18n::text("visuals-rows-clear-selection").into();
            l.default_order = i18n::text("visuals-rows-default-order").into();
            l.sort_by = |header| i18n::text_with("visuals-rows-sort-by", [("column", header.into())]);
            l.no_results = i18n::text("visuals-rows-no-results").into();
            l.empty = i18n::text("visuals-rows-empty").into();
            l.no_matches = |query| i18n::text_with("visuals-rows-no-matches", [("query", query.into())]);
            l.clear_search = i18n::text(CLEAR).into();
            l.showing = |shown, total| {
                i18n::text_with(
                    "visuals-rows-showing",
                    [("shown", i18n::plain(shown)), ("total", i18n::plain(total))],
                )
            };
            l.show_more = |n| i18n::text_with("visuals-rows-show-more", [("count", i18n::plain(n))]);
        })
        .default_sort(default_sort(&spec))
        .page_size(PAGE)
        // Web's `maxHeight={Infinity}`, its text cells breaking.
        .wrap_rows()
        .density(Density::Compact)
        .background(BACKGROUND())
        // Web's `ring-1 ring-black/[0.07] dark:ring-white/[0.07]`.
        .ring(overlay(0x12))
        .reduce_motion(reduced);
    match search {
        Some(search) => searched_by(table, search),
        None => table,
    }
}

/// The app's own search box of `rows`, in place of EGPUI's on a device used by touch: the one of these to open a menu as
/// it is pressed long, and to be brought over the keyboard.
fn search_box(rows: &[Row], columns: &[Value], cx: &mut gpui::Context<DataTable<Row>>) -> Entity<TextInput> {
    let search = cx.new(|cx| TextInput::new(false, "", Placeholder::Text(SEARCH), cx).field());
    let (rows, columns) = (rows.to_vec(), columns.to_vec());
    cx.subscribe(&search, move |table, search, event, cx| {
        if matches!(event, InputEvent::Edited) {
            table.set_rows(matching(&rows, &columns, search.read(cx).text()), cx);
        }
    })
    .detach();
    SEARCHES.with_borrow_mut(|searches| {
        searches.retain(|search| search.upgrade().is_some());
        searches.push(search.read(cx).focus_handle(cx).downgrade());
    });
    search
}

thread_local! {
    /// The search boxes there are ([`search_box`]).
    static SEARCHES: RefCell<Vec<WeakFocusHandle>> = const { RefCell::new(Vec::new()) };
}

/// Whether a table's own search box has the focus, which [`Root`](crate::ui::Root) is to leave there.
pub(in crate::ui) fn searched(window: &Window) -> bool {
    SEARCHES.with_borrow(|searches| {
        (searches.iter())
            .filter_map(WeakFocusHandle::upgrade)
            .any(|search| search.is_focused(window))
    })
}

/// `table` with `search` on the right of its bar.
fn searched_by(table: DataTable<Row>, search: Entity<TextInput>) -> DataTable<Row> {
    let typed = search.clone();
    table
        .toolbar(move |_, _| {
            div()
                .debug_selector(|| "table-search".into())
                .w(px(200.))
                .child(search.clone())
        })
        .empty_state(move |_, cx| {
            let search = typed.clone();
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text_with(
                    "visuals-rows-no-matches",
                    [("query", typed.read(cx).text().trim().into())],
                ))
                .child(
                    quiet_button("table-search-clear", i18n::text(CLEAR), true)
                        .debug_selector(|| "table-search-clear".into())
                        .on_click(move |_, _, cx| {
                            search.update(cx, |search, cx| {
                                search.set_text("", cx);
                                cx.emit(InputEvent::Edited);
                            })
                        }),
                )
        })
}

/// Those of `rows` which say `words` in any of `columns`, as EGPUI's own search finds them.
fn matching(rows: &[Row], columns: &[Value], words: &str) -> Vec<Row> {
    let words = words.trim().to_lowercase();
    let says = |row: &Row| {
        columns.iter().any(|column| {
            let cell = column["key"].as_str().and_then(|key| row.cells.get(key));
            sort_value(column, cell).is_some_and(|value| {
                let text = match value {
                    SortValue::Text(text) => text,
                    SortValue::Number(n) => n.to_string(),
                };
                text.to_lowercase().contains(&words)
            })
        })
    };
    rows.iter()
        .filter(|row| words.is_empty() || says(row))
        .cloned()
        .collect()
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

fn column(
    table: &SharedString,
    spec: &Value,
    primary: bool,
    block: &Format,
    animate: bool,
    texts: &Texts,
) -> DataTableColumn<Row> {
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
    let said = {
        let (texts, table, key) = (texts.clone(), table.clone(), key.clone());
        move |row: &Row, text: String| texts.cell(&table, row, &key, text)
    };
    // A cell with nothing in it.
    let empty = {
        let said = said.clone();
        move |row: &Row| {
            div()
                .text_color(NEUTRAL_400())
                .child(said(row, "—".to_owned()))
                .into_any_element()
        }
    };
    match spec["type"].as_str() {
        Some("number") => base
            .align(ColumnAlign::Right)
            .cell(
                move |row: &Row, _: &mut Window, _: &mut App| match row.cells.get(&key) {
                    None => empty(row),
                    Some(v) => div()
                        .whitespace_nowrap()
                        .tw_tabular_nums()
                        .child(said(row, cell_text(&spec, Some(v), &block)))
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
                    Some(v) => {
                        // `Math.round`, a half up. EGPUI's pill rounds as an `f32`, so what it says is written here.
                        let change = (v * 10. + 0.5).floor() / 10.;
                        let text = said(row, i18n::decimal(&format!("{:.1}%", change.abs())));
                        DeltaPill::new(change as f32)
                            .good_when(good_when)
                            .label(move |_| text)
                            .into_any_element()
                    }
                    None => empty(row),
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
                        [] => empty(row),
                        // One point is its value: no line.
                        [_] => div()
                            .tw_tabular_nums()
                            .child(said(row, cell_text(&spec, row.cells.get(&key), &block)))
                            .into_any_element(),
                        _ => Sparkline::new(
                            SharedString::from(format!("{table}-{}-{key}", row.id)),
                            from_the_least(&points),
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
                None => empty(row),
                Some(v) => div()
                    .child(said(row, cell_text(&spec, Some(v), &block)))
                    .into_any_element(),
            },
        ),
    }
}

/// `numbers` as the `f32`s EGPUI's line takes, each less the least of them: what tells large ones apart is not rounded
/// away, and the line, drawn from the least to the greatest, is the same.
fn from_the_least(numbers: &[f64]) -> Vec<f32> {
    let least = numbers.iter().copied().fold(f64::INFINITY, f64::min);
    numbers.iter().map(|n| (n - least) as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_app_s_search_finds_the_rows_that_say_the_words() {
        let columns = [
            json!({"key": "name", "label": "名前", "type": "text"}),
            json!({"key": "n", "label": "数", "type": "number"}),
        ];
        let rows: Vec<Row> = [
            json!({"name": "Alpha", "n": 12}),
            json!({"name": "beta", "n": 3.5}),
            json!({"n": 7}),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, cells)| Row { id, cells })
        .collect();
        let found = |words: &str| -> Vec<usize> { matching(&rows, &columns, words).iter().map(|row| row.id).collect() };
        assert_eq!(found("  "), [0, 1, 2]);
        assert_eq!(found(" ALPHA "), [0]);
        assert_eq!(found("3.5"), [1]);
        assert_eq!(found("null"), [] as [usize; 0]);
    }

    // 123,456,785, 123,456,786 and 123,456,787 are one `f32`.
    #[test]
    fn the_line_of_large_numbers_is_not_flat() {
        assert_eq!(
            from_the_least(&[123_456_786., 123_456_785., 123_456_787.]),
            [1., 0., 2.]
        );
    }

    #[test]
    fn the_default_sort_is_the_block_s() {
        assert_eq!(default_sort(&json!({})), None);
        let sort = |dir| default_sort(&json!({"defaultSort": {"key": "n", "dir": dir}}));
        assert_eq!(sort("desc"), Some(Sort::desc("n")));
        assert_eq!(sort("asc"), Some(Sort::asc("n")));
    }
}

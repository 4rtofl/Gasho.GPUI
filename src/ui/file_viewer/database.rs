// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A SQLite database in the Viewer: at the left its tables, with how many rows each has, and beside them the rows of the
//! one picked (`grid.rs`), read as they come into view (`grid/parts.rs`).

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, Context, Entity, FocusHandle, Render, SharedString, WeakEntity, Window, div, prelude::*, px, relative,
};

use super::super::anim::HoverColorsExt;
use super::super::files_panel::TEXT_SIZE;
use super::super::lazy_rows::lazy_rows;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{FOREGROUND, MUTED_FG, SURFACE_RAISED, TwText, border};
use super::super::tooltip;
use super::formats::Format;
use super::grid::{TablePane, with_commas};
use super::reader;
use super::sqlite::{Ask, DatabaseTable};
use super::table::TableBuilder;

const NO_TABLES: &str = "表がありません。";
const UNREAD: &str = "この表の行は、読み取れませんでした。";
const WAL: &str = "WAL モードのデータベースです。書き込んだばかりの行は、まだ出ないことがあります。";

pub(super) struct DatabasePane {
    format: &'static Format,
    /// The file, to read the rows from.
    bytes: Arc<Vec<u8>>,
    tables: Rc<[DatabaseTable]>,
    /// The rows of each table, as they were left, once it is picked.
    panes: Vec<Option<Entity<TablePane>>>,
    shown: usize,
    /// What was written last may be in another file.
    wal: bool,
    /// The rows' keys, whichever table's are shown.
    focus: FocusHandle,
}

impl DatabasePane {
    /// The database `bytes`, read by `format`, with the first of its `tables` picked.
    pub(super) fn new(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        tables: Vec<DatabaseTable>,
        wal: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut pane = Self {
            format,
            bytes,
            panes: vec![None; tables.len()],
            tables: tables.into(),
            shown: 0,
            wal,
            focus: cx.focus_handle(),
        };
        pane.show(0, cx);
        pane
    }

    /// Has the keys once a cell is pressed.
    pub(super) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// Shows the rows of the table `table`.
    fn show(&mut self, table: usize, cx: &mut Context<Self>) {
        self.shown = table;
        if let Some(DatabaseTable {
            rows: Some(rows),
            columns,
            ..
        }) = self.tables.get(table)
            && self.panes[table].is_none()
        {
            let mut heading = TableBuilder::headed();
            for (i, column) in columns.iter().enumerate() {
                heading.put(0, i, &column.name, false);
            }
            let kinds = columns.iter().map(|column| column.kind.clone().into()).collect();
            let format = self.format;
            let read = Box::new(move |sort, part| reader::command(format, Ask { table, sort, part }.number()));
            let pane = TablePane::in_parts(
                heading.done(),
                kinds,
                *rows,
                self.bytes.clone(),
                read,
                self.focus.clone(),
            );
            self.panes[table] = Some(cx.new(|_| pane));
        }
        cx.notify();
    }

    fn render_tables(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (tables, shown, me) = (self.tables.clone(), self.shown, cx.weak_entity());
        div()
            .id("file-viewer-database-tables")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(lazy_rows(tables.len(), move |rows, _, _| {
                rows.map(|i| table_row(&tables[i], i, i == shown, &me)).collect()
            }))
            .scrollbars()
    }
}

/// The table `table`, the `i`th of the list: pressed, its rows are shown.
fn table_row(table: &DatabaseTable, i: usize, picked: bool, pane: &WeakEntity<DatabasePane>) -> AnyElement {
    let count = table.rows.map(|rows| format!("{} 行", with_commas(rows)));
    let selector = format!(
        "file-viewer-database-table {} {}",
        table.name,
        count.as_deref().unwrap_or_default()
    );
    let pane = pane.clone();
    div()
        .id(("file-viewer-database-table", i))
        .debug_selector(move || selector)
        .tooltip(tooltip::text_on_viewer(table.name.clone()))
        .w_full()
        .h(px(32.))
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .cursor_pointer()
        .text_color(if picked { FOREGROUND() } else { MUTED_FG() })
        .when(picked, |b| b.bg(SURFACE_RAISED()))
        .hover_now(|b| b.text_color(FOREGROUND()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(table.name.clone())),
        )
        .children(count.map(|count| {
            div()
                .flex_none()
                .tw_text_xs()
                .tabular_nums()
                .text_color(MUTED_FG())
                .child(count)
        }))
        .on_click(move |_, _, cx| {
            pane.update(cx, |pane, cx| pane.show(i, cx)).ok();
        })
        .into_any_element()
}

impl Render for DatabasePane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = match self.panes.get(self.shown) {
            Some(Some(pane)) => pane.clone().into_any_element(),
            table => {
                let said = if table.is_some() { UNREAD } else { NO_TABLES };
                div()
                    .debug_selector(move || format!("file-viewer-database-said {said}"))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .text_center()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(said)
                    .into_any_element()
            }
        };
        let wal = self.wal.then(|| {
            div()
                .debug_selector(|| "file-viewer-database-wal".into())
                .flex_none()
                .px_3()
                .py_2()
                .border_t_1()
                .border_color(border())
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(WAL)
        });
        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .child(
                div()
                    .flex_none()
                    .w(px(240.))
                    .max_w(relative(0.4))
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .border_r_1()
                    .border_color(border())
                    .text_size(px(TEXT_SIZE))
                    .child(self.render_tables(cx))
                    .children(wal),
            )
            .child(div().flex_1().min_w_0().min_h_0().flex().flex_col().child(rows))
    }
}

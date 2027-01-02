// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A SQLite database in the Viewer: at the left its tables, with how many rows each has, and beside them the rows of the
//! one picked (`grid.rs`), read as they come into view (`grid/parts.rs`). The keys come to the list once, and go along
//! it.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, Context, Div, Entity, KeyDownEvent, Pixels, ScrollHandle, SharedString, WeakEntity, Window,
    canvas, div, point, prelude::*, px, relative,
};

use super::super::Root;
use super::super::anim::HoverColorsExt;
use super::super::files_panel::TEXT_SIZE;
use super::super::focus_ring::FocusRingExt as _;
use super::super::lazy_rows::lazy_rows;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, RADIUS_XL, TwText, border, selected_bg, selected_fg,
};
use super::super::tooltip;
use super::super::touch::ScrollsDown as _;
use super::formats::Format;
use super::grid::{Keys, TablePane, name_said, nearest};
use super::reader;
use super::sqlite::{Ask, DatabaseTable};
use super::table::TableBuilder;

/// How high a table is in the list, and what the list is called among what the keys come to.
const LISTED: f32 = 32.;
/// The most the rows that are read take together, in bytes: past it, only those of the table shown are kept.
const MAX_KEPT: usize = 96 * 1024 * 1024;
const TABLES: &str = "tables";
/// The ids of what is said in place of the rows ([`i18n::text`]).
const NO_TABLES: &str = "viewer-database-no-tables";
const UNREAD: &str = "viewer-database-table-unread";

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
    keys: Keys,
    /// What the list of the tables scrolls by.
    list: ScrollHandle,
    /// How high the list was as it was drawn last.
    height: Rc<Cell<Pixels>>,
}

impl DatabasePane {
    /// The database `bytes`, read by `format`, with the first of its `tables` picked.
    pub(super) fn new(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        tables: Vec<DatabaseTable>,
        wal: bool,
        keys: Keys,
        cx: &mut App,
    ) -> Self {
        let keys = Keys {
            beside_list: true,
            ..keys
        };
        let mut pane = Self {
            format,
            bytes,
            panes: vec![None; tables.len()],
            tables: tables.into(),
            shown: 0,
            wal,
            keys,
            list: ScrollHandle::new(),
            height: Rc::default(),
        };
        pane.show(0, cx);
        pane
    }

    /// The rows of the table picked, if they can be read.
    pub(super) fn table(&self) -> Option<&Entity<TablePane>> {
        self.panes.get(self.shown)?.as_ref()
    }

    /// The table `key` goes to in the list from the one picked: none for a key that goes to none.
    fn next(&self, key: &str) -> Option<usize> {
        let last = self.tables.len().checked_sub(1)?;
        // One fewer than there is room for, to go on reading from.
        let page = ((f32::from(self.list.bounds().size.height) / LISTED) as usize)
            .saturating_sub(1)
            .max(1);
        let table = match key {
            "up" => self.shown.saturating_sub(1),
            "down" => self.shown + 1,
            "pageup" => self.shown.saturating_sub(page),
            "pagedown" => self.shown + page,
            "home" => 0,
            "end" => last,
            _ => return None,
        };
        Some(table.min(last))
    }

    /// Shows the rows of the table `table`.
    fn show(&mut self, table: usize, cx: &mut App) {
        if table != self.shown
            && let Some(left) = self.table()
        {
            left.update(cx, |left, _| left.leave());
        }
        self.shown = table;
        let kept: usize = (self.panes.iter().flatten()).map(|pane| pane.read(cx).size()).sum();
        if kept > MAX_KEPT {
            let others = self.panes.iter().enumerate().filter(|(i, _)| *i != table);
            for pane in others.filter_map(|(_, pane)| pane.as_ref()) {
                pane.update(cx, |pane, _| pane.let_go());
            }
        }
        // Rows that could not be read are read again, also as the table is picked while it is shown.
        if let Some(pane) = self.table() {
            pane.update(cx, |pane, cx| pane.try_again(cx));
        }
        if let Some(DatabaseTable {
            rows: Some(rows),
            broken,
            columns,
            ..
        }) = self.tables.get(table)
            && !columns.is_empty()
            && self.panes[table].is_none()
        {
            let mut heading = TableBuilder::headed();
            for (i, column) in columns.iter().enumerate() {
                heading.put(0, i, &column.name, false);
            }
            let kinds = columns.iter().map(|column| name_said(&column.kind).into()).collect();
            let format = self.format;
            let read = Box::new(move |sort, part| reader::command(format, Ask { table, sort, part }.number())());
            let pane = TablePane::in_parts(
                heading.done(),
                kinds,
                *rows,
                *broken,
                self.bytes.clone(),
                read,
                self.keys.clone(),
            );
            self.panes[table] = Some(cx.new(|_| pane));
        }
    }

    /// The tables and the rows of the one picked: a press in either brings the keys to it.
    pub(super) fn render(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let rows = match self.table() {
            Some(pane) => pane.clone().into_any_element(),
            None => {
                let said = i18n::text(if self.tables.is_empty() { NO_TABLES } else { UNREAD });
                div()
                    .debug_selector(|| format!("file-viewer-database-said {said}"))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .text_center()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(SharedString::from(said))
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
                .child(SharedString::from(i18n::text("viewer-database-wal")))
        });
        let (tables, table) = (self.keys.stops.get(TABLES, cx), self.keys.table(cx).focus);
        let pressed = tables.clone();
        let (list, height, shown) = (self.list.clone(), self.height.clone(), self.shown);
        // The table picked stays in view as the window is made lower.
        let kept = canvas(
            move |_, window, _| {
                let now = list.bounds().size.height;
                if now < height.replace(now) {
                    reveal(&list, shown);
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        );
        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .child(
                div()
                    .track_focus(&tables.clone().tab_stop(!self.tables.is_empty()))
                    // A press takes the focus off all in the Viewer first, and one on the scrollbar is not told of here.
                    .capture_any_mouse_down(move |_, window, cx| window.focus(&pressed, cx))
                    .on_key_down(cx.listener(Root::viewed_tables_key))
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
                    .child(kept.absolute().size_0())
                    .children(wal)
                    // Its ring is within the round corners of the box the list is in, which gpui does not cut it to.
                    .rounded_l(px(RADIUS_XL - 1.))
                    .focus_ring(Some(&tables))
                    .inset(),
            )
            .child(
                div()
                    .track_focus(&table.tab_stop(self.table().is_some()))
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(rows),
            )
    }

    fn render_tables(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let (tables, shown, root) = (self.tables.clone(), self.shown, cx.weak_entity());
        let (list, wal) = (self.list.clone(), self.wal);
        div()
            .id("file-viewer-database-tables")
            .flex_1()
            .min_h_0()
            .scroll_down()
            .restrict_scroll_to_axis()
            .track_scroll(&self.list)
            .child(lazy_rows(tables.len(), move |rows, _, _| {
                rows.map(|i| {
                    let ground = (i == shown).then(|| ground(i, &list, wal));
                    table_row(&tables[i], i, ground, &root)
                })
                .collect()
            }))
            .scrollbars()
            .handle(&self.list)
    }
}

/// Scrolls `list` to the table `table`.
fn reveal(list: &ScrollHandle, table: usize) {
    let top = |table: usize| table as f64 * f64::from(LISTED);
    let at = nearest(
        -f64::from(list.offset().y),
        top(table)..top(table + 1),
        f64::from(list.bounds().size.height),
    );
    list.set_offset(point(px(0.), px(-at as f32)));
}

/// The ground of the table picked, the `i`th of `list`: as much of it as is in view, within the round corners of the box
/// the list is in, which gpui does not cut it to. `over`: whether something is under the list in that box.
fn ground(i: usize, list: &ScrollHandle, over: bool) -> Div {
    let none = px(0.);
    let above = px(i as f32 * LISTED) + list.offset().y;
    let below = list.bounds().size.height - above - px(LISTED);
    let round = |to_edge: Pixels| (px(RADIUS_XL - 1.) - to_edge.max(none)).max(none);
    div()
        .absolute()
        .left_0()
        .right_0()
        .top((-above).max(none))
        .bottom((-below).max(none))
        .rounded_tl(round(above))
        .rounded_bl(if over { none } else { round(below) })
        .bg(selected_bg(HIGHLIGHT()))
}

/// The table `table`, the `i`th of the list, on its `ground` while it is the one picked: pressed, its rows are shown.
fn table_row(table: &DatabaseTable, i: usize, ground: Option<Div>, root: &WeakEntity<Root>) -> AnyElement {
    let picked = ground.is_some();
    let name = SharedString::from(name_said(&table.name));
    let count = table.rows.map(|rows| {
        let count = [("count", rows.into())];
        if table.broken {
            i18n::text_with("viewer-database-rows-or-more", count)
        } else {
            i18n::text_with("viewer-database-rows", count)
        }
    });
    let root = root.clone();
    div()
        .id(("file-viewer-database-table", i))
        .debug_selector(|| {
            let count = count.as_deref().unwrap_or_default();
            format!("file-viewer-database-table {name} {count}")
        })
        .tooltip(tooltip::text_on_viewer(name.clone()))
        .w_full()
        .h(px(LISTED))
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .cursor_pointer()
        .text_color(if picked { selected_fg(FOREGROUND()) } else { MUTED_FG() })
        .hover_now(|b| if picked { b } else { b.text_color(FOREGROUND()) })
        .children(ground)
        .child(div().flex_1().min_w_0().truncate().child(name))
        .children(count.map(|count| {
            div()
                .flex_none()
                .tw_text_xs()
                .tabular_nums()
                .text_color(if picked { MUTED_ON_GRAY() } else { MUTED_FG() })
                .child(count)
        }))
        .on_click(move |_, _, cx| {
            root.update(cx, |root, cx| root.show_viewed_table(i, cx)).ok();
        })
        .into_any_element()
}

impl Root {
    /// Shows the rows of the table `table` of the database in the Viewer.
    fn show_viewed_table(&mut self, table: usize, cx: &mut Context<Self>) {
        if let Some(pane) = self.viewed_database() {
            pane.show(table, cx);
            cx.notify();
        }
    }

    /// The arrows, Page Up and Page Down, Home and End pick another table while the keys are in the list of them.
    fn viewed_tables_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        if let Some(pane) = self.viewed_database()
            && let Some(table) = pane.next(&event.keystroke.key)
        {
            pane.show(table, cx);
            reveal(&pane.list, table);
            // They pick a cell elsewhere in the Viewer ([`Root::viewed_table_key`]).
            cx.stop_propagation();
            cx.notify();
        }
    }
}

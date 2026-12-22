// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A table in the Viewer and in the file panel, as Excel shows a sheet: the names of the columns and the numbers of the
//! rows stay as the cells scroll, a press picks a cell, whose whole text is above them, and Ctrl+C (⌘C) copies it. Only
//! the cells in view are made each frame: a sheet may have a million rows.
//!
//! The columns of a table with a heading are named by it, and a press of a name puts the rows in the order of its
//! column (`sort.rs`). Here a row is told by its place among those shown, unless it is said to be the table's: of a
//! table read a part at a time (`parts.rs`), the table has only the rows that are read.

mod parts;

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClipboardItem, ContentMask, Context, Div, Element, ElementId, FocusHandle,
    FontWeight, GlobalElementId, InspectorElementId, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, Pixels,
    Point, Render, Rgba, ScrollHandle, SharedString, Style, Task, WeakEntity, Window, div, fill, point, prelude::*, px,
    relative, size,
};

use self::parts::{Parts, ReadParts};
use super::super::anim::HoverColorsExt;
use super::super::files_panel::{LINE_HEIGHT, TEXT_SIZE};
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{FOREGROUND, MUTED_FG, PRIMARY, SURFACE, SURFACE_RAISED, TwText, alpha, border};
use super::sort::{Sort, order};
use super::table::{Cell, Merged, Table, column_name, text_width};

const ROW_HEIGHT: f32 = 24.;
/// How wide a halfwidth character is taken to be at [`TEXT_SIZE`]: a little more than a digit of Gen Interface JP is
/// (8.105), as a number cut short reads as another.
const CHARACTER: f32 = 8.2;
/// What a cell has on each side of its text.
const PADDING: f32 = 8.;
const NARROWEST: f32 = 56.;
/// The room for what is said in a row that is not read yet, over its first cells.
const READING_WIDTH: f32 = 120.;
/// The arrow beside the name of the column the rows are in the order of, and what is between them.
const ARROW: f32 = 14.;
const ARROW_GAP: f32 = 4.;
/// More columns than a table has: Excel has 16,384.
const COLUMNS: usize = 1 << 20;
/// The most characters of a cell that are drawn: more than the widest column has room for.
const DRAWN_CHARACTERS: usize = 400;

pub(super) struct TablePane {
    table: Arc<Table>,
    /// The type of each column, said beside its name, of a table whose columns have one.
    kinds: Rc<[SharedString]>,
    places: Rc<Places>,
    rows: Rows,
    /// What reads the rows, of a table read a part at a time.
    parts: Option<Parts>,
    sort: Option<Sort>,
    sorting: Option<Task<()>>,
    /// The row and the column of the cell pressed last, the first one before that.
    picked: (usize, usize),
    /// Takes Ctrl+C once a cell is pressed.
    focus: FocusHandle,
    scroll: ScrollHandle,
}

/// Which of the table's rows each row shown is.
#[derive(Clone)]
enum Rows {
    /// All after its heading, from this one.
    From(usize),
    /// All after its heading, put in order.
    Ordered(Rc<[usize]>),
    /// Those of the parts that are read.
    Read(Rc<ReadParts>),
}

impl Rows {
    fn at(&self, shown: usize) -> Option<usize> {
        match self {
            Rows::From(first) => Some(first + shown),
            Rows::Ordered(order) => order.get(shown).copied(),
            Rows::Read(parts) => parts.row(shown),
        }
    }

    /// The number beside a row: that of the row in the file, or its place where the file gives it none.
    fn number(&self, shown: usize) -> usize {
        match self {
            Rows::Read(_) => shown + 1,
            _ => self.at(shown).map_or(0, |row| row + 1),
        }
    }

    /// Whether a row is still to be read.
    fn is_unread(&self, shown: usize) -> bool {
        matches!(self, Rows::Read(parts) if !parts.has(shown))
    }
}

impl TablePane {
    pub(super) fn new(table: Table, cx: &App) -> Self {
        Self {
            places: Rc::new(Places::new(&table, table.row_count() - table.first_row(), &[])),
            rows: Rows::From(table.first_row()),
            table: Arc::new(table),
            kinds: Rc::default(),
            parts: None,
            sort: None,
            sorting: None,
            picked: (0, 0),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Has the keys once a cell is pressed.
    pub(super) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    fn picked_cell(&self) -> Cell<'_> {
        let row = self.rows.at(self.picked.0);
        row.map(|row| self.table.cell(row, self.picked.1)).unwrap_or_default()
    }

    /// Picks the cell at `position` of the window.
    fn press(&mut self, position: Point<Pixels>) {
        let bounds = self.scroll.bounds();
        if bounds.contains(&position)
            && let Some((row, column)) = self.places.cell_at(position - bounds.origin, self.scroll.offset())
        {
            let merged = self.table.merged().iter().find(|merged| merged.has(row, column));
            self.picked = merged.map_or((row, column), |merged| (merged.top, merged.left));
        }
    }

    /// The name of `column` is pressed: the rows are put in order away from the window, as a long table takes longer
    /// than a frame.
    fn sort_by(&mut self, column: usize, cx: &mut Context<Self>) {
        self.sort = Sort::pressed(self.sort, column);
        self.sorting = None;
        match self.sort {
            _ if self.parts.is_some() => self.read_part(0, true, cx),
            None => self.put_in_order(None, cx),
            Some(sort) => {
                let table = self.table.clone();
                let sorted = cx.background_executor().spawn(async move { order(&table, sort) });
                self.sorting = Some(cx.spawn(async move |this, cx| {
                    let order = sorted.await;
                    this.update(cx, |this, cx| this.put_in_order(Some(order), cx)).ok();
                }));
            }
        }
        cx.notify();
    }

    /// Shows the rows in `order` from the first of them, or as they are in the file.
    fn put_in_order(&mut self, order: Option<Vec<usize>>, cx: &mut Context<Self>) {
        let picked = self.rows.at(self.picked.0);
        let first = self.table.first_row();
        self.picked.0 = picked.map_or(0, |picked| match &order {
            Some(order) => order.iter().position(|&row| row == picked).unwrap_or(0),
            None => picked.saturating_sub(first),
        });
        self.rows = order.map_or(Rows::From(first), |order| Rows::Ordered(order.into()));
        self.scroll.set_offset(point(self.scroll.offset().x, px(0.)));
        cx.notify();
    }

    /// Ctrl+C (⌘C) copies the text of the cell picked.
    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key != "c" || !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(self.picked_cell().text.to_owned()));
        cx.stop_propagation();
    }

    /// The cell picked: where it is, and its whole text.
    fn render_picked(&self) -> impl IntoElement + use<> {
        let (row, column) = self.picked;
        let number = self.rows.number(row);
        let address = if self.table.is_headed() {
            format!("{number} 行め · {}", heading_name(&self.table, column))
        } else {
            format!("{}{number}", column_name(column))
        };
        let cell = self.picked_cell();
        let (said, text) = (cell.said, SharedString::from(cell.text.to_owned()));
        let selector = format!("file-viewer-picked {address} {text}");
        div()
            .debug_selector(move || selector)
            .flex_none()
            .flex()
            .gap_3()
            .px_3()
            .py(px(6.))
            .border_b_1()
            .border_color(border())
            .child(
                div()
                    .flex_none()
                    .min_w(px(40.))
                    .max_w(relative(0.4))
                    .truncate()
                    .text_color(MUTED_FG())
                    .child(address),
            )
            // Of one height, for the cells not to move as they are picked.
            .child(
                div()
                    // Another cell is read from its first line.
                    .id(("file-viewer-picked-text", number * COLUMNS + column))
                    .flex_1()
                    .min_w_0()
                    .h(px(2. * LINE_HEIGHT))
                    .overflow_y_scroll()
                    .when(said, |b| b.text_color(MUTED_FG()))
                    .child(text),
            )
    }
}

impl Render for TablePane {
    /// In a column that it fills, or takes no more than the height of.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.read_in_view(cx);
        let cut = match &self.parts {
            Some(parts) => parts.said.clone(),
            None => self.table.is_cut().then(|| {
                let rows = with_commas(self.table.row_count());
                format!("大きいので、{rows} 行めまで表示しています。").into()
            }),
        };
        let cut = cut.map(|said| {
            let selector = format!("file-viewer-cut {said}");
            div()
                .debug_selector(move || selector)
                .flex_none()
                .px_3()
                .py(px(6.))
                .border_t_1()
                .border_color(border())
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(said)
        });
        let cells = div()
            .id("file-viewer-table")
            .debug_selector(|| "file-viewer-table".into())
            .track_focus(&self.focus)
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.scroll)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.press(event.position);
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(Self::key_down))
            .child(Grid {
                table: self.table.clone(),
                kinds: self.kinds.clone(),
                places: self.places.clone(),
                rows: self.rows.clone(),
                sort: self.sort,
                picked: self.picked,
                pane: cx.weak_entity(),
            })
            .scrollbars()
            .handle(&self.scroll);
        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_size(px(TEXT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .text_color(FOREGROUND())
            .tabular_nums()
            // A heading may have no rows under it.
            .when(self.places.rows > 0, |b| b.child(self.render_picked()))
            .child(cells)
            .children(cut)
    }
}

/// What the heading of `table` names the column `column`: its letter, as Excel's, where the heading has nothing.
fn heading_name(table: &Table, column: usize) -> String {
    let name = table.cell(0, column).text;
    if name.trim().is_empty() {
        column_name(column)
    } else {
        name.to_owned()
    }
}

pub(super) fn with_commas(number: usize) -> String {
    let digits = number.to_string();
    let mut said = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            said.push(',');
        }
        said.push(digit);
    }
    said
}

/// The type of the column `column`, where it has one.
fn kind(kinds: &[SharedString], column: usize) -> Option<&SharedString> {
    kinds.get(column).filter(|kind| !kind.is_empty())
}

/// Where the cells of a table are, from the left of the first column and the top of the first row shown.
struct Places {
    /// The left of each column, and the right of the last.
    lefts: Vec<f32>,
    /// How many are shown: all but the heading.
    rows: usize,
    /// How wide the numbers of the rows are.
    gutter: f32,
}

impl Places {
    /// Of `rows` rows shown, whose columns are of the types `kinds`.
    fn new(table: &Table, rows: usize, kinds: &[SharedString]) -> Self {
        let mut lefts = vec![0.];
        for (column, width) in table.widths().iter().enumerate() {
            let mut text = *width as f32 * CHARACTER;
            if table.is_headed() {
                let mut name = text_width(table.cell(0, column).text) as f32 * CHARACTER;
                if let Some(kind) = kind(kinds, column) {
                    name += ARROW_GAP + text_width(kind) as f32 * CHARACTER;
                }
                text = text.max(name + ARROW_GAP + ARROW);
            }
            let width = (text + 2. * PADDING + 1.).max(NARROWEST);
            lefts.push((lefts[lefts.len() - 1] + width).round());
        }
        let digits = (table.first_row() + rows).to_string().len() as f32;
        Self {
            lefts,
            rows,
            gutter: (digits * CHARACTER + 2. * PADDING).round().max(40.),
        }
    }

    fn width(&self) -> f32 {
        self.lefts[self.lefts.len() - 1]
    }

    /// The columns between `left` and `right`, those partly there too.
    fn columns_between(&self, left: f32, right: f32) -> Range<usize> {
        let count = self.lefts.len() - 1;
        let first = self.lefts[1..].partition_point(|&column_right| column_right <= left);
        first
            ..self.lefts[..count]
                .partition_point(|&column_left| column_left < right)
                .max(first)
    }

    /// The rows between `top` and `bottom`, those partly there too.
    fn rows_between(&self, top: f64, bottom: f64) -> Range<usize> {
        let height = f64::from(ROW_HEIGHT);
        let first = ((top / height).floor().max(0.) as usize).min(self.rows);
        first..((bottom / height).ceil().max(0.) as usize).clamp(first, self.rows)
    }

    /// The cell at `position` of the box that shows the table, scrolled by `offset`: none where the names of the
    /// columns or the numbers of the rows are, nor past the last cell.
    fn cell_at(&self, position: Point<Pixels>, offset: Point<Pixels>) -> Option<(usize, usize)> {
        let (x, y) = (position.x - px(self.gutter), position.y - px(ROW_HEIGHT));
        if x < px(0.) || y < px(0.) {
            return None;
        }
        let x = f32::from(x - offset.x);
        let row = ((f64::from(y) - f64::from(offset.y)) / f64::from(ROW_HEIGHT)) as usize;
        let column = self.lefts[1..].partition_point(|&right| right <= x);
        (row < self.rows && column + 1 < self.lefts.len()).then_some((row, column))
    }
}

/// The cells of a table inside a box that scrolls both ways, with the names of the columns at the top of what the box
/// shows and the numbers of the rows at its left.
struct Grid {
    table: Arc<Table>,
    kinds: Rc<[SharedString]>,
    places: Rc<Places>,
    rows: Rows,
    sort: Option<Sort>,
    picked: (usize, usize),
    /// Whose rows a press of a column's name puts in order.
    pane: WeakEntity<TablePane>,
}

/// What of a table is in view, made to be drawn.
struct InView {
    /// The lines between the cells, and the cells over them.
    lines: Vec<Bounds<Pixels>>,
    cells: Vec<AnyElement>,
    cells_mask: ContentMask<Pixels>,
    /// The names of the columns and the numbers of the rows, each within its strip, and the corner between them.
    names: Vec<AnyElement>,
    names_mask: ContentMask<Pixels>,
    numbers: Vec<AnyElement>,
    numbers_mask: ContentMask<Pixels>,
    corner: AnyElement,
}

impl Grid {
    /// The cells merged with the one picked, or that one alone.
    fn picked(&self) -> Merged {
        let (row, column) = self.picked;
        let merged = self.table.merged().iter().find(|merged| merged.has(row, column));
        merged.copied().unwrap_or(Merged {
            top: row,
            left: column,
            bottom: row,
            right: column,
        })
    }

    /// The name the heading gives the column `column`, over the texts of it, and its type: pressed, it puts the rows in
    /// order.
    fn column_heading(&self, column: usize, picked: bool) -> impl Styled + IntoElement + use<> {
        let name = heading_name(&self.table, column);
        let kind = kind(&self.kinds, column).cloned();
        let selector = match &kind {
            Some(kind) => format!("file-viewer-heading {name} {kind}"),
            None => format!("file-viewer-heading {name}"),
        };
        // Beside a type, a name starts where the others do.
        let at_right = kind.is_none() && self.table.cell(self.table.first_row(), column).number;
        let arrow = self.sort.filter(|sort| sort.column == column).map(|sort| {
            let name = if sort.descending { "arrow-down" } else { "arrow-up" };
            icon(name, ARROW, FOREGROUND())
        });
        let pane = self.pane.clone();
        heading(picked)
            .id(("file-viewer-heading", column))
            .debug_selector(move || selector)
            .gap(px(ARROW_GAP))
            .px(px(PADDING))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover_now(|b| b.text_color(FOREGROUND()))
            .child(cell_text(&name).when(at_right, |b| b.text_right()))
            .children(kind.map(|kind| {
                div()
                    .flex_none()
                    .max_w(relative(0.6))
                    .truncate()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(kind)
            }))
            .children(arrow)
            .on_click(move |_, _, cx| {
                pane.update(cx, |pane, cx| pane.sort_by(column, cx)).ok();
            })
    }
}

/// The box of the name of a column or of the number of a row.
fn heading(picked: bool) -> Div {
    div()
        .flex()
        .items_center()
        .border_r_1()
        .border_b_1()
        .border_color(border())
        .bg(SURFACE_RAISED())
        .text_color(if picked { FOREGROUND() } else { MUTED_FG() })
}

/// `element`, made to be drawn `at` its place in the window.
fn place(element: impl Styled + IntoElement, at: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> AnyElement {
    let mut element = element.w(at.size.width).h(at.size.height).into_any_element();
    element.layout_as_root(at.size.map(AvailableSpace::Definite), window, cx);
    element.prepaint_at(at.origin, window, cx);
    element
}

/// The text of a cell on one line, cut where the cell ends.
fn cell_text(text: &str) -> Div {
    let line: String = text
        .chars()
        .take(DRAWN_CHARACTERS)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    div().flex_1().min_w_0().truncate().child(line)
}

impl Element for Grid {
    type RequestLayoutState = ();
    type PrepaintState = InView;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            flex_shrink: 0.,
            ..Style::default()
        };
        style.size.width = px(self.places.gutter + self.places.width()).into();
        style.size.height = px(ROW_HEIGHT * (self.places.rows + 1) as f32).into();
        style.min_size.width = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> InView {
        let places = self.places.clone();
        let view = window.content_mask().bounds;
        let (gutter, head) = (px(places.gutter), px(ROW_HEIGHT));
        // Where the first cell in view would be drawn, and how far the table is scrolled: in f64, as the last rows of a
        // long one are further than f32 tells the pixels of.
        let origin = point(
            view.left().max(bounds.left()) + gutter,
            view.top().max(bounds.top()) + head,
        );
        let left = f32::from((view.left() - bounds.left()).max(px(0.)));
        let top = f64::from((view.top() - bounds.top()).max(px(0.)));
        let columns = places.columns_between(left, left + f32::from(view.right() - origin.x).max(0.));
        let rows = places.rows_between(top, top + f64::from(view.bottom() - origin.y).max(0.));
        let x = |column: usize| origin.x + px(places.lefts[column] - left);
        let y = |row: usize| origin.y + px((row as f64 * f64::from(ROW_HEIGHT) - top).round() as f32);
        let area = |cells: &Merged| {
            Bounds::from_corners(
                point(x(cells.left), y(cells.top)),
                point(x(cells.right + 1), y(cells.bottom + 1)),
            )
        };
        let end = point(
            x(places.lefts.len() - 1).min(view.right()),
            y(places.rows).min(view.bottom()),
        );
        let mask = |from: Point<Pixels>, to: Point<Pixels>| ContentMask {
            bounds: Bounds::from_corners(from, point(to.x.max(from.x), to.y.max(from.y))),
        };
        let cells_mask = mask(origin, end);
        let names_mask = mask(point(origin.x, origin.y - head), point(end.x, origin.y));
        let numbers_mask = mask(point(origin.x - gutter, origin.y), point(origin.x, end.y));

        let mut lines: Vec<Bounds<Pixels>> = Vec::new();
        for column in columns.clone() {
            lines.push(Bounds::new(
                point(x(column + 1) - px(1.), origin.y),
                size(px(1.), cells_mask.bounds.size.height),
            ));
        }
        for row in rows.clone() {
            lines.push(Bounds::new(
                point(origin.x, y(row + 1) - px(1.)),
                size(cells_mask.bounds.size.width, px(1.)),
            ));
        }

        let merged: Vec<Merged> = (self.table.merged().iter())
            .filter(|merged| {
                merged.top < rows.end
                    && merged.bottom >= rows.start
                    && merged.left < columns.end
                    && merged.right >= columns.start
            })
            .copied()
            .collect();
        let cells = window.with_content_mask(Some(cells_mask), |window| {
            let mut cells = Vec::new();
            for row in rows.clone() {
                let Some(table_row) = self.rows.at(row) else {
                    if self.rows.is_unread(row) && !columns.is_empty() {
                        let at = Bounds::from_corners(
                            point(origin.x, y(row)),
                            point(origin.x + px(READING_WIDTH), y(row + 1)),
                        );
                        let reading = div()
                            .flex()
                            .items_center()
                            .px(px(PADDING))
                            .text_color(MUTED_FG())
                            .child("読み込み中…");
                        cells.push(place(reading, at, window, cx));
                    }
                    continue;
                };
                let shown = self.table.cells(table_row).enumerate();
                for (column, cell) in shown.take(columns.end).skip(columns.start) {
                    if cell.text.is_empty() || merged.iter().any(|merged| merged.has(row, column)) {
                        continue;
                    }
                    let at = Merged {
                        top: row,
                        left: column,
                        bottom: row,
                        right: column,
                    };
                    let selector = format!(
                        "file-viewer-cell{} {}{} {}",
                        if cell.said { "-said" } else { "" },
                        column_name(column),
                        self.rows.number(row),
                        cell.text
                    );
                    let element = div()
                        .debug_selector(move || selector)
                        .flex()
                        .items_center()
                        .px(px(PADDING))
                        .when(cell.said, |b| b.text_color(MUTED_FG()))
                        .child(cell_text(cell.text).when(cell.number, |b| b.text_right()));
                    cells.push(place(element, area(&at), window, cx));
                }
            }
            for merged in &merged {
                let cell = self.table.cell(merged.top, merged.left);
                let selector = format!(
                    "file-viewer-cell {}{} {}",
                    column_name(merged.left),
                    merged.top + 1,
                    cell.text
                );
                // Excel merges cells to have a text in the middle of them.
                let element = div()
                    .debug_selector(move || selector)
                    .flex()
                    .items_center()
                    .px(px(PADDING))
                    .bg(SURFACE())
                    .border_r_1()
                    .border_b_1()
                    .border_color(border())
                    .child(cell_text(cell.text).text_center());
                cells.push(place(element, area(merged), window, cx));
            }
            let ring = div().border_2().border_color(PRIMARY()).bg(alpha(PRIMARY(), 0x14));
            cells.push(place(ring, area(&self.picked()), window, cx));
            cells
        });

        let picked = self.picked();
        let names = window.with_content_mask(Some(names_mask), |window| {
            let names = columns.clone().map(|column| {
                let at = Bounds::from_corners(point(x(column), origin.y - head), point(x(column + 1), origin.y));
                let picked = (picked.left..=picked.right).contains(&column);
                if self.table.is_headed() {
                    return place(self.column_heading(column, picked), at, window, cx);
                }
                let name = column_name(column);
                let selector = format!("file-viewer-column {name}");
                let heading = heading(picked).justify_center().child(name);
                place(heading.debug_selector(move || selector), at, window, cx)
            });
            names.collect::<Vec<_>>()
        });
        let numbers = window.with_content_mask(Some(numbers_mask), |window| {
            let numbers = rows.clone().map(|row| {
                let number = self.rows.number(row).to_string();
                let selector = format!("file-viewer-row {number}");
                let at = Bounds::from_corners(point(origin.x - gutter, y(row)), point(origin.x, y(row + 1)));
                let heading = heading((picked.top..=picked.bottom).contains(&row));
                let heading = heading.justify_center().child(number);
                place(heading.debug_selector(move || selector), at, window, cx)
            });
            numbers.collect::<Vec<_>>()
        });
        let corner = Bounds::new(origin - point(gutter, head), size(gutter, head));
        InView {
            lines,
            cells,
            cells_mask,
            names,
            names_mask,
            numbers,
            numbers_mask,
            corner: place(heading(false), corner, window, cx),
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        in_view: &mut InView,
        window: &mut Window,
        cx: &mut App,
    ) {
        let color: Rgba = border();
        window.with_content_mask(Some(in_view.cells_mask), |window| {
            for line in &in_view.lines {
                window.paint_quad(fill(*line, color));
            }
            for cell in &mut in_view.cells {
                cell.paint(window, cx);
            }
        });
        for (headings, mask) in [
            (&mut in_view.names, in_view.names_mask),
            (&mut in_view.numbers, in_view.numbers_mask),
        ] {
            window.with_content_mask(Some(mask), |window| {
                for heading in headings {
                    heading.paint(window, cx);
                }
            });
        }
        in_view.corner.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::super::table::TableBuilder;
    use super::*;

    /// Two columns, 56 and 140 wide, and `rows` rows beside a gutter.
    fn places(rows: usize) -> Places {
        let mut table = TableBuilder::default();
        table.put(0, 1, "123456789012345", true);
        table.put(rows - 1, 0, "end", false);
        Places::new(&table.done(), rows, &[])
    }

    // Condition 6.
    #[test]
    fn only_the_rows_and_columns_in_view_are_made() {
        let places = places(100_000);
        assert_eq!(places.lefts, [0., 56., 196.]);
        // From the middle of row 50,001 on, 240 high.
        let top = 50_000.5 * f64::from(ROW_HEIGHT);
        assert_eq!(places.rows_between(top, top + 240.), 50_000..50_011);
        assert_eq!(places.rows_between(0., 240.), 0..10);
        // The last ones, the view going on past them.
        let end = 100_000. * f64::from(ROW_HEIGHT);
        assert_eq!(places.rows_between(end - 24., end + 240.), 99_999..100_000);
        assert_eq!(places.columns_between(0., 56.), 0..1);
        assert_eq!(places.columns_between(56., 500.), 1..2);
        assert_eq!(places.columns_between(300., 500.), 2..2);
    }

    #[test]
    fn the_cell_pressed_is_the_one_drawn_there_however_far_the_table_is_scrolled() {
        let places = places(100_000);
        let at = |x: f32, y: f32| point(px(places.gutter + x), px(ROW_HEIGHT + y));
        let still = Point::default();
        assert_eq!(places.cell_at(at(55., 23.), still), Some((0, 0)));
        assert_eq!(places.cell_at(at(56., 24.), still), Some((1, 1)));
        let scrolled = point(px(-50.), px(-24. * 90_000.));
        assert_eq!(places.cell_at(at(5., 30.), scrolled), Some((90_001, 0)));
        assert_eq!(places.cell_at(at(6., 30.), scrolled), Some((90_001, 1)));
        // The name of a column, the number of a row, and past the last cell.
        assert_eq!(places.cell_at(at(10., -1.), scrolled), None);
        assert_eq!(places.cell_at(at(-1., 10.), scrolled), None);
        assert_eq!(places.cell_at(at(196., 0.), still), None);
        assert_eq!(places.cell_at(at(0., 24. * 100_000.), still), None);
    }

    #[test]
    fn a_number_is_said_with_commas() {
        assert_eq!([7, 1234, 1_048_576].map(with_commas), ["7", "1,234", "1,048,576"]);
    }
}

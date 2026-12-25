// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A table in the Viewer, as Excel shows a sheet: the names of the columns and the numbers of the rows stay as the
//! cells scroll, a press picks a cell, whose whole text is above them, and Ctrl+C (⌘C) copies it. Only the cells in
//! view are made each frame: a sheet may have a million rows.

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClipboardItem, ContentMask, Context, Div, Element, ElementId, FocusHandle,
    GlobalElementId, InspectorElementId, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, Pixels, Point, Rgba,
    ScrollHandle, SharedString, Style, Window, div, fill, point, prelude::*, px, relative, size,
};

use super::super::Root;
use super::super::files_panel::{LINE_HEIGHT, TEXT_SIZE};
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{FOREGROUND, MUTED_FG, PRIMARY, SURFACE, SURFACE_RAISED, TwText, alpha, border};
use super::table::{Merged, Table, column_name};

const ROW_HEIGHT: f32 = 24.;
/// How wide a halfwidth character is taken to be at [`TEXT_SIZE`]: a little more than a digit of Gen Interface JP is
/// (8.105), as a number cut short reads as another.
const CHARACTER: f32 = 8.2;
/// What a cell has on each side of its text.
const PADDING: f32 = 8.;
const NARROWEST: f32 = 56.;
/// More columns than a table has: Excel has 16,384.
const COLUMNS: usize = 1 << 20;
/// The most characters of a cell that are drawn: more than the widest column has room for.
const DRAWN_CHARACTERS: usize = 400;

pub(super) struct TablePane {
    table: Rc<Table>,
    places: Rc<Places>,
    /// The row and the column of the cell pressed last, the first one before that.
    picked: (usize, usize),
    /// Takes Ctrl+C once a cell is pressed.
    focus: FocusHandle,
    scroll: ScrollHandle,
}

impl TablePane {
    pub(super) fn new(table: Table, cx: &App) -> Self {
        Self {
            places: Rc::new(Places::new(&table)),
            table: Rc::new(table),
            picked: (0, 0),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Whether the cell pressed has the keys, which copy it.
    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// About how much memory it takes, in bytes.
    pub(super) fn size(&self) -> usize {
        self.table.size()
    }

    fn picked_text(&self) -> &str {
        self.table.cell(self.picked.0, self.picked.1).text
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

    /// The table, whose scroller is the element `id`.
    pub(super) fn render(&self, id: ElementId, cx: &Context<Root>) -> impl IntoElement + use<> {
        let (row, column) = self.picked;
        let address = format!("{}{}", column_name(column), row + 1);
        let text = SharedString::from(self.picked_text().to_owned());
        let selector = format!("file-viewer-picked {address} {text}");
        let picked = div()
            .debug_selector(move || selector)
            .flex_none()
            .flex()
            .gap_3()
            .px_3()
            .py(px(6.))
            .border_b_1()
            .border_color(border())
            .child(div().flex_none().min_w(px(40.)).text_color(MUTED_FG()).child(address))
            // Of one height, for the cells not to move as they are picked.
            .child(
                div()
                    // Another cell is read from its first line.
                    .id(("file-viewer-picked-text", row * COLUMNS + column))
                    .flex_1()
                    .min_w_0()
                    .h(px(2. * LINE_HEIGHT))
                    .overflow_y_scroll()
                    .child(text),
            );
        let cut = self.table.is_cut().then(|| {
            let said = format!(
                "大きいので、{} 行めまで表示しています。",
                with_commas(self.table.row_count())
            );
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
            .id(id)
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
                    if let Some(pane) = this.viewed_table() {
                        window.focus(&pane.focus, cx);
                        pane.press(event.position);
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| this.viewed_table_key(event, cx)))
            .child(Grid {
                table: self.table.clone(),
                places: self.places.clone(),
                picked: self.picked,
            })
            .scrollbars()
            .handle(&self.scroll);
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .text_size(px(TEXT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .text_color(FOREGROUND())
            .tabular_nums()
            .child(picked)
            .child(cells)
            .children(cut)
    }
}

impl Root {
    /// Ctrl+C (⌘C) copies the text of the cell picked.
    fn viewed_table_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key != "c" || !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return;
        }
        if let Some(pane) = self.viewed_table() {
            cx.write_to_clipboard(ClipboardItem::new_string(pane.picked_text().to_owned()));
            cx.stop_propagation();
        }
    }
}

fn with_commas(number: usize) -> String {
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

/// Where the cells of a table are, from the left of the first column and the top of the first row.
struct Places {
    /// The left of each column, and the right of the last.
    lefts: Vec<f32>,
    rows: usize,
    /// How wide the numbers of the rows are.
    gutter: f32,
}

impl Places {
    fn new(table: &Table) -> Self {
        let mut lefts = vec![0.];
        for width in table.widths() {
            let width = (*width as f32 * CHARACTER + 2. * PADDING + 1.).max(NARROWEST);
            lefts.push((lefts[lefts.len() - 1] + width).round());
        }
        let digits = table.row_count().to_string().len() as f32;
        Self {
            lefts,
            rows: table.row_count(),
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
    table: Rc<Table>,
    places: Rc<Places>,
    picked: (usize, usize),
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
}

/// The name of a column or the number of a row.
fn heading(text: String, picked: bool) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .border_r_1()
        .border_b_1()
        .border_color(border())
        .bg(SURFACE_RAISED())
        .text_color(if picked { FOREGROUND() } else { MUTED_FG() })
        .child(text)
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

        let mut place = |element: Div, at: Bounds<Pixels>, window: &mut Window| {
            let mut element = element.w(at.size.width).h(at.size.height).into_any_element();
            element.layout_as_root(at.size.map(AvailableSpace::Definite), window, cx);
            element.prepaint_at(at.origin, window, cx);
            element
        };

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
                let shown = self.table.cells(row).enumerate();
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
                    let selector = format!("file-viewer-cell {}{} {}", column_name(column), row + 1, cell.text);
                    let element = div()
                        .debug_selector(move || selector)
                        .flex()
                        .items_center()
                        .px(px(PADDING))
                        .child(cell_text(cell.text).when(cell.number, |b| b.text_right()));
                    cells.push(place(element, area(&at), window));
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
                cells.push(place(element, area(merged), window));
            }
            let ring = div().border_2().border_color(PRIMARY()).bg(alpha(PRIMARY(), 0x14));
            cells.push(place(ring, area(&self.picked()), window));
            cells
        });

        let picked = self.picked();
        let names = window.with_content_mask(Some(names_mask), |window| {
            let names = columns.clone().map(|column| {
                let name = column_name(column);
                let selector = format!("file-viewer-column {name}");
                let at = Bounds::from_corners(point(x(column), origin.y - head), point(x(column + 1), origin.y));
                let heading = heading(name, (picked.left..=picked.right).contains(&column));
                place(heading.debug_selector(move || selector), at, window)
            });
            names.collect::<Vec<_>>()
        });
        let numbers = window.with_content_mask(Some(numbers_mask), |window| {
            let numbers = rows.clone().map(|row| {
                let number = (row + 1).to_string();
                let selector = format!("file-viewer-row {number}");
                let at = Bounds::from_corners(point(origin.x - gutter, y(row)), point(origin.x, y(row + 1)));
                let heading = heading(number, (picked.top..=picked.bottom).contains(&row));
                place(heading.debug_selector(move || selector), at, window)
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
            corner: place(heading(String::new(), false), corner, window),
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

    /// Two columns, 56 and 139 wide, and `rows` rows beside a gutter.
    fn table(rows: usize) -> Table {
        let mut table = TableBuilder::default();
        table.put(0, 1, "123456789012345", true);
        table.put(rows - 1, 0, "end", false);
        table.done()
    }

    // Condition 6.
    #[test]
    fn only_the_rows_and_columns_in_view_are_made() {
        let places = Places::new(&table(100_000));
        assert_eq!(places.lefts, [0., 56., 195.]);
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
        let places = Places::new(&table(100_000));
        // Where the window has the first cell in view: with the whole Viewer scrolled, not where the table starts.
        let origin = point(px(140.), px(70.));
        let cell_at = |x: f32, y: f32, left: f32, top: f64| {
            places.cell_at(origin + point(px(x), px(y)), View { origin, left, top })
        };
        assert_eq!(cell_at(55., 23., 0., 0.), Some((0, 0)));
        assert_eq!(cell_at(56., 24., 0., 0.), Some((1, 1)));
        let far = 24. * 90_000.;
        assert_eq!(cell_at(5., 30., 50., far), Some((90_001, 0)));
        assert_eq!(cell_at(6., 30., 50., far), Some((90_001, 1)));
        // The name of a column, the number of a row, and past the last cell.
        assert_eq!(cell_at(10., -1., 50., far), None);
        assert_eq!(cell_at(-1., 10., 50., far), None);
        assert_eq!(cell_at(195., 0., 0., 0.), None);
        assert_eq!(cell_at(0., 24., 0., 24. * 99_999.), None);
    }

    #[test]
    fn the_keys_go_from_cell_to_cell_and_past_merged_ones() {
        let title = Merged {
            top: 1,
            left: 0,
            bottom: 2,
            right: 1,
        };
        let mut cells = TableBuilder::new([title]);
        cells.put(1, 0, "title", false);
        cells.put(0, 2, "c1", false);
        cells.put(9, 1, "b10", false);
        let mut pane = TablePane::new(cells.done(), Some(((0, 1), Point::default())));
        for (key, picked) in [
            ("down", (1, 0)),
            // In the column it came from.
            ("down", (3, 1)),
            ("up", (1, 0)),
            ("right", (2, 2)),
            ("left", (1, 0)),
            ("up", (0, 1)),
            ("up", (0, 1)),
            ("home", (0, 0)),
            ("left", (0, 0)),
            ("end", (0, 2)),
            ("right", (0, 2)),
        ] {
            assert!(pane.go(key));
            let cell = pane.picked();
            assert_eq!((cell.top, cell.left), picked, "{key}");
        }
        for _ in 0..20 {
            assert!(pane.go("pagedown"));
        }
        assert_eq!(pane.picked, (9, 2));
        assert!(!pane.go("enter"));
    }

    #[test]
    fn a_cell_is_scrolled_into_view_as_little_as_that_takes() {
        assert_eq!(nearest(100., 120.0..144., 200.), 100.);
        assert_eq!(nearest(100., 72.0..96., 200.), 72.);
        assert_eq!(nearest(100., 288.0..312., 200.), 112.);
        // Larger than the room, from its start.
        assert_eq!(nearest(100., 120.0..500., 200.), 120.);
    }

    // Past 2^24 px down, at row 699,051, an f32 tells every other pixel.
    #[test]
    fn a_slow_scroll_moves_a_long_table_however_far_down_it_is() {
        let (scroll, left) = (ScrollHandle::new(), Cell::new(0.));
        let start = -20_000_000.;
        scroll.set_offset(point(px(0.), px(start)));
        for _ in 0..10 {
            let delta = point(px(0.), px(-1.));
            Grid::keep_left(&scroll, &left, delta);
            // As the scroller then moves it.
            scroll.set_offset(scroll.offset() + delta);
        }
        let moved = f64::from(scroll.offset().y) - f64::from(start);
        assert!((moved + left.get() + 10.).abs() < 0.001, "{moved} and {}", left.get());
        assert!(moved <= -8., "{moved}");
    }

    #[test]
    fn a_text_goes_on_over_the_cells_without_one_up_to_the_next_that_has_one() {
        let merged = Merged {
            top: 3,
            left: 2,
            bottom: 3,
            right: 3,
        };
        let long = "とても長い文字がここに入っています";
        let mut cells = TableBuilder::new([merged]);
        for (row, column, text, number) in [
            (0, 0, long, false),
            (1, 0, long, false),
            (1, 2, "c2", false),
            (2, 0, "12345678901234567890123456789", true),
            (3, 1, long, false),
            (3, 2, "merged", false),
            (4, 0, "short", false),
            (4, 5, "f5", false),
        ] {
            cells.put(row, column, text, number);
        }
        let cells = cells.done();
        let mut places = Places::new(&cells);
        places.lefts = (0..7).map(|column| column as f32 * 56.).collect();
        let grid = Grid {
            picked: cells.merged_with(0, 0),
            table: Rc::new(cells),
            places: Rc::new(places),
            scroll: ScrollHandle::new(),
            drawn: Rc::default(),
        };
        // 17 letters of 12.125px, and 17px beside them: over four columns.
        for (row, column, last) in [(0, 0, 3), (1, 0, 1), (2, 0, 0), (3, 1, 1), (4, 0, 0), (4, 5, 5)] {
            let spans = grid.table.spans(row);
            assert_eq!(grid.last_under(row, column, &spans, &[merged]), last, "{row}, {column}");
        }
    }

    #[test]
    fn a_number_is_said_with_commas() {
        assert_eq!([7, 1234, 1_048_576].map(with_commas), ["7", "1,234", "1,048,576"]);
    }
}

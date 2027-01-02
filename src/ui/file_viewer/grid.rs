// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A table in the Viewer and in the file panel, as Excel shows a sheet: the names of the columns and the numbers of the
//! rows stay as the cells scroll, a press or an arrow key picks a cell, whose whole text is above them, and Ctrl+C (⌘C)
//! copies it. Only the cells in view are made each frame: a sheet may have a million rows.
//!
//! The columns of a table with a heading are named by it, and a press of a name puts the rows in the order of its
//! column (`sort.rs`). Here a row is told by its place among those shown, unless it is said to be the table's: of a
//! table read a part at a time (`parts.rs`), the table has only the rows that are read.

mod parts;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::file_text::normalize_newlines;
use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClipboardItem, ContentMask, Context, DispatchPhase, Div, Element,
    ElementId, Entity, FontWeight, GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, Keystroke, LayoutId,
    MouseButton, MouseDownEvent, Pixels, Point, Render, ScrollEvent, ScrollHandle, SharedString, Style, Task,
    WeakEntity, Window, div, fill, point, prelude::*, px, relative, size,
};

use self::parts::{Parts, ReadParts};
use super::super::anim::HoverColorsExt;
use super::super::files_panel::{LINE_HEIGHT, TEXT_SIZE};
use super::super::focus_ring::{FocusRingExt, focus_visible};
use super::super::icons::icon;
use super::super::reading;
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::tab_stops::{Stop, Stops, reveal};
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, PRIMARY, RADIUS_XL, SURFACE, TwText, alpha, border, selected_bg,
    selected_fg,
};
use super::super::tooltip;
use super::super::touch::ScrollsDown as _;
use super::sort::{Sort, order};
use super::table::{self, MAX_WIDTH, Merged, Span, Table, around, column_name, column_width, text_width, width_up_to};

const ROW_HEIGHT: f32 = 24.;
/// What a cell has on each side of its text.
const PADDING: f32 = 8.;
/// How many lines there is room for of the text of the cell picked, over the table.
const TEXT_LINES: f32 = 2.;
/// The most columns the text of a cell is drawn over beside its own.
const DRAWN_OVER: usize = 100;
/// The width of the narrowest letters (`i`), in that of the size of them all.
const NARROWEST_LETTER: f32 = 0.25;
/// The arrow beside the name of the column the rows are in the order of, and what is between them.
const ARROW: f32 = 14.;
const ARROW_GAP: f32 = 4.;
/// The most room for the type of a column beside its name.
const MAX_KIND: f32 = 160.;
/// The room for what is said in a row that is not read yet, over its first cells.
const READING_WIDTH: f32 = 120.;
/// A table of more rows is let go of on a thread of its own: a million of them would hold the window.
const MANY_ROWS: usize = 10_000;

/// The id of the table among the stops of where it is shown…
const TABLE: &str = "table";
/// …that of the text of the cell picked in it…
const PICKED: &str = "picked";
/// …and that of the names of the columns: Tab comes to that of the cell picked.
const HEADING: &str = "heading";
/// The most letters shown of the text of the cell picked, as many as a cell of Excel has. A value of a CSV may be as
/// long as the file, and that takes seconds to lay out.
const MAX_PICKED: usize = 32_767;
/// The most letters of the name of its column there is room for beside that text.
const MAX_NAME: usize = 500;
/// The most letters of it that its tooltip says, for that to have room in the smallest window.
const MAX_SAID: usize = 1000;

pub(super) struct TablePane {
    table: Arc<Table>,
    /// The one read last, which is shown once its rows are in order.
    latest: Arc<Table>,
    /// The type of each column, said beside its name, of a table whose columns have one.
    kinds: Rc<[SharedString]>,
    places: Rc<Places>,
    rows: Rows,
    /// What reads the rows, of a table read a part at a time.
    parts: Option<Parts>,
    sort: Option<Sort>,
    sorting: Option<Task<()>>,
    /// The row and the column of the cell pressed last or the keys came to, the first one before that.
    picked: (usize, usize),
    /// How far the text of that cell is scrolled, over the table.
    text_scroll: ScrollHandle,
    keys: Keys,
    /// Whether the keys had come to the name of a column as the table was drawn last.
    on_heading: bool,
    scroll: ScrollHandle,
    drawn: Rc<Drawn>,
}

/// The parts the keys come to where a table is shown, in the Viewer or in the file panel, with those of the table among
/// them.
#[derive(Clone, Default)]
pub(super) struct Keys {
    pub(super) stops: Stops,
    /// What the file panel scrolls by; none in the Viewer.
    pub(super) within: Option<ScrollHandle>,
    /// Whether the tabs of its sheets are under the table, in the same box.
    pub(super) over_tabs: bool,
    /// Whether the list of the tables is at the left of the table, in the same box.
    pub(super) beside_list: bool,
}

impl Keys {
    fn stop(&self, id: impl Into<SharedString>, cx: &App) -> Stop {
        match &self.within {
            Some(within) => self.stops.stop_in(id, within, cx),
            None => self.stops.stop(id, cx),
        }
    }

    /// Where the keys come to the table.
    pub(super) fn table(&self, cx: &App) -> Stop {
        self.stop(TABLE, cx)
    }
}

/// Whether a part of a table has the focus, of those `stops` is of.
pub(super) fn have_keys(stops: &Stops, window: &Window) -> bool {
    (stops.focused_id(window)).is_some_and(|id| [TABLE, PICKED, HEADING].contains(&id.as_str()))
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
    fn of(table: &Table) -> Self {
        Rows::From(table.first_row())
    }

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

    /// Where the table's row `row` is shown, if it is in the order.
    fn place(&self, row: usize) -> Option<usize> {
        match self {
            Rows::From(first) => row.checked_sub(*first),
            Rows::Ordered(order) => order.iter().position(|&other| other == row),
            Rows::Read(_) => None,
        }
    }
}

/// Where the person was in a table: the cell picked, and how far it was scrolled.
pub(super) type Place = ((usize, usize), Point<Pixels>);

/// What drawing the table leaves for a press in it, and for drawing it again.
#[derive(Default)]
struct Drawn {
    view: Cell<Option<View>>,
    /// Where the cells of the table's rows in view are in them.
    spans: RefCell<HashMap<usize, Rc<[Span]>>>,
    /// Where the text of the cell picked is, by the row of the table and the column it is in.
    picked: RefCell<Option<((usize, usize), Span)>>,
    /// How much further it was asked to scroll down than it did: so far down that f32 tells no single pixels, a slow
    /// scroll would not move it at all.
    left: Cell<f64>,
}

/// Where the first cell in view would be, and how far the table is scrolled there. In f64, as the last rows of a long
/// table are further down than f32 tells the pixels of.
#[derive(Clone, Copy)]
struct View {
    origin: Point<Pixels>,
    left: f32,
    top: f64,
}

impl TablePane {
    /// The table, as it was left at `place`.
    pub(super) fn new(table: Table, place: Option<Place>, keys: Keys) -> Self {
        let (picked, offset) = place.unwrap_or_default();
        let scroll = ScrollHandle::new();
        scroll.set_offset(offset);
        let table = Arc::new(table);
        Self {
            places: Rc::new(Places::new(&table)),
            rows: Rows::of(&table),
            latest: table.clone(),
            table,
            kinds: Rc::default(),
            parts: None,
            sort: None,
            sorting: None,
            picked,
            text_scroll: ScrollHandle::new(),
            keys,
            on_heading: false,
            scroll,
            drawn: Rc::default(),
        }
    }

    /// The same file was written since, and read again into `table`: the order, the cell picked and how far it was
    /// scrolled stay, as far as it still has them.
    pub(super) fn read_again(&mut self, table: Table, cx: &mut Context<Self>) {
        self.sort = self.sort.filter(|sort| sort.column < table.widths().len());
        self.latest = Arc::new(table);
        self.arrange(false, cx);
    }

    pub(super) fn place(&self) -> Place {
        (self.picked, self.scroll.offset())
    }

    /// About how much memory it takes, in bytes.
    pub(super) fn size(&self) -> usize {
        self.table.size()
    }

    /// The cells merged with the one picked, or that one alone.
    fn picked(&self) -> Merged {
        self.table.merged_with(self.picked.0, self.picked.1)
    }

    /// The text of that cell, which Ctrl+C (⌘C) copies wherever in the Viewer the focus is.
    pub(super) fn picked_text(&self) -> &str {
        self.picked_cell().text
    }

    fn picked_cell(&self) -> table::Cell<'_> {
        let picked = self.picked();
        let Some(row) = self.rows.at(picked.top) else {
            let parts = self.parts.as_ref();
            return parts.and_then(|parts| parts.let_go_of(&picked)).unwrap_or_default();
        };
        let at = (row, picked.left);
        let mut kept = self.drawn.picked.borrow_mut();
        // Finding it goes through all the texts before it, which may be as long as the file.
        let (_, span) = match kept.take() {
            Some(known) if known.0 == at => kept.insert(known),
            _ => kept.insert((at, self.table.span(at.0, at.1))),
        };
        self.table.at(at.0, span)
    }

    /// Picks the cell at `position` of the window.
    fn press(&mut self, position: Point<Pixels>) {
        if let Some(cell) = (self.drawn.view.get()).and_then(|view| self.places.cell_at(position, view)) {
            self.pick(cell);
        }
    }

    fn pick(&mut self, cell: (usize, usize)) {
        let before = self.picked();
        self.picked = cell;
        // Another cell is read from its first line.
        if self.picked() != before {
            self.text_scroll.set_offset(Point::default());
        }
    }

    /// Scrolls the text of the cell picked by `key`: false where all of it is in view, or for a key that scrolls none.
    fn scroll_text(&self, key: &str) -> bool {
        let most = self.text_scroll.max_offset().y;
        let down = match key {
            "up" => px(-LINE_HEIGHT),
            "down" => px(LINE_HEIGHT),
            "pageup" => px(-TEXT_LINES * LINE_HEIGHT),
            "pagedown" => px(TEXT_LINES * LINE_HEIGHT),
            "home" => -most,
            "end" => most,
            _ => return false,
        };
        let mut offset = self.text_scroll.offset();
        offset.y = (offset.y - down).clamp(-most.max(px(0.)), px(0.));
        self.text_scroll.set_offset(offset);
        most > px(0.)
    }

    /// Picks the cell `key` goes to from the one picked: false for a key that goes to none.
    fn go(&mut self, key: &str) -> bool {
        // One row fewer than there is room for, to go on reading from.
        let page = ((f32::from(self.scroll.bounds().size.height) / ROW_HEIGHT) as usize)
            .saturating_sub(3)
            .max(1);
        let (from, (row, column)) = (self.picked(), self.picked);
        let (row, column) = match key {
            "up" => (from.top.saturating_sub(1), column),
            "down" => (from.bottom + 1, column),
            "left" => (row, from.left.saturating_sub(1)),
            "right" => (row, from.right + 1),
            "pageup" => (from.top.saturating_sub(page), column),
            "pagedown" => (from.bottom + page, column),
            "home" => (row, 0),
            "end" => (row, usize::MAX),
            _ => return false,
        };
        let columns = self.places.lefts.len() - 1;
        self.pick((
            row.min(self.places.rows.saturating_sub(1)),
            column.min(columns.saturating_sub(1)),
        ));
        true
    }

    /// Scrolls to the row of the cell picked.
    fn show_row(&self) {
        let (cell, bounds) = (self.picked(), self.scroll.bounds());
        let view = bounds.size;
        let down = |row: usize| row as f64 * f64::from(ROW_HEIGHT);
        let top = nearest(
            -f64::from(self.scroll.offset().y),
            down(cell.top)..down(cell.bottom + 1),
            f64::from(f32::from(view.height) - ROW_HEIGHT - THICKNESS),
        );
        self.scroll.set_offset(point(self.scroll.offset().x, px(-top as f32)));
        self.drawn.left.set(0.);
        // A low window has no room for the whole table in the file panel, which then scrolls too.
        // From above the row, where the names of the columns are drawn over the one before it.
        let above = point(bounds.left(), bounds.top() + px((down(cell.top) - top) as f32));
        let shown = Bounds::new(above, size(view.width, px(2. * ROW_HEIGHT)));
        reveal(shown, &self.keys.within);
    }

    /// Scrolls sideways to the column of the cell picked.
    fn show_column(&self) {
        let (cell, lefts, offset) = (self.picked(), &self.places.lefts, self.scroll.offset());
        let left = nearest(
            -f64::from(offset.x),
            f64::from(lefts[cell.left])..f64::from(lefts[cell.right + 1]),
            f64::from(f32::from(self.scroll.bounds().size.width) - self.places.gutter - THICKNESS),
        );
        self.scroll.set_offset(point(px(-left as f32), offset.y));
    }

    /// The name of `column` is pressed.
    fn sort_by(&mut self, column: usize, cx: &mut Context<Self>) {
        self.sort = Sort::pressed(self.sort, column);
        if !self.read_anew(cx) {
            self.arrange(true, cx);
        }
        cx.notify();
    }

    /// Shows the table read last with its rows in the order asked for, `from_top` or scrolled as far as now. They are put
    /// in it away from the window, as a long table takes longer than a frame.
    fn arrange(&mut self, from_top: bool, cx: &mut Context<Self>) {
        let table = self.latest.clone();
        self.sorting = None;
        match self.sort {
            None => self.show(table, None, from_top, cx),
            Some(sort) => {
                let sorted = cx.background_executor().spawn({
                    let table = table.clone();
                    async move { order(&table, sort) }
                });
                self.sorting = Some(cx.spawn(async move |this, cx| {
                    let order = sorted.await;
                    this.update(cx, |this, cx| this.show(table, Some(order), from_top, cx))
                        .ok();
                }));
            }
        }
        cx.notify();
    }

    /// Shows the rows of `table` in `order`, or as they are in the file, with the cell picked where its row is now.
    fn show(&mut self, table: Arc<Table>, order: Option<Vec<usize>>, from_top: bool, cx: &mut Context<Self>) {
        let before = (self.rows.at(self.picked.0), self.picked.1);
        if !Arc::ptr_eq(&table, &self.table) {
            self.places = Rc::new(Places::new(&table));
            self.drawn.spans.borrow_mut().clear();
            *self.drawn.picked.borrow_mut() = None;
            self.table = table;
        }
        self.rows = order.map_or_else(|| Rows::of(&self.table), |order| Rows::Ordered(order.into()));
        let row = before.0.and_then(|row| self.rows.place(row));
        let row = row.unwrap_or(self.picked.0);
        self.picked = (
            row.min(self.places.rows.saturating_sub(1)),
            self.picked.1.min(self.places.lefts.len().saturating_sub(2)),
        );
        if (self.rows.at(self.picked.0), self.picked.1) != before {
            self.text_scroll.set_offset(Point::default());
        }
        if from_top {
            self.scroll.set_offset(point(self.scroll.offset().x, px(0.)));
            self.drawn.left.set(0.);
        }
        cx.notify();
    }

    /// The arrows, Page Up and Page Down, Home and End pick another cell, whatever part around the table has the focus,
    /// which the table then takes, unless they go along the names of the columns. On the text of the cell picked, they
    /// scroll it where it has more lines than there is room for. Whether `keystroke` was one of them.
    pub(super) fn key_down(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (key, modifiers) = (keystroke.key.as_str(), keystroke.modifiers);
        if modifiers.modified() {
            return false;
        }
        let on = |id: &'static str| self.keys.stop(id, cx).focus.is_focused(window);
        let along = on(HEADING) && matches!(key, "left" | "right" | "home" | "end");
        if !(on(PICKED) && self.scroll_text(key)) {
            if !self.go(key) {
                return false;
            }
            self.show_column();
            // Along the names, the rows in view stay.
            if !along {
                self.show_row();
                window.focus(&self.keys.table(cx).focus, cx);
            }
        }
        cx.notify();
        true
    }

    /// Ctrl+C (⌘C) with the focus in the table copies the text of the cell picked, and an empty one leaves what was
    /// copied before. Whether `keystroke` was that.
    fn copy(&self, keystroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let modifiers = keystroke.modifiers;
        if keystroke.key != "c" || !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return false;
        }
        let text = self.picked_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        }
        true
    }

    /// The cell picked: where it is, and its whole text.
    fn render_picked(&self, cx: &App) -> impl IntoElement + use<> {
        let picked = self.picked();
        let number = self.rows.number(picked.top);
        let address = if self.table.is_headed() {
            let name = heading_name(&self.table, &self.places, picked.left);
            // As text, for its digits not to be grouped: a sheet's address has them as they are.
            let args = [
                ("row", number.to_string().into()),
                ("column", one_line(&name, MAX_NAME).into()),
            ];
            i18n::text_with("viewer-table-cell", args)
        } else {
            format!("{}{number}", column_name(picked.left))
        };
        let cell = self.picked_cell();
        let (said, text) = (cell.said, SharedString::from(shown_text(cell.text)));
        let stop = self.keys.stop(PICKED, cx);
        stop.drawn(div().id("file-viewer-picked"))
            .debug_selector(|| format!("file-viewer-picked {address} {text}"))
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
                    .id("file-viewer-picked-text")
                    .track_focus(&stop.focus.clone().tab_stop(!text.is_empty()))
                    // A press takes the focus off all in the Viewer first, and one on the scrollbar is not told of here.
                    .when(self.keys.within.is_none(), |b| {
                        let focus = stop.focus.clone();
                        b.capture_any_mouse_down(move |_, window, cx| window.focus(&focus, cx))
                    })
                    .flex_1()
                    .min_w_0()
                    .h(px(TEXT_LINES * LINE_HEIGHT))
                    .scroll_down()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.text_scroll)
                    .on_scroll(kept_scroll(&self.text_scroll))
                    .when(said, |b| b.text_color(MUTED_FG()))
                    .child(div().debug_selector(|| "file-viewer-picked-text".into()).child(text))
                    .scrollbars()
                    .handle(&self.text_scroll)
                    .focus_ring(Some(&stop.focus)),
            )
    }
}

impl Render for TablePane {
    /// In a column that it fills, or takes no more than the height of: ringed while the keys brought the focus to it,
    /// which what it is in takes.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.read_in_view(cx);
        let heading = (self.table.is_headed()).then(|| self.keys.stop(HEADING, cx));
        let on_heading = (heading.as_ref()).is_some_and(|stop| focus_visible(&stop.focus, window, cx));
        if on_heading && !self.on_heading {
            self.show_column();
        }
        self.on_heading = on_heading;
        let cut = match &self.parts {
            Some(parts) => parts.said(),
            None => self.table.is_cut().then(|| {
                let count = [("count", self.table.row_count().into())];
                let said = if self.table.is_cut_in_row() {
                    i18n::text_with("viewer-table-cut-in-row", count)
                } else {
                    i18n::text_with("viewer-table-cut", count)
                };
                said.into()
            }),
        };
        let cut = cut.map(|said| {
            div()
                .debug_selector(|| format!("file-viewer-cut {said}"))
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
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.scroll)
            .on_scroll(kept_scroll(&self.scroll))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.press(event.position);
                    cx.notify();
                }),
            )
            .child(Grid {
                table: self.table.clone(),
                kinds: self.kinds.clone(),
                places: self.places.clone(),
                rows: self.rows.clone(),
                sort: self.sort,
                picked: self.picked(),
                scroll: self.scroll.clone(),
                drawn: self.drawn.clone(),
                heading,
                on_viewer: self.keys.within.is_none(),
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
            .when(self.places.rows > 0, |b| b.child(self.render_picked(cx)))
            // The first column is at the left, as in Excel for a workbook made so.
            .child(reading::left_to_right(cells))
            .children(cut)
            // Its ring is within the round corners of the box the table is in, which gpui does not cut it to.
            .rounded_t(px(RADIUS_XL - 1.))
            .when(!self.keys.over_tabs, |b| b.rounded_b(px(RADIUS_XL - 1.)))
            .when(self.keys.beside_list, |b| b.rounded_l(px(0.)))
            .focus_ring(Some(&self.keys.table(cx).focus))
            .inset()
    }
}

impl Drop for TablePane {
    fn drop(&mut self) {
        if self.table.row_count().max(self.latest.row_count()) > MANY_ROWS {
            // No element that draws them is left between two frames.
            let tables = (std::mem::take(&mut self.table), std::mem::take(&mut self.latest));
            std::thread::spawn(move || drop(tables));
        }
    }
}

/// The table `pane` where nothing around it takes the focus for it: a press in it brings the keys to `stop`, its own
/// ([`Keys::table`]), as Tab does.
pub(super) fn with_keys(pane: &Entity<TablePane>, stop: &Stop) -> impl IntoElement + use<> {
    let keyed = pane.clone();
    stop.drawn(div().id("file-viewer-keyed-table"))
        .track_focus(&stop.focus)
        .flex_1()
        .min_h_0()
        .min_w_0()
        .flex()
        .flex_col()
        .on_key_down(move |event, window, cx| {
            let key = &event.keystroke;
            if keyed.update(cx, |pane, cx| pane.key_down(key, window, cx) || pane.copy(key, cx)) {
                cx.stop_propagation();
            }
        })
        .child(pane.clone())
}

/// What the heading of `table` names the column `column`: its letter, as Excel's, where the heading has nothing.
fn heading_name<'a>(table: &'a Table, places: &Places, column: usize) -> Cow<'a, str> {
    let name = places.name(table, column);
    if name.trim().is_empty() {
        column_name(column).into()
    } else {
        name.into()
    }
}

/// The text of the cell picked as it is shown: up to [`MAX_PICKED`], its lines ended as this system's fonts draw them.
fn shown_text(text: &str) -> String {
    let (text, more) = match text.char_indices().nth(MAX_PICKED) {
        Some((end, _)) => (&text[..end], "…"),
        None => (text, ""),
    };
    normalize_newlines(text).replace(|c: char| c.is_control() && c != '\n', " ") + more
}

/// Keeps a scroll over what `scroll` moves from what is around it, which scrolls too in a low window: it goes on there
/// once that was at its end before it.
fn kept_scroll(scroll: &ScrollHandle) -> impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static {
    let (scroll, before) = (scroll.clone(), scroll.offset());
    move |_, _, cx| {
        let most = scroll.max_offset();
        // The scroll has moved it by now, past its end too.
        let shown = |at: Point<Pixels>| point(at.x.clamp(-most.x, px(0.)), at.y.clamp(-most.y, px(0.)));
        let at = shown(scroll.offset());
        if at != shown(before) || (at.y < px(0.) && at.y > -most.y) {
            cx.stop_propagation();
        }
    }
}

/// How far to scroll from `at` for what is at `there` to be in the `room` there is, as little as brings it in: to its
/// start, where it is larger than that.
pub(super) fn nearest(at: f64, there: Range<f64>, room: f64) -> f64 {
    if there.start < at || there.end - there.start > room {
        there.start
    } else {
        at.max(there.end - room)
    }
}

/// The type of the column `column`, where it has one.
fn kind(kinds: &[SharedString], column: usize) -> Option<&SharedString> {
    kinds.get(column).filter(|kind| !kind.is_empty())
}

/// `width`, in hundredths of the size of the letters, in whole pixels.
fn pixels(width: usize) -> f32 {
    (width as f32 * TEXT_SIZE / 100.).ceil()
}

/// Where the cells of a table are, from the left of the first column and the top of the first row shown.
struct Places {
    /// The left of each column, and the right of the last.
    lefts: Vec<f32>,
    /// How many are shown: all but the heading.
    rows: usize,
    /// How wide the numbers of the rows are.
    gutter: f32,
    /// Where the names of the columns are in the heading, and which of the columns begin with a number under it: finding
    /// a cell goes through those before it, of which one line may have very many.
    names: Vec<Span>,
    numbers: Vec<bool>,
}

impl Places {
    fn new(table: &Table) -> Self {
        Self::of(table, table.row_count() - table.first_row(), &[])
    }

    /// Of `rows` rows shown, whose columns are of the types `kinds`.
    fn of(table: &Table, rows: usize, kinds: &[SharedString]) -> Self {
        let (names, first) = if table.is_headed() {
            (table.spans(0), table.spans(table.first_row()))
        } else {
            Default::default()
        };
        let mut lefts = vec![0.];
        for (column, width) in table.widths().iter().enumerate() {
            let mut width = pixels(column_width(*width));
            if table.is_headed() {
                // Its letters are heavier than those of the cells, and a little wider.
                let name = names.get(column).map_or("", |span| table.at(0, span).text);
                let kind = kind(kinds, column).map_or(0., |kind| ARROW_GAP + pixels(text_width(kind)).min(MAX_KIND));
                width = width.max(pixels(around(text_width(name) * 104 / 100)) + kind + ARROW_GAP + ARROW);
            }
            lefts.push(lefts[lefts.len() - 1] + width);
        }
        Self {
            lefts,
            rows,
            gutter: pixels(around(text_width(&(table.first_row() + rows).to_string()))).max(40.),
            names,
            numbers: first.iter().map(|span| span.number).collect(),
        }
    }

    /// What the heading of `table` has for `column`.
    fn name<'a>(&self, table: &'a Table, column: usize) -> &'a str {
        self.names.get(column).map_or("", |span| table.at(0, span).text)
    }

    /// How far to be scrolled for the first column in view, `left` of the way along where the columns were `before`, to
    /// stay where it is as those before it got wider.
    fn kept_from(&self, before: &Places, left: f32) -> f32 {
        let column = before.lefts.partition_point(|&column_left| column_left <= left).max(1) - 1;
        match (self.lefts.get(column), before.lefts.get(column)) {
            (Some(now), Some(then)) => left + now - then,
            _ => left,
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

    /// The cell at `position` of the window, in which the table is drawn at `view`: none where the names of the columns
    /// or the numbers of the rows are, nor past the last cell.
    fn cell_at(&self, position: Point<Pixels>, view: View) -> Option<(usize, usize)> {
        let at = position - view.origin;
        if at.x < px(0.) || at.y < px(0.) {
            return None;
        }
        let x = f32::from(at.x) + view.left;
        let row = ((f64::from(at.y) + view.top) / f64::from(ROW_HEIGHT)) as usize;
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
    picked: Merged,
    scroll: ScrollHandle,
    drawn: Rc<Drawn>,
    /// Where the keys come to the names of the columns, of a table with a heading.
    heading: Option<Stop>,
    /// Drawn on the Viewer, not in the file panel.
    on_viewer: bool,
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
    /// All of it, where nothing lies over it.
    area: Hitbox,
}

impl Grid {
    /// Where the cells of the rows `rows` are in them, kept as long as these are in view: none in one not read yet.
    fn spans(&self, rows: &Range<usize>) -> Vec<Rc<[Span]>> {
        let rows: Vec<Option<usize>> = rows.clone().map(|row| self.rows.at(row)).collect();
        let mut kept = self.drawn.spans.borrow_mut();
        kept.retain(|row, _| rows.contains(&Some(*row)));
        let mut spans = |row| kept.entry(row).or_insert_with(|| self.table.spans(row).into()).clone();
        rows.into_iter()
            .map(|row| row.map(&mut spans).unwrap_or_default())
            .collect()
    }

    /// The last column the text in `column` is drawn over, in the row `row` whose cells are `spans`: its own, or one
    /// after it, as long as they have no text and it is wider than those before. Under a heading, that of another column
    /// would name it.
    fn last_under(&self, row: usize, column: usize, spans: &[Span], merged: &[Merged]) -> usize {
        let goes_on = |span: &&Span| !span.number && !self.table.is_headed();
        let (Some(span), Some(table_row)) = (spans.get(column).filter(goes_on), self.rows.at(row)) else {
            return column;
        };
        let (text, lefts) = (self.table.at(table_row, span).text, &self.places.lefts);
        let free = |column: usize| {
            column + 1 < lefts.len()
                && spans.get(column).is_none_or(Span::is_empty)
                && !merged.iter().any(|merged| merged.has(row, column))
        };
        if !free(column + 1) {
            return column;
        }
        let widest = lefts[lefts.len().min(column + DRAWN_OVER) - 1] - lefts[column];
        let width = pixels(around(width_up_to(text, (widest / TEXT_SIZE * 100.) as usize)));
        let mut last = column;
        while lefts[last + 1] - lefts[column] < width && last < column + DRAWN_OVER && free(last + 1) {
            last += 1;
        }
        last
    }

    /// What a scroll of `delta` moves the table less than it says, for the next one to make up for: before the scroller
    /// moves it. Whether this one made up for some.
    fn keep_left(scroll: &ScrollHandle, left: &Cell<f64>, delta: Point<Pixels>) -> bool {
        if delta.y.abs() <= delta.x.abs() {
            return false;
        }
        let mut offset = scroll.offset();
        let (mut at, before) = (f32::from(offset.y), f32::from(offset.y));
        at += left.get() as f32;
        if at != before {
            offset.y = px(at);
            scroll.set_offset(offset);
        }
        let made_up = f64::from(at) - f64::from(before);
        let moved = f64::from(at + f32::from(delta.y)) - f64::from(at);
        left.set(left.get() - made_up + f64::from(delta.y) - moved);
        at != before
    }

    /// The name the heading gives the column `column`, and its type, drawn `at` its place over the texts of it: pressed,
    /// it puts the rows in order. The keys come by `stop` to that of the cell picked.
    fn column_heading(
        &self,
        column: usize,
        stop: &Stop,
        at: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let picked = (self.picked.left..=self.picked.right).contains(&column);
        let name = heading_name(&self.table, &self.places, column);
        let kind = kind(&self.kinds, column).cloned();
        // Where columns have types, all the names start at the left, as they do beside one.
        let at_right = self.kinds.is_empty() && self.places.numbers.get(column).copied().unwrap_or_default();
        let kind_cut = (kind.as_ref()).is_some_and(|kind| pixels(text_width(kind)) > MAX_KIND);
        let cut = (kind_cut || text_width(&name) >= MAX_WIDTH).then(|| match &kind {
            Some(kind) => format!("{} {kind}", name_said(&name)),
            None => name_said(&name),
        });
        let arrow = self.sort.filter(|sort| sort.column == column).map(|sort| {
            let name = if sort.descending { "arrow-down" } else { "arrow-up" };
            icon(name, ARROW, FOREGROUND())
        });
        let pane = self.pane.clone();
        let press = move |_: &mut Window, cx: &mut App| {
            pane.update(cx, |pane, cx| pane.sort_by(column, cx)).ok();
        };
        let heading = heading(picked)
            .id(("file-viewer-heading", column))
            .debug_selector(|| match &kind {
                Some(kind) => format!("file-viewer-heading {name} {kind}"),
                None => format!("file-viewer-heading {name}"),
            })
            .gap(px(ARROW_GAP))
            .px(px(PADDING))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover_now(|b| if picked { b } else { b.text_color(FOREGROUND()) })
            .child(cell_text(&name, at.size.width).when(at_right, |b| b.text_right()))
            .children(kind.map(|kind| {
                div()
                    .flex_none()
                    .max_w(px(MAX_KIND))
                    .truncate()
                    .tw_text_xs()
                    .text_color(MUTED_ON_GRAY())
                    .child(kind)
            }))
            .children(arrow)
            .when_some(cut, |b, said| b.tooltip(tooltip::said(said.into(), self.on_viewer)));
        if column == self.picked.left {
            place(stop.button(heading, Some(press)).inset(), at, window, cx)
        } else {
            place(heading.on_click(move |_, window, cx| press(window, cx)), at, window, cx)
        }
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
        .bg(if picked { selected_bg(HIGHLIGHT()) } else { HIGHLIGHT() })
        .text_color(if picked {
            selected_fg(FOREGROUND())
        } else {
            MUTED_ON_GRAY()
        })
}

/// `element`, made to be drawn `at` its place in the window.
fn place(element: impl Styled + IntoElement, at: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> AnyElement {
    let mut element = element.w(at.size.width).h(at.size.height).into_any_element();
    element.layout_as_root(at.size.map(AvailableSpace::Definite), window, cx);
    element.prepaint_at(at.origin, window, cx);
    element
}

/// The text of a cell `width` wide on one line, cut where the cell ends: a text may be much longer than what is drawn.
fn cell_text(text: &str, width: Pixels) -> Div {
    let most = (f32::from(width) / (NARROWEST_LETTER * TEXT_SIZE)) as usize + 1;
    div().flex_1().min_w_0().truncate().child(one_line(text, most))
}

/// The name `name` as a tooltip says it whole: up to [`MAX_SAID`].
pub(super) fn name_said(name: &str) -> String {
    let more = if name.chars().nth(MAX_SAID).is_some() {
        "…"
    } else {
        ""
    };
    one_line(name, MAX_SAID) + more
}

/// The first `most` letters of `text`, on one line.
fn one_line(text: &str, most: usize) -> String {
    let letters = text.chars().take(most);
    letters.map(|c| if c.is_control() { ' ' } else { c }).collect()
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
        // The bars are drawn over the end of what they scroll, which is then under neither.
        style.size.width = px(self.places.gutter + self.places.width() + THICKNESS).into();
        style.size.height = px(ROW_HEIGHT * (self.places.rows + 1) as f32 + THICKNESS).into();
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
        let origin = point(
            view.left().max(bounds.left()) + gutter,
            view.top().max(bounds.top()) + head,
        );
        let left = f32::from((view.left() - bounds.left()).max(px(0.)));
        let top = f64::from((view.top() - bounds.top()).max(px(0.)));
        self.drawn.view.set(Some(View { origin, left, top }));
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
        // What is said in a row that is not read yet may be wider than all the columns.
        let said_end = (origin.x + px(READING_WIDTH)).min(view.right());
        let cells_mask = mask(origin, point(end.x.max(said_end), end.y));
        let width = (end.x - origin.x).max(px(0.));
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
            lines.push(Bounds::new(point(origin.x, y(row + 1) - px(1.)), size(width, px(1.))));
        }

        // Those a text of the rows in view may come to, and those in view.
        let merged: Vec<Merged> = (self.table.merged().iter())
            .filter(|merged| merged.top < rows.end && merged.bottom >= rows.start)
            .filter(|merged| merged.left < columns.end && merged.right + DRAWN_OVER >= columns.start)
            .copied()
            .collect();
        let spans = self.spans(&rows);
        let cells = window.with_content_mask(Some(cells_mask), |window| {
            let mut cells = Vec::new();
            for (row, spans) in rows.clone().zip(&spans) {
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
                            .child(SharedString::from(i18n::text("viewer-loading")));
                        cells.push(place(reading, at, window, cx));
                    }
                    continue;
                };
                // A text before the first column in view may go on into it.
                let before = (spans.iter().take(columns.start).enumerate().rev())
                    .take(DRAWN_OVER)
                    .find(|(_, span)| !span.is_empty())
                    .map(|(column, _)| column)
                    .filter(|&column| self.last_under(row, column, spans, &merged) >= columns.start);
                for column in before.into_iter().chain(columns.clone()) {
                    let Some(span) = spans.get(column).filter(|span| !span.is_empty()) else {
                        continue;
                    };
                    if merged.iter().any(|merged| merged.has(row, column)) {
                        continue;
                    }
                    let cell = self.table.at(table_row, span);
                    let last = self.last_under(row, column, spans, &merged);
                    let mut at = area(&Merged {
                        top: row,
                        left: column,
                        bottom: row,
                        right: last,
                    });
                    let element = div()
                        .debug_selector(|| {
                            let said = if cell.said { "-said" } else { "" };
                            let address = format!("{}{}", column_name(column), self.rows.number(row));
                            format!("file-viewer-cell{said} {address} {}", cell.text)
                        })
                        .flex()
                        .items_center()
                        .px(px(PADDING))
                        // On the ground of the cell picked too.
                        .when(cell.said, |b| b.text_color(MUTED_ON_GRAY()))
                        // Over the lines between the columns it goes on over, but not over those around it.
                        .when(last > column, |b| b.bg(SURFACE()))
                        .child(cell_text(cell.text, at.size.width).when(cell.number, |b| b.text_right()));
                    if last > column {
                        at.size = at.size - size(px(1.), px(1.));
                    }
                    cells.push(place(element, at, window, cx));
                }
            }
            for merged in merged.iter().filter(|merged| merged.right >= columns.start) {
                let at = area(merged);
                let cell = match merged.top.checked_sub(rows.start).and_then(|row| spans.get(row)) {
                    Some(spans) => {
                        let span = spans.get(merged.left);
                        span.map(|span| self.table.at(merged.top, span)).unwrap_or_default()
                    }
                    None => self.table.cell(merged.top, merged.left),
                };
                // Excel merges cells to have a text in the middle of them.
                let element = div()
                    .debug_selector(|| {
                        let address = format!("{}{}", column_name(merged.left), merged.top + 1);
                        format!("file-viewer-cell {address} {}", cell.text)
                    })
                    .flex()
                    .items_center()
                    .px(px(PADDING))
                    .bg(SURFACE())
                    .border_r_1()
                    .border_b_1()
                    .border_color(border())
                    .child(cell_text(cell.text, at.size.width).text_center());
                cells.push(place(element, at, window, cx));
            }
            let ring = div().border_2().border_color(PRIMARY()).bg(alpha(PRIMARY(), 0x14));
            cells.push(place(ring, area(&self.picked), window, cx));
            cells
        });

        let picked = self.picked;
        let names = window.with_content_mask(Some(names_mask), |window| {
            // The name the keys come to is there wherever the table is scrolled to.
            let keyed = (self.heading.is_some() && !columns.contains(&picked.left)).then_some(picked.left);
            let names = columns.clone().chain(keyed).map(|column| {
                let at = Bounds::from_corners(point(x(column), origin.y - head), point(x(column + 1), origin.y));
                if let Some(stop) = &self.heading {
                    return self.column_heading(column, stop, at, window, cx);
                }
                let name = column_name(column);
                let heading = heading((picked.left..=picked.right).contains(&column))
                    .justify_center()
                    .debug_selector(|| format!("file-viewer-column {name}"))
                    .child(name);
                place(heading, at, window, cx)
            });
            names.collect::<Vec<_>>()
        });
        let numbers = window.with_content_mask(Some(numbers_mask), |window| {
            let numbers = rows.clone().map(|row| {
                let number = self.rows.number(row).to_string();
                let at = Bounds::from_corners(point(origin.x - gutter, y(row)), point(origin.x, y(row + 1)));
                let heading = heading((picked.top..=picked.bottom).contains(&row))
                    .justify_center()
                    .debug_selector(|| format!("file-viewer-row {number}"))
                    .child(number);
                place(heading, at, window, cx)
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
            area: window.insert_hitbox(view, HitboxBehavior::Normal),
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
        // Not seen through: where two of them cross, the line would be brighter.
        let color = SURFACE().blend(border());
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
        let (scroll, drawn, line_height) = (self.scroll.clone(), self.drawn.clone(), window.line_height());
        let (view, area) = (window.current_view(), in_view.area.clone());
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            // Told before the scroller, which it is in, and which has the table drawn again for what it moves alone.
            if phase == DispatchPhase::Bubble
                && area.should_handle_scroll(window)
                && Self::keep_left(&scroll, &drawn.left, event.delta.pixel_delta(line_height))
            {
                cx.notify(view);
            }
        });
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
        let mut pane = TablePane::new(cells.done(), Some(((0, 1), Point::default())), Keys::default());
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
            rows: Rows::of(&cells),
            sort: None,
            table: Arc::new(cells),
            kinds: Rc::default(),
            places: Rc::new(places),
            scroll: ScrollHandle::new(),
            drawn: Rc::default(),
            heading: None,
            on_viewer: true,
            pane: WeakEntity::new_invalid(),
        };
        // 17 letters of 12.125px, and 17px beside them: over four columns.
        for (row, column, last) in [(0, 0, 3), (1, 0, 1), (2, 0, 0), (3, 1, 1), (4, 0, 0), (4, 5, 5)] {
            let spans = grid.table.spans(row);
            assert_eq!(grid.last_under(row, column, &spans, &[merged]), last, "{row}, {column}");
        }
    }

    // In the heading's own weight, with the arrow beside it: `customer_name` is drawn 95.4px wide.
    #[test]
    fn a_column_has_room_for_its_name_and_the_arrow_beside_it() {
        let mut cells = TableBuilder::headed();
        cells.put(0, 0, "customer_name", false);
        cells.put(1, 0, "a", false);
        let places = Places::new(&cells.done());
        assert_eq!(places.rows, 1);
        let room = places.width() - 2. * PADDING - 1. - ARROW_GAP - ARROW;
        assert!((95.4..102.).contains(&room), "{room}");
    }

    // The window goes on being drawn as the rows of a long table are put in order.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_rows_are_put_in_order_away_from_the_window() {
        let mut cells = TableBuilder::headed();
        for (row, text) in ["n", "2", "1"].into_iter().enumerate() {
            cells.put(row, 0, text, row > 0);
        }
        let mut cx = gpui::TestAppContext::single();
        let pane = cx.new(|_| TablePane::new(cells.done(), None, Keys::default()));
        let rows =
            |cx: &gpui::TestAppContext| pane.read_with(cx, |pane, _| [0, 1].map(|row| pane.rows.at(row).unwrap()));
        pane.update(&mut cx, |pane, cx| pane.sort_by(0, cx));
        assert_eq!(rows(&cx), [1, 2]);
        cx.run_until_parked();
        assert_eq!(rows(&cx), [2, 1]);
    }

    #[test]
    fn every_line_break_of_the_cell_picked_is_shown_as_one() {
        assert_eq!(shown_text("a\r\nb\rc\n\r\nd\te\r\r\nf"), "a\nb\nc\n\nd e\n\nf");
        let long = "あ".repeat(MAX_PICKED);
        assert_eq!(shown_text(&long), long);
        assert_eq!(shown_text(&format!("{long}\r")), format!("{long}…"));
    }

    // All of a file may be on one line. Finding each name from the start of the line would take minutes.
    #[test]
    fn a_heading_of_very_many_columns_is_laid_out_at_once() {
        let mut cells = TableBuilder::headed();
        for column in 0..200_000 {
            cells.put(0, column, "name", false);
        }
        let cells = cells.done();
        let started = std::time::Instant::now();
        let places = Places::new(&cells);
        assert_eq!(places.lefts.len(), 200_001);
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }
}

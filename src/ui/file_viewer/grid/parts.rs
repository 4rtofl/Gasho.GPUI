// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The rows of a table too long to be read at once, read [`PART`] at a time as they come into view, by processes of
//! their own as the first ones were with the file (`reader.rs`). The heading pressed has them read again in the order of
//! its column: what reads them puts all of them in it.

use std::collections::BTreeMap;
use std::ops::Range;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use gasho_gpui::i18n;
use gpui::{Context, Point, SharedString, Task, point, px};

use super::super::formats::Contents;
use super::super::reader::{self, Failure};
use super::super::sheets::Reading;
use super::super::sort::Sort;
use super::super::sqlite::UNREAD;
use super::super::table::{Cell, Merged, PART, Table};
use super::{Keys, Places, Rows, TablePane};

/// How many rows above and below those in view are read before they are scrolled to.
const AHEAD: usize = 300;
/// The most the rows that are read take together, in bytes: past it, only those read last are kept. The parts in view
/// and beside it, two at most, take less.
const MAX_KEPT: usize = 192 * 1024 * 1024;
/// How long a part is read for before one in view is read in its place, once it is in view no more.
const LONG: Duration = Duration::from_millis(300);
/// The id of what is said under rows some of which are too large to be shown ([`i18n::text`]).
const CUT: &str = "viewer-database-rows-cut";

/// Starts what reads the part of this number, from 0, of the rows put in this order.
pub(in crate::ui::file_viewer) type ReadPart = Box<dyn Fn(Option<Sort>, usize) -> Command>;

/// What reads the rows.
pub(super) struct Parts {
    read: ReadPart,
    /// The file.
    bytes: Arc<Vec<u8>>,
    /// One part is read at a time.
    reading: Option<ReadingPart>,
    /// Another order was asked for since the rows there are were read: they are read anew in it, from the first.
    anew: bool,
    /// Where the cell picked is, its text and whether that is said in place of a value, once its row was let go of.
    picked: Option<((usize, usize), String, bool)>,
    /// The most the rows that are read take together ([`MAX_KEPT`]).
    max_kept: usize,
    /// Some of the rows are too large to be shown.
    cut: bool,
    /// Some of the rows could not be read, and those of a `broken` table never can.
    unread: bool,
    broken: bool,
}

struct ReadingPart {
    part: usize,
    /// It is read for longer than [`LONG`], which `_long` tells.
    long: bool,
    _long: Task<()>,
    _reading: Reading,
}

impl Parts {
    /// Why some of the rows are not shown.
    pub(super) fn said(&self) -> Option<SharedString> {
        if self.unread || self.broken {
            Some(i18n::text(UNREAD).into())
        } else {
            self.cut.then(|| i18n::text(CUT).into())
        }
    }

    /// The cell `picked`, whose row was let go of.
    pub(super) fn let_go_of(&self, picked: &Merged) -> Option<Cell<'_>> {
        let (_, text, said) = (self.picked.as_ref()).filter(|(at, ..)| *at == (picked.top, picked.left))?;
        Some(Cell {
            text,
            said: *said,
            ..Cell::default()
        })
    }
}

/// How many rows the part `part` has, of a table of `count`.
fn rows_of(part: usize, count: usize) -> usize {
    PART.min(count.saturating_sub(part * PART))
}

/// The parts that are read, by their numbers: which of the table's rows each is. One that could not be read has fewer
/// than it should, or none.
#[derive(Clone, Default)]
pub(super) struct ReadParts(BTreeMap<usize, Range<usize>>);

impl ReadParts {
    pub(super) fn row(&self, shown: usize) -> Option<usize> {
        let part = self.0.get(&(shown / PART))?;
        Some(part.start + shown % PART).filter(|row| part.contains(row))
    }

    pub(super) fn has(&self, shown: usize) -> bool {
        self.0.contains_key(&(shown / PART))
    }

    /// The first part of the rows `shown` that is not read.
    fn unread(&self, shown: Range<usize>) -> Option<usize> {
        let mut parts = shown.start / PART..shown.end.div_ceil(PART);
        parts.find(|part| !self.0.contains_key(part))
    }
}

impl TablePane {
    /// Of `count` rows under `heading`, whose columns are of the types `kinds`, read by `read` from the file `bytes`: a
    /// `broken` one may have more, which cannot be read.
    pub(in crate::ui::file_viewer) fn in_parts(
        heading: Table,
        kinds: Vec<SharedString>,
        count: usize,
        broken: bool,
        bytes: Arc<Vec<u8>>,
        read: ReadPart,
        keys: Keys,
    ) -> Self {
        let mut pane = Self::new(heading.with_columns(kinds.len()), None, keys);
        pane.places = Rc::new(Places::of(&pane.table, count, &kinds));
        pane.rows = Rows::Read(Rc::default());
        pane.kinds = kinds.into();
        pane.parts = Some(Parts {
            read,
            bytes,
            reading: None,
            anew: false,
            picked: None,
            max_kept: MAX_KEPT,
            cut: false,
            unread: false,
            broken,
        });
        // No other is read whole, and the rows are put into this one while nothing else has it.
        pane.latest = Arc::default();
        pane
    }

    /// Another table is shown: what is still to be read of this one is once it is shown again.
    pub(in crate::ui::file_viewer) fn leave(&mut self) {
        if let Some(parts) = &mut self.parts {
            parts.reading = None;
        }
    }

    /// Lets go of its rows, but for the text of the cell picked: those in view are read again as it is drawn.
    pub(in crate::ui::file_viewer) fn let_go(&mut self) {
        let picked = self.picked();
        let cell = self.picked_cell();
        let kept = ((picked.top, picked.left), cell.text.to_owned(), cell.said);
        let (Rows::Read(shown), Some(parts)) = (&mut self.rows, &mut self.parts) else {
            return;
        };
        parts.picked = Some(kept);
        parts.unread = false;
        Rc::make_mut(shown).0.clear();
        Arc::make_mut(&mut self.table).keep_heading();
        // They are of other rows from now on.
        self.drawn.spans.borrow_mut().clear();
        *self.drawn.picked.borrow_mut() = None;
    }

    /// The rows that could not be read are read again once they are in view.
    pub(in crate::ui::file_viewer) fn try_again(&mut self, cx: &mut Context<Self>) {
        let count = self.places.rows;
        if let (Rows::Read(shown), Some(parts)) = (&mut self.rows, &mut self.parts)
            && std::mem::take(&mut parts.unread)
        {
            (Rc::make_mut(shown).0).retain(|&part, rows| rows.len() == rows_of(part, count));
            cx.notify();
        }
    }

    /// Reads the rows in the order asked for now: false of a table that is not read a part at a time.
    pub(super) fn read_anew(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(parts) = &mut self.parts else {
            return false;
        };
        parts.anew = true;
        self.read_part(0, cx);
        true
    }

    /// Reads the rows in view that are not read yet, or those near them.
    pub(super) fn read_in_view(&mut self, cx: &mut Context<Self>) {
        let (Rows::Read(read), Some(parts)) = (&self.rows, &self.parts) else {
            return;
        };
        if parts.anew {
            if parts.reading.is_none() {
                self.read_part(0, cx);
            }
            return;
        }
        if parts.reading.as_ref().is_some_and(|reading| !reading.long) {
            return;
        }
        let top = -f64::from(self.scroll.offset().y);
        // Before it is drawn, it has no height.
        let height = f64::from(self.scroll.bounds().size.height).max(1.);
        let view = self.places.rows_between(top, top + height);
        let near = view.start.saturating_sub(AHEAD)..(view.end + AHEAD).min(self.places.rows);
        let part = if let Some(reading) = &parts.reading {
            let near = near.start / PART..near.end.div_ceil(PART);
            read.unread(view).filter(|_| !near.contains(&reading.part))
        } else {
            read.unread(view).or_else(|| read.unread(near))
        };
        if let Some(part) = part {
            self.read_part(part, cx);
        }
    }

    /// Reads the part `part` in place of the one being read.
    fn read_part(&mut self, part: usize, cx: &mut Context<Self>) {
        let Some(parts) = &mut self.parts else {
            return;
        };
        let stop = Arc::new(AtomicBool::new(false));
        let (command, bytes, stopped) = ((parts.read)(self.sort, part), parts.bytes.clone(), stop.clone());
        let read =
            (cx.background_executor()).spawn(async move { reader::read(command, bytes, reader::WITHIN, &stopped) });
        let task = cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.part_read(part, read, cx)).ok();
        });
        let long = cx.background_executor().timer(LONG);
        let long = cx.spawn(async move |this, cx| {
            long.await;
            this.update(cx, |this, cx| {
                if let Some(reading) = this.parts.as_mut().and_then(|parts| parts.reading.as_mut()) {
                    reading.long = true;
                    cx.notify();
                }
            })
            .ok();
        });
        parts.reading = Some(ReadingPart {
            part,
            long: false,
            _long: long,
            _reading: Reading { stop, _task: task },
        });
    }

    fn part_read(&mut self, part: usize, read: Result<Contents, Failure>, cx: &mut Context<Self>) {
        let Some(parts) = &mut self.parts else {
            return;
        };
        parts.reading = None;
        let anew = std::mem::take(&mut parts.anew);
        let max_kept = parts.max_kept;
        let (rows, unread) = match read {
            Ok(Contents::Rows(rows)) => {
                let unread = !rows.is_cut() && rows.row_count() < rows_of(part, self.places.rows);
                (rows, unread)
            }
            _ => (Table::default(), true),
        };
        if anew || self.table.size() + rows.size() > max_kept {
            self.let_go();
        }
        let (Rows::Read(shown), Some(parts)) = (&mut self.rows, &mut self.parts) else {
            return;
        };
        if anew {
            // Until now, the rows were those of the order before.
            parts.cut = false;
            parts.picked = None;
            self.picked.0 = 0;
            self.text_scroll.set_offset(Point::default());
            self.scroll.set_offset(point(self.scroll.offset().x, px(0.)));
            self.drawn.left.set(0.);
        }
        parts.cut |= rows.is_cut();
        parts.unread |= unread;
        let rows = Arc::make_mut(&mut self.table).append(rows);
        Rc::make_mut(shown).0.insert(part, rows);
        let places = Places::of(&self.table, self.places.rows, &self.kinds);
        let offset = self.scroll.offset();
        let left = places.kept_from(&self.places, -f32::from(offset.x));
        self.scroll.set_offset(point(px(-left), offset.y));
        self.places = Rc::new(places);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    use gpui::AppContext as _;

    #[cfg(target_os = "linux")]
    use super::super::ROW_HEIGHT;
    use super::*;

    #[test]
    fn a_row_shown_is_that_of_its_part_wherever_in_the_table_it_was_read_into() {
        let mut read = ReadParts::default();
        // The last part, of fewer rows, was read before the one it follows; one could not be read.
        read.0.insert(2, 1..11);
        read.0.insert(1, 11..1011);
        read.0.insert(4, 1011..1011);
        assert_eq!(read.row(1000), Some(11));
        assert_eq!(read.row(1999), Some(1010));
        assert_eq!(read.row(2009), Some(10));
        assert_eq!((read.row(2010), read.has(2010)), (None, true));
        assert_eq!((read.row(4000), read.has(4000)), (None, true));
        assert_eq!((read.row(999), read.has(999)), (None, false));
        assert_eq!(read.unread(1000..2000), None);
        assert_eq!(read.unread(1500..3001), Some(3));
        assert_eq!(read.unread(999..1001), Some(0));
        assert_eq!(read.unread(0..0), None);
    }

    /// A table of a row of one cell, in which the process that reads it says the order it was asked for.
    #[cfg(target_os = "linux")]
    fn pane() -> TablePane {
        let mut heading = super::super::super::table::TableBuilder::headed();
        heading.put(0, 0, "n", false);
        let read = |sort: Option<Sort>, _| {
            let mut command = Command::new("sh");
            let order = sort.map_or("file", |sort| if sort.descending { "down" } else { "up" });
            let answer =
                r#"cat > /dev/null; printf '{"rows":{"rows":["\177%s"],"widths":[300],"merged":[],"cut":false}}' "$0""#;
            command.args(["-c", answer, order]);
            command
        };
        TablePane::in_parts(
            heading.done(),
            Vec::new(),
            1,
            false,
            Arc::default(),
            Box::new(read),
            Keys::default(),
        )
    }

    // Another table is picked before this one is read: its file is not read on beside that of the other.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_table_left_is_read_no_more_and_as_it_was_asked_for_once_it_is_shown_again() {
        let mut cx = gpui::TestAppContext::single();
        let pane = cx.new(|_| pane());
        let first = |cx: &gpui::TestAppContext| pane.read_with(cx, |pane, _| pane.picked_text().to_owned());
        pane.update(&mut cx, |pane, cx| {
            pane.read_in_view(cx);
            pane.leave();
        });
        cx.run_until_parked();
        assert_eq!(first(&cx), "", "it was stopped");
        pane.update(&mut cx, |pane, cx| pane.read_in_view(cx));
        cx.run_until_parked();
        assert_eq!(first(&cx), "file");

        // Left as the rows were read in another order, it has them in it.
        pane.update(&mut cx, |pane, cx| {
            pane.sort_by(0, cx);
            pane.leave();
        });
        cx.run_until_parked();
        assert_eq!(first(&cx), "file");
        pane.update(&mut cx, |pane, cx| pane.read_in_view(cx));
        cx.run_until_parked();
        assert_eq!(first(&cx), "up");
        pane.update(&mut cx, |pane, cx| pane.read_in_view(cx));
        cx.run_until_parked();
        assert_eq!(first(&cx), "up", "all of it is read");
    }

    // One far down a long table put in order takes seconds, and the table may be scrolled on in the meantime.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_part_long_in_reading_gives_way_to_those_in_view() {
        let mut cx = gpui::TestAppContext::single();
        let pane = cx.new(|_| {
            let mut pane = pane();
            pane.places = Rc::new(Places::of(&pane.table, 10_000, &[]));
            pane
        });
        pane.update(&mut cx, |pane, cx| {
            let mut reads = |scrolled: usize, long: bool| {
                pane.scroll
                    .set_offset(point(px(0.), px(-(scrolled as f32) * ROW_HEIGHT)));
                if let Some(reading) = pane.parts.as_mut().and_then(|parts| parts.reading.as_mut()) {
                    reading.long = long;
                }
                pane.read_in_view(cx);
                pane.parts
                    .as_ref()
                    .and_then(|parts| parts.reading.as_ref())
                    .map(|reading| reading.part)
            };
            assert_eq!(reads(0, false), Some(0));
            assert_eq!(reads(5_500, false), Some(0), "it may be there in no time");
            assert_eq!(reads(100, true), Some(0), "it is in view");
            assert_eq!(reads(5_500, true), Some(5));
            // The first of the rows in another order, which are shown from the top once they are there.
            pane.sort_by(0, cx);
            let reading = pane
                .parts
                .as_mut()
                .and_then(|parts| parts.reading.as_mut())
                .expect("they are read");
            reading.long = true;
            pane.read_in_view(cx);
            let parts = pane.parts.as_ref().expect("it is read in parts");
            assert_eq!(parts.reading.as_ref().map(|reading| reading.part), Some(0));
        });
    }

    // The tables take much memory together, and so do the rows of one that is scrolled through.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_cell_picked_has_its_text_after_its_row_is_let_go_of() {
        let mut cx = gpui::TestAppContext::single();
        let pane = cx.new(|_| pane());
        pane.update(&mut cx, |pane, cx| pane.read_in_view(cx));
        cx.run_until_parked();
        pane.update(&mut cx, |pane, _| {
            assert_eq!(pane.rows.at(0), Some(1));
            // Again before the row is read again, too.
            for _ in 0..2 {
                pane.let_go();
                assert_eq!((pane.rows.at(0), pane.picked_text()), (None, "file"));
            }
        });
        pane.update(&mut cx, |pane, cx| pane.read_in_view(cx));
        cx.run_until_parked();
        pane.read_with(&cx, |pane, _| {
            assert_eq!((pane.rows.at(0), pane.picked_text()), (Some(1), "file"));
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_rows_read_first_are_let_go_of_once_they_take_much_memory() {
        let mut cx = gpui::TestAppContext::single();
        let pane = cx.new(|_| {
            let mut pane = pane();
            pane.places = Rc::new(Places::of(&pane.table, 10_000, &[]));
            let parts = pane.parts.as_mut().expect("it is read in parts");
            // Two of the rows, with what keeps each.
            parts.max_kept = pane.table.size() + 2 * (size_of::<String>() + "\u{7f}file".len());
            pane
        });
        for (part, kept) in [(0, vec![0]), (3, vec![0, 3]), (5, vec![5]), (0, vec![0, 5])] {
            pane.update(&mut cx, |pane, cx| pane.read_part(part, cx));
            cx.run_until_parked();
            let read = pane.read_with(&cx, |pane, _| {
                (0..10)
                    .filter(|part| pane.rows.at(part * PART).is_some())
                    .collect::<Vec<_>>()
            });
            assert_eq!(read, kept);
        }
    }

    // Further down, the numbers of the first column may be longer, and the column wider.
    #[test]
    fn the_columns_in_view_stay_where_they_are_as_those_before_them_get_wider() {
        let places = |first: usize| {
            let mut table = super::super::super::table::TableBuilder::headed();
            table.put(0, 0, "a", false);
            table.put(1, 0, &"1".repeat(first), true);
            for column in 1..4 {
                table.put(1, column, "0123456789", true);
            }
            Places::new(&table.done())
        };
        let (narrow, wide) = (places(4), places(20));
        let wider = wide.lefts[1] - narrow.lefts[1];
        assert!(wider > 0.);
        // From the first column on, it stays there; past it, by as much as that got wider.
        assert_eq!(wide.kept_from(&narrow, 0.), 0.);
        let into = narrow.lefts[2] + 5.;
        assert_eq!(wide.kept_from(&narrow, into), into + wider);
        // Within the column that got wider, its start does not move.
        assert_eq!(wide.kept_from(&narrow, 10.), 10.);
    }
}

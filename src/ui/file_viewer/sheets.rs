// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A workbook in the Viewer: the table of one of its sheets (`grid.rs`), and under it a tab for each sheet, where Excel
//! has them. A sheet is read as its tab is picked, by a process of its own as the first one was with the file.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use egpui::TabItem;
use gpui::{
    AnyElement, Context, FocusHandle, MouseButton, Pixels, ScrollHandle, SharedString, Task, canvas, div, prelude::*,
    px,
};

use super::super::gauge::Pick;
use super::super::tab_stops::reveal_across;
use super::super::tabs::animated_tab_list;
use super::super::theme::{MUTED_FG, TwText, border};
use super::super::touch::ScrollsAcross as _;
use super::super::{Detail, Root};
use super::formats::{Contents, Format};
use super::grid::{Place, TablePane};
use super::reader::{self, Failure};
use super::table::Table;

/// The most the sheets that are read take together, in bytes: past it, only the one shown is kept.
const MAX_KEPT: usize = 96 * 1024 * 1024;
const EMPTY: &str = "このシートには、表示できるセルがありません。";
const NOT_READ: &str = "このシートは読めませんでした。「別のアプリで開く」で開いてください。";
const TIMED_OUT: &str =
    "このシートは、30 秒たっても読み終わらないので、読むのを止めました。「別のアプリで開く」で開いてください。";
/// What a tab has at each side of its name, and what the bar and the row have beside the last one.
const BESIDE_NAME: f32 = 14. + 4. + 6.;

pub(super) struct SheetsPane {
    format: &'static Format,
    /// The file, to read its other sheets from.
    bytes: Arc<Vec<u8>>,
    names: Vec<SharedString>,
    /// As many as the names.
    sheets: Vec<Sheet>,
    /// Where the person was in those let go of since ([`SheetsPane::let_go`]).
    places: HashMap<usize, Place>,
    shown: usize,
    tabs: ScrollHandle,
    /// The tab scrolled into view last, whether it had the focus, and how wide the row of them was.
    revealed: Rc<Cell<(usize, bool, Pixels)>>,
}

enum Sheet {
    Unread,
    Reading(Reading),
    Read(TablePane),
    Empty,
    /// Why it could not be read.
    Said(SharedString),
}

/// What reads a sheet, which stops as this is dropped.
struct Reading {
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Sheet {
    fn of(table: Table, place: Option<Place>) -> Self {
        if table.is_empty() {
            Sheet::Empty
        } else {
            Sheet::Read(TablePane::new(table, place))
        }
    }
}

impl SheetsPane {
    /// The workbook `bytes`, read by `format`, of the sheets `names`, with the first of them.
    pub(super) fn new(format: &'static Format, bytes: Arc<Vec<u8>>, names: Vec<String>, first: Table) -> Self {
        let mut sheets = vec![Sheet::of(first, None)];
        sheets.resize_with(names.len().max(1), || Sheet::Unread);
        Self {
            format,
            bytes,
            names: names.into_iter().map(SharedString::from).collect(),
            sheets,
            places: HashMap::new(),
            shown: 0,
            tabs: ScrollHandle::new(),
            revealed: Rc::default(),
        }
    }

    pub(super) fn table(&self) -> Option<&TablePane> {
        match self.sheets.get(self.shown)? {
            Sheet::Read(pane) => Some(pane),
            _ => None,
        }
    }

    pub(super) fn table_mut(&mut self) -> Option<&mut TablePane> {
        match self.sheets.get_mut(self.shown)? {
            Sheet::Read(pane) => Some(pane),
            _ => None,
        }
    }

    /// Keeps the sheet shown alone, where they are more than `most` bytes together.
    pub(super) fn let_go(&mut self, most: usize) {
        let kept: usize = (self.sheets.iter())
            .map(|sheet| match sheet {
                Sheet::Read(pane) => pane.size(),
                _ => 0,
            })
            .sum();
        if kept > most {
            for (i, sheet) in self.sheets.iter_mut().enumerate() {
                if i != self.shown
                    && let Sheet::Read(pane) = sheet
                {
                    self.places.insert(i, pane.place());
                    *sheet = Sheet::Unread;
                }
            }
        }
    }

    /// What stops the reading of the sheet shown, while it is read.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn reading(&self) -> Option<Arc<AtomicBool>> {
        match self.sheets.get(self.shown)? {
            Sheet::Reading(reading) => Some(reading.stop.clone()),
            _ => None,
        }
    }

    /// The table and the tabs under it: a press in them brings the keys to the table, and Tab to it, to the text of the
    /// cell picked and to the tabs.
    pub(super) fn render(&self, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
        let said = |said: SharedString| -> AnyElement {
            div()
                .debug_selector(|| format!("file-viewer-sheet-said {said}"))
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
        };
        let focus = detail.viewer_stops.get(super::TABLE, cx);
        let sheet = match self.sheets.get(self.shown) {
            Some(Sheet::Read(pane)) => pane
                .render(
                    ("file-viewer-sheet", self.shown).into(),
                    &focus,
                    &detail.viewer_stops.get(super::PICKED, cx),
                    cx,
                )
                .into_any_element(),
            Some(Sheet::Empty) => said(EMPTY.into()),
            Some(Sheet::Said(why)) => said(why.clone()),
            _ => said("読み込み中…".into()),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            // Kept while a sheet is read, for its table to have the keys then.
            .track_focus(&focus.clone().tab_stop(self.table().is_some()))
            .child(sheet)
            .child(self.render_tabs(&focus, &detail.viewer_stops.get("sheets", cx), cx))
    }

    /// The tabs, whose keys `focus` has. A press in them brings the keys to `table`.
    fn render_tabs(&self, table: &FocusHandle, focus: &FocusHandle, cx: &Context<Root>) -> impl IntoElement + use<> {
        let (me, table) = (cx.weak_entity(), table.clone());
        let pick: Pick = Rc::new(move |&sheet, _, cx| {
            me.update(cx, |this, cx| this.show_viewed_sheet(sheet, cx)).ok();
        });
        let items = self.names.iter().enumerate().map(|(i, name)| {
            let item = TabItem::new(i.to_string(), name.clone());
            if i != self.shown {
                return item;
            }
            // It comes into view as it is picked, as the keys come to it, or as the window is made narrower, once it is
            // laid out.
            let (tabs, revealed, focus) = (self.tabs.clone(), self.revealed.clone(), focus.clone());
            let reveal = canvas(
                move |bounds, window, _| {
                    let now = (i, focus.is_focused(window), tabs.bounds().size.width);
                    let last = revealed.replace(now);
                    if last.0 != now.0 || (now.1 && !last.1) || now.2 < last.2 {
                        reveal_across(bounds, &tabs);
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            );
            item.trailing(
                reveal
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-BESIDE_NAME))
                    .right(px(-BESIDE_NAME)),
            )
        });
        let tabs = animated_tab_list("file-viewer-sheet-tabs", Vec::new(), self.shown, pick, Some(focus)).tabs(items);
        div()
            .id("file-viewer-sheets")
            .flex_none()
            .flex()
            .p(px(6.))
            .border_t_1()
            .border_color(border())
            .scroll_across()
            .track_scroll(&self.tabs)
            // Told after the tab of the sheet shown, which takes the focus itself.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| window.focus(&table, cx))
            .child(
                div()
                    .debug_selector(|| "file-viewer-sheets".into())
                    .flex_none()
                    .child(tabs),
            )
    }
}

impl Root {
    /// Shows the sheet `sheet` of the workbook in the Viewer, which is read first unless it is there already. One that
    /// could not be read is read again, also as its tab is pressed while it is shown.
    pub(super) fn show_viewed_sheet(&mut self, sheet: usize, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_sheets() else {
            return;
        };
        // One sheet is read at a time.
        if pane.shown != sheet
            && let Some(left) = pane.sheets.get_mut(pane.shown)
            && matches!(left, Sheet::Reading(_))
        {
            *left = Sheet::Unread;
        }
        pane.shown = sheet;
        if let Some(asked) = pane.sheets.get_mut(sheet)
            && matches!(asked, Sheet::Unread | Sheet::Said(_))
        {
            let stop = Arc::new(AtomicBool::new(false));
            let (command, bytes, stopped) = (reader::command(pane.format, sheet), pane.bytes.clone(), stop.clone());
            let read =
                (cx.background_executor()).spawn(async move { reader::read(command, bytes, reader::WITHIN, &stopped) });
            let reading = stop.clone();
            let task = cx.spawn(async move |this, cx| {
                let read = read.await;
                this.update(cx, |this, cx| this.viewed_sheet_read(sheet, &reading, read, cx))
                    .ok();
            });
            *asked = Sheet::Reading(Reading { stop, _task: task });
        }
        cx.notify();
    }

    fn viewed_sheet_read(
        &mut self,
        sheet: usize,
        stop: &Arc<AtomicBool>,
        read: Result<Contents, Failure>,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.viewed_sheets() else {
            return;
        };
        let Some(asked) = pane.sheets.get_mut(sheet) else {
            return;
        };
        if !matches!(asked, Sheet::Reading(reading) if Arc::ptr_eq(&reading.stop, stop)) {
            return;
        }
        *asked = match read {
            Ok(Contents::Sheet { table, .. }) => Sheet::of(table, pane.places.remove(&sheet)),
            // The file is open: what is said of one that is not would be wrong.
            Err(Failure::TimedOut) => Sheet::Said(TIMED_OUT.into()),
            Ok(_) | Err(_) => Sheet::Said(NOT_READ.into()),
        };
        pane.let_go(MAX_KEPT);
        cx.notify();
    }
}

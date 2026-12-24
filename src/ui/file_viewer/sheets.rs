// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A workbook in the Viewer: the table of one of its sheets (`grid.rs`), and under it a tab for each sheet, where Excel
//! has them. A sheet is read as its tab is picked, by a process of its own as the first one was with the file.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{AnyElement, App, Context, SharedString, Task, div, prelude::*, px};

use super::super::Root;
use super::super::gauge::Pick;
use super::super::tabs::{ListTab, animated_tab_list};
use super::super::theme::{MUTED_FG, TwText, border};
use super::formats::{Contents, Format};
use super::reader::{self, Failure};
use super::table::Table;
use super::views::View;

/// The most the sheets that are read take together, in bytes: past it, only the one shown is kept.
const MAX_KEPT: usize = 96 * 1024 * 1024;
const EMPTY: &str = "このシートには、表示できるセルがありません。";

pub(super) struct SheetsPane {
    format: &'static Format,
    /// The file, to read its other sheets from.
    bytes: Arc<Vec<u8>>,
    names: Vec<SharedString>,
    /// As many as the names.
    sheets: Vec<Sheet>,
    shown: usize,
}

enum Sheet {
    Unread,
    Reading(Reading),
    Read {
        view: View,
        /// About how much memory its table takes, in bytes.
        size: usize,
    },
    /// Why it is not shown.
    Said(SharedString),
}

/// What reads a sheet, or some of the rows of another table (`grid/parts.rs`), which stops as this is dropped.
pub(super) struct Reading {
    pub(super) stop: Arc<AtomicBool>,
    pub(super) _task: Task<()>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Sheet {
    fn of(table: Table, cx: &mut App) -> Self {
        if table.is_empty() {
            Sheet::Said(EMPTY.into())
        } else {
            Sheet::Read {
                size: table.size(),
                view: View::table(table, cx),
            }
        }
    }
}

impl SheetsPane {
    /// The workbook `bytes`, read by `format`, of the sheets `names`, with the first of them.
    pub(super) fn new(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        names: Vec<String>,
        first: Table,
        cx: &mut App,
    ) -> Self {
        let mut sheets = vec![Sheet::of(first, cx)];
        sheets.resize_with(names.len().max(1), || Sheet::Unread);
        Self {
            format,
            bytes,
            names: names.into_iter().map(SharedString::from).collect(),
            sheets,
            shown: 0,
        }
    }

    /// The table shown.
    pub(super) fn view(&self) -> Option<&View> {
        match self.sheets.get(self.shown)? {
            Sheet::Read { view, .. } => Some(view),
            _ => None,
        }
    }

    /// Keeps no more of the sheets than [`MAX_KEPT`].
    fn let_go(&mut self) {
        let kept: usize = (self.sheets.iter())
            .map(|sheet| match sheet {
                Sheet::Read { size, .. } => *size,
                _ => 0,
            })
            .sum();
        if kept > MAX_KEPT {
            for (i, sheet) in self.sheets.iter_mut().enumerate() {
                if i != self.shown {
                    *sheet = Sheet::Unread;
                }
            }
        }
    }

    pub(super) fn render(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let said = |said: SharedString| -> AnyElement {
            let selector = format!("file-viewer-sheet-said {said}");
            div()
                .debug_selector(move || selector)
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
        let sheet = match self.sheets.get(self.shown) {
            Some(Sheet::Read { view, .. }) => view.drawn().into_any_element(),
            Some(Sheet::Said(why)) => said(why.clone()),
            _ => said("読み込み中…".into()),
        };
        let tabs = (self.names.iter())
            .map(|name| ListTab {
                label: name.clone(),
                count: None,
                accent: false,
            })
            .collect();
        let me = cx.weak_entity();
        let pick: Pick = Rc::new(move |&sheet, _, cx| {
            me.update(cx, |this, cx| this.show_viewed_sheet(sheet, cx)).ok();
        });
        div().flex_1().min_h_0().flex().flex_col().child(sheet).child(
            div()
                .id("file-viewer-sheets")
                .flex_none()
                .flex()
                .p(px(6.))
                .border_t_1()
                .border_color(border())
                .overflow_x_scroll()
                .child(
                    div()
                        .debug_selector(|| "file-viewer-sheets".into())
                        .flex_none()
                        .child(animated_tab_list(
                            "file-viewer-sheet-tabs",
                            tabs,
                            self.shown,
                            pick,
                            None,
                        )),
                ),
        )
    }
}

impl Root {
    /// Shows the sheet `sheet` of the workbook in the Viewer, which is read first unless it is there already.
    fn show_viewed_sheet(&mut self, sheet: usize, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_sheets().filter(|pane| pane.shown != sheet) else {
            return;
        };
        // One sheet is read at a time.
        if let Some(left) = pane.sheets.get_mut(pane.shown)
            && matches!(left, Sheet::Reading(_))
        {
            *left = Sheet::Unread;
        }
        pane.shown = sheet;
        if let Some(asked) = pane.sheets.get_mut(sheet)
            && !matches!(asked, Sheet::Read { .. })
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
            Ok(Contents::Sheet { table, .. }) => Sheet::of(table, cx),
            Ok(Contents::Refused(why)) => Sheet::Said(why.into()),
            Ok(_) => Sheet::Said(super::NOT_SHOWN.into()),
            Err(failure) => Sheet::Said(failure.said().into()),
        };
        pane.let_go();
        cx.notify();
    }
}

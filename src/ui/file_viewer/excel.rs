// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An Excel file, read a sheet at a time into a table of what its cells show: dates, percentages and money by their
//! formats (`number_format.rs`), and of a formula the result the file keeps. What a file has besides, as its charts and
//! colors, is not shown.

mod number_format;
#[cfg(test)]
mod tests;
mod xls;

use std::io::Cursor;

use calamine::{DataType, Dimensions, Reader, SheetVisible, Xls, XlsError, Xlsx, XlsxError};

use self::number_format::{NumberFormat, built_in};
use super::formats::Contents;
use super::table::{Merged, Table, TableBuilder};

const LOCKED: &str = "パスワードが付いているので、開けません。";
const BROKEN: &str = "ファイルを開けませんでした。壊れているか、Excel のファイルではありません。";

/// What an xls file starts with, as other files of Office before 2007 and those with a password do.
const COMPOUND_FILE: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

/// The sheet `sheet`, from 0, of those Excel shows of the file. What the file is, its first bytes tell: an xls may be
/// named xlsx, and the other way round.
pub(super) fn read(bytes: Vec<u8>, sheet: usize) -> Contents {
    let read = if !bytes.starts_with(COMPOUND_FILE) {
        read_xlsx(&bytes, sheet)
    } else {
        match read_xls(&bytes, sheet) {
            // An xlsx with a password is a compound file too, and has no xls in it.
            Err(BROKEN) => read_xlsx(&bytes, sheet),
            read => read,
        }
    };
    match read {
        Ok((names, table)) => Contents::Sheet { names, table },
        Err(why) => Contents::Refused(why.into()),
    }
}

/// The names of the sheets Excel shows, and one of them.
type Sheet = (Vec<String>, Table);

/// The sheets Excel shows, by their places among all of them.
fn shown(sheets: &[calamine::Sheet]) -> Vec<(usize, String)> {
    (sheets.iter().enumerate())
        .filter(|(_, sheet)| sheet.visible == SheetVisible::Visible)
        .map(|(i, sheet)| (i, sheet.name.clone()))
        .collect()
}

fn names(sheets: Vec<(usize, String)>) -> Vec<String> {
    sheets.into_iter().map(|(_, name)| name).collect()
}

/// What a cell shows, `number` showing the numbers and the dates, and whether it is one of them.
fn shown_value(value: &impl DataType, number: impl Fn(f64) -> String) -> (String, bool) {
    let shown = value.get_datetime().map(|date| date.as_f64());
    if let Some(value) = shown
        .or(value.get_float())
        .or(value.get_int().map(|value| value as f64))
    {
        return (number(value), true);
    }
    let text = if let Some(value) = value.get_bool() {
        if value { "TRUE" } else { "FALSE" }.to_owned()
    } else if let Some(error) = value.get_error() {
        error.to_string()
    } else if let Some(date) = value.get_datetime_iso() {
        date.replace('T', " ")
    } else {
        value.get_string().unwrap_or_default().to_owned()
    };
    (text, false)
}

fn merged(cells: Vec<Dimensions>) -> impl Iterator<Item = Merged> {
    cells.into_iter().map(|cells| Merged {
        top: cells.start.0 as usize,
        left: cells.start.1 as usize,
        bottom: cells.end.0 as usize,
        right: cells.end.1 as usize,
    })
}

fn read_xlsx(bytes: &[u8], sheet: usize) -> Result<Sheet, &'static str> {
    let why = |error: XlsxError| match error {
        XlsxError::Password => LOCKED,
        _ => BROKEN,
    };
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(why)?;
    let sheets = shown(book.sheets_metadata());
    let (_, name) = sheets.get(sheet).ok_or(BROKEN)?;
    let from_1904 = book.has_1904_epoch();
    let mut table = TableBuilder::new(merged(book.merge_cells_by_sheet_name(name).map_err(why)?));
    let mut cells = match book.worksheet_cells_reader(name) {
        Ok(cells) => cells,
        // A sheet that is a chart.
        Err(XlsxError::NotAWorksheet(_)) => return Ok((names(sheets), table.done())),
        Err(error) => return Err(why(error)),
    };
    let formats: Vec<NumberFormat> = (cells.styles().iter())
        .map(|style| NumberFormat::new(style.number_format.as_ref().map_or("General", code)))
        .collect();
    let unformatted = NumberFormat::new("General");
    // The cells with nothing to show, which may be of formulas without a result.
    let mut blank = false;
    while let Some((cell, style)) = cells.next_cell_with_style_id().map_err(why)? {
        let format = formats.get(style).unwrap_or(&unformatted);
        let (row, column) = cell.get_position();
        let (text, number) = shown_value(cell.get_value(), |value| format.show(value, from_1904));
        blank |= text.is_empty();
        if !table.put(row as usize, column as usize, &text, number) {
            blank = false;
            break;
        }
    }
    drop(cells);
    // What wrote the file and does not calculate, as openpyxl, leaves the results out until Excel opens it: the formula
    // says more than an empty cell.
    if blank {
        let mut cells = book.worksheet_cells_reader(name).map_err(why)?;
        while let Some(cell) = cells.next_cell_with_formula().map_err(why)? {
            if let Some(formula) = cell.formula
                && shown_value(&cell.value, |value| value.to_string()).0.is_empty()
                && !table.put(cell.pos.0 as usize, cell.pos.1 as usize, &format!("={formula}"), false)
            {
                break;
            }
        }
    }
    Ok((names(sheets), table.done()))
}

/// The code of a cell's format. calamine gives those a file names by their number alone as Excel in English shows them,
/// and none for those of Japanese.
fn code(format: &calamine::NumberFormat) -> &str {
    match (format.format_id, format.format_code.as_str()) {
        (Some(id @ 14), "mm-dd-yy") | (Some(id @ 22), "m/d/yy h:mm") | (Some(id), "General") => built_in(id),
        (_, code) => code,
    }
}

fn read_xls(bytes: &[u8], sheet: usize) -> Result<Sheet, &'static str> {
    let why = |error: XlsError| match error {
        XlsError::Password => LOCKED,
        _ => BROKEN,
    };
    let mut book: Xls<_> = Xls::new(Cursor::new(bytes)).map_err(why)?;
    let sheets = shown(book.sheets_metadata());
    let (place, name) = sheets.get(sheet).ok_or(BROKEN)?;
    let from_1904 = book.has_1904_epoch();
    let cells = book.worksheet_range(name).map_err(why)?;
    let formats = xls::Formats::read(bytes, *place);
    let mut table = TableBuilder::new(merged(book.merge_cells_by_sheet_name(name).map_err(why)?));
    let (top, left) = cells.start().unwrap_or_default();
    for (row, column, value) in cells.used_cells() {
        let (row, column) = (top + row as u32, left + column as u32);
        let (text, number) = shown_value(value, |value| formats.show(row, column, value, from_1904));
        if !table.put(row as usize, column as usize, &text, number) {
            break;
        }
    }
    Ok((names(sheets), table.done()))
}

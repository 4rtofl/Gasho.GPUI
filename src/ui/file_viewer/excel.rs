// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An Excel file, read a sheet at a time into a table of what its cells show: dates, percentages and money by their
//! formats (`number_format.rs`), and of a formula the result the file keeps. What a file has besides, as its charts and
//! colors, is not shown.

mod number_format;
mod rich_value;
#[cfg(test)]
mod tests;
mod xls;

use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Read as _};

use calamine::{
    CellErrorType, Data, DataRef, DataType, Dimensions, Reader, SheetType, SheetVisible, Xls, XlsError, XlsOptions,
    Xlsx, XlsxError,
};

use self::number_format::{NumberFormat, built_in, serial};
use super::formats::{Contents, text};
use super::table::{Merged, Table, TableBuilder, column_name};

// The ids of what is said of a file that is not shown. The window looks them up: the process that reads the file is not
// told the language.
const LOCKED: &str = "viewer-excel-locked";
const BROKEN: &str = "viewer-excel-broken";
const TOO_WIDE: &str = "viewer-excel-too-wide";

/// The most cells of an xls, with those that are empty between others and those of its formulas. calamine makes them all
/// as it opens the file, of 32 bytes each, and those of the sheet asked for once more: within the 1 GiB the process that
/// reads a file may hold (`reader.rs`).
const MAX_XLS_CELLS: usize = 12_000_000;
/// The largest text shown, as where a file is called one (`formats.rs`).
const MAX_TEXT: usize = 1024 * 1024;

/// The numbers old files have for the encoding of their texts, where Excel in Japanese wrote them.
const SHIFT_JIS: u16 = 932;
const SHIFT_JIS_OF_A_MAC: u16 = 10001;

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
        // A page or a text that is called an xls, for Excel to open it.
        Err(BROKEN) if bytes.len() <= MAX_TEXT => match text(bytes) {
            Contents::Unknown => Contents::Refused(BROKEN.into()),
            text => text,
        },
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

fn number(value: &impl DataType) -> Option<f64> {
    (value.get_datetime().map(|date| date.as_f64()))
        .or(value.get_float())
        .or(value.get_int().map(|value| value as f64))
}

/// What a cell with `value` shows by its format, and whether it is a number or a date.
fn shown_value(value: &impl DataType, format: &NumberFormat, from_1904: bool) -> (String, bool) {
    let number = number(value).or_else(|| serial(value.get_datetime_iso()?, from_1904));
    if let Some(number) = number {
        return (format.show(number, from_1904), true);
    }
    let text = if let Some(value) = value.get_bool() {
        format.show_text(if value { "TRUE" } else { "FALSE" })
    } else if let Some(error) = value.get_error() {
        match error {
            // calamine has another name for it.
            CellErrorType::GettingData => "#GETTING_DATA".into(),
            error => error.to_string(),
        }
    } else if let Some(date) = value.get_datetime_iso() {
        date.replace('T', " ")
    } else {
        value
            .get_string()
            .map(|text| format.show_text(&text.replace("\r\n", "\n")))
            .unwrap_or_default()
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
    let (place, name) = sheets.get(sheet).ok_or(BROKEN)?;
    let from_1904 = book.has_1904_epoch();
    let mut table = TableBuilder::new(merged(book.merge_cells_by_sheet_name(name).map_err(why)?));
    let mut cells = match book.worksheet_cells_reader(name) {
        Ok(cells) => cells,
        // A sheet that is a chart.
        Err(XlsxError::NotAWorksheet(_)) => return Ok((names(sheets), table.done())),
        Err(error) => return Err(why(error)),
    };
    let gannen = gannen_formats(bytes);
    let formats: Vec<NumberFormat> = (cells.styles().iter())
        .map(|style| match &style.number_format {
            Some(format) if format.format_id.is_some_and(|id| gannen.contains(&id)) => {
                NumberFormat::new(&format!("[$-ja-JP-x-gannen]{}", code(format)))
            }
            format => NumberFormat::new(format.as_ref().map_or("General", code)),
        })
        .collect();
    let unformatted = NumberFormat::new("General");
    // There are cells without a value, and cells with a 0: formulas without a result, some of them.
    let (mut empty, mut zero) = (false, false);
    let mut kept_apart = None;
    while let Some((cell, style)) = cells.next_cell_with_style_id().map_err(why)? {
        let format = formats.get(style).unwrap_or(&unformatted);
        let (row, column) = cell.get_position();
        // Not one whose result is a text without letters, as `=IF(A1="","",A1)` often has.
        empty |= cell.get_value().is_empty();
        zero |= is_zero(cell.get_value());
        let (mut text, number) = shown_value(cell.get_value(), format, from_1904);
        if matches!(cell.get_value(), DataRef::Error(CellErrorType::Value)) {
            let kept_apart = kept_apart.get_or_insert_with(|| rich_value::read(bytes, *place));
            let name = format!("{}{}", column_name(column as usize), row + 1);
            text = kept_apart.remove(&name).unwrap_or(text);
        }
        if !table.put(row as usize, column as usize, &text, number) {
            break;
        }
    }
    drop(cells);
    // What writes a file without calculating leaves the results out, as openpyxl and EPPlus do, or saves 0 for them.
    let not_calculated = zero
        && match zeros(bytes) {
            Zeros::Results => false,
            Zeros::NoResults => true,
            Zeros::NoResultsIfAlone { kept } => has_zeros_alone(&mut book, name, kept).map_err(why)?,
        };
    let no_result = |value: &DataRef| value.is_empty() || (not_calculated && is_zero(value));
    // The formula says more than an empty cell, and a 0 would be taken for the result.
    if empty || not_calculated {
        let mut cells = book.worksheet_cells_reader(name).map_err(why)?;
        // The formulas of the row `at`, which are put in it at once: it may have thousands of them.
        let (mut at, mut formulas) = (0, BTreeMap::new());
        while let Some(cell) = cells.next_cell_with_formula().map_err(why)? {
            let (row, column) = (cell.pos.0 as usize, cell.pos.1 as usize);
            if table.ends_before(row) {
                break;
            }
            // It has no letters where it is what a 「データ テーブル」 works out, as openpyxl writes it.
            let Some(formula) = (cell.formula).filter(|formula| !formula.is_empty() && no_result(&cell.value)) else {
                continue;
            };
            if row != at {
                table.fill(at, &std::mem::take(&mut formulas));
                at = row;
            }
            formulas.insert(column, shown_formula(formula));
        }
        table.fill(at, &formulas);
    }
    Ok((names(sheets), table.done()))
}

/// `formula` as Excel shows it: without what its files have before the names newer than their format.
fn shown_formula(formula: String) -> String {
    let names = ["_xlfn.", "_xlws.", "_xlpm."];
    names
        .iter()
        .fold(format!("={formula}"), |formula, before| formula.replace(before, ""))
}

/// What the zeros are that an xlsx has for the results of its formulas.
enum Zeros {
    Results,
    /// The program that wrote it does not calculate.
    NoResults,
    /// It calculates where it is told to: then some result is another. Where `kept`, the file may have those that Excel
    /// saved before it, among which the texts without letters are as old as the zeros.
    NoResultsIfAlone {
        kept: bool,
    },
}

/// By what tells the program that wrote the xlsx.
fn zeros(bytes: &[u8]) -> Zeros {
    let book = part(bytes, "xl/workbook.xml");
    let calculation = elements(&book, "calcPr").next().unwrap_or_default();
    let asked = attribute(calculation, "fullCalcOnLoad=").unwrap_or_default();
    match (attribute(calculation, "calcId=").unwrap_or_default(), asked) {
        // XlsxWriter, with what is made after it in other languages, and PhpSpreadsheet told not to calculate. Excel
        // 2007, which has the first number too, does not ask to calculate as the file is opened.
        ("124519" | "999999", "1") => Zeros::NoResults,
        // NPOI and Apache POI told to ask it, also of a file of Excel's: EPPlus, which always does, has neither.
        ("0", "1") | (_, "true") => Zeros::NoResultsIfAlone { kept: true },
        _ => {
            let about = part(bytes, "docProps/app.xml");
            if about.contains(">Apache POI<") || about.contains(">NPOI<") {
                Zeros::NoResultsIfAlone { kept: false }
            } else {
                Zeros::Results
            }
        }
    }
}

/// Whether the result `value` of a formula is 0, as a number or, as PhpSpreadsheet saves it, a text.
fn is_zero(value: &DataRef) -> bool {
    number(value) == Some(0.) || value.get_string() == Some("0")
}

/// Whether the sheet `name` has formulas with a 0, and none with another result: a text without letters is one unless
/// `kept`.
fn has_zeros_alone(book: &mut Xlsx<Cursor<&[u8]>>, name: &str, kept: bool) -> Result<bool, XlsxError> {
    let mut cells = book.worksheet_cells_reader(name)?;
    let mut zero = false;
    while let Some(cell) = cells.next_cell_with_formula()? {
        if cell.formula.is_none() || cell.value.is_empty() || (kept && cell.value.get_string() == Some("")) {
            continue;
        }
        if !is_zero(&cell.value) {
            return Ok(false);
        }
        zero = true;
    }
    Ok(zero)
}

/// The numbers of the formats of an xlsx which write the first year of an era as 元年. Excel says it in an attribute
/// calamine does not read, `x16r2:formatCode16="[$-ja-JP-x-gannen]ggge…"`, beside `formatCode="[$]ggge…"` for older ones.
fn gannen_formats(bytes: &[u8]) -> HashSet<u32> {
    elements(&part(bytes, "xl/styles.xml"), "numFmt")
        .filter(|element| attribute(element, "formatCode16=").is_some_and(|code| code.contains("gannen")))
        .filter_map(|element| attribute(element, "numFmtId=")?.parse().ok())
        .collect()
}

/// The part `name` of an xlsx, in XML, for what calamine does not tell of it: as much as what is looked for is within.
fn part(bytes: &[u8], name: &str) -> String {
    part_up_to(bytes, name, 1 << 20)
}

/// As [`part`], of its first `most` bytes.
fn part_up_to(bytes: &[u8], name: &str, most: u64) -> String {
    let mut read = Vec::new();
    if let Ok(mut file) = zip::ZipArchive::new(Cursor::new(bytes))
        && let Ok(part) = file.by_name(name)
    {
        // What was read before an error is as good.
        part.take(most).read_to_end(&mut read).ok();
    }
    String::from_utf8_lossy(&read).into_owned()
}

/// The elements `name` of `xml` with an attribute, whatever prefix they have.
fn elements<'a>(xml: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    xml.split('<').filter(move |element| {
        let (element, _) = element.split_once(char::is_whitespace).unwrap_or_default();
        element.rsplit(':').next() == Some(name)
    })
}

/// What `element` has after `name`, in quotes.
fn attribute<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    let (_, value) = element.split_once(name)?;
    let quote = value.chars().next()?;
    value.strip_prefix(quote)?.split(quote).next()
}

/// The code of a cell's format. calamine gives those a file names by their number alone as Excel in English shows them,
/// and none for those of Japanese.
fn code(format: &calamine::NumberFormat) -> &str {
    let code = format.format_code.as_str();
    let Some(id) = format.format_id else {
        return code;
    };
    let in_english = match id {
        14 => "mm-dd-yy",
        22 => "m/d/yy h:mm",
        37 => "#,##0 ;(#,##0)",
        38 => "#,##0 ;[Red](#,##0)",
        39 => "#,##0.00;(#,##0.00)",
        40 => "#,##0.00;[Red](#,##0.00)",
        41 => r#"_(* #,##0_);_(* (#,##0);_(* "-"_);_(@_)"#,
        42 => r#"_($* #,##0_);_($* (#,##0);_($* "-"_);_(@_)"#,
        43 => r#"_(* #,##0.00_);_(* (#,##0.00);_(* "-"??_);_(@_)"#,
        44 => r#"_($* #,##0.00_);_($* (#,##0.00);_($* "-"??_);_(@_)"#,
        47 => "mmss.0",
        _ => "General",
    };
    if code == in_english { built_in(id) } else { code }
}

fn read_xls(bytes: &[u8], sheet: usize) -> Result<Sheet, &'static str> {
    let why = |error: XlsError| match error {
        XlsError::Password => LOCKED,
        XlsError::CellLimitExceeded { .. } => TOO_WIDE,
        _ => BROKEN,
    };
    let stream = xls::stream(bytes);
    // calamine tells only of the ways to lock a file newer than the first.
    if xls::is_locked(&stream) {
        return Err(LOCKED);
    }
    let mut code_page = xls::code_page(&stream).unwrap_or(SHIFT_JIS);
    let mut options = XlsOptions::default();
    options.max_cells = MAX_XLS_CELLS;
    if code_page == SHIFT_JIS_OF_A_MAC {
        // calamine reads no file that says this one.
        code_page = SHIFT_JIS;
        options.force_codepage = Some(SHIFT_JIS);
    }
    let mut book: Xls<_> = Xls::new_with_options(Cursor::new(bytes), options).map_err(why)?;
    let sheets = shown(book.sheets_metadata());
    let (place, name) = sheets.get(sheet).ok_or(BROKEN)?;
    // The cells of a chart are the numbers it draws, which Excel does not show.
    if book.sheets_metadata()[*place].typ == SheetType::ChartSheet {
        return Ok((names(sheets), Table::default()));
    }
    let from_1904 = book.has_1904_epoch();
    let mut table = TableBuilder::new(merged(book.merge_cells_by_sheet_name(name).map_err(why)?));
    let cells = book.worksheet_range(name).map_err(why)?;
    let not_calculated = xls::not_calculated(&stream, *place);
    let (formulas, outside_names) = if not_calculated.is_empty() {
        Default::default()
    } else {
        let formulas = book.worksheet_formula(name).map_err(why)?;
        (formulas, xls::outside_names(&stream, *place, book.defined_names()))
    };
    // It has every sheet, which with the formats of a large one would be more than there is memory for.
    drop(book);
    let formats = xls::Formats::read(&stream, code_page, *place);
    let mut long_results = xls::long_results(&stream, *place);
    let (top, left) = cells.start().unwrap_or_default();
    for (row, column, value) in cells.used_cells() {
        let (row, column) = (top + row as u32, left + column as u32);
        let whole = long_results.remove(&(row, column)).map(Data::String);
        let value = whole.as_ref().unwrap_or(value);
        // What calamine does not make a formula of, it says so in place of it.
        let formula = (formulas.get_value((row, column)))
            .filter(|_| not_calculated.contains(&(row, column)))
            .filter(|formula| !formula.is_empty() && !formula.starts_with("Unrecognised formula"));
        let (text, number) = match formula {
            Some(formula) => {
                let names = outside_names.get(&(row, column)).map_or(&[][..], Vec::as_slice);
                (shown_formula(xls::written(formula, names)), false)
            }
            None => shown_value(value, formats.of_cell(row, column), from_1904),
        };
        if !table.put(row as usize, column as usize, &text, number) {
            break;
        }
    }
    Ok((names(sheets), table.done()))
}

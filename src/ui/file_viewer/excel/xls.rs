// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats of the cells of an xls file, which of its formulas have no result, the names in these that are of what is
//! outside the file, and the results that are long texts. calamine tells no more of these than which formats are of dates
//! and how the texts start, so the records that say them (MS-XLS) are read here.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};

use super::number_format::{NumberFormat, built_in};

const BOF: u16 = 0x0809;
const EOF: u16 = 0x000A;
const BOUND_SHEET: u16 = 0x0085;
const CODE_PAGE: u16 = 0x0042;
const FILE_PASS: u16 = 0x002F;
const WRITE_ACCESS: u16 = 0x005C;
const RECALC_ID: u16 = 0x01C1;
const UNCALCED: u16 = 0x005E;
const SUP_BOOK: u16 = 0x01AE;
const EXTERN_NAME: u16 = 0x0023;
const EXTERN_SHEET: u16 = 0x0017;
const FORMAT: u16 = 0x041E;
const XF: u16 = 0x00E0;
const FORMULA: u16 = 0x0006;
const STRING: u16 = 0x0207;
const CONTINUE: u16 = 0x003C;
const NUMBER: u16 = 0x0203;
const RK: u16 = 0x027E;
const MUL_RK: u16 = 0x00BD;
const LABEL_SST: u16 = 0x00FD;
const LABEL: u16 = 0x0204;
const BOOLEAN: u16 = 0x0205;
const RICH_STRING: u16 = 0x00D6;

/// What the formula of a cell starts with where another record has it, as that of a formula entered over many cells.
const ELSEWHERE: u8 = 0x01;

/// The version a file of Excel 97 and later says in its first record. An older one has its texts otherwise.
const EXCEL_97: u16 = 0x0600;

/// The kinds of cells, by their row and column.
type Kinds = HashMap<(u32, u32), u16>;

/// The formats of the cells of a sheet that have a number or a text.
pub(super) struct Formats {
    /// Of each kind of cell the file has.
    kinds: Vec<NumberFormat>,
    cells: Kinds,
    /// Of a cell of no kind.
    general: NumberFormat,
}

/// The records of the file `bytes`; none of them where it is not as it should be.
pub(super) fn stream(bytes: &[u8]) -> Vec<u8> {
    let mut stream = Vec::new();
    let read = cfb::CompoundFile::open(Cursor::new(bytes)).and_then(|mut file| {
        let mut book = file.open_stream("Workbook").or_else(|_| file.open_stream("Book"))?;
        book.read_to_end(&mut stream)
    });
    read.map(|_| stream).unwrap_or_default()
}

/// The number of the encoding the file of the records `stream` says its texts are in, unless they are in UTF-16.
pub(super) fn code_page(stream: &[u8]) -> Option<u16> {
    u16_at(of_the_book(stream, CODE_PAGE)?, 0)
}

/// Whether the file of the records `stream` has a password, by which the rest of them is made unreadable.
pub(super) fn is_locked(stream: &[u8]) -> bool {
    of_the_book(stream, FILE_PASS).is_some()
}

/// The rows and columns of the formulas that were not calculated before the file of the records `stream` was saved, of
/// its sheet `sheet`, from 0. Most of what saves one so saves 0 for its result, and asks Excel to calculate it.
pub(super) fn not_calculated(stream: &[u8], sheet: usize) -> HashSet<(u32, u32)> {
    // Who wrote the file, or the program. Others put its length before it, in two bytes, but not xlwt, nor JExcelApi. In
    // a file for Excel 95 it is one byte, but no result there is a text without letters.
    let name = of_the_book(stream, WRITE_ACCESS).unwrap_or_default();
    let without_length = name.get(1).is_some_and(|byte| *byte != 0);
    // OpenOffice, and LibreOffice up to 5.3, ask it of each formula they save, all of which they calculated.
    let by_calc = name.starts_with(b"\x04\0\0Calc") || name.starts_with(b"\x04Calc");
    // It is asked of all formulas where the book says no version of Excel calculated it, or the sheet has a record for
    // it, which is before its cells.
    let version = of_the_book(stream, RECALC_ID).and_then(|data| data.get(4..8));
    let mut asks_of_all = version.is_some_and(|version| version == [0; 4]);
    let (mut formulas, mut zeros, mut calculated) = (HashSet::new(), Vec::new(), false);
    let mut over_many = Vec::new();
    for (record, data) in of_the_sheet(stream, sheet) {
        asks_of_all |= record == UNCALCED;
        let (FORMULA, Some(row), Some(column), Some(result), Some(options)) = (
            record,
            u16_at(data, 0),
            u16_at(data, 2),
            data.get(6..14),
            u16_at(data, 14),
        ) else {
            continue;
        };
        let cell = (u32::from(row), u32::from(column));
        let asks = options & 2 != 0;
        let without_letters = matches!(result, [3, .., 0xFF, 0xFF]);
        // xlwt writes a text without letters for each result, and never asks. JExcelApi writes 4 for that of each formula
        // it adds to a file, and then these bytes, and asks also of those the file had, with their results.
        let by_xlwt = without_length && !asks && without_letters;
        let by_jxl =
            asks && result == 4f64.to_le_bytes() && data.get(16..20).is_some_and(|more| more == [0, 0, 0xE0, 0xFC]);
        if by_xlwt || by_jxl {
            formulas.insert(cell);
        } else if asks_of_all || (asks && !by_calc) {
            if result == [0; 8] {
                zeros.push(cell);
            } else {
                // A text without letters is as old as the zeros, where all are to be calculated again.
                calculated |= !(asks_of_all && without_letters);
            }
        } else if options == 0 && data.get(22) == Some(&ELSEWHERE) {
            over_many.push((cell, result == [0; 8]));
        }
    }
    // Apache POI and PhpSpreadsheet ask it also of the formulas they calculated, if they did: 0 is then a result.
    if !calculated {
        // Apache POI does not ask it of the formulas entered over many cells: they are as the others of the sheet.
        if !zeros.is_empty() && over_many.iter().all(|(_, zero)| *zero) {
            formulas.extend(over_many.into_iter().map(|(cell, _)| cell));
        }
        formulas.extend(zeros);
    }
    formulas
}

/// The names that the formulas of the sheet `sheet`, from 0, of the file of the records `stream` have of what is outside
/// it, by the row and column of each formula: those of the functions xls has no number for, as IFERROR, most of them.
/// `own`: the names of the file itself, which they may have in the same way.
pub(super) fn outside_names(stream: &[u8], sheet: usize, own: &[(String, String)]) -> HashMap<(u32, u32), Vec<String>> {
    // The names in each book, and the book that is at each place the formulas say.
    let (mut books, mut places) = (Vec::<Vec<String>>::new(), Vec::new());
    for (record, data) in records(stream).take_while(|(record, _)| *record != EOF) {
        match record {
            SUP_BOOK if data.get(2..4).is_some_and(|kind| kind == [1, 4]) => {
                books.push(own.iter().map(|(name, _)| name.clone()).collect())
            }
            SUP_BOOK => books.push(Vec::new()),
            EXTERN_NAME => {
                let name = data.get(6).zip(data.get(7..).and_then(units));
                let name = name.map(|(&count, name)| name.into_iter().take(count.into()).collect::<Vec<_>>());
                if let Some(book) = books.last_mut() {
                    book.push(String::from_utf16_lossy(&name.unwrap_or_default()));
                }
            }
            EXTERN_SHEET => {
                let all = data.get(2..).unwrap_or_default().as_chunks::<6>().0;
                places.extend(all.iter().map(|[low, high, ..]| u16::from_le_bytes([*low, *high])));
            }
            _ => {}
        }
    }
    let name = |token: &[u8]| {
        // Its place, and its number there, from 1. A cell of the row 58 or 90 may look like one, but for its number.
        let &[0x39 | 0x59, place, 0, low, high, 0, 0] = token else {
            return None;
        };
        let book = books.get(usize::from(*places.get(usize::from(place))?))?;
        let number = usize::from(u16::from_le_bytes([low, high]));
        book.get(number.checked_sub(1)?).cloned()
    };
    let formulas = of_the_sheet(stream, sheet).filter(|(record, _)| *record == FORMULA);
    let names = formulas.filter_map(|(_, data)| {
        let cell = (u32::from(u16_at(data, 0)?), u32::from(u16_at(data, 2)?));
        let names: Vec<String> = data.get(22..)?.windows(7).filter_map(name).collect();
        (!names.is_empty()).then_some((cell, names))
    });
    names.collect()
}

/// `formula` as Excel writes it, of what calamine does: with its `names` ([`outside_names`]).
pub(super) fn written(formula: &str, names: &[String]) -> String {
    // calamine reads no table within a formula either.
    let formula = formula.replace("{PtgArray}", "{…}");
    let formula = (names.iter()).fold(formula, |formula, name| formula.replacen("[PtgNameX]", name, 1));
    // A function without a number is the first of what 「User」 is given.
    let mut parts = formula.split("User(");
    let mut shown = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (name, given) = part.split_at(part.find([',', ')']).unwrap_or_default());
        // A text may have the word too.
        if name.is_empty() || name.contains('"') {
            shown.extend(["User(", part]);
        } else {
            shown.extend([name, "(", given.strip_prefix(',').unwrap_or(given)]);
        }
    }
    shown
}

/// The results of formulas that are texts too long for a record, by their row and column, of the sheet `sheet`, from 0,
/// of the file of the records `stream`: calamine does not read the records they go on in.
pub(super) fn long_results(stream: &[u8], sheet: usize) -> HashMap<(u32, u32), String> {
    let mut results = HashMap::new();
    let mut cell = None;
    let mut records = of_the_sheet(stream, sheet).peekable();
    while let Some((record, data)) = records.next() {
        match record {
            FORMULA => cell = u16_at(data, 0).zip(u16_at(data, 2)),
            STRING if records.peek().is_some_and(|(next, _)| *next == CONTINUE) => {
                let mut parts = vec![data.get(2..).and_then(units)];
                while let Some((_, more)) = records.next_if(|(next, _)| *next == CONTINUE) {
                    parts.push(units(more));
                }
                let text: Option<Vec<Vec<u16>>> = parts.into_iter().collect();
                if let (Some((row, column)), Some(count), Some(text)) = (cell, u16_at(data, 0), text) {
                    let mut text = text.concat();
                    text.truncate(usize::from(count));
                    results.insert((u32::from(row), u32::from(column)), String::from_utf16_lossy(&text));
                }
            }
            _ => {}
        }
    }
    results
}

/// The first record `wanted` of those before the sheets.
fn of_the_book(stream: &[u8], wanted: u16) -> Option<&[u8]> {
    let mut records = records(stream).take_while(|(record, _)| *record != EOF);
    records.find(|(record, _)| *record == wanted).map(|(_, data)| data)
}

/// The records of the sheet `sheet`, from 0, but those of a chart in it, which has a BOF and an EOF of its own.
fn of_the_sheet(stream: &[u8], sheet: usize) -> impl Iterator<Item = (u16, &[u8])> {
    let mut sheets = records(stream)
        .take_while(|(record, _)| *record != EOF)
        .filter(|(record, _)| *record == BOUND_SHEET);
    let start = sheets
        .nth(sheet)
        .and_then(|(_, data)| Some(u32::from_le_bytes(data.get(..4)?.try_into().ok()?)));
    let sheet = start.and_then(|start| stream.get(start as usize..)).unwrap_or_default();
    let mut depth = 0;
    let with_depth = records(sheet).map_while(move |(record, data)| {
        match record {
            BOF => depth += 1,
            EOF => depth -= 1,
            _ => {}
        }
        (depth > 0).then_some((depth, record, data))
    });
    with_depth
        .filter(|(depth, ..)| *depth == 1)
        .map(|(_, record, data)| (record, data))
}

impl Formats {
    /// Those of the sheet `sheet`, from 0, of the file of the records `stream`, whose texts are in the encoding
    /// `code_page`; none of them where the file is not as it should be.
    pub(super) fn read(stream: &[u8], code_page: u16, sheet: usize) -> Self {
        let (kinds, cells) = Self::of(stream, code_page, sheet).unwrap_or_default();
        Self {
            kinds,
            cells,
            general: NumberFormat::new("General"),
        }
    }

    fn of(stream: &[u8], code_page: u16, sheet: usize) -> Option<(Vec<NumberFormat>, Kinds)> {
        let mut codes = HashMap::new();
        let mut version = EXCEL_97;
        let mut kinds = Vec::new();
        for (record, data) in records(stream) {
            match record {
                BOF => version = u16_at(data, 0)?,
                FORMAT => {
                    let code = if version == EXCEL_97 {
                        code(data)
                    } else {
                        old_code(data, code_page)
                    };
                    codes.insert(u16_at(data, 0)?, code);
                }
                XF => kinds.push(u16_at(data, 2)?),
                EOF => break,
                _ => {}
            }
        }
        let kinds = kinds.iter().map(|id| match codes.get(id) {
            Some(Some(code)) => NumberFormat::new(code),
            _ => NumberFormat::new(built_in(u32::from(*id))),
        });
        Some((kinds.collect(), cells(of_the_sheet(stream, sheet))))
    }

    pub(super) fn of_cell(&self, row: u32, column: u32) -> &NumberFormat {
        let kind = self.cells.get(&(row, column));
        kind.and_then(|&kind| self.kinds.get(usize::from(kind)))
            .unwrap_or(&self.general)
    }
}

/// The kind of each cell of the sheet that has the records `records`.
fn cells<'a>(records: impl Iterator<Item = (u16, &'a [u8])>) -> Kinds {
    let mut cells = Kinds::new();
    for (record, data) in records {
        match record {
            FORMULA | NUMBER | RK | LABEL_SST | LABEL | BOOLEAN | RICH_STRING => {
                if let (Some(row), Some(column), Some(kind)) = (u16_at(data, 0), u16_at(data, 2), u16_at(data, 4)) {
                    cells.insert((u32::from(row), u32::from(column)), kind);
                }
            }
            // Its row, its first column, the kind and the number (4 bytes) of each cell, and its last column.
            MUL_RK => {
                let (Some(row), Some(first)) = (u16_at(data, 0), u16_at(data, 2)) else {
                    continue;
                };
                let numbers = data.get(4..data.len().saturating_sub(2)).unwrap_or_default();
                for (column, [kind, more, ..]) in (u32::from(first)..).zip(numbers.as_chunks::<6>().0) {
                    cells.insert((u32::from(row), column), u16::from_le_bytes([*kind, *more]));
                }
            }
            _ => {}
        }
    }
    cells
}

/// The records of `stream`: what each is, and its bytes.
fn records(mut stream: &[u8]) -> impl Iterator<Item = (u16, &[u8])> {
    std::iter::from_fn(move || {
        let record = u16_at(stream, 0)?;
        let end = 4 + usize::from(u16_at(stream, 2)?);
        let data = stream.get(4..end)?;
        stream = &stream[end..];
        Some((record, data))
    })
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

/// The code of a format: after its number, how many characters it has, and them.
fn code(data: &[u8]) -> Option<String> {
    let count = usize::from(u16_at(data, 2)?);
    Some(String::from_utf16_lossy(units(data.get(4..)?)?.get(..count)?))
}

/// The characters of `part`, after the byte that says whether they are of two bytes, in UTF-16.
fn units(part: &[u8]) -> Option<Vec<u16>> {
    let (wide, text) = part.split_first()?;
    match wide {
        0 => Some(text.iter().map(|&byte| u16::from(byte)).collect()),
        1 => Some(
            (text.as_chunks().0.iter())
                .map(|unit| u16::from_le_bytes(*unit))
                .collect(),
        ),
        _ => None,
    }
}

/// The code of a format of a file older than Excel 97's: after its number, how many bytes it has, and them, in the
/// encoding `code_page`.
fn old_code(data: &[u8], code_page: u16) -> Option<String> {
    let text = data.get(3..3 + usize::from(*data.get(2)?))?;
    let encoding = codepage::to_encoding(code_page)?;
    Some(encoding.decode_without_bom_handling(text).0.into_owned())
}

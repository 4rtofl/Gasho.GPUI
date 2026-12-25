// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats of the cells of an xls file. calamine keeps no more of them than which are dates, so the records that say
//! them (MS-XLS) are read here.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use super::number_format::{NumberFormat, built_in};

const BOF: u16 = 0x0809;
const EOF: u16 = 0x000A;
const BOUND_SHEET: u16 = 0x0085;
const CODE_PAGE: u16 = 0x0042;
const FILE_PASS: u16 = 0x002F;
const WRITE_ACCESS: u16 = 0x005C;
const FORMAT: u16 = 0x041E;
const XF: u16 = 0x00E0;
const FORMULA: u16 = 0x0006;
const NUMBER: u16 = 0x0203;
const RK: u16 = 0x027E;
const MUL_RK: u16 = 0x00BD;
const LABEL_SST: u16 = 0x00FD;
const LABEL: u16 = 0x0204;
const BOOLEAN: u16 = 0x0205;
const RICH_STRING: u16 = 0x00D6;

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

/// Whether xlwt wrote the file of the records `stream`, which gives each formula a text without letters for its result: the
/// name of who wrote it is `None`, unless it is told one, with no length before it as others have.
pub(super) fn by_xlwt(stream: &[u8]) -> bool {
    of_the_book(stream, WRITE_ACCESS).is_some_and(|name| name.starts_with(b"None "))
}

/// The first record `wanted` of those before the sheets.
fn of_the_book(stream: &[u8], wanted: u16) -> Option<&[u8]> {
    let mut records = records(stream).take_while(|(record, _)| *record != EOF);
    records.find(|(record, _)| *record == wanted).map(|(_, data)| data)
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
        let mut sheets = Vec::new();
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
                BOUND_SHEET => sheets.push(u32::from_le_bytes(data.get(..4)?.try_into().ok()?) as usize),
                EOF => break,
                _ => {}
            }
        }
        let kinds = kinds.iter().map(|id| match codes.get(id) {
            Some(Some(code)) => NumberFormat::new(code),
            _ => NumberFormat::new(built_in(u32::from(*id))),
        });
        Some((kinds.collect(), cells(stream.get(*sheets.get(sheet)?..)?)))
    }

    pub(super) fn of_cell(&self, row: u32, column: u32) -> &NumberFormat {
        let kind = self.cells.get(&(row, column));
        kind.and_then(|&kind| self.kinds.get(usize::from(kind)))
            .unwrap_or(&self.general)
    }
}

/// The kind of each cell of the sheet whose records `stream` starts with.
fn cells(stream: &[u8]) -> Kinds {
    let mut cells = Kinds::new();
    // A chart in the sheet has records of its own, between a BOF and an EOF.
    let mut depth = 0;
    for (record, data) in records(stream) {
        match record {
            BOF => depth += 1,
            EOF => depth -= 1,
            _ if depth != 1 => {}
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
        if depth == 0 {
            break;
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

/// The code of a format: after its number, how many characters it has, whether they are of two bytes, and them.
fn code(data: &[u8]) -> Option<String> {
    let count = usize::from(u16_at(data, 2)?);
    let text = data.get(5..)?;
    match data.get(4)? {
        0 => Some(text.get(..count)?.iter().map(|&b| char::from(b)).collect()),
        1 => {
            let units = text.get(..count * 2)?.as_chunks().0.iter();
            let units: Vec<u16> = units.map(|unit| u16::from_le_bytes(*unit)).collect();
            Some(String::from_utf16_lossy(&units))
        }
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

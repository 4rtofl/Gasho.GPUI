// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats of the numbers of an xls file. calamine keeps no more of them than which are dates, so the records that
//! say them (MS-XLS) are read here.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use super::number_format::{NumberFormat, built_in};

const BOF: u16 = 0x0809;
const EOF: u16 = 0x000A;
const BOUND_SHEET: u16 = 0x0085;
const FORMAT: u16 = 0x041E;
const XF: u16 = 0x00E0;
const FORMULA: u16 = 0x0006;
const NUMBER: u16 = 0x0203;
const RK: u16 = 0x027E;
const MUL_RK: u16 = 0x00BD;

/// The formats of the cells of a sheet that have a number.
#[derive(Default)]
pub(super) struct Formats {
    /// Of each kind of cell the file has.
    kinds: Vec<NumberFormat>,
    /// The kind of each cell, by its row and column.
    cells: HashMap<(u32, u32), u16>,
}

impl Formats {
    /// Those of the sheet `sheet`, from 0, of the file `bytes`; none of them where the file is not as it should be.
    pub(super) fn read(bytes: &[u8], sheet: usize) -> Self {
        let mut stream = Vec::new();
        let read = cfb::CompoundFile::open(Cursor::new(bytes)).and_then(|mut file| {
            let mut book = file.open_stream("Workbook").or_else(|_| file.open_stream("Book"))?;
            book.read_to_end(&mut stream)
        });
        match read {
            Ok(_) => Self::of(&stream, sheet).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    fn of(stream: &[u8], sheet: usize) -> Option<Self> {
        let mut codes = HashMap::new();
        let mut kinds = Vec::new();
        let mut sheets = Vec::new();
        for (record, data) in records(stream) {
            match record {
                FORMAT => {
                    codes.insert(u16_at(data, 0)?, code(data));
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
        Some(Self {
            kinds: kinds.collect(),
            cells: cells(stream.get(*sheets.get(sheet)?..)?),
        })
    }

    pub(super) fn show(&self, row: u32, column: u32, value: f64, from_1904: bool) -> String {
        let kind = self
            .cells
            .get(&(row, column))
            .and_then(|&kind| self.kinds.get(usize::from(kind)));
        match kind {
            Some(format) => format.show(value, from_1904),
            None => NumberFormat::new("General").show(value, from_1904),
        }
    }
}

/// The kind of each cell of the sheet whose records `stream` starts with.
fn cells(stream: &[u8]) -> HashMap<(u32, u32), u16> {
    let mut cells = HashMap::new();
    // A chart in the sheet has records of its own, between a BOF and an EOF.
    let mut depth = 0;
    for (record, data) in records(stream) {
        match record {
            BOF => depth += 1,
            EOF => depth -= 1,
            _ if depth != 1 => {}
            FORMULA | NUMBER | RK => {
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

/// The code of a format: after its number, how many characters it has, whether they are of two bytes, and them. None
/// of a file older than Excel 97's, which has them otherwise.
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

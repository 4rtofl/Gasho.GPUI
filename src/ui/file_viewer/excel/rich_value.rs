// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the cells of an xlsx show that Excel keeps apart from them (MS-XLSX 2.3.6), with #VALUE! in the cells for what is
//! older: the errors that came after #N/A, as #SPILL!, stocks and the like, and the pictures placed in cells. calamine
//! does not tell them from a #VALUE!.

use std::collections::HashMap;
use std::io::{BufRead as _, BufReader, Cursor};

use super::{attribute, elements, part, part_up_to};

/// The most read of a part, which has less than 200 bytes of each of these cells, but for long names.
const MAX_PART: u64 = 64 << 20;

/// What is kept apart: what kind it is of, and what it has, by name.
struct Value<'a> {
    kind: &'a str,
    has: HashMap<&'a str, &'a str>,
}

/// What these cells show of the sheet `sheet`, from 0, by the name of each, as A1.
pub(super) fn read(bytes: &[u8], sheet: usize) -> HashMap<String, String> {
    let cells = shown(bytes).and_then(|shown| cells(bytes, sheet, &shown));
    cells.unwrap_or_default()
}

/// What is shown of each value, in the order cells say its number by; none where it is of a kind not known here.
fn shown(bytes: &[u8]) -> Option<Vec<Option<String>>> {
    let metadata = part_up_to(bytes, "xl/metadata.xml", MAX_PART);
    // What is said of a cell is of several kinds, by their numbers from 1.
    let kind = elements(&metadata, "metadataType").position(|kind| attribute(kind, " name=") == Some("XLRICHVALUE"))?;
    let kind = (kind + 1).to_string();
    let places: Vec<&str> = (elements(&metadata, "rvb"))
        .filter_map(|place| attribute(place, " i="))
        .collect();
    let (_, said) = metadata.split_once("<valueMetadata")?;

    let structures = part_up_to(bytes, "xl/richData/rdrichvaluestructure.xml", MAX_PART);
    let structures: Vec<(&str, Vec<&str>)> = (structures.split("<s ").skip(1))
        .map(|structure| {
            let names = elements(structure, "k").filter_map(|key| attribute(key, " n="));
            (attribute(structure, "t=").unwrap_or_default(), names.collect())
        })
        .collect();
    let values = part_up_to(bytes, "xl/richData/rdrichvalue.xml", MAX_PART);
    let values: Vec<Option<Value<'_>>> = (values.split("<rv ").skip(1))
        .map(|value| {
            let (kind, names) = structures.get(attribute(value, "s=")?.parse::<usize>().ok()?)?;
            let texts = (value.split('<')).filter_map(|part| Some(part.strip_prefix('v')?.split_once('>')?.1));
            let has = names.iter().copied().zip(texts).collect();
            Some(Value { kind, has })
        })
        .collect();
    let value = |place: &str| values.get(place.parse::<usize>().ok()?)?.as_ref();
    let shown = said.split("<bk>").skip(1).map(|said| {
        let said = elements(said, "rc").find(|said| attribute(said, " t=") == Some(kind.as_str()))?;
        let place = attribute(said, " v=")?.parse::<usize>().ok()?;
        text(value(places.get(place)?)?, value)
    });
    Some(shown.collect())
}

/// What a cell with `value` shows. `other`: the value at a place.
fn text<'a>(value: &Value<'a>, other: impl Fn(&str) -> Option<&'a Value<'a>>) -> Option<String> {
    // What a stock is, is kept in another value.
    let core = value.has.get("%cvi").and_then(|place| other(place));
    let name = [Some(value), core]
        .into_iter()
        .flatten()
        .find_map(|value| value.has.get("_DisplayString"));
    if let Some(name) = name {
        let marks = [
            ("&lt;", "<"),
            ("&gt;", ">"),
            ("&quot;", "\""),
            ("&apos;", "'"),
            ("&amp;", "&"),
        ];
        return Some((marks.iter()).fold((*name).to_owned(), |name, (mark, letter)| name.replace(mark, letter)));
    }
    let shown = match (value.kind, value.has.get("errorType").copied().unwrap_or_default()) {
        // As a picture over the cells, it is not shown.
        ("_localImage" | "_webimage", _) => "",
        ("_error", "4") => "#NAME?",
        ("_error", "8") => "#SPILL!",
        ("_error", "9") => "#CONNECT!",
        ("_error", "10") => "#BLOCKED!",
        ("_error", "11") => "#UNKNOWN!",
        ("_error", "12") => "#FIELD!",
        ("_error", "13") => "#CALC!",
        ("_error", "14" | "17") => "#BUSY!",
        ("_error", "18") => "#PYTHON!",
        ("_error", "19") => "#TIMEOUT!",
        _ => return None,
    };
    Some(shown.into())
}

/// The cells of the sheet `sheet`, from 0, that say the number of a value, with what is `shown` of it.
fn cells(bytes: &[u8], sheet: usize, shown: &[Option<String>]) -> Option<HashMap<String, String>> {
    let book = part(bytes, "xl/workbook.xml");
    let id = attribute(elements(&book, "sheet").nth(sheet)?, ":id=")?;
    let related = part(bytes, "xl/_rels/workbook.xml.rels");
    let sheet = elements(&related, "Relationship").find(|sheet| attribute(sheet, " Id=") == Some(id))?;
    let name = attribute(sheet, " Target=")?;
    let name = (name.strip_prefix('/')).map_or_else(|| format!("xl/{name}"), str::to_owned);

    let mut file = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut cells = HashMap::new();
    // It may be too large to have at once.
    for element in BufReader::new(file.by_name(&name).ok()?)
        .split(b'<')
        .map_while(Result::ok)
    {
        let element = String::from_utf8_lossy(&element);
        if element.starts_with("/sheetData") {
            break;
        }
        let Some(cell) = elements(&element, "c").next() else {
            continue;
        };
        let text = attribute(cell, " vm=").and_then(|value| {
            let value = value.parse::<usize>().ok()?.checked_sub(1)?;
            shown.get(value)?.clone()
        });
        if let Some((name, text)) = attribute(cell, " r=").zip(text) {
            cells.insert(name.to_owned(), text);
        }
    }
    Some(cells)
}

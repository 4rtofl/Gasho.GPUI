// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of the files in `tests/fixtures/excel/`: `book.xlsx`, `book.xls` made of it, and `locked.xlsx`, which
//! has a password. Each book has the sheets 売上, 内訳, 作業用 (hidden), グラフ (a chart) and 未計算. What only some
//! files have is read of those made here ([`xlsx`], [`xls`]).

use std::io::Write as _;

use super::super::formats::Contents;
use super::super::table::{Merged, Table};
use super::*;

const XLSX: &[u8] = include_bytes!("../../../../tests/fixtures/excel/book.xlsx");
const XLS: &[u8] = include_bytes!("../../../../tests/fixtures/excel/book.xls");
const WITH_PASSWORD: &[u8] = include_bytes!("../../../../tests/fixtures/excel/locked.xlsx");
const BOOKS: [(&str, &[u8]); 2] = [("xlsx", XLSX), ("xls", XLS)];

#[track_caller]
fn sheet(bytes: &[u8], sheet: usize) -> (Vec<String>, Table) {
    match read(bytes.to_vec(), sheet) {
        Contents::Sheet { names, table } => (names, table),
        other => panic!("{other:?}"),
    }
}

fn row(table: &Table, row: usize) -> Vec<&str> {
    (table.spans(row).iter()).map(|span| table.at(row, span).text).collect()
}

/// An xlsx of one sheet, whose rows are `rows` in XML. A cell's `s` is a place in `kinds`, which has the numbers of
/// formats: those of Excel's own, and those `codes` says the codes of.
fn xlsx(codes: &[(u32, &str)], kinds: &[u32], rows: &str) -> Vec<u8> {
    xlsx_with("", codes, kinds, rows)
}

/// As [`xlsx`], with `calculation` after the sheets of the workbook, in XML.
fn xlsx_with(calculation: &str, codes: &[(u32, &str)], kinds: &[u32], rows: &str) -> Vec<u8> {
    let codes: Vec<String> = (codes.iter())
        .map(|(id, code)| format!("<numFmt numFmtId='{id}' formatCode='{code}'/>"))
        .collect();
    let kinds: Vec<String> = kinds.iter().map(|id| format!("<xf numFmtId='{id}'/>")).collect();
    let related = |kind: &str, target: &str| {
        format!("<Relationships><Relationship Id='a' Type='/relationships/{kind}' Target='{target}'/></Relationships>")
    };
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, part) in [
        ("_rels/.rels", related("officeDocument", "xl/workbook.xml")),
        (
            "xl/_rels/workbook.xml.rels",
            related("worksheet", "worksheets/sheet1.xml"),
        ),
        (
            "xl/workbook.xml",
            format!("<workbook><sheets><sheet name='a' sheetId='1' r:id='a'/></sheets>{calculation}</workbook>"),
        ),
        (
            "xl/styles.xml",
            format!(
                "<styleSheet><numFmts>{}</numFmts><cellXfs>{}</cellXfs></styleSheet>",
                codes.concat(),
                kinds.concat()
            ),
        ),
        (
            "xl/worksheets/sheet1.xml",
            format!("<worksheet><sheetData>{rows}</sheetData></worksheet>"),
        ),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(part.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A record of an xls, of the parts `data`.
fn record(id: u16, data: &[&[u8]]) -> Vec<u8> {
    let data = data.concat();
    [&id.to_le_bytes()[..], &(data.len() as u16).to_le_bytes(), &data].concat()
}

/// An xls of one sheet, of the kind `sheet` (0, or 2 for a chart), whose cells are the records `cells`, all of one
/// format: `format` is what its record has after its number. `version` is 0x0600, or 0x0500 for one of Excel 95.
fn xls(version: u16, sheet: u8, format: &[u8], cells: &[Vec<u8>]) -> Vec<u8> {
    let begins = |kind: u16| record(0x0809, &[&version.to_le_bytes(), &kind.to_le_bytes(), &[0; 4]]);
    let ends = record(0x000A, &[]);
    let name: &[u8] = if version == 0x0600 { b"\x01\0a" } else { b"\x01a" };
    let book = |sheet_at: u32| {
        [
            begins(0x0005),
            // Shift_JIS, where a text says no other encoding.
            record(0x0042, &[&932u16.to_le_bytes()]),
            record(0x041E, &[&164u16.to_le_bytes(), format]),
            record(0x00E0, &[&0u16.to_le_bytes(), &164u16.to_le_bytes(), &[0; 16]]),
            record(0x0085, &[&sheet_at.to_le_bytes(), &[0, sheet], name]),
            ends.clone(),
        ]
        .concat()
    };
    let sheet_at = book(0).len() as u32;
    let stream = [book(sheet_at), begins(0x0010), cells.concat(), ends.clone()].concat();
    let mut file = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    let at = if version == 0x0600 { "Workbook" } else { "Book" };
    file.create_stream(at).unwrap().write_all(&stream).unwrap();
    file.flush().unwrap();
    file.into_inner().into_inner()
}

/// The record of the number `value` in a cell of the first column.
fn number_record(row: u16, value: f64) -> Vec<u8> {
    record(0x0203, &[&row.to_le_bytes(), &[0; 4], &value.to_le_bytes()])
}

// Conditions 1 and 2.
#[test]
fn each_sheet_excel_shows_is_read_as_a_table() {
    for (kind, book) in BOOKS {
        let (names, first) = sheet(book, 0);
        assert_eq!(names[..2], ["売上", "内訳"], "{kind}");
        assert!(!names.iter().any(|name| name == "作業用"), "{kind}: {names:?}");
        assert_eq!(row(&first, 1), ["日付", "達成率", "金額", "税込", "メモ"], "{kind}");
        assert_eq!(first.cell(3, 4).text, "1 行め\n2 行め", "{kind}");

        let (_, second) = sheet(book, 1);
        assert!(row(&second, 0).is_empty(), "{kind}");
        assert_eq!(row(&second, 1), ["", "2 つめのシート"], "{kind}");
        assert_eq!(row(&second, 2), ["", "", "3.14"], "{kind}");
        assert!(second.cell(2, 2).number && !second.cell(1, 1).number, "{kind}");
    }
}

// Condition 3.
#[test]
fn a_date_a_percentage_and_money_are_read_as_their_cells_show_them() {
    for (kind, book) in BOOKS {
        let (_, table) = sheet(book, 0);
        assert_eq!(row(&table, 2)[..3], ["2026/12/21", "12.5%", "¥1,234,567"], "{kind}");
        assert_eq!(row(&table, 3)[..3], ["令和8年12月22日", "105.0%", "¥-980"], "{kind}");
        assert!(table.cell(2, 0).number, "{kind}");
    }
}

// Condition 4.
#[test]
fn a_formula_is_read_as_its_result() {
    for (kind, book) in BOOKS {
        let (_, table) = sheet(book, 0);
        assert_eq!(table.cell(2, 3).text, "1,358,024", "{kind}");
        assert_eq!(
            [2, 4].map(|column| table.cell(4, column).text),
            ["¥1,233,587", "TRUE"],
            "{kind}"
        );
        assert_eq!(table.cell(5, 4).text, "#DIV/0!", "{kind}");
    }
    // LibreOffice, which made the xls, writes 0 for a result that is a text.
    assert_eq!(sheet(XLSX, 0).1.cell(4, 3).text, "黒字");
}

// openpyxl writes a formula without its result, which Excel works out when it opens the file.
#[test]
fn a_formula_without_a_result_is_read_as_it_is_written() {
    let (names, _) = sheet(XLSX, 0);
    let place = names.iter().position(|name| name == "未計算").unwrap();
    let (_, table) = sheet(XLSX, place);
    assert_eq!([table.cell(0, 0).text, table.cell(1, 0).text], ["2", "=A1*3"]);
}

// XlsxWriter, which pandas writes with, saves 0 for each result, and asks Excel to work them out.
#[test]
fn a_formula_not_calculated_yet_is_read_as_it_is_written() {
    let rows = "<row r='1'><c><f>SUM(B1:C1)</f><v>0</v></c><c><v>0</v></c><c><v>5</v></c><c><f>C1*2</f><v>10</v></c>
        <c s='1'><f>TODAY()</f><v>0</v></c><c><f>_xlfn._xlws.SORT(B1:C1)</f><v/></c></row>";
    for (calculation, shown) in [
        (
            "<calcPr calcId='124519' fullCalcOnLoad='1'/>",
            ["=SUM(B1:C1)", "0", "5", "10", "=TODAY()", "=SORT(B1:C1)"],
        ),
        (
            "<calcPr calcId='191029'/>",
            ["0", "0", "5", "10", "1900/1/0", "=SORT(B1:C1)"],
        ),
    ] {
        let (_, table) = sheet(&xlsx_with(calculation, &[], &[0, 14], rows), 0);
        assert_eq!(row(&table, 0), shown);
    }
}

// Excel writes the result of `=IF(B1="","",B1)` as a text without letters, and shows an empty cell.
#[test]
fn a_formula_whose_result_is_an_empty_text_shows_nothing() {
    let book = xlsx(
        &[],
        &[0],
        r#"<row r="1"><c r="A1" t="str"><f>IF(B1="","",B1)</f><v></v></c><c r="C1"><f>1+1</f></c></row>
           <row r="2"><c r="A2"><f>A1</f><v/></c><c r="B2" t="str"><f>C1</f><v>済</v></c></row>"#,
    );
    let (_, table) = sheet(&book, 0);
    assert_eq!(row(&table, 0), ["", "", "=1+1"]);
    assert_eq!(row(&table, 1), ["=A1", "済"]);
}

// Condition 3: calamine says these as Excel in English shows them.
#[test]
fn the_formats_excel_names_by_number_alone_are_those_of_excel_in_japanese() {
    // The last two are of the file's own, whose codes are the same as calamine's for others.
    let codes = [(164, "#,##0 ;(#,##0)"), (165, "mm-dd-yy")];
    let kinds = [37, 40, 41, 14, 22, 47, 58, 164, 165];
    let values = [-1234., -1234.5, 0., 46378., 46378.5, 0.00065, 46378., -1234., 46378.];
    let cells: Vec<String> = (values.iter().enumerate())
        .map(|(kind, value)| format!("<c s='{kind}'><v>{value}</v></c>"))
        .collect();
    let book = xlsx(&codes, &kinds, &format!("<row r='1'>{}</row>", cells.concat()));
    let shown = [
        "-1,234",
        "-1,234.50",
        "-",
        "2026/12/22",
        "2026/12/22 12:00",
        "00:56.2",
        "令和8年12月22日",
        "(1,234)",
        "12-22-26",
    ];
    assert_eq!(row(&sheet(&book, 0).1, 0), shown);
}

// Condition 3, of files that write their dates in words (ISO 8601), as Excel's 「Strict Open XML」 does.
#[test]
fn a_date_written_in_words_and_a_text_are_read_as_their_cells_show_them() {
    let codes = [(164, r#"yyyy"年"m"月"d"日""#), (165, r#"@"様""#), (166, ";;;")];
    let book = xlsx(
        &codes,
        &[164, 21, 165, 166],
        r#"<row r="1"><c s="0" t="d"><v>2026-12-22</v></c><c s="1" t="d"><v>2026-12-22T13:05:09</v></c>
             <c s="2" t="str"><v>田中</v></c><c s="3" t="b"><v>1</v></c><c s="0" t="d"><v>12月</v></c></row>"#,
    );
    let (_, table) = sheet(&book, 0);
    // `;;;` is how TRUE is hidden under a box that is checked.
    assert_eq!(row(&table, 0), ["2026年12月22日", "13:05:09", "田中様", "", "12月"]);
    assert!(table.cell(0, 0).number && !table.cell(0, 4).number);
}

// Condition 3. Excel has 元年 in an attribute of its own, beside a code for those that do not know it.
#[test]
fn the_first_year_of_an_era_is_shown_as_the_file_says_it() {
    let code = |language: &str| {
        let shown = r#"ggge"年"m"月""#;
        format!("[$]{shown};@' x16r2:formatCode16='[$-{language}]{shown};@")
    };
    let (gannen, plain) = (code("ja-JP-x-gannen"), code("ja-JP"));
    let book = xlsx(
        &[(176, gannen.as_str()), (177, plain.as_str())],
        &[176, 177],
        "<row r='1'><c s='0'><v>43586</v></c><c s='1'><v>43586</v></c><c s='0'><v>46378</v></c></row>",
    );
    assert_eq!(row(&sheet(&book, 0).1, 0), ["令和元年5月", "令和1年5月", "令和8年12月"]);
}

#[test]
fn an_xls_shows_its_numbers_and_texts_by_the_formats_it_has() {
    // `#,##0"件";-#,##0"件";0;"→"@`, in UTF-16.
    let code: Vec<u8> = "#,##0\"件\";-#,##0\"件\";0;\"→\"@"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let format = [&(code.len() as u16 / 2).to_le_bytes()[..], &[1], &code].concat();
    let text = record(0x0204, &[&1u16.to_le_bytes(), &[0; 4], &[2, 0, 0], b"ok"]);
    let yes = record(0x0205, &[&2u16.to_le_bytes(), &[0; 4], &[1, 0]]);
    let (_, table) = sheet(&xls(0x0600, 0, &format, &[number_record(0, 1234.), text, yes]), 0);
    assert_eq!([0, 1, 2].map(|at| row(&table, at)), [["1,234件"], ["→ok"], ["→TRUE"]]);

    // `0"件";"▲"0"ｶﾌﾞ"` in Shift_JIS, as Excel 95 wrote it.
    let code = b"0\"\x8C\x8F\";\"\x81\xA3\"0\"\xB6\xCC\xDE\"";
    let format = [&[code.len() as u8][..], code].concat();
    let numbers = [number_record(0, 10.), number_record(1, -5.)];
    let book = xls(0x0500, 0, &format, &numbers);
    // A Mac has a number of its own for the same encoding.
    let mut of_a_mac = book.clone();
    let says = record(0x0042, &[&932u16.to_le_bytes()]);
    let at = book.windows(says.len()).position(|bytes| bytes == says).unwrap();
    of_a_mac[at + 4..at + 6].copy_from_slice(&10001u16.to_le_bytes());
    for book in [book, of_a_mac] {
        let (_, table) = sheet(&book, 0);
        assert_eq!([row(&table, 0), row(&table, 1)], [["10件"], ["▲5ｶﾌﾞ"]]);
    }
}

// Condition 5.
#[test]
fn merged_cells_are_read_as_one() {
    let title = Merged {
        top: 0,
        left: 0,
        bottom: 0,
        right: 4,
    };
    let total = Merged {
        top: 4,
        left: 0,
        bottom: 5,
        right: 0,
    };
    for (kind, book) in BOOKS {
        let (_, table) = sheet(book, 0);
        assert_eq!(row(&table, 0), ["2026年度 売上"], "{kind}");
        assert_eq!(table.cell(4, 0).text, "合計", "{kind}");
        let mut merged = table.merged().to_vec();
        merged.sort_by_key(|merged| merged.top);
        assert_eq!(merged, [title, total], "{kind}");
    }
}

// Condition 8.
#[test]
fn a_file_that_is_broken_or_has_a_password_is_refused() {
    // The record after the first says how the rest is locked, in an xls that has a password.
    let mut locked_xls = XLS.to_vec();
    let first = [0x09, 0x08, 0x10, 0x00, 0x00, 0x06, 0x05, 0x00];
    let at = XLS.windows(8).position(|bytes| bytes == first).unwrap() + 4 + 0x10;
    locked_xls[at..at + 2].copy_from_slice(&[0x2F, 0x00]);
    // The first way there was to lock one, by a password alone.
    let mut old_locked_xls = locked_xls.clone();
    old_locked_xls[at + 4..at + 6].fill(0);
    for locked in [WITH_PASSWORD, &locked_xls, &old_locked_xls] {
        assert_eq!(read(locked.to_vec(), 0), Contents::Refused(LOCKED.into()));
    }

    let refused = Contents::Refused(BROKEN.into());
    assert_eq!(read(Vec::new(), 0), refused);
    assert_eq!(read(b"name,price\n".to_vec(), 0), refused);
    for (kind, book) in BOOKS {
        assert_eq!(read(book[..book.len() / 3].to_vec(), 0), refused, "{kind}");
        // No sheet of that number.
        assert_eq!(read(book.to_vec(), 9), refused, "{kind}");
    }
}

#[test]
fn a_sheet_that_is_a_chart_has_no_cell() {
    let (names, _) = sheet(XLSX, 0);
    let place = names.iter().position(|name| name == "グラフ").unwrap();
    assert!(sheet(XLSX, place).1.is_empty());

    // An xls has the numbers its chart draws as the cells of its sheet.
    let general = [&[7, 0, 0][..], b"General"].concat();
    let numbers = [number_record(0, 1.), number_record(1, 2.)];
    assert!(sheet(&xls(0x0600, 2, &general, &numbers), 0).1.is_empty());
    assert!(!sheet(&xls(0x0600, 0, &general, &numbers), 0).1.is_empty());
}

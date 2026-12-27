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
    xlsx_by("Microsoft Excel", "", codes, kinds, rows)
}

/// As [`xlsx`], which says `application` wrote it, with `calculation` after the sheets of the workbook, in XML.
fn xlsx_by(application: &str, calculation: &str, codes: &[(u32, &str)], kinds: &[u32], rows: &str) -> Vec<u8> {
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
            "docProps/app.xml",
            format!("<Properties><Application>{application}</Application></Properties>"),
        ),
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
    xls_with(&[], version, sheet, format, cells)
}

/// As [`xls`], with the records `more` before the sheet's.
fn xls_with(more: &[u8], version: u16, sheet: u8, format: &[u8], cells: &[Vec<u8>]) -> Vec<u8> {
    let begins = |kind: u16| record(0x0809, &[&version.to_le_bytes(), &kind.to_le_bytes(), &[0; 4]]);
    let ends = record(0x000A, &[]);
    let name: &[u8] = if version == 0x0600 { b"\x01\0a" } else { b"\x01a" };
    let book = |sheet_at: u32| {
        [
            begins(0x0005),
            // Shift_JIS, where a text says no other encoding.
            record(0x0042, &[&932u16.to_le_bytes()]),
            more.to_vec(),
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

    // It writes that of a 「データ テーブル」 of Excel without letters.
    let rows = "<row r='1'><c><f t='dataTable' ref='A1:A2' r1='C1'/><v/></c><c><v>1</v></c></row>";
    assert_eq!(row(&sheet(&xlsx(&[], &[0], rows), 0).1, 0), ["", "1"]);
}

// XlsxWriter, which pandas writes with, saves 0 for each result it is not given, and asks Excel to work them out.
// PhpSpreadsheet does it as Laravel Excel has it write, in a text. Apache POI and NPOI save 0 too, unless they have
// calculated, and keep what Excel saved in the file they start from, which they ask Excel to calculate again. EPPlus, which
// asks it as well, saves the results it has worked out alone.
#[test]
fn a_formula_not_calculated_yet_is_read_as_it_is_written() {
    let zeros = "<row r='1'><c><f>SUM(B1:C1)</f><v>0</v></c><c><v>0</v></c><c><v>5</v></c>
        <c s='1'><f>TODAY()</f><v>0</v></c><c t='str'><f>T(B1)</f><v></v></c>
        <c><f>_xlfn._xlws.SORT(B1:C1)</f><v/></c></row>";
    let with_a_result = format!("{zeros}<row r='2'><c><f>C1*2</f><v>10</v></c></row>");
    let as_written = ["=SUM(B1:C1)", "0", "5", "=TODAY()", "", "=SORT(B1:C1)"];
    let results = ["0", "0", "5", "1900/1/0", "", "=SORT(B1:C1)"];
    let texts = zeros.replace("<c><f>SUM", "<c t='str'><f>SUM");
    // A text without letters is a result Apache POI has worked out.
    let alone = zeros.replace("<c t='str'><f>T(B1)</f><v></v></c>", "<c><v/></c>");
    let (with_a_result, texts, alone) = (with_a_result.as_str(), texts.as_str(), alone.as_str());
    let (excel, poi) = ("Microsoft Excel", "Apache POI");
    let of_xlsxwriter = "<calcPr calcId='124519' fullCalcOnLoad='1'/>";
    let from_a_file_of_excel = "<calcPr calcId='191029' fullCalcOnLoad='true'/>";
    for (application, calculation, rows, shown) in [
        (excel, of_xlsxwriter, zeros, as_written),
        (excel, of_xlsxwriter, with_a_result, as_written),
        (excel, "<calcPr calcId='124519'/>", zeros, results),
        (excel, "<calcPr calcId='999999' fullCalcOnLoad='1'/>", texts, as_written),
        (excel, "<calcPr calcId='999999' fullCalcOnLoad='0'/>", zeros, results),
        (excel, "<x:calcPr fullCalcOnLoad='1'/>", zeros, results),
        (poi, "", alone, as_written),
        (poi, "", zeros, results),
        (poi, "", with_a_result, results),
        ("NPOI", "", alone, as_written),
        (excel, from_a_file_of_excel, zeros, as_written),
        (excel, from_a_file_of_excel, with_a_result, results),
        (excel, "<calcPr calcId='0' fullCalcOnLoad='1'/>", zeros, as_written),
    ] {
        let (_, table) = sheet(&xlsx_by(application, calculation, &[], &[0, 14], rows), 0);
        assert_eq!(row(&table, 0), shown, "{application} {calculation}");
    }
}

// Of some cells Excel keeps what it shows apart, and has #VALUE! in them for what is older: the errors that came after
// #N/A, stocks and the like, and the pictures placed in cells, which XlsxWriter writes so too.
#[test]
fn a_cell_whose_value_is_kept_apart_is_read_as_excel_shows_it() {
    let cells: String = (["A1", "B1", "C1", "D1", "E1"].iter().zip(1..))
        .map(|(name, value)| format!(r#"<c r="{name}" t="e" vm="{value}"><v>#VALUE!</v></c>"#))
        .collect();
    let rows = format!(r#"<row r="1">{cells}<c r="F1" t="e"><v>#VALUE!</v></c></row>"#);
    let blocks: String = [0, 1, 3, 4, 5]
        .map(|value| format!(r#"<bk><extLst><ext uri="a"><xlrd:rvb i="{value}"/></ext></extLst></bk>"#))
        .concat();
    let places: String = [0, 1, 2, 3, 4]
        .map(|place| format!(r#"<bk><rc t="2" v="{place}"/></bk>"#))
        .concat();
    let metadata = format!(
        r#"<metadata><metadataTypes count="2"><metadataType name="XLDAPR"/><metadataType name="XLRICHVALUE"/>
           </metadataTypes><futureMetadata name="XLRICHVALUE">{blocks}</futureMetadata>
           <cellMetadata count="1"><bk><rc t="1" v="0"/></bk></cellMetadata>
           <valueMetadata count="5">{places}</valueMetadata></metadata>"#
    );
    let structures = r#"<rvStructures count="5"><s t="_error"><k n="colOffset" t="i"/><k n="errorType" t="i"/></s>
        <s t="_localImage"><k n="_rvRel:LocalImageIdentifier" t="i"/><k n="CalcOrigin" t="i"/></s>
        <s t="_linkedentitycore"><k n="%EntityId" t="s"/><k n="_DisplayString" t="s"/></s>
        <s t="_linkedentity"><k n="%cvi" t="r"/></s><s t="_error"><k n="errorType" t="i"/></s></rvStructures>"#;
    let values = r#"<rvData count="6"><rv s="0"><v>1</v><v>8</v></rv><rv s="1"><v>0</v><v>5</v></rv>
        <rv s="2"><v>a1</v><v>AT&amp;T INC.</v></rv><rv s="3"><v>2</v></rv><rv s="4"><v>13</v></rv><rv s="4"><v>17</v></rv></rvData>"#;
    let mut file = zip::ZipWriter::new_append(Cursor::new(xlsx(&[], &[0], &rows))).unwrap();
    for (name, part) in [
        ("xl/metadata.xml", metadata.as_str()),
        ("xl/richData/rdrichvaluestructure.xml", structures),
        ("xl/richData/rdrichvalue.xml", values),
    ] {
        file.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        file.write_all(part.as_bytes()).unwrap();
    }
    let (_, table) = sheet(&file.finish().unwrap().into_inner(), 0);
    assert_eq!(
        row(&table, 0),
        ["#SPILL!", "", "AT&T INC.", "#CALC!", "#BUSY!", "#VALUE!"]
    );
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

// xlwt, which pandas wrote xls files with, saves a text without letters for each result. Of another program, it is one.
// Apache POI saves 0 for each it has not calculated, and asks Excel to calculate the formula, or the sheet, or the book.
// JExcelApi saves 4 for each it adds to a file, and asks it also of those the file had, with their results. OpenOffice
// asks it of the formulas it has calculated.
#[test]
fn a_formula_of_an_xls_without_its_result_is_read_as_it_is_written() {
    let (empty, zero) = ([3, 0, 0, 0, 0, 0, 0xFF, 0xFF], [0; 8]);
    let [three, four] = [3f64, 4.].map(f64::to_le_bytes);
    let (saved, asks, of_jxl) = ([0; 6], [2, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0xE0, 0xFC]);
    // `1+2`: two numbers, and what adds them.
    let formula = |column: u8, (result, options): ([u8; 8], [u8; 6])| {
        let tokens = [7, 0, 0x1E, 1, 0, 0x1E, 2, 0, 0x03];
        record(0x0006, &[&[0, 0, column, 0, 0, 0], &result, &options, &tokens])
    };
    let general = [&[7, 0, 0][..], b"General"].concat();
    let by = |name: &str| record(0x005C, &[format!("{name:112}").as_bytes()]);
    let (by_xlwt, told_a_name, by_jxl) = (by("None"), by("sales"), by("Java Excel API v2.6.12"));
    let (by_calc, as_excel_95) = (by("\x04\0\0Calc"), by("\x04Calc"));
    let by_another = by("\x05\0\0sales");
    let asks_of_all = record(0x01C1, &[&[0xC1, 1], &[0; 6]]);
    for (more, [first, second], shown) in [
        (&by_xlwt, [(empty, saved), (empty, saved)], ["=1+2", "=1+2"]),
        (&told_a_name, [(empty, saved), (empty, saved)], ["=1+2", "=1+2"]),
        (&by_another, [(empty, saved), (three, saved)], ["", "3"]),
        (&by_another, [(zero, asks), (zero, saved)], ["=1+2", "0"]),
        (&by_another, [(zero, asks), (three, saved)], ["=1+2", "3"]),
        (&by_another, [(zero, asks), (four, asks)], ["0", "4"]),
        (&by_another, [(empty, asks), (zero, asks)], ["", "0"]),
        (&by_jxl, [(four, asks), (four, of_jxl)], ["4", "=1+2"]),
        (&by_jxl, [(empty, asks), (four, of_jxl)], ["", "=1+2"]),
        (&by_jxl, [(zero, asks), (four, of_jxl)], ["=1+2", "=1+2"]),
        (&told_a_name, [(empty, asks), (four, of_jxl)], ["", "=1+2"]),
        (&by_calc, [(zero, asks), (zero, asks)], ["0", "0"]),
        (&as_excel_95, [(zero, asks), (zero, asks)], ["0", "0"]),
        (&asks_of_all, [(zero, saved), (zero, saved)], ["=1+2", "=1+2"]),
        (&asks_of_all, [(empty, saved), (zero, saved)], ["", "=1+2"]),
    ] {
        let cells = [formula(0, first), formula(1, second)];
        let (_, table) = sheet(&xls_with(more, 0x0600, 0, &general, &cells), 0);
        assert_eq!(row(&table, 0), shown, "{first:?} {second:?}");
    }
    let asks_of_the_sheet = record(0x005E, &[&[0; 2]]);
    let cells = [asks_of_the_sheet, formula(0, (zero, saved)), formula(1, (zero, saved))];
    let (_, table) = sheet(&xls(0x0600, 0, &general, &cells), 0);
    assert_eq!(row(&table, 0), ["=1+2", "=1+2"]);
}

// Apache POI does not ask it of a formula entered over many cells, for which it saves 0 too. Excel does not either, of
// those it has calculated.
#[test]
fn a_formula_of_many_cells_of_an_xls_without_its_result_is_read_as_it_is_written() {
    let general = [&[7, 0, 0][..], b"General"].concat();
    let formula = |column: u8, result: f64, asks: u8, tokens: &[u8]| {
        let result = result.to_le_bytes();
        record(
            0x0006,
            &[&[0, 0, column, 0, 0, 0], &result, &[asks, 0, 0, 0, 0, 0], tokens],
        )
    };
    let sum = [7, 0, 0x1E, 1, 0, 0x1E, 2, 0, 0x03];
    // Of the cells A1 and B1, each of which says where the first is.
    let over_two = record(0x0221, &[&[0, 0, 0, 0, 0, 1], &[0; 6], &sum]);
    let there = [5, 0, 0x01, 0, 0, 0, 0];
    for (first, second, third, shown) in [
        (0., 0., 2, ["=1+2", "=1+2", "=1+2"]),
        (0., 0., 0, ["0", "0", "0"]),
        (0., 5., 2, ["0", "5", "=1+2"]),
    ] {
        let cells = [
            formula(0, first, 0, &there),
            over_two.clone(),
            formula(1, second, 0, &there),
            formula(2, 0., third, &sum),
        ];
        let (_, table) = sheet(&xls(0x0600, 0, &general, &cells), 0);
        assert_eq!(row(&table, 0), shown);
    }
}

// Those xls has no number for, as IFERROR, are named in records before the sheets', as Apache POI and xlwt name them.
#[test]
fn a_function_newer_than_xls_is_read_by_its_name() {
    let name = |name: &str| {
        record(
            0x0023,
            &[&[0; 6], &[name.len() as u8, 0], name.as_bytes(), &[2, 0, 0x1C, 0x17]],
        )
    };
    let more = [
        // The book itself, and what the functions are of: then which of the two each place in the formulas is.
        record(0x0018, &[&[0, 0, 0, 3], &[0; 11], b"TAX"]),
        record(0x01AE, &[&[1, 0, 1, 4]]),
        record(0x01AE, &[&[1, 0, 1, 0x3A]]),
        name("IFERROR"),
        name("_xlfn.EDATE"),
        record(0x0017, &[&[2, 0], &[0; 6], &[1, 0, 0xFE, 0xFF, 0xFE, 0xFF]]),
    ];
    let tokens = [
        // `A90=""`: the row of the cell, the empty text and the sign, some bytes of which are as those of a name.
        &[0x44u8, 0x59, 0, 0, 0xC0, 0x17, 0, 0, 0x0B][..],
        &[0x59, 1, 0, 1, 0, 0, 0],
        // `EDATE(1)`: the name, what it is given, and what calls it.
        &[0x59, 1, 0, 2, 0, 0, 0, 0x1E, 1, 0, 0x42, 2, 0xFF, 0],
        // A table, and a name of the file itself.
        &[0x60, 0, 0, 0, 0, 0, 0, 0],
        &[0x59, 0, 0, 1, 0, 0, 0],
        &[0x42, 4, 0xFF, 0, 0x08],
    ]
    .concat();
    let formula = record(
        0x0006,
        &[&[0; 14], &[2, 0, 0, 0, 0, 0], &[tokens.len() as u8, 0], &tokens],
    );
    let general = [&[7, 0, 0][..], b"General"].concat();
    let (_, table) = sheet(&xls_with(&more.concat(), 0x0600, 0, &general, &[formula]), 0);
    assert_eq!(row(&table, 0), ["=A90=\"\"&IFERROR(EDATE(1),{…},TAX)"]);

    // One of the file's own macros; and a text that is no function.
    assert_eq!(xls::written(r#"User(TAX,A1)&"User(""#, &[]), r#"TAX(A1)&"User(""#);
}

// A record holds 8,224 bytes: the rest of a longer text goes on in others, each of which says how wide its letters are.
#[test]
fn a_long_text_that_is_the_result_of_a_formula_of_an_xls_is_read_whole() {
    let is_a_text = [0, 0, 0, 0, 0, 0, 0xFF, 0xFF];
    let formula = record(0x0006, &[&[0; 6], &is_a_text, &[0; 6], &[3, 0, 0x1E, 1, 0]]);
    let wide = [0x42, 0x30].repeat(4110);
    let text = record(0x0207, &[&5000u16.to_le_bytes(), &[1], &wide]);
    let more = record(0x003C, &[&[0], &[b'a'; 890]]);
    let general = [&[7, 0, 0][..], b"General"].concat();
    let (_, table) = sheet(&xls(0x0600, 0, &general, &[formula, text, more]), 0);
    assert_eq!(table.cell(0, 0).text, "あ".repeat(4110) + &"a".repeat(890));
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
             <c s="2" t="str"><v>田中</v></c><c s="3" t="b"><v>1</v></c><c s="0" t="d"><v>12月</v></c>
             <c s="0" t="str"><v>1_x000D_&#10;2</v></c></row>"#,
    );
    let (_, table) = sheet(&book, 0);
    // `;;;` is how TRUE is hidden under a box that is checked. The last is of a program that ends its lines as Windows
    // does: one break, not two.
    assert_eq!(
        row(&table, 0),
        ["2026年12月22日", "13:05:09", "田中様", "", "12月", "1\n2"]
    );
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
    // Condition 4: the result of a formula that is a text comes in the record after its own.
    let formula = [&[0u8, 0, 0, 0, 0, 0, 0xFF, 0xFF][..], &[0; 6], &[3, 0, 0x1E, 1, 0]].concat();
    let formula = record(0x0006, &[&3u16.to_le_bytes(), &[0; 4], &formula]);
    let result = record(0x0207, &[&[2, 0, 0], b"ok"]);
    let waiting = record(0x0205, &[&4u16.to_le_bytes(), &[0; 4], &[0x2B, 1]]);
    let cells = [number_record(0, 1234.), text, yes, formula, result, waiting];
    let (_, table) = sheet(&xls(0x0600, 0, &format, &cells), 0);
    assert_eq!(
        [0, 1, 2, 3, 4].map(|at| row(&table, at)),
        [["1,234件"], ["→ok"], ["→TRUE"], ["→ok"], ["#GETTING_DATA"]]
    );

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
    assert_eq!(read(vec![b'a'; MAX_TEXT + 1], 0), refused);
    for (kind, book) in BOOKS {
        assert_eq!(read(book[..book.len() / 3].to_vec(), 0), refused, "{kind}");
        // No sheet of that number.
        assert_eq!(read(book.to_vec(), 9), refused, "{kind}");
    }
}

// What a site or another program calls an xls is often a page or a text, which Excel opens too.
#[test]
fn a_text_named_as_an_excel_file_is_read_as_a_text() {
    for text in ["<table><tr><td>売上</td></tr></table>", "日付\t金額\n", ""] {
        assert_eq!(read(text.into(), 0), Contents::Text(text.into()));
    }
}

// calamine makes a cell of each between the first and the last of an xls, which takes more memory than there may be.
#[test]
fn an_xls_whose_cells_are_far_apart_says_why_it_is_not_shown() {
    let last = [
        &u16::MAX.to_le_bytes()[..],
        &255u16.to_le_bytes(),
        &[0; 2],
        &1f64.to_le_bytes(),
    ]
    .concat();
    let cells = [number_record(0, 1.), record(0x0203, &[&last])];
    let general = [&[7, 0, 0][..], b"General"].concat();
    let book = xls(0x0600, 0, &general, &cells);
    assert_eq!(read(book, 0), Contents::Refused(TOO_WIDE.into()));
}

// Condition 6: the window is given all of them, in one answer of 64 MiB at most (`reader.rs`).
#[test]
fn a_sheet_of_100_000_rows_is_read_whole() {
    let rows: String = (1..=100_000)
        .map(|row| format!("<row><c t='str'><v>r{row}</v></c><c s='1'><v>{row}</v></c></row>"))
        .collect();
    let read = read(xlsx(&[], &[0, 14], &rows), 0);
    assert!(serde_json::to_vec(&read).unwrap().len() < 64 * 1024 * 1024);
    let Contents::Sheet { table, .. } = read else {
        panic!("a sheet");
    };
    assert_eq!((table.row_count(), table.is_cut()), (100_000, false));
    assert_eq!(row(&table, 99_999), ["r100000", "2173/10/14"]);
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

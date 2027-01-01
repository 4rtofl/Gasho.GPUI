// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text and the tables of a doc, as the docx that is laid out in its place (`word.rs`): the paragraphs, with the
//! numbers and the bullets of the lists, how large each text is and whether it is bold, struck through or raised, what
//! goes from right to left, where a new page starts, and the tables, in one font on pages of A4. The pictures, the
//! notes, and what is over and under each page are left out.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Write};
use std::mem;

use docboss_cfb::codepage::{decode, encode_char, is_single_byte};
use docboss_model::{
    Block, Break, Document, Drawing, Inline, Level, NumberFormat, NumberingRef, Paragraph, RevisionKind, Run,
    RunContent, RunProperties, SectionBreak, Table, TableRow, VerticalAlign, VerticalMerge, linear_text, number_label,
};
use zip::result::ZipResult;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::office::{OWN, in_unicode, is_of_symbols, is_unseen};

/// What each text of [`body`] comes after.
pub(super) const TEXT: &str = r#"<w:t xml:space="preserve">"#;

const NAMESPACE: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;

/// The size of a page, and what is left around what is on it, in twentieths of a point, as every length here.
pub(super) struct Page {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) margin: i32,
}

/// A4 with an inch around.
pub(super) const A4: Page = Page {
    width: 11906,
    height: 16838,
    margin: 1440,
};
/// How wide the text of a page is.
const WIDTH: i32 = A4.width - 2 * A4.margin;
/// How far each level of a list is from the one it is in, and its text from its number.
const LEVEL: i32 = 360;
/// What is left on each side of the text of a cell.
const CELL_MARGIN: i32 = 108;

/// What an `EQ` field draws a character in: ○ ◯ 〇 □ △ ◇.
const ENCLOSING: [&str; 6] = ["○", "◯", "\u{3007}", "□", "△", "◇"];

/// A docx of `body` ([`body`]) on pages of `page`, with the parts docxide-pdf reads.
pub(super) fn docx(body: &str, page: &Page) -> ZipResult<Vec<u8>> {
    let styles = format!(
        r#"<w:styles {NAMESPACE}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{OWN}" w:hAnsi="{OWN}" w:eastAsia="{OWN}" w:cs="{OWN}"/><w:sz w:val="20"/><w:lang w:eastAsia="ja-JP"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="0"/></w:pPr></w:pPrDefault></w:docDefaults></w:styles>"#
    );
    let Page { width, height, margin } = page;
    let edge = margin / 2;
    let page = format!(
        r#"<w:sectPr><w:pgSz w:w="{width}" w:h="{height}"/><w:pgMar w:top="{margin}" w:right="{margin}" w:bottom="{margin}" w:left="{margin}" w:header="{edge}" w:footer="{edge}" w:gutter="0"/></w:sectPr>"#
    );
    let document = format!("<w:document {NAMESPACE}><w:body>{body}{page}</w:body></w:document>");
    let mut file = ZipWriter::new(Cursor::new(Vec::new()));
    // It is read at once, and goes nowhere.
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (part, xml) in [("word/styles.xml", styles), ("word/document.xml", document)] {
        file.start_file(part, options)?;
        file.write_all(xml.as_bytes())?;
    }
    Ok(file.finish()?.into_inner())
}

/// What the body of the docx of `document` has, whose text is in `code_page` if it is of a Word before 97.
pub(super) fn body(document: &Document, code_page: Option<u32>) -> String {
    let mut body = Body {
        document,
        counts: HashMap::new(),
        started: HashSet::new(),
        starts_page: false,
        breaks_page: false,
        in_cell: false,
        code_page,
        look: String::new(),
        xml: String::new(),
    };
    for (at, section) in document.sections.iter().enumerate() {
        // The first starts one whatever it says.
        body.starts_page |= at > 0
            && matches!(
                section.properties.start,
                SectionBreak::NextPage | SectionBreak::EvenPage | SectionBreak::OddPage
            );
        body.blocks(&section.blocks, WIDTH);
    }
    body.xml
}

struct Body<'a> {
    document: &'a Document,
    /// The number that each level of a list has got to, if it has one since the last above it.
    counts: HashMap<i64, [Option<u32>; 9]>,
    /// What paragraphs have referred to a list by, and at which level.
    started: HashSet<(i64, u8)>,
    /// Whether what comes next is at the top of a page.
    starts_page: bool,
    /// Whether a page ends within the paragraph being written: docxide-pdf ends no other in the same one.
    breaks_page: bool,
    /// Whether it is in a cell of a table, where docxide-pdf ends none.
    in_cell: bool,
    /// What the text of the doc is in, if it is of a Word before 97.
    code_page: Option<u32>,
    /// The `<w:rPr>` of a field that has no result, which is told of its code alone.
    look: String,
    xml: String,
}

impl<'a> Body<'a> {
    /// `blocks`, where the text is `width` wide.
    fn blocks(&mut self, blocks: &'a [Block], width: i32) {
        for block in blocks {
            match block {
                Block::Paragraph(paragraph) => self.paragraph(paragraph, width),
                Block::Table(table) => {
                    if mem::take(&mut self.starts_page) {
                        self.xml += "<w:p><w:pPr><w:pageBreakBefore/></w:pPr></w:p>";
                    }
                    self.table(table, width);
                }
            }
        }
    }

    fn paragraph(&mut self, paragraph: &'a Paragraph, width: i32) {
        let Document { styles, numbering, .. } = self.document;
        let style = paragraph.style_id.as_deref();
        let mark = styles.resolve_run(style, &paragraph.mark);
        self.breaks_page = false;
        self.look = size_and_weight(&mark);
        let before = mem::take(&mut self.xml);
        let mut boxes = Vec::new();
        self.inlines(&paragraph.inlines, style, &mut boxes);
        let runs = mem::replace(&mut self.xml, before);
        // One deleted while its changes were tracked, or hidden to its end, has no line left, and no number.
        if runs.is_empty() && boxes.is_empty() && (has_deleted(&paragraph.inlines) || mark.is_hidden()) {
            return;
        }
        let properties = styles.resolve_paragraph(paragraph, numbering);
        self.xml += "<w:p><w:pPr>";
        if mem::take(&mut self.starts_page) || properties.page_break_before == Some(true) {
            self.xml += "<w:pageBreakBefore/>";
        }
        if properties.bidi == Some(true) {
            self.xml += "<w:bidi/>";
        }
        let label = properties
            .numbering
            .and_then(|list| self.label(list))
            .filter(|(_, label)| !label.is_empty());
        if let Some((level, label)) = label {
            let left = LEVEL * (i32::from(level.level) + 1);
            let mut its = mark;
            its.apply(&level.run);
            self.xml += &format!(
                r#"<w:ind w:left="{left}" w:hanging="{LEVEL}"/></w:pPr><w:r>{}"#,
                look(&its)
            );
            // docboss-doc has a • of its own for a bullet that the doc has no character of, whatever the font.
            self.text_in(&label, its.fonts.ascii.as_deref().filter(|_| label != "•"));
            self.xml += "<w:tab/></w:r>";
        } else {
            self.xml += "</w:pPr>";
        }
        self.xml += &runs;
        self.xml += "</w:p>";
        for text_box in boxes {
            self.blocks(text_box, width);
        }
    }

    /// What is before the text of the next paragraph of `list`, its number or its bullet, and the level that says so.
    /// docboss-model can tell it too, but starts no list again where the doc does, and has every number under a heading
    /// start again.
    fn label(&mut self, list: NumberingRef) -> Option<(&'a Level, String)> {
        let numbering = &self.document.numbering;
        let instance = numbering.instance(list.num_id)?;
        let level_at = |level: u8| numbering.level(NumberingRef { level, ..list });
        let level = level_at(list.level)?;
        // Where the paragraphs that refer to the list by this number start it again.
        let again_at = |level: u8| {
            let (_, start) = instance.start_overrides.iter().find(|(its, _)| *its == level)?;
            let mut own = instance.level_overrides.iter();
            Some(own.find(|own| own.level == level).map_or(*start, |own| own.start))
        };
        let start_at = |level: u8| again_at(level).or_else(|| Some(level_at(level)?.start)).unwrap_or(1);
        let counts = self.counts.entry(instance.abstract_id).or_default();
        for (under, count) in (0..).zip(counts.iter_mut()).skip(usize::from(list.level) + 1) {
            // One can go on after some of the levels it is under.
            let goes_on = level_at(under).and_then(|level| level.restart_after);
            if goes_on.is_none_or(|from| list.level < from) {
                *count = None;
            }
        }
        let is_first = self.started.insert((list.num_id, list.level));
        let count = counts.get_mut(usize::from(list.level))?;
        *count = again_at(list.level)
            .filter(|_| is_first)
            .or_else(|| Some((*count)? + 1))
            .or_else(|| Some(start_at(list.level)));

        let font = level.run.fonts.ascii.as_deref();
        let text = match self.code_page {
            Some(code_page) => read(&level.text, font, code_page),
            None if level.format == NumberFormat::Bullet => level.text.chars().map(|its| bullet(font, its)).collect(),
            None => level.text.clone(),
        };
        if level.format == NumberFormat::Bullet {
            // Of one of two bytes docboss-doc has the first alone.
            return Some((level, text.replace(char::REPLACEMENT_CHARACTER, "•")));
        }
        let mut label = String::new();
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            // `%1` is the number of the first level.
            let digit = characters.next_if(|next| character == '%' && ('1'..='9').contains(next));
            let Some(of) = digit.and_then(|digit| digit.to_digit(10)) else {
                label.push(character);
                continue;
            };
            let of = of as u8 - 1;
            let value = counts[usize::from(of)].unwrap_or_else(|| start_at(of));
            let format = level_at(of)
                .filter(|_| !level.legal)
                .map_or(&NumberFormat::Decimal, |level| &level.format);
            let own = match format {
                NumberFormat::Other(name) => written(name, value),
                _ => None,
            };
            label += &own.unwrap_or_else(|| number_label(format, value));
        }
        Some((level, label))
    }

    /// `inlines` of a paragraph of the style `style`. What is in its boxes of text is added to `boxes`.
    fn inlines(&mut self, inlines: &'a [Inline], style: Option<&str>, boxes: &mut Vec<&'a [Block]>) {
        for inline in inlines {
            match inline {
                Inline::Run(run) => self.run(run, style, boxes),
                Inline::Hyperlink(link) => self.inlines(&link.inlines, style, boxes),
                Inline::Field(field) if field.result.is_empty() => self.without_result(&field.instruction),
                Inline::Field(field) => self.inlines(&field.result, style, boxes),
                Inline::Revision(revision) if revision.kind == RevisionKind::Insertion => {
                    self.inlines(&revision.inlines, style, boxes);
                }
                _ => {}
            }
        }
    }

    /// What the field of the instruction `code` shows, if it is of a kind that a doc has no result of.
    fn without_result(&mut self, code: &str) {
        let code = code.trim_start();
        let end = code.find(|next: char| !next.is_ascii_alphabetic());
        let (name, rest) = code.split_at(end.unwrap_or(code.len()));
        let (name, rest) = (name.to_ascii_uppercase(), rest.trim());
        if !["EQ", "SYMBOL", "MACROBUTTON", "GOTOBUTTON"].contains(&name.as_str()) {
            return;
        }
        self.xml += &format!("<w:r>{}", self.look);
        match name.as_str() {
            // Word writes a text with its ruby, or a character in a circle, as one: the ruby is after what it is over, in
            // parentheses.
            "EQ" => self.text(drawn(rest, 0).trim()),
            "SYMBOL" => {
                if let Some((font, character)) = symbol_of(rest) {
                    self.symbol(Some(font), character);
                }
            }
            // It is after what a click on it runs, or goes to.
            _ => self.text(
                rest.split_once(char::is_whitespace)
                    .map_or("", |(_, shown)| shown.trim()),
            ),
        }
        self.xml += "</w:r>";
    }

    fn run(&mut self, run: &'a Run, style: Option<&str>, boxes: &mut Vec<&'a [Block]>) {
        let properties = self.document.styles.resolve_run(style, &run.properties);
        if properties.is_hidden() {
            return;
        }
        self.look = size_and_weight(&properties);
        self.xml += &format!("<w:r>{}", look(&properties));
        for content in &run.content {
            match content {
                RunContent::Text(text) => self.text_in(text, properties.fonts.ascii.as_deref()),
                RunContent::Tab => self.xml += "<w:tab/>",
                RunContent::Break(Break::Page) if !self.breaks_page && !self.in_cell => {
                    self.breaks_page = true;
                    self.xml += r#"<w:br w:type="page"/>"#;
                }
                RunContent::Break(_) | RunContent::CarriageReturn => self.xml += "<w:br/>",
                RunContent::NoBreakHyphen => self.text("-"),
                RunContent::Symbol { font, char } => self.symbol(font.as_deref(), *char),
                RunContent::Math(math) => self.text(&linear_text(&math.nodes)),
                RunContent::Drawing(drawing) => self.drawing(drawing, boxes),
                _ => {}
            }
        }
        self.xml += "</w:r>";
    }

    /// The text of `drawing`: its equation here, and what is in its boxes, or in those grouped in it, into `boxes`.
    fn drawing(&mut self, drawing: &'a Drawing, boxes: &mut Vec<&'a [Block]>) {
        if let Some(math) = &drawing.math {
            self.text(&linear_text(&math.nodes));
        }
        if !drawing.text_box.is_empty() {
            boxes.push(&drawing.text_box);
        }
        for member in &drawing.members {
            self.drawing(&member.drawing, boxes);
        }
    }

    /// `text`, which is in the font `font`: one of symbols, as Wingdings, has them at characters of its own, and before
    /// Word 97 at the places of letters.
    fn text_in(&mut self, text: &str, font: Option<&str>) {
        let has_japanese = !self.code_page.is_some_and(is_single_byte);
        let mut said = String::new();
        for character in text.chars() {
            // A space in any font, and what is typed in Japanese, which is in another font of the same text.
            let typed = character == '\u{A0}' || has_japanese && "§¨°±´¶×÷".contains(character);
            let its = font.filter(|_| !typed);
            let place = self
                .code_page
                .map_or(character.into(), |code_page| byte(code_page, character));
            if let Some(known) = its.and_then(|font| in_unicode(font, place)) {
                said.push(known);
            } else if its.is_some_and(is_of_symbols) && (0x21..=0xFF).contains(&place) {
                self.text(&mem::take(&mut said));
                self.symbol(font, 0xF000 + place);
            } else if ('\u{F020}'..='\u{F0FF}').contains(&character) {
                self.text(&mem::take(&mut said));
                self.symbol(font, character.into());
            } else {
                said.push(character);
            }
        }
        self.text(&said);
    }

    /// What `font`, one of symbols or not, has at `character`.
    fn symbol(&mut self, font: Option<&str>, character: u32) {
        let font = font.unwrap_or("Symbol");
        if let Some(known) = in_unicode(font, character) {
            self.text(&known.to_string());
        } else {
            self.xml += &format!(r#"<w:sym w:font="{}" w:char="{character:04X}"/>"#, escaped(font));
        }
    }

    fn text(&mut self, text: &str) {
        if !text.is_empty() {
            self.xml += &format!("{TEXT}{}</w:t>", escaped(text));
        }
    }

    fn table(&mut self, table: &'a Table, width: i32) {
        let columns = columns(table, width);
        let whole: i32 = columns.iter().sum();
        let from_right = table.properties.bidi_visual;
        self.xml += "<w:tbl><w:tblPr>";
        if from_right {
            self.xml += "<w:bidiVisual/>";
        }
        self.xml += &format!(r#"<w:tblW w:w="{whole}" w:type="dxa"/><w:tblBorders>"#);
        for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
            self.xml += &format!(r#"<w:{side} w:val="single" w:sz="4" w:space="0" w:color="auto"/>"#);
        }
        self.xml += r#"</w:tblBorders><w:tblLayout w:type="fixed"/><w:tblCellMar>"#;
        for side in ["left", "right"] {
            self.xml += &format!(r#"<w:{side} w:w="{CELL_MARGIN}" w:type="dxa"/>"#);
        }
        self.xml += "</w:tblCellMar></w:tblPr><w:tblGrid>";
        for column in &columns {
            self.xml += &format!(r#"<w:gridCol w:w="{column}"/>"#);
        }
        self.xml += "</w:tblGrid>";
        let in_cell = mem::replace(&mut self.in_cell, true);
        for row in table.rows.iter().filter(|row| !row.cells.is_empty()) {
            let before = before(row, &table.grid, columns.len());
            let spans: usize = row.cells.iter().map(|cell| cell.span() as usize).sum();
            // docxide-pdf turns the cells around, and leaves this many columns on the left all the same.
            let on_left = if from_right {
                columns.len().saturating_sub(before + spans)
            } else {
                before
            };
            self.xml += &format!(r#"<w:tr><w:trPr><w:gridBefore w:val="{on_left}"/></w:trPr>"#);
            let mut left = &columns[before..];
            for cell in &row.cells {
                let (over, rest) = left.split_at(left.len().min(cell.span() as usize));
                left = rest;
                let (span, width) = (over.len(), over.iter().sum::<i32>());
                self.xml +=
                    &format!(r#"<w:tc><w:tcPr><w:tcW w:w="{width}" w:type="dxa"/><w:gridSpan w:val="{span}"/>"#);
                self.xml += match cell.properties.vertical_merge {
                    Some(VerticalMerge::Restart) => r#"<w:vMerge w:val="restart"/>"#,
                    Some(VerticalMerge::Continue) => "<w:vMerge/>",
                    None => "",
                };
                self.xml += "</w:tcPr>";
                // What is in one joined to the one over it is not seen, and its numbers are not counted.
                if cell.properties.vertical_merge != Some(VerticalMerge::Continue) {
                    self.blocks(&cell.blocks, width - 2 * CELL_MARGIN);
                }
                // A cell ends with a paragraph.
                if !self.xml.ends_with("</w:p>") {
                    self.xml += "<w:p/>";
                }
                self.xml += "</w:tc>";
            }
            self.xml += "</w:tr>";
        }
        self.xml += "</w:tbl>";
        self.in_cell = in_cell;
    }
}

/// How many of the `count` columns of a table are left of `row`, which can start more to the right than another: those
/// before the ones as wide as its cells are, in the `grid` the doc has. docboss-doc tells only over how many columns each
/// cell is, and how wide.
fn before(row: &TableRow, grid: &[i32], count: usize) -> usize {
    let spans: usize = row.cells.iter().map(|cell| cell.span() as usize).sum();
    if grid.len() != count || spans >= count {
        return 0;
    }
    // How much wider or narrower than its columns each cell is, all together, with the first at `start`.
    let apart = |start: usize| -> i64 {
        let mut at = start;
        let mut apart = 0;
        for cell in &row.cells {
            let over = &grid[at..at + cell.span() as usize];
            at += over.len();
            let columns: i64 = over.iter().map(|column| i64::from(*column)).sum();
            apart += cell
                .properties
                .width
                .map_or(0, |width| (i64::from(width) - columns).abs());
        }
        apart
    };
    // A row has at most 63 cells: one that starts after more columns than that is of a broken file.
    (0..=(count - spans).min(63))
        .min_by_key(|start| apart(*start))
        .unwrap_or(0)
}

/// How wide each column of `table` is: as in the doc, unless that is wider than `width` in all.
fn columns(table: &Table, width: i32) -> Vec<i32> {
    let spans = |row: &TableRow| row.cells.iter().map(|cell| cell.span() as usize).sum::<usize>();
    let count = table.rows.iter().map(spans).max().unwrap_or(0).max(1);
    if table.grid.len() < count {
        return vec![(width / count as i32).max(1); count];
    }
    let whole: i64 = table.grid.iter().map(|column| i64::from(*column)).sum();
    let fit = |column: i32| {
        if whole > i64::from(width) {
            (i64::from(column) * i64::from(width) / whole) as i32
        } else {
            column
        }
    };
    table.grid.iter().map(|column| fit(*column).max(1)).collect()
}

/// The `<w:rPr>` of what is kept of the look of a text of `properties`.
fn look(properties: &RunProperties) -> String {
    let mut look = String::from("<w:rPr>");
    // Word has a weight and a size apart (`Cs`) for a text from right to left, and for one of Thai and the like.
    let from_right = properties.right_to_left == Some(true);
    let (bold, size, its) = if from_right || properties.complex_script == Some(true) {
        look += if from_right { "<w:rtl/>" } else { "<w:cs/>" };
        let size = properties.size_complex.or(properties.size);
        (properties.bold_complex == Some(true), size, "Cs")
    } else {
        (properties.is_bold(), properties.size, "")
    };
    if bold {
        look += &format!("<w:b{its}/>");
    }
    if properties.strike == Some(true) || properties.double_strike == Some(true) {
        look += "<w:strike/>";
    }
    if let Some(size) = size {
        // In halves of a point: Word's own go from 1 to 1638 points.
        look += &format!(r#"<w:sz{its} w:val="{}"/>"#, size.clamp(2, 3276));
    }
    look += match properties.vertical_align {
        Some(VerticalAlign::Superscript) => r#"<w:vertAlign w:val="superscript"/>"#,
        Some(VerticalAlign::Subscript) => r#"<w:vertAlign w:val="subscript"/>"#,
        _ => "",
    };
    look + "</w:rPr>"
}

/// What `character` is in a doc of a Word before 97, where each is a byte: docboss-doc has read them all as in
/// `code_page`, that of the language of the doc, those of a font of symbols too.
fn byte(code_page: u32, character: char) -> u32 {
    encode_char(code_page, character)
        // Its table has this at each byte that is no character.
        .filter(|_| character != char::REPLACEMENT_CHARACTER)
        .map_or(character.into(), u32::from)
}

/// `text` of a level of a list in the font `font`, in a doc of a Word before 97, for [`Body::text_in`] to write:
/// docboss-doc has each byte of it for a character, and has read none as in `code_page`.
fn read(text: &str, font: Option<&str>, code_page: u32) -> String {
    // Where Word has it from 97 on.
    let symbol = |character: char| match character {
        '\u{21}'..='\u{9F}' | '\u{A1}'..='\u{FF}' => char::from_u32(0xF000 + u32::from(character)),
        _ => Some(character),
    };
    if font.is_some_and(is_of_symbols) {
        return text.chars().filter_map(symbol).collect();
    }
    let bytes: Result<Vec<u8>, _> = text.chars().map(u8::try_from).collect();
    bytes.map_or(text.into(), |bytes| decode(code_page, &bytes).0)
}

/// Whether any of `inlines` was deleted while its changes were tracked.
fn has_deleted(inlines: &[Inline]) -> bool {
    inlines.iter().any(|inline| match inline {
        Inline::Revision(change) => change.kind == RevisionKind::Deletion || has_deleted(&change.inlines),
        Inline::Field(field) => has_deleted(&field.result),
        Inline::Hyperlink(link) => has_deleted(&link.inlines),
        _ => false,
    })
}

/// The look of a text as large and as bold as one of `properties`, and in its direction, but as that in nothing else.
fn size_and_weight(properties: &RunProperties) -> String {
    look(&RunProperties {
        strike: None,
        double_strike: None,
        vertical_align: None,
        ..properties.clone()
    })
}

/// `bullet` of a list, in the font `font`, for [`Body::text_in`] to write. docboss-doc has made some of them a character
/// of any font already, by its place in the font alone, whichever font it is.
fn bullet(font: Option<&str>, bullet: char) -> char {
    let of_wingdings = font.is_some_and(|font| font.eq_ignore_ascii_case("Wingdings"));
    // Where Word has it from 97 on.
    let place = match bullet {
        // What docboss-doc has for F0B7 too, that of Symbol.
        '•' if of_wingdings => '\u{F0A7}',
        '◦' => '\u{F06F}',
        '▪' => '\u{F0A8}',
        '➢' => '\u{F0D8}',
        '✓' => '\u{F0FC}',
        '❖' => '\u{F076}',
        ' '..='\u{FF}' => char::from_u32(0xF000 + u32::from(bullet)).unwrap_or(bullet),
        _ => bullet,
    };
    let of_symbols = font.is_some_and(is_of_symbols);
    match bullet {
        _ if of_symbols && ('\u{F020}'..='\u{F0FF}').contains(&place) => place,
        '\u{E000}'..='\u{F8FF}' => '•',
        _ => bullet,
    }
}

/// `value` as Word writes the numbers of a list in the format that docboss-doc names `format`, by its code (MSONFC in
/// \[MS-OSHARED\]). `None` for one that is written 1, 2, 3, and for the formats of other languages than Japanese.
fn written(format: &str, value: u32) -> Option<String> {
    fn nth(mut all: impl Iterator<Item = char>, value: u32) -> Option<String> {
        all.nth(value.checked_sub(1)? as usize).map(String::from)
    }
    let in_digits = |zero_to_nine: &str| -> Option<String> {
        let digits = value.to_string();
        let digits = digits
            .chars()
            .map(|digit| zero_to_nine.chars().nth(digit.to_digit(10)? as usize));
        digits.collect()
    };
    // The characters are no texts of a screen, to be translated: they are written by their numbers, with what they are
    // before them.
    // アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン
    let katakana = "\u{30a2}\u{30a4}\u{30a6}\u{30a8}\u{30aa}\u{30ab}\u{30ad}\u{30af}\u{30b1}\u{30b3}\u{30b5}\u{30b7}\
        \u{30b9}\u{30bb}\u{30bd}\u{30bf}\u{30c1}\u{30c4}\u{30c6}\u{30c8}\u{30ca}\u{30cb}\u{30cc}\u{30cd}\
        \u{30ce}\u{30cf}\u{30d2}\u{30d5}\u{30d8}\u{30db}\u{30de}\u{30df}\u{30e0}\u{30e1}\u{30e2}\u{30e4}\
        \u{30e6}\u{30e8}\u{30e9}\u{30ea}\u{30eb}\u{30ec}\u{30ed}\u{30ef}\u{30f2}\u{30f3}";
    // ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜｦﾝ
    let halfwidth = "\u{ff71}\u{ff72}\u{ff73}\u{ff74}\u{ff75}\u{ff76}\u{ff77}\u{ff78}\u{ff79}\u{ff7a}\u{ff7b}\u{ff7c}\
        \u{ff7d}\u{ff7e}\u{ff7f}\u{ff80}\u{ff81}\u{ff82}\u{ff83}\u{ff84}\u{ff85}\u{ff86}\u{ff87}\u{ff88}\
        \u{ff89}\u{ff8a}\u{ff8b}\u{ff8c}\u{ff8d}\u{ff8e}\u{ff8f}\u{ff90}\u{ff91}\u{ff92}\u{ff93}\u{ff94}\
        \u{ff95}\u{ff96}\u{ff97}\u{ff98}\u{ff99}\u{ff9a}\u{ff9b}\u{ff9c}\u{ff66}\u{ff9d}";
    // イロハニホヘトチリヌルヲワカヨタレソツネナラムウヰノオクヤマケフコエテアサキユメミシヱヒモセスン
    let iroha = "\u{30a4}\u{30ed}\u{30cf}\u{30cb}\u{30db}\u{30d8}\u{30c8}\u{30c1}\u{30ea}\u{30cc}\u{30eb}\u{30f2}\
        \u{30ef}\u{30ab}\u{30e8}\u{30bf}\u{30ec}\u{30bd}\u{30c4}\u{30cd}\u{30ca}\u{30e9}\u{30e0}\u{30a6}\
        \u{30f0}\u{30ce}\u{30aa}\u{30af}\u{30e4}\u{30de}\u{30b1}\u{30d5}\u{30b3}\u{30a8}\u{30c6}\u{30a2}\
        \u{30b5}\u{30ad}\u{30e6}\u{30e1}\u{30df}\u{30b7}\u{30f1}\u{30d2}\u{30e2}\u{30bb}\u{30b9}\u{30f3}";
    // It has none for ヰ and ヱ.
    // ｲﾛﾊﾆﾎﾍﾄﾁﾘﾇﾙｦﾜｶﾖﾀﾚｿﾂﾈﾅﾗﾑｳ
    let halfwidth_iroha = "\u{ff72}\u{ff9b}\u{ff8a}\u{ff86}\u{ff8e}\u{ff8d}\u{ff84}\u{ff81}\u{ff98}\u{ff87}\u{ff99}\u{ff66}\
        \u{ff9c}\u{ff76}\u{ff96}\u{ff80}\u{ff9a}\u{ff7f}\u{ff82}\u{ff88}\u{ff85}\u{ff97}\u{ff91}\u{ff73}";
    match format.strip_prefix("msonfc")?.parse::<u8>().ok()? {
        // 〇一二三四五六七八九
        10 | 17 => in_digits("\u{3007}\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}\u{516b}\u{4e5d}"),
        // 一二三四五六七八九 千 百 十
        11 | 33 | 35 | 37 | 39 => counted(
            value,
            "\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}\u{516b}\u{4e5d}",
            ["\u{5343}", "\u{767e}", "\u{5341}", ""],
            false,
        ),
        12 => nth(halfwidth.chars(), value),
        13 => nth(halfwidth_iroha.chars(), value),
        // ０１２３４５６７８９
        14 | 19 => in_digits("\u{ff10}\u{ff11}\u{ff12}\u{ff13}\u{ff14}\u{ff15}\u{ff16}\u{ff17}\u{ff18}\u{ff19}"),
        // 壱弐参四伍六七八九 阡 百 拾
        16 => counted(
            value,
            "\u{58f1}\u{5f10}\u{53c2}\u{56db}\u{4f0d}\u{516d}\u{4e03}\u{516b}\u{4e5d}",
            ["\u{9621}", "\u{767e}", "\u{62fe}", ""],
            true,
        ),
        18 | 28 => nth(('①'..='⑳').chain('㉑'..='㉟').chain('㊱'..='㊿'), value),
        20 => nth(katakana.chars(), value),
        21 => nth(iroha.chars(), value),
        26 => nth('⒈'..='⒛', value),
        27 => nth('⑴'..='⒇', value),
        29 => nth('㊀'..='㊉', value),
        // 甲乙丙丁戊己庚辛壬癸
        30 => nth(
            "\u{7532}\u{4e59}\u{4e19}\u{4e01}\u{620a}\u{5df1}\u{5e9a}\u{8f9b}\u{58ec}\u{7678}".chars(),
            value,
        ),
        // 子丑寅卯辰巳午未申酉戌亥
        31 => nth(
            "\u{5b50}\u{4e11}\u{5bc5}\u{536f}\u{8fb0}\u{5df3}\u{5348}\u{672a}\u{7533}\u{9149}\u{620c}\u{4ea5}".chars(),
            value,
        ),
        _ => None,
    }
}

/// `value`, of up to four digits, as 二十一: its `digits`, from the one for 1, each with that of `units` which tells its
/// place, from the thousands. A 1 is told before a unit if `ones`, as in 壱拾.
fn counted(value: u32, digits: &str, units: [&str; 4], ones: bool) -> Option<String> {
    let mut counted = String::new();
    for (place, unit) in [1000, 100, 10, 1].into_iter().zip(units) {
        let digit = value / place % 10;
        if digit > 1 || digit == 1 && (ones || place == 1) {
            counted.extend(digits.chars().nth(digit as usize - 1));
        }
        if digit > 0 {
            counted += unit;
        }
    }
    (1..10_000).contains(&value).then_some(counted)
}

/// The font and the character of a `SYMBOL` field of this `code`, as `183 \f "Symbol" \s 10`.
fn symbol_of(code: &str) -> Option<(&str, u32)> {
    let number = code.split_whitespace().next()?;
    let character = match number.strip_prefix("0x") {
        Some(digits) => u32::from_str_radix(digits, 16),
        None => number.parse(),
    };
    let font = code.split_once(r"\f").and_then(|(_, font)| {
        let font = font.trim_start();
        match font.strip_prefix('"') {
            Some(quoted) => quoted.split('"').next(),
            None => font.split_whitespace().next(),
        }
    });
    Some((font.unwrap_or(OWN), character.ok()?))
}

/// What `code`, of an `EQ` field, draws. It is in the parentheses of `within` others.
fn drawn(code: &str, within: usize) -> String {
    let mut said = String::new();
    // Those before the next parenthesis, as in `\o\ad(`.
    let mut switches = String::new();
    let mut characters = code.chars();
    while let Some(character) = characters.next() {
        let rest = characters.as_str();
        match character {
            '\\' if rest.starts_with(|next: char| next.is_ascii_alphabetic()) => {
                let (switch, after) = rest.split_at(rest.find(['\\', '(']).unwrap_or(rest.len()));
                switches += switch;
                characters = after.chars();
            }
            // How it looks, as in `\* "Font:ＭＳ 明朝"`.
            '\\' if rest.starts_with('*') => {
                characters = rest[rest.find('\\').unwrap_or(rest.len())..].chars();
            }
            // The character after it.
            '\\' => said.extend(characters.next()),
            '(' if !switches.is_empty() && within < 8 => {
                let (parts, after) = arguments(rest);
                characters = after.chars();
                let texts: Vec<String> = parts.iter().map(|part| drawn(part, within + 1)).collect();
                match (mem::take(&mut switches).chars().next(), &texts[..]) {
                    // With one that is lowered too, it is two rows of characters in one line.
                    (Some('o' | 'O'), [ruby, under @ ..])
                        if parts[0].contains("\\up")
                            && !under.is_empty()
                            && !parts.iter().any(|part| part.contains("\\do")) =>
                    {
                        said += &format!("{}({ruby})", under.concat());
                    }
                    (Some('o' | 'O'), [around, inside @ ..])
                        if ENCLOSING.contains(&around.trim()) && !inside.is_empty() =>
                    {
                        said += &inside.concat();
                    }
                    (Some('f' | 'F'), _) => said += &texts.join("/"),
                    _ => said += &texts.concat(),
                }
            }
            _ => said.push(character),
        }
    }
    said
}

/// What `code` has before the parenthesis that ends it, apart where it has a comma, and what is after that.
fn arguments(code: &str) -> (Vec<&str>, &str) {
    let (mut parts, mut from, mut within, mut escaped) = (Vec::new(), 0, 0, false);
    for (at, character) in code.char_indices() {
        match character {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '(' => within += 1,
            ')' if within > 0 => within -= 1,
            ')' => {
                parts.push(&code[from..at]);
                return (parts, &code[at + 1..]);
            }
            ',' | ';' if within == 0 => {
                parts.push(&code[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&code[from..]);
    (parts, "")
}

/// `text` within XML, without the characters XML does not take, and those that are not seen. docxide-pdf reads a tab as
/// one of Word.
pub(super) fn escaped(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped += "&amp;",
            '<' => escaped += "&lt;",
            '>' => escaped += "&gt;",
            '"' => escaped += "&quot;",
            '\t' => escaped.push(character),
            '\0'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}' => {}
            _ if is_unseen(character) => {}
            _ => escaped.push(character),
        }
    }
    escaped
}

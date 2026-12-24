// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text and the tables of a doc, as the docx that is laid out in its place (`word.rs`): the paragraphs, with the
//! numbers and the bullets of the lists, how large each text is and whether it is bold, and the tables, in one font on
//! pages of A4. The pictures, the notes, and what is over and under each page are left out.

use std::io::{Cursor, Write};

use docboss_model::{
    Block, Document, Inline, NumberingCounter, Paragraph, RevisionKind, Run, RunContent, Table, TableRow,
    VerticalMerge, linear_text,
};
use zip::result::ZipResult;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::office::LAST_RESORT;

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

/// A docx of `body` ([`body`]) on pages of `page`, with the parts docxide-pdf reads.
pub(super) fn docx(body: &str, page: &Page) -> ZipResult<Vec<u8>> {
    let styles = format!(
        r#"<w:styles {NAMESPACE}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{LAST_RESORT}" w:hAnsi="{LAST_RESORT}" w:eastAsia="{LAST_RESORT}" w:cs="{LAST_RESORT}"/><w:sz w:val="20"/><w:lang w:eastAsia="ja-JP"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="0"/></w:pPr></w:pPrDefault></w:docDefaults></w:styles>"#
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

/// What the body of the docx has.
pub(super) fn body(document: &Document) -> String {
    let mut body = Body {
        document,
        labels: document.numbering.counter(),
        xml: String::new(),
    };
    for section in &document.sections {
        body.blocks(&section.blocks, WIDTH);
    }
    body.xml
}

struct Body<'a> {
    document: &'a Document,
    /// The numbers and the bullets of the lists, in the order of their paragraphs.
    labels: NumberingCounter<'a>,
    xml: String,
}

impl<'a> Body<'a> {
    /// `blocks`, where the text is `width` wide.
    fn blocks(&mut self, blocks: &'a [Block], width: i32) {
        for block in blocks {
            match block {
                Block::Paragraph(paragraph) => self.paragraph(paragraph, width),
                Block::Table(table) => self.table(table, width),
            }
        }
    }

    fn paragraph(&mut self, paragraph: &'a Paragraph, width: i32) {
        self.xml += "<w:p>";
        let Document { styles, numbering, .. } = self.document;
        if let Some(list) = styles.resolve_paragraph(paragraph, numbering).numbering
            && let Some(label) = self.labels.next(list)
            && !label.is_empty()
        {
            let left = LEVEL * (i32::from(list.level) + 1);
            self.xml += &format!(r#"<w:pPr><w:ind w:left="{left}" w:hanging="{LEVEL}"/></w:pPr><w:r>"#);
            // A bullet of a font of symbols, which has no other character for it.
            self.text(&label.replace(|bullet: char| ('\u{E000}'..='\u{F8FF}').contains(&bullet), "•"));
            self.xml += "<w:tab/></w:r>";
        }
        let mut boxes = Vec::new();
        self.inlines(&paragraph.inlines, paragraph.style_id.as_deref(), &mut boxes);
        self.xml += "</w:p>";
        for text_box in boxes {
            self.blocks(text_box, width);
        }
    }

    /// `inlines` of a paragraph of the style `style`. What is in its boxes of text is added to `boxes`.
    fn inlines(&mut self, inlines: &'a [Inline], style: Option<&str>, boxes: &mut Vec<&'a [Block]>) {
        for inline in inlines {
            match inline {
                Inline::Run(run) => self.run(run, style, boxes),
                Inline::Hyperlink(link) => self.inlines(&link.inlines, style, boxes),
                Inline::Field(field) => self.inlines(&field.result, style, boxes),
                Inline::Revision(revision) if revision.kind == RevisionKind::Insertion => {
                    self.inlines(&revision.inlines, style, boxes);
                }
                _ => {}
            }
        }
    }

    fn run(&mut self, run: &'a Run, style: Option<&str>, boxes: &mut Vec<&'a [Block]>) {
        let properties = self.document.styles.resolve_run(style, &run.properties);
        if properties.is_hidden() {
            return;
        }
        self.xml += "<w:r><w:rPr>";
        if properties.is_bold() {
            self.xml += "<w:b/>";
        }
        if let Some(size) = properties.size {
            // In halves of a point: Word's own go from 1 to 1638 points.
            self.xml += &format!(r#"<w:sz w:val="{}"/>"#, size.clamp(2, 3276));
        }
        self.xml += "</w:rPr>";
        for content in &run.content {
            match content {
                RunContent::Text(text) => self.text(text),
                RunContent::Tab => self.xml += "<w:tab/>",
                RunContent::Break(_) | RunContent::CarriageReturn => self.xml += "<w:br/>",
                RunContent::NoBreakHyphen => self.text("-"),
                RunContent::Symbol { font, char } => {
                    let font = escaped(font.as_deref().unwrap_or("Symbol"));
                    self.xml += &format!(r#"<w:sym w:font="{font}" w:char="{char:04X}"/>"#);
                }
                RunContent::Math(math) => self.text(&linear_text(&math.nodes)),
                RunContent::Drawing(drawing) => {
                    if let Some(math) = &drawing.math {
                        self.text(&linear_text(&math.nodes));
                    }
                    boxes.push(&drawing.text_box);
                }
                _ => {}
            }
        }
        self.xml += "</w:r>";
    }

    fn text(&mut self, text: &str) {
        if !text.is_empty() {
            self.xml += &format!("{TEXT}{}</w:t>", escaped(text));
        }
    }

    fn table(&mut self, table: &'a Table, width: i32) {
        let columns = columns(table, width);
        let whole: i32 = columns.iter().sum();
        self.xml += &format!(r#"<w:tbl><w:tblPr><w:tblW w:w="{whole}" w:type="dxa"/><w:tblBorders>"#);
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
        for row in table.rows.iter().filter(|row| !row.cells.is_empty()) {
            self.xml += "<w:tr>";
            let mut left = &columns[..];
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
                self.blocks(&cell.blocks, width - 2 * CELL_MARGIN);
                // A cell ends with a paragraph.
                if !matches!(cell.blocks.last(), Some(Block::Paragraph(_))) {
                    self.xml += "<w:p/>";
                }
                self.xml += "</w:tc>";
            }
            self.xml += "</w:tr>";
        }
        self.xml += "</w:tbl>";
    }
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

/// `text` within XML, without the characters XML does not take.
pub(super) fn escaped(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped += "&amp;",
            '<' => escaped += "&lt;",
            '>' => escaped += "&gt;",
            '"' => escaped += "&quot;",
            '\0'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}' => {}
            _ => escaped.push(character),
        }
    }
    escaped
}
